use crate::display::colors::Color::{Blue, Cyan, Green, Magenta, Ocean, Orange, Raspberry, Red, SpringGreen, Turquoise, Violet, Yellow};
use crate::display::transitions::blue::*;
use crate::display::transitions::cyan::*;
use crate::display::transitions::green::*;
use crate::display::transitions::magenta::*;
use crate::display::transitions::ocean::*;
use crate::display::transitions::orange::*;
use crate::display::transitions::raspberry::*;
use crate::display::transitions::red::*;
use crate::display::transitions::spring_green::*;
use crate::display::transitions::turquoise::*;
use crate::display::transitions::violet::*;
use crate::display::transitions::yellow::*;
use embedded_graphics::pixelcolor::Rgb888;
use enum_iterator::Sequence;

const RED: isize = 0;
const ORANGE: isize = 1;
const YELLOW: isize = 2;
const SPRING_GREEN: isize = 3;
const GREEN: isize = 4;
const TURQUOISE: isize = 5;
const CYAN: isize = 6;
const OCEAN: isize = 7;
const BLUE: isize = 8;
const VIOLET: isize = 9;
const MAGENTA: isize = 10;
const RASPBERRY: isize = 11;


#[derive(Copy, Clone, Debug, Default, Sequence)]
pub(crate) enum Color {
    #[default]
    Red = RED,
    Orange = ORANGE,
    Yellow = YELLOW,
    SpringGreen = SPRING_GREEN,
    Green = GREEN,
    Turquoise = TURQUOISE,
    Cyan = CYAN,
    Ocean = OCEAN,
    Blue = BLUE,
    Violet = VIOLET,
    Magenta = MAGENTA,
    Raspberry = RASPBERRY,
}

impl Color {
    pub(crate) fn count() -> usize {
        Color::CARDINALITY
    }
}

impl From<u8> for Color {
    fn from(value: u8) -> Self {
        match value as isize {
            RED => Red,
            ORANGE => Orange,
            YELLOW => Yellow,
            SPRING_GREEN => SpringGreen,
            GREEN => Green,
            TURQUOISE => Turquoise,
            CYAN => Cyan,
            OCEAN => Ocean,
            BLUE => Blue,
            VIOLET => Violet,
            MAGENTA => Magenta,
            _ => Raspberry,
        }
    }
}

