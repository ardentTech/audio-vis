use crate::controls::tasks::Control;
use crate::display::colors::Color;
use crate::orchestration::event::{EVENT_BUS, Event};
use defmt::debug;
use embassy_rp::aon_timer::AonTimer;
use crate::display::msg::Msg::{Render, SetA, SetANext, SetAPrev, SetB, SetBNext, SetBPrev};
use crate::display::msg::MSG_BUS;
use crate::mic::tasks::PROCESS_SAMPLES_HANDLER;

#[embassy_executor::task]
pub(crate) async fn event_bus(mut aon: AonTimer<'static>) {
    debug!("event_bus");
    let receiver = EVENT_BUS.receiver();
    let display_msg_bus = MSG_BUS.sender();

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
                        display_msg_bus.send(SetB(color)).await;
                    },
                    Control::LeftEncoder => {
                        debug!("left PEC11 pressed");
                        display_msg_bus.send(SetA(color)).await;
                    },
                }
            },
            Event::EncoderRotatedCW(pec11) => match pec11 {
                Control::RightEncoder => {
                    debug!("right PEC11 rotated CW");
                    display_msg_bus.send(SetBNext).await;
                },
                Control::LeftEncoder => {
                    debug!("left PEC11 rotated CW");
                    display_msg_bus.send(SetANext).await;
                },
            }
            Event::EncoderRotatedCCW(pec11) => match pec11 {
                Control::RightEncoder => {
                    debug!("right PEC11 rotated CCW");
                    display_msg_bus.send(SetBPrev).await;
                },
                Control::LeftEncoder => {
                    debug!("left PEC11 rotated CCW");
                    display_msg_bus.send(SetAPrev).await;
                },
            }
            Event::SamplesRead(samples) => {
                debug!("samples read");
                // TODO need abstraction in front of this?
                PROCESS_SAMPLES_HANDLER.signal(samples);
            }
            Event::SamplesProcessed(samples) => {
                debug!("sample processed");
                // TODO need abstraction in front of this?
                display_msg_bus.send(Render(samples)).await;
            }
        }
    }
}