use defmt::Format;
use embassy_futures::select::select;
use embassy_rp::gpio::Input;
use crate::encoder::Direction::{Clockwise, CounterClockwise};

// if each index is represented by 4 bits, then the 2 MSB represent the previous state and the 2 LSB
// represent the next state. the validity of the combination of the two states is encoded as:
// 0: invalid (NOP)
// 1: valid (CW or CCW)
static QUAD_STATES: [u8; 16] = [0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0, 1, 1, 0];

#[derive(Debug, Format)]
pub(crate) enum Direction {
    Clockwise,
    CounterClockwise,
}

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

    pub(crate) async fn read_with_debounce(&mut self) -> Option<Direction> {
        select(self.clk.wait_for_any_edge(), self.data.wait_for_any_edge()).await;

        self.prev_next <<= 2;
        // TODO try switching clk and data line wires
        if self.clk.is_high() {
            self.prev_next |= 0x02;
        }
        if self.data.is_high() {
            self.prev_next |= 0x01;
        }
        self.prev_next &= 0x0f;

        if QUAD_STATES[self.prev_next as usize] == 1 {
            self.store <<= 4;
            self.store |= self.prev_next as u16;
            if (self.store & 0xff) == 0x2b {
                return Some(CounterClockwise);
            }
            if (self.store & 0xff) == 0x17 {
                return Some(Clockwise);
            }
        }
        None
    }
}