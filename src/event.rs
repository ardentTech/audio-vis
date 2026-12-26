use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel;
use microfft::Complex32;
use crate::display::PANEL_WIDTH;
use crate::MIC_SAMPLE_BLOCK_SIZE;
use crate::user_input::UserInput;

pub(crate) enum Event {
    ButtonPressed(UserInput),
    EncoderRotatedCW(UserInput),
    EncoderRotatedCCW(UserInput),
    SamplesRead([f32; MIC_SAMPLE_BLOCK_SIZE]),
    SamplesProcessed([Complex32; PANEL_WIDTH]),
}

/// Channel for events from worker tasks to the orchestrator
pub(crate) static EVENT_CHANNEL: channel::Channel<CriticalSectionRawMutex, Event, 10> = channel::Channel::new();