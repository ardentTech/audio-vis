use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel;
use crate::display::tasks::Samples;

pub(crate) enum Msg {
    Render(Samples),
}

pub(crate) static MSG_BUS: channel::Channel<CriticalSectionRawMutex, Msg, 10> = channel::Channel::new();