#![no_std]
#![no_main]

mod display;
mod color;
mod vis;
mod colors;
mod encoder;
mod button;

use core::cell::RefCell;
use defmt::{debug, unwrap};
#[allow(unused_imports)]
use {defmt_rtt as _, panic_probe as _};
use embassy_executor::Spawner;
use embassy_rp::adc::{self, Adc, Async, Channel, Config};
use embassy_rp::{bind_interrupts, clocks, pac, pio, Peri, aon_timer};
use embassy_rp::aon_timer::{AlarmWakeMode, AonTimer, ClockSource};
use embassy_rp::gpio::{Input, Pull};
use embassy_rp::interrupt::typelevel::Handler;
use embassy_rp::peripherals::{DMA_CH0, DMA_CH1, PIO0, TRNG};
use embassy_rp::pio::Pio;
use embassy_sync::blocking_mutex::Mutex;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel;
use embassy_sync::signal::Signal;
use embassy_time::Duration;
use microfft::Complex32;
use rp_hub75::{on_dma_irq, Hub75Pins16, Hub75, Hub75Config, hub75_descriptors};
use crate::button::Debouncer;
use crate::color::Color;
use crate::display::{Fb, PANEL_CLOCK_HZ, PANEL_WIDTH};
use crate::encoder::{Direction, RotaryEncoder};
use crate::vis::{FullHeightVis, Vis};


#[derive(Clone, Copy, Debug)]
enum Pec11 {
    Right,
    Left,
}

/// The driver's frame-boundary work, in the DMA interrupt.
struct DmaIrqHandler;

impl Handler<embassy_rp::interrupt::typelevel::DMA_IRQ_0> for DmaIrqHandler {
    unsafe fn on_interrupt() {
        on_dma_irq();
    }
}


/// A `'static` place for a value, for the driver's `&'static mut` framebuffers.
macro_rules! mk_static {
    ($t:ty,$val:expr) => {{
        static STATIC_CELL: static_cell::StaticCell<$t> = static_cell::StaticCell::new();
        #[deny(unused_attributes)]
        let x = STATIC_CELL.uninit().write($val);
        x
    }};
}

const ADC_RESOLUTION: i32 = 4096;
const MIC_SAMPLE_BLOCK_SIZE: usize = PANEL_WIDTH * 2;
const READS_PER_SAMPLE: usize = 96;

// TODO this is a command... need trait?
struct ProcessSamples([f32; MIC_SAMPLE_BLOCK_SIZE]);
struct DrawSamples([Complex32; PANEL_WIDTH]);


enum Event {
    ButtonPressed(Pec11),
    EncoderRotatedCW(Pec11),
    EncoderRotatedCCW(Pec11),
    SamplesRead([f32; MIC_SAMPLE_BLOCK_SIZE]),
    SamplesProcessed([Complex32; PANEL_WIDTH]),
}

/// Channel for events from worker tasks to the orchestrator
static EVENT_CHANNEL: channel::Channel<CriticalSectionRawMutex, Event, 10> = channel::Channel::new();
static PROCESS_SAMPLES_HANDLER: Signal<CriticalSectionRawMutex, ProcessSamples> = Signal::new();
static DRAW_AMPLITUDES_HANDLER: Signal<CriticalSectionRawMutex, DrawSamples> = Signal::new();
static VIS: Mutex<CriticalSectionRawMutex, RefCell<Option<Vis>>> = Mutex::new(RefCell::new(None));

bind_interrupts!(struct Irqs {
    ADC_IRQ_FIFO => adc::InterruptHandler;
    DMA_IRQ_0 => DmaIrqHandler;
    PIO0_IRQ_0 => pio::InterruptHandler<PIO0>;
    POWMAN_IRQ_TIMER => embassy_rp::aon_timer::InterruptHandler;
    TRNG_IRQ => embassy_rp::trng::InterruptHandler<TRNG>;
});

