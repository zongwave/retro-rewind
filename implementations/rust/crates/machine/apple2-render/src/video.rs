//! Apple II video: 280x192 hi-res (HGR) and 40x24 text, rendered to RGBA.
//!
//! The HGR colour model is the standard Apple II artifact-colour algorithm
//! used by the JavaScript front end: each 7-bit byte is expanded to 14
//! half-pixels, shifted by the neighbouring bytes' low bits, and the
//! high bit selects the orange/blue or green/violet palette.

use font8x8::UnicodeFonts;

/// ★【P337】Which page and which modes the display is currently in — the video
/// soft switches' *observable* half. It lives here, next to the renderer that
/// reads it, because rendering needs the mode but no emulator does; the bus keeps
/// updating it from `$C050..=$C057` and re-exports the type, so every
/// `apple2_machine::bus::VideoState` path still resolves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoState {
    pub text: bool,
    pub mixed: bool,
    pub hires: bool,
    pub page: u8,
}

impl Default for VideoState {
    fn default() -> Self {
        Self {
            text: true,
            mixed: false,
            hires: false,
            page: 1,
        }
    }
}

pub const W: usize = 280;
pub const H: usize = 192;

pub const BLACK: [u8; 3] = [0, 0, 0];
pub const WHITE: [u8; 3] = [255, 255, 255];
pub const VIOLET: [u8; 3] = [255, 68, 253];
pub const GREEN: [u8; 3] = [20, 245, 60];
pub const BLUE: [u8; 3] = [20, 207, 253];
pub const ORANGE: [u8; 3] = [255, 106, 60];

#[inline]
pub fn hires_base(y: usize) -> usize {
    0x2000 + (y & 7) * 0x400 + ((y >> 3) & 7) * 0x80 + (y >> 6) * 0x28
}

#[inline]
fn dim(c: [u8; 3]) -> [u8; 3] {
    [
        (c[0] as u32 * 3 / 4) as u8,
        (c[1] as u32 * 3 / 4) as u8,
        (c[2] as u32 * 3 / 4) as u8,
    ]
}

/// Render the hi-res page at `ram` (the full 48K image) into `out`
/// (`W * H * 4` RGBA bytes).
pub fn render_hires(ram: &[u8], out: &mut [u8]) {
    debug_assert_eq!(out.len(), W * H * 4);
    let mut row = [[0u8; 3]; W];
    for y in 0..H {
        let base = hires_base(y);
        row.fill(BLACK);
        for col in 0..40 {
            let b0 = if col > 0 { ram[base + col - 1] } else { 0 };
            let b2 = if col < 39 { ram[base + col + 1] } else { 0 };
            let mut val = ram[base + col];
            let hbs = val & 0x80 != 0;
            val &= 0x7f;
            val |= (b2 & 0x03) << 7;
            let mut v0 = b0 & 0x20;
            let mut v1 = b0 & 0x40;
            let mut v2 = val & 0x01;
            let mut odd = col & 1 == 0;
            let odd_col = if hbs { ORANGE } else { GREEN };
            let even_col = if hbs { BLUE } else { VIOLET };
            for idx in 0..9 {
                val >>= 1;
                let c = if v1 != 0 {
                    if v0 != 0 || v2 != 0 {
                        WHITE
                    } else if odd {
                        odd_col
                    } else {
                        even_col
                    }
                } else if odd && v2 != 0 && v0 != 0 {
                    if v0 != 0 {
                        dim(even_col)
                    } else {
                        even_col
                    }
                } else if !odd && v0 != 0 && v2 != 0 {
                    if v2 != 0 {
                        dim(odd_col)
                    } else {
                        odd_col
                    }
                } else {
                    BLACK
                };
                let dx = col as i32 * 14 - 2 + idx as i32 * 2;
                if dx >= 0 && dx < (W * 2) as i32 && (dx & 1) == 0 {
                    row[(dx >> 1) as usize] = c;
                }
                v0 = v1;
                v1 = v2;
                v2 = val & 1;
                odd = !odd;
            }
        }
        let o = y * W * 4;
        for x in 0..W {
            let c = row[x];
            let p = o + x * 4;
            out[p] = c[0];
            out[p + 1] = c[1];
            out[p + 2] = c[2];
            out[p + 3] = 255;
        }
    }
}

/// Render the 40x24 text page (page 1) into `out` (`W * H * 4` RGBA bytes).
pub fn render_text(ram: &[u8], out: &mut [u8]) {
    debug_assert_eq!(out.len(), W * H * 4);
    for p in out.chunks_exact_mut(4) {
        p.copy_from_slice(&[0, 0, 0, 255]);
    }
    for row in 0..24 {
        let base = 0x400 + (row & 7) * 0x80 + (row >> 3) * 0x28;
        for col in 0..40 {
            let ch = ram[base + col] & 0x7f;
            let ch = if ch >= 0x20 && ch < 0x7f { ch } else { b' ' };
            let glyph = match font8x8::BASIC_FONTS.get(ch as char) {
                Some(g) => g,
                None => continue,
            };
            let x0 = col * 7;
            let y0 = row * 8;
            for (gy, bits) in glyph.iter().enumerate() {
                for gx in 0..7 {
                    if bits & (1 << gx) != 0 {
                        let x = x0 + gx;
                        let y = y0 + gy;
                        if x < W && y < H {
                            let p = (y * W + x) * 4;
                            out[p] = 255;
                            out[p + 1] = 255;
                            out[p + 2] = 255;
                            out[p + 3] = 255;
                        }
                    }
                }
            }
        }
    }
}

/// Render the current video state into an RGBA buffer.
pub fn render(ram: &[u8], video: VideoState, out: &mut [u8]) {
    if video.hires {
        render_hires(ram, out);
    } else {
        render_text(ram, out);
    }
}
