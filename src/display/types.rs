use crate::display::{NROWS, PANEL_WIDTH, PLANES};
use microfft::Complex32;
use rp_hub75::framebuffer::bitplane::plain::DmaFrameBuffer;

pub(crate) type Fb = DmaFrameBuffer<NROWS, PANEL_WIDTH, PLANES>;
pub(crate) type Samples = [Complex32; PANEL_WIDTH];