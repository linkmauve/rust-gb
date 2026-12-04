//! Compressed tile support.
//!
//! This isn’t a native format on the GameBoy, but can be very useful to reduce
//! the cost of storing tiles in ROM.
//!
//! For images which only use two colors instead of four, this format uses only
//! eight bytes by tile instead of sixteen.

use crate::mmio::VRAM_TILES;
use super::Access;
use super::tile::SLOT_COUNT;

/// One 8x8 1bpp tile: 8 bytes, one byte per row.
pub type CompressedTile = [u8; 8];

/// Uncompress `data` into consecutive slots from `first`.
///
/// # Panics
///
/// If the run would reach [`SLOT_COUNT`].
pub fn uncompress_all(access: Access<'_>, first: u16, data: &[CompressedTile]) {
    assert!(
        (first as usize)
            .checked_add(data.len())
            .is_some_and(|end| end <= SLOT_COUNT as usize)
    );
    if data.is_empty() {
        return;
    }
    let mut dst = VRAM_TILES.index(first as usize).as_usize() as *mut u8;
    for line in data.as_flattened() {
        // TODO: access.write() makes the generated code much uglier and very long here.
        //unsafe { access.write(dst, &[*line, *line]) };
        unsafe { *dst.wrapping_add(0) = *line };
        unsafe { *dst.wrapping_add(1) = *line };
        dst = dst.wrapping_add(2);
    }
}
