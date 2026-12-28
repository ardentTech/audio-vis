use crate::display::PANEL_WIDTH;

pub mod tasks;
pub mod types;

pub(crate) const ADC_RESOLUTION: i32 = 4096;
pub(crate) const MIC_SAMPLE_BLOCK_SIZE: usize = PANEL_WIDTH * 2;