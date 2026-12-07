//! ROM image helpers.
//!
//! The core never embeds or ships ROM data. Game crates describe how their
//! user-supplied image maps into RAM; these helpers cover the common cases.

/// A contiguous `(load address, bytes)` segment.
pub struct Segment<'a> {
    pub addr: u16,
    pub bytes: &'a [u8],
}

/// Split a merged image into `(addr, bytes)` segments.
///
/// `layout` is a list of `(file_offset, load_address, length)` entries.
pub fn segments<'a>(image: &'a [u8], layout: &[(usize, u16, usize)]) -> Vec<(u16, &'a [u8])> {
    let mut out = Vec::with_capacity(layout.len());
    for &(off, addr, len) in layout {
        let end = off + len;
        assert!(end <= image.len(), "ROM layout exceeds image length");
        out.push((addr, &image[off..end]));
    }
    out
}
