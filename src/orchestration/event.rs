use crate::controls::tasks::Control;
use crate::display::types::Samples;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel;
use crate::mic::types::RawSamples;

pub(crate) enum Event {
    ButtonPressed(Control),
    EncoderRotatedCW(Control),
    EncoderRotatedCCW(Control),
    SamplesRead(RawSamples),
    SamplesProcessed(Samples),
}

/// Channel for events from worker tasks to the orchestrator
pub(crate) static EVENT_BUS: channel::Channel<CriticalSectionRawMutex, Event, 10> = channel::Channel::new();