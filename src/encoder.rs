use embassy_futures::select::select;
use embassy_rp::gpio::Input;
use crate::encoder::Direction::{Clockwise, CounterClockwise};

static STATE: [u8; 16] = [0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0];

pub(crate) enum Direction {
    Clockwise,
    CounterClockwise,
}

// TODO handle btn
pub(crate) struct RotaryEncoder<'a> {
    clk: Input<'a>,
    data: Input<'a>,
    prev_next: u8,
    store: u16
}

impl <'a> RotaryEncoder<'a> {
    pub(crate) fn new(clk: Input<'a>, data: Input<'a>) -> Self {
        Self { clk, data, prev_next: 0, store: 0 }
    }

    pub(crate) async fn debounce(&mut self) -> Option<Direction> {
        let mut res = None;
        select(self.clk.wait_for_any_edge(), self.data.wait_for_any_edge()).await;

        self.prev_next <<= 2;
        if (self.clk.is_high()) {
            self.prev_next |= 0x02;
        }
        if (self.data.is_high()) {
            self.prev_next |= 0x01;
        }
        self.prev_next &= 0x0f;

        if STATE[self.prev_next as usize] == 1 {
            self.store <<= 4;
            self.store |= self.prev_next as u16;
            if ((self.store & 0xff) == 0x2b) {
                res = Some(CounterClockwise);
            }
            if ((self.store & 0xff) == 0x17) {
                res = Some(Clockwise);
            }
        }
        res
    }
}