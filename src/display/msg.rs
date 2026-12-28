use crate::display::colors::Color;
use crate::display::types::Samples;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel;

pub(crate) enum Msg {
    Render(Samples),
    SetA(Color),
    SetB(Color),
    SetANext,
    SetAPrev,
    SetBNext,
    SetBPrev,
}

pub(crate) static MSG_BUS: channel::Channel<CriticalSectionRawMutex, Msg, 10> = channel::Channel::new();