pub(crate) static LERP: [[[Rgb888; 32]; 12]; 12] = [
    [
        RED_TO_RED,
        RED_TO_ORANGE,
        RED_TO_YELLOW,
        RED_TO_SPRING_GREEN,
        RED_TO_GREEN,
        RED_TO_TURQUOISE,
        RED_TO_CYAN,
        RED_TO_OCEAN,
        RED_TO_BLUE,
        RED_TO_VIOLET,
        RED_TO_MAGENTA,
        RED_TO_RASPBERRY
    ],
    [
        ORANGE_TO_RED,
        ORANGE_TO_ORANGE,
        ORANGE_TO_YELLOW,
        ORANGE_TO_SPRING_GREEN,
        ORANGE_TO_GREEN,
        ORANGE_TO_TURQUOISE,
        ORANGE_TO_CYAN,
        ORANGE_TO_OCEAN,
        ORANGE_TO_BLUE,
        ORANGE_TO_VIOLET,
        ORANGE_TO_MAGENTA,
        ORANGE_TO_RASPBERRY
    ],
    [
        YELLOW_TO_RED,
        YELLOW_TO_ORANGE,
        YELLOW_TO_YELLOW,
        YELLOW_TO_SPRING_GREEN,
        YELLOW_TO_GREEN,
        YELLOW_TO_TURQUOISE,
        YELLOW_TO_CYAN,
        YELLOW_TO_OCEAN,
        YELLOW_TO_BLUE,
        YELLOW_TO_VIOLET,
        YELLOW_TO_MAGENTA,
        YELLOW_TO_RASPBERRY
    ],
    [
        SPRING_GREEN_TO_RED,
        SPRING_GREEN_TO_ORANGE,
        SPRING_GREEN_TO_YELLOW,
        SPRING_GREEN_TO_SPRING_GREEN,
        SPRING_GREEN_TO_GREEN,
        SPRING_GREEN_TO_TURQUOISE,
        SPRING_GREEN_TO_CYAN,
        SPRING_GREEN_TO_OCEAN,
        SPRING_GREEN_TO_BLUE,
        SPRING_GREEN_TO_VIOLET,
        SPRING_GREEN_TO_MAGENTA,
        SPRING_GREEN_TO_RASPBERRY
    ],
    [
        GREEN_TO_RED,
        GREEN_TO_ORANGE,
        GREEN_TO_YELLOW,
        GREEN_TO_SPRING_GREEN,
        GREEN_TO_GREEN,
        GREEN_TO_TURQUOISE,
        GREEN_TO_CYAN,
        GREEN_TO_OCEAN,
        GREEN_TO_BLUE,
        GREEN_TO_VIOLET,
        GREEN_TO_MAGENTA,
        GREEN_TO_RASPBERRY
    ],
    [
        TURQUOISE_TO_RED,
        TURQUOISE_TO_ORANGE,
        TURQUOISE_TO_YELLOW,
        TURQUOISE_TO_SPRING_GREEN,
        TURQUOISE_TO_GREEN,
        TURQUOISE_TO_TURQUOISE,
        TURQUOISE_TO_CYAN,
        TURQUOISE_TO_OCEAN,
        TURQUOISE_TO_BLUE,
        TURQUOISE_TO_VIOLET,
        TURQUOISE_TO_MAGENTA,
        TURQUOISE_TO_RASPBERRY
    ],
    [
        CYAN_TO_RED,
        CYAN_TO_ORANGE,
        CYAN_TO_YELLOW,
        CYAN_TO_SPRING_GREEN,
        CYAN_TO_GREEN,
        CYAN_TO_TURQUOISE,
        CYAN_TO_CYAN,
        CYAN_TO_OCEAN,
        CYAN_TO_BLUE,
        CYAN_TO_VIOLET,
        CYAN_TO_MAGENTA,
        CYAN_TO_RASPBERRY
    ],
    [
        OCEAN_TO_RED,
        OCEAN_TO_ORANGE,
        OCEAN_TO_YELLOW,
        OCEAN_TO_SPRING_GREEN,
        OCEAN_TO_GREEN,
        OCEAN_TO_TURQUOISE,
        OCEAN_TO_CYAN,
        OCEAN_TO_OCEAN,
        OCEAN_TO_BLUE,
        OCEAN_TO_VIOLET,
        OCEAN_TO_MAGENTA,
        OCEAN_TO_RASPBERRY
    ],
    [
        BLUE_TO_RED,
        BLUE_TO_ORANGE,
        BLUE_TO_YELLOW,
        BLUE_TO_SPRING_GREEN,
        BLUE_TO_GREEN,
        BLUE_TO_TURQUOISE,
        BLUE_TO_CYAN,
        BLUE_TO_OCEAN,
        BLUE_TO_BLUE,
        BLUE_TO_VIOLET,
        BLUE_TO_MAGENTA,
        BLUE_TO_RASPBERRY
    ],
    [
        VIOLET_TO_RED,
        VIOLET_TO_ORANGE,
        VIOLET_TO_YELLOW,
        VIOLET_TO_SPRING_GREEN,
        VIOLET_TO_GREEN,
        VIOLET_TO_TURQUOISE,
        VIOLET_TO_CYAN,
        VIOLET_TO_OCEAN,
        VIOLET_TO_BLUE,
        VIOLET_TO_VIOLET,
        VIOLET_TO_MAGENTA,
        VIOLET_TO_RASPBERRY
    ],
    [
        MAGENTA_TO_RED,
        MAGENTA_TO_ORANGE,
        MAGENTA_TO_YELLOW,
        MAGENTA_TO_SPRING_GREEN,
        MAGENTA_TO_GREEN,
        MAGENTA_TO_TURQUOISE,
        MAGENTA_TO_CYAN,
        MAGENTA_TO_OCEAN,
        MAGENTA_TO_BLUE,
        MAGENTA_TO_VIOLET,
        MAGENTA_TO_MAGENTA,
        MAGENTA_TO_RASPBERRY
    ],
    [
        RASPBERRY_TO_RED,
        RASPBERRY_TO_ORANGE,
        RASPBERRY_TO_YELLOW,
        RASPBERRY_TO_SPRING_GREEN,
        RASPBERRY_TO_GREEN,
        RASPBERRY_TO_TURQUOISE,
        RASPBERRY_TO_CYAN,
        RASPBERRY_TO_OCEAN,
        RASPBERRY_TO_BLUE,
        RASPBERRY_TO_VIOLET,
        RASPBERRY_TO_MAGENTA,
        RASPBERRY_TO_RASPBERRY
    ],
];