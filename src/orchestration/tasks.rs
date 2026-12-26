use crate::controls::tasks::Control;
use crate::display::colors::Color;
use crate::display::tasks::{DrawSamples, DRAW_AMPLITUDES_HANDLER, VIS};
use crate::orchestration::event::{EVENT_CHANNEL, Event};
use defmt::debug;
use embassy_rp::aon_timer::AonTimer;
use crate::mic::tasks::{ProcessSamples, PROCESS_SAMPLES_HANDLER};

#[embassy_executor::task]
pub(crate) async fn orchestration_task(mut aon: AonTimer<'static>) {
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