use rp_hub75::framebuffer::compute_rows;

pub mod tasks;
pub mod viz;
pub mod transitions;
pub mod colors;
pub mod msg;
pub mod types;

/// The panel this example is wired to: 64×64, 1/32 scan.
pub(crate) const PANEL_WIDTH: usize = 64;
pub(crate) const PANEL_HEIGHT: usize = 32;
/// Row pairs: a 1/32-scan panel lights its top half and its bottom half at once.
const NROWS: usize = compute_rows(PANEL_HEIGHT);
/// Six planes: 63 panel scans a frame, where eight flickers.
const PLANES: usize = 6;