#[embassy_executor::task]
async fn samples_read_task(
    mut adc: Adc<'static, Async>,
    mut adc_channel: Channel<'static>,
) {
    debug!("samples_read_task");
    let sender = EVENT_CHANNEL.sender();
    let mut samples = [0.0; MIC_SAMPLE_BLOCK_SIZE];

    loop {
        for i in 0..MIC_SAMPLE_BLOCK_SIZE {
            let mut sum = 0.0f32;
            for _ in 0..READS_PER_SAMPLE {
                sum += adc.read(&mut adc_channel).await.unwrap() as f32;
            }
            samples[i] = sum / READS_PER_SAMPLE as f32;
        }
        sender.send(Event::SamplesRead(samples)).await;
        samples = [0.0; MIC_SAMPLE_BLOCK_SIZE];
    }
}

#[embassy_executor::task]
async fn samples_processing_task() {
    debug!("samples_processing_task");
    let sender = EVENT_CHANNEL.sender();

    loop {
        let mut samples = PROCESS_SAMPLES_HANDLER.wait().await;
        let spectrum = microfft::real::rfft_128(&mut samples.0);
        spectrum[0].re = 0.0;
        sender.send(Event::SamplesProcessed(*spectrum)).await;
    }
}

#[embassy_executor::task]
async fn display_task(
    pio: Pio<'static, PIO0>,
    pins: Hub75Pins16,
    dma_ch0: Peri<'static, DMA_CH0>,
    dma_ch1: Peri<'static, DMA_CH1>,
) {
    debug!("display_task");

    // One framebuffer is the panel's at any moment and the other is this loop's;
    // a swap exchanges them.
    let fb0: &'static mut Fb = mk_static!(Fb, Fb::new());
    let fb1: &'static mut Fb = mk_static!(Fb, Fb::new());

    let hub75 = Hub75::new(
        pio,
        dma_ch0,
        dma_ch1,
        pins,
        clocks::clk_sys_freq(),
        Hub75Config::new(pac::Interrupt::DMA_IRQ_0).with_panel_clock_hz(PANEL_CLOCK_HZ),
        fb0,
        hub75_descriptors!(Fb),
    )
        .expect("failed to start the panel");

    let mut fb = fb1;

    loop {
        let samples = DRAW_AMPLITUDES_HANDLER.wait().await;
        VIS.lock(|v| v.borrow_mut().as_mut().unwrap().draw(fb, samples.0) );

        match hub75.swap(fb) {
            Ok(mut swap) => {
                swap.wait_for_done().await;
                fb = swap.wait();
            }
            Err((_error, returned)) => fb = returned,
        }
    }
}

#[embassy_executor::task]
async fn orchestration_task(mut aon: AonTimer<'static>) {
    debug!("orchestration_task");
    let receiver = EVENT_CHANNEL.receiver();

    // start counter so it can be used for selecting random colors on btn press
    aon.set_counter(0);
    aon.start();

    loop {
        match receiver.receive().await {
            Event::ButtonPressed(pec11) => {

                let color = Color::from((aon.now() % Color::count() as u64) as u8);
                match pec11 {
                    Pec11::Right => {
                        debug!("right PEC11 pressed");
                        VIS.lock(|v| v.borrow_mut().as_mut().unwrap().bottom_color(color))
                    },
                    Pec11::Left => {
                        debug!("left PEC11 pressed");
                        VIS.lock(|v| v.borrow_mut().as_mut().unwrap().top_color(color))
                    },
                }
            },
            Event::EncoderRotatedCW(pec11) => match pec11 {
                Pec11::Right => {
                    debug!("right PEC11 rotated CW");
                    VIS.lock(|v| v.borrow_mut().as_mut().unwrap().next_bottom_color())
                },
                Pec11::Left => {
                    debug!("left PEC11 rotated CW");
                    VIS.lock(|v| v.borrow_mut().as_mut().unwrap().next_top_color())
                },
            }
            Event::EncoderRotatedCCW(pec11) => match pec11 {
                Pec11::Right => {
                    debug!("right PEC11 rotated CCW");
                    VIS.lock(|v| v.borrow_mut().as_mut().unwrap().prev_bottom_color())
                },
                Pec11::Left => {
                    debug!("left PEC11 rotated CCW");
                    VIS.lock(|v| v.borrow_mut().as_mut().unwrap().prev_top_color())
                },
            }
            Event::SamplesRead(samples) => {
                PROCESS_SAMPLES_HANDLER.signal(ProcessSamples(samples));
            }
            Event::SamplesProcessed(samples) => {
                DRAW_AMPLITUDES_HANDLER.signal(DrawSamples(samples));
            }
        }
    }
}

