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
use microfft::Complex32;
use rp_hub75::framebuffer::bitplane::plain::DmaFrameBuffer;
use rp_hub75::framebuffer::compute_rows;
pub(crate) use rp_hub75::{Hub75, Hub75Config, Hub75Pins16, hub75_descriptors, on_dma_irq};
use static_cell::StaticCell;
use crate::display::msg::{Msg, MSG_BUS};

//pub(crate) struct DrawSamples(pub [Complex32; PANEL_WIDTH]);
pub(crate) type Samples = [Complex32; PANEL_WIDTH];

pub(crate) struct DmaIrqHandler;
impl Handler<embassy_rp::interrupt::typelevel::DMA_IRQ_0> for DmaIrqHandler {
    unsafe fn on_interrupt() {
        on_dma_irq();
    }
}

pub(crate) static VIS: Mutex<CriticalSectionRawMutex, RefCell<Option<Viz>>> = Mutex::new(RefCell::new(None));
static DRAW_AMPLITUDES_HANDLER: Signal<CriticalSectionRawMutex, Samples> = Signal::new();

/// The panel this example is wired to: 64×64, 1/32 scan.
pub(crate) const PANEL_WIDTH: usize = 64;
pub(crate) const PANEL_HEIGHT: usize = 32;
/// Row pairs: a 1/32-scan panel lights its top half and its bottom half at once.
const NROWS: usize = compute_rows(PANEL_HEIGHT);
/// Six planes: 63 panel scans a frame, where eight flickers.
const PLANES: usize = 6;

const PANEL_CLOCK_HZ: u32 = 10_000_000;

pub(crate) type Fb = DmaFrameBuffer<NROWS, PANEL_WIDTH, PLANES>;

static FB0: StaticCell<Fb> = StaticCell::new();
static FB1: StaticCell<Fb> = StaticCell::new();

#[embassy_executor::task]
pub(crate) async fn display_controller() {
    debug!("display_controller");
    let receiver = MSG_BUS.receiver();

    loop {
        match receiver.receive().await {
            Msg::Render(samples) => {
                DRAW_AMPLITUDES_HANDLER.signal(samples);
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
        let samples = DRAW_AMPLITUDES_HANDLER.wait().await;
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