#![no_std]
#![no_main]

mod controls;
mod display;
mod orchestration;
mod mic;

use crate::display::tasks::{display_controller, display_task};
use crate::orchestration::tasks::orchestration_task;
use controls::tasks::{Control, button_task, encoder_task};
use defmt::unwrap;
use display::tasks::{DmaIrqHandler, Hub75Pins16, VIS};
use display::viz::Viz;
use embassy_executor::Spawner;
use embassy_rp::adc::{self, Adc, Channel, Config};
use embassy_rp::aon_timer::{AlarmWakeMode, AonTimer, ClockSource};
use embassy_rp::gpio::{Input, Pull};
use embassy_rp::peripherals::PIO0;
use embassy_rp::pio::Pio;
use embassy_rp::{aon_timer, bind_interrupts, pio};
use embassy_time::Duration;
use orchestration::event::{EVENT_BUS, Event};
#[allow(unused_imports)]
use {defmt_rtt as _, panic_probe as _};
use crate::mic::tasks::{samples_processing_task, samples_read_task};

bind_interrupts!(struct Irqs {
    ADC_IRQ_FIFO => adc::InterruptHandler;
    DMA_IRQ_0 => DmaIrqHandler;
    PIO0_IRQ_0 => pio::InterruptHandler<PIO0>;
    POWMAN_IRQ_TIMER => aon_timer::InterruptHandler;
});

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

    spawner.spawn(unwrap!(display_controller()));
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