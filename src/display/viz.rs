// code for visualizations on the LED matrix
use crate::display::colors::{Color, LERP};
use crate::display::types::Fb;
use crate::display::viz::VizStyle::FullHeightAmplitude;
use crate::display::{PANEL_HEIGHT, PANEL_WIDTH};
use crate::mic::ADC_RESOLUTION;
use embedded_graphics::geometry::Point;
use enum_iterator::{next_cycle, previous_cycle};
use microfft::Complex32;

fn calc_amplitudes(samples: [Complex32; PANEL_WIDTH], out_max: i32) -> [u32; PANEL_WIDTH] {
    let mut amplitudes = [0u32; PANEL_WIDTH];
    samples.iter().enumerate().for_each(|(i, v)| {
        amplitudes[i] = map_range(v.l1_norm() as i32, 0, ADC_RESOLUTION, 0, out_max) as u32; // TODO so many type casts
    });
    amplitudes
}

fn map_range(a: i32, in_min: i32, in_max: i32, out_min: i32, out_max: i32) -> i32 {
    if a < in_min {
        return out_min;
    } else if a > in_max {
        return out_max;
    }
    (a - in_min) * (out_max - out_min) / (in_max - in_min) + out_min
}

#[derive(Clone, Copy, Debug, Default)]
enum VizStyle {
    #[default]
    FullHeightAmplitude
}

impl VizStyle {
    fn render(&self, fb: &mut Fb, samples: [Complex32; PANEL_WIDTH], a: Color, b: Color) {
        match self {
            FullHeightAmplitude => {
                // TODO can abstract away the next two lines?
                let amplitudes = calc_amplitudes(samples, PANEL_HEIGHT as i32);
                let colors = LERP[a as usize][b as usize];
                fb.erase();

                for (col, v) in amplitudes.iter().enumerate() {
                    for row in 0..*v {
                        fb.set_pixel(Point::new(col as i32, (PANEL_HEIGHT as i32) - (*v - row) as i32), colors[row as usize]);
                    }
                }
            }
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct Viz {
    a: Color,
    b: Color,
    style: VizStyle,
}

impl Viz {
    pub(crate) fn render(&self, fb: &mut Fb, samples: [Complex32; PANEL_WIDTH]) {
        self.style.render(fb, samples, self.a, self.b);
    }

    pub(crate) fn set_a(&mut self, a: Color) {
        self.a = a;
    }

    pub(crate) fn set_b(&mut self, b: Color) {
        self.b = b;
    }

    pub(crate) fn set_a_next(&mut self) {
        self.a = next_cycle(&self.a);
    }

    pub(crate) fn set_b_next(&mut self) {
        self.b = next_cycle(&self.b);
    }

    pub(crate) fn set_a_prev(&mut self) {
        self.a = previous_cycle(&self.a);
    }

    pub(crate) fn set_b_prev(&mut self) {
        self.b = previous_cycle(&self.b);
    }
}