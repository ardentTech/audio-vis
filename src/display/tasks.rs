use crate::display::msg::{MSG_BUS, Msg};
use crate::display::types::{Fb, Samples};
use crate::display::viz::Viz;
use core::cell::RefCell;
use defmt::debug;
use embassy_rp::interrupt::typelevel::Handler;
use embassy_rp::peripherals::{DMA_CH0, DMA_CH1, PIO0};
use embassy_rp::pio::Pio;
use embassy_rp::{Peri, clocks, pac};
use embassy_sync::blocking_mutex::Mutex;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
pub(crate) use rp_hub75::{Hub75, Hub75Config, Hub75Pins16, hub75_descriptors, on_dma_irq};
use static_cell::StaticCell;

pub(crate) struct DmaIrqHandler;
impl Handler<embassy_rp::interrupt::typelevel::DMA_IRQ_0> for DmaIrqHandler {
    unsafe fn on_interrupt() {
        on_dma_irq();
    }
}

const PANEL_CLOCK_HZ: u32 = 10_000_000;

static VIS: Mutex<CriticalSectionRawMutex, RefCell<Option<Viz>>> = Mutex::new(RefCell::new(None));
static DRAW_AMPLITUDES: Signal<CriticalSectionRawMutex, Samples> = Signal::new();
static FB0: StaticCell<Fb> = StaticCell::new();
static FB1: StaticCell<Fb> = StaticCell::new();

#[embassy_executor::task]
pub(crate) async fn display_controller() {
    debug!("display_controller");
    VIS.lock(|v| v.borrow_mut().replace(Viz::default()));
    let receiver = MSG_BUS.receiver();

    loop {
        match receiver.receive().await {
            Msg::Render(samples) => {
                DRAW_AMPLITUDES.signal(samples);
            },
            Msg::SetA(color) => {
                VIS.lock(|v| v.borrow_mut().as_mut().unwrap().set_a(color))
            },
            Msg::SetB(color) => {
                VIS.lock(|v| v.borrow_mut().as_mut().unwrap().set_b(color))
            },
            Msg::SetANext => {
                VIS.lock(|v| v.borrow_mut().as_mut().unwrap().set_a_next())
            },
            Msg::SetAPrev => {
                VIS.lock(|v| v.borrow_mut().as_mut().unwrap().set_a_prev())
            },
            Msg::SetBNext => {
                VIS.lock(|v| v.borrow_mut().as_mut().unwrap().set_b_next())
            },
            Msg::SetBPrev => {
                VIS.lock(|v| v.borrow_mut().as_mut().unwrap().set_b_prev())
            }
        }
    }
}

#[embassy_executor::task]
pub(crate) async fn display_task(
    pio: Pio<'static, PIO0>,
    pins: Hub75Pins16,
    dma_ch0: Peri<'static, DMA_CH0>,
    dma_ch1: Peri<'static, DMA_CH1>,
) {
    debug!("display_task");

    // One framebuffer is the panel's at any moment and the other is this loop's;
    // a swap exchanges them.
    let fb0 = FB0.init(Fb::new());
    let fb1 = FB1.init(Fb::new());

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
        let samples = DRAW_AMPLITUDES.wait().await;
        VIS.lock(|v| v.borrow_mut().as_mut().unwrap().render(fb, samples) );

        match hub75.swap(fb) {
            Ok(mut swap) => {
                swap.wait_for_done().await;
                fb = swap.wait();
            }
            Err((_error, returned)) => fb = returned,
        }
    }
}