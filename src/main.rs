#![no_std]
#![no_main]

mod mic;
mod event;
mod controls;
mod display;
mod cmd;

use crate::cmd::{DrawSamples, ProcessSamples};
use crate::event::{EVENT_CHANNEL, Event};
use crate::mic::{samples_processing_task, samples_read_task, PROCESS_SAMPLES_HANDLER};
use controls::tasks::{Control, button_task, encoder_task};
use defmt::{debug, unwrap};
use display::colors::Color;
use display::tasks::{DRAW_AMPLITUDES_HANDLER, VIS, Hub75Pins16, display_task, on_dma_irq};
use display::viz::Viz;
use embassy_executor::Spawner;
use embassy_rp::adc::{self, Adc, Channel, Config};
use embassy_rp::aon_timer::{AlarmWakeMode, AonTimer, ClockSource};
use embassy_rp::gpio::{Input, Pull};
use embassy_rp::interrupt::typelevel::Handler;
use embassy_rp::peripherals::PIO0;
use embassy_rp::pio::Pio;
use embassy_rp::{aon_timer, bind_interrupts, pio};
use embassy_time::Duration;
#[allow(unused_imports)]
use {defmt_rtt as _, panic_probe as _};

struct DmaIrqHandler;
impl Handler<embassy_rp::interrupt::typelevel::DMA_IRQ_0> for DmaIrqHandler {
    unsafe fn on_interrupt() {
        on_dma_irq();
    }
}

bind_interrupts!(struct Irqs {
    ADC_IRQ_FIFO => adc::InterruptHandler;
    DMA_IRQ_0 => DmaIrqHandler;
    PIO0_IRQ_0 => pio::InterruptHandler<PIO0>;
    POWMAN_IRQ_TIMER => aon_timer::InterruptHandler;
});

#[embassy_executor::task]
async fn orchestration_task(mut aon: AonTimer<'static>) {
    debug!("orchestration_task");
    let receiver = EVENT_CHANNEL.receiver();

    // start counter so it can be used for selecting random transitions on btn press
    aon.set_counter(0);
    aon.start();

    loop {
        match receiver.receive().await {
            Event::ButtonPressed(pec11) => {

                let color = Color::from((aon.now() % Color::count() as u64) as u8);
                match pec11 {
                    Control::RightEncoder => {
                        debug!("right PEC11 pressed");
                        VIS.lock(|v| v.borrow_mut().as_mut().unwrap().set_b(color))
                    },
                    Control::LeftEncoder => {
                        debug!("left PEC11 pressed");
                        VIS.lock(|v| v.borrow_mut().as_mut().unwrap().set_a(color))
                    },
                }
            },
            Event::EncoderRotatedCW(pec11) => match pec11 {
                Control::RightEncoder => {
                    debug!("right PEC11 rotated CW");
                    VIS.lock(|v| v.borrow_mut().as_mut().unwrap().set_b_next())
                },
                Control::LeftEncoder => {
                    debug!("left PEC11 rotated CW");
                    VIS.lock(|v| v.borrow_mut().as_mut().unwrap().set_a_next())
                },
            }
            Event::EncoderRotatedCCW(pec11) => match pec11 {
                Control::RightEncoder => {
                    debug!("right PEC11 rotated CCW");
                    VIS.lock(|v| v.borrow_mut().as_mut().unwrap().set_b_prev())
                },
                Control::LeftEncoder => {
                    debug!("left PEC11 rotated CCW");
                    VIS.lock(|v| v.borrow_mut().as_mut().unwrap().set_a_prev())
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

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());

    VIS.lock(|v| v.borrow_mut().replace(Viz::default()));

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
    let pin = Channel::new_pin(p.PIN_40, Pull::Up);
    spawner.spawn(unwrap!(samples_read_task(adc, pin)));

    // rotary encoders
    spawner.spawn(encoder_task(Input::new(p.PIN_16, Pull::Up), Input::new(p.PIN_17, Pull::Up), Control::RightEncoder).unwrap());
    spawner.spawn(encoder_task(Input::new(p.PIN_18, Pull::Up), Input::new(p.PIN_19, Pull::Up), Control::LeftEncoder).unwrap());

    // push buttons
    spawner.spawn(button_task(Input::new(p.PIN_20, Pull::Up), Duration::from_millis(20), Control::RightEncoder).unwrap());
    spawner.spawn(button_task(Input::new(p.PIN_21, Pull::Up), Duration::from_millis(20), Control::LeftEncoder).unwrap());
}