#[embassy_executor::task(pool_size = 2)]
async fn button_task(
    input: Input<'static>,
    debounce_duration: Duration,
    button: Pec11
) {
    debug!("button_task");
    let mut btn = Debouncer::new(input, debounce_duration);
    let sender = EVENT_CHANNEL.sender();

    loop {
        btn.debounce().await;
        sender.send(Event::ButtonPressed(button)).await;
    }
}

// TODO can button_task and encoder_task be combined?

#[embassy_executor::task(pool_size = 2)]
async fn encoder_task(
    clk: Input<'static>,
    data: Input<'static>,
    pec11: Pec11
) {
    debug!("encoder_task");
    let mut rot_enc = RotaryEncoder::new(clk, data);
    let sender = EVENT_CHANNEL.sender();

    loop {
        if let Some(dir) = rot_enc.read_with_debounce().await {
            match dir {
                Direction::Clockwise => {
                    sender.send(Event::EncoderRotatedCW(pec11)).await;
                },
                Direction::CounterClockwise => {
                    sender.send(Event::EncoderRotatedCCW(pec11)).await;
                },
            }
        }
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());

    VIS.lock(|v| v.borrow_mut().replace(Vis::FullHeight(FullHeightVis::default())));

    let config = aon_timer::Config {
        clock_source: ClockSource::Xosc,
        clock_freq_khz: 12000,
        alarm_wake_mode: AlarmWakeMode::WfiOnly,
    };
    let aon = AonTimer::new(p.POWMAN, Irqs, config);
    spawner.spawn(unwrap!(orchestration_task(aon)));

    // The PIO is built first: embassy makes a PIO pin from it.
    let mut pio = Pio::new(p.PIO0, Irqs);
    let pins = Hub75Pins16::new(
        &mut pio, p.PIN_0, p.PIN_1, p.PIN_2, p.PIN_3, p.PIN_4, p.PIN_5, p.PIN_6, p.PIN_7, p.PIN_8,
        p.PIN_9, p.PIN_10,
        // STB and OE are the word's last two signal bits; the clock is not a
        // signal at all — the side-set drives it, and it is wired to GP11.
        p.PIN_12, p.PIN_13, p.PIN_11,
    );

    spawner.spawn(unwrap!(display_task(pio, pins, p.DMA_CH0, p.DMA_CH1)));
    spawner.spawn(unwrap!(samples_processing_task()));

    let adc = Adc::new(p.ADC, Irqs, Config::default());
    let pin = Channel::new_pin(p.PIN_26, Pull::Up);
    spawner.spawn(unwrap!(samples_read_task(adc, pin)));

    // rotary encoders
    spawner.spawn(encoder_task(Input::new(p.PIN_16, Pull::Up), Input::new(p.PIN_17, Pull::Up), Pec11::Right).unwrap());
    spawner.spawn(encoder_task(Input::new(p.PIN_18, Pull::Up), Input::new(p.PIN_19, Pull::Up), Pec11::Left).unwrap());

    // push buttons
    spawner.spawn(button_task(Input::new(p.PIN_20, Pull::Up), Duration::from_millis(20), Pec11::Right).unwrap());
    spawner.spawn(button_task(Input::new(p.PIN_21, Pull::Up), Duration::from_millis(20), Pec11::Left).unwrap());
}