use crate::controls::button::Debouncer;
use crate::controls::encoder::{Direction, RotaryEncoder};
use crate::{EVENT_CHANNEL, Event};
use defmt::debug;
use embassy_rp::gpio::Input;
use embassy_time::Duration;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Control {
    RightEncoder,
    LeftEncoder,
}

#[embassy_executor::task(pool_size = 2)]
pub(crate) async fn button_task(
    input: Input<'static>,
    debounce_duration: Duration,
    control: Control
) {
    debug!("button_task");
    let mut btn = Debouncer::new(input, debounce_duration);
    let sender = EVENT_CHANNEL.sender();

    loop {
        btn.debounce().await;
        sender.send(Event::ButtonPressed(control)).await;
    }
}

#[embassy_executor::task(pool_size = 2)]
pub(crate) async fn encoder_task(
    clk: Input<'static>,
    data: Input<'static>,
    control: Control
) {
    debug!("encoder_task");
    let mut rot_enc = RotaryEncoder::new(clk, data);
    let sender = EVENT_CHANNEL.sender();

    loop {
        if let Some(dir) = rot_enc.read_with_debounce().await {
            match dir {
                Direction::Clockwise => {
                    sender.send(Event::EncoderRotatedCW(control)).await;
                },
                Direction::CounterClockwise => {
                    sender.send(Event::EncoderRotatedCCW(control)).await;
                },
            }
        }
    }
}