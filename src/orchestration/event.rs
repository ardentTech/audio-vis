use crate::controls::tasks::Control;
use crate::display::tasks::PANEL_WIDTH;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel;
use microfft::Complex32;
use crate::mic::tasks::MIC_SAMPLE_BLOCK_SIZE;

pub(crate) enum Event {
    ButtonPressed(Control),
    EncoderRotatedCW(Control),
    EncoderRotatedCCW(Control),
    SamplesRead([f32; MIC_SAMPLE_BLOCK_SIZE]),
    SamplesProcessed([Complex32; PANEL_WIDTH]),
}

/// Channel for events from worker tasks to the orchestrator
pub(crate) static EVENT_CHANNEL: channel::Channel<CriticalSectionRawMutex, Event, 10> = channel::Channel::new();