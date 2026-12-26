use microfft::Complex32;
use crate::display::led_matrix::PANEL_WIDTH;
use crate::MIC_SAMPLE_BLOCK_SIZE;

// TODO this is a command... need trait? enum?
pub(crate) struct ProcessSamples(pub [f32; MIC_SAMPLE_BLOCK_SIZE]);
pub(crate) struct DrawSamples(pub [Complex32; PANEL_WIDTH]);