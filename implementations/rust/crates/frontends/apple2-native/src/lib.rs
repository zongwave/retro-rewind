//! Reusable native front end for `apple2-machine`.
//!
//! Keeps windowing, scaling and keyboard mapping out of the emulator core so
//! the same core can also be compiled to WASM. Game binaries provide a small
//! adapter (see `sabotage-native`).
//!
//! ★【P287a】The crate also carries the **live speaker pipeline**
//! ([`live`]): cycle-stamped `$C030` toggles in, PCM chunks out, on a ring
//! the audio callback drains. It is windowing-free and device-free — the
//! device half lives in the game binary, behind its `audio` feature.

pub mod live;

use apple2_machine::video::{H, W};
use minifb::{Key, KeyRepeat, Window, WindowOptions};

pub use minifb::Key as WindowKey;

pub struct Display {
    window: Window,
    scale: usize,
    buf: Vec<u32>,
}

impl Display {
    pub fn new(title: &str, scale: usize) -> Result<Self, minifb::Error> {
        let scale = scale.max(1);
        let mut window = Window::new(
            title,
            W * scale,
            H * scale,
            WindowOptions {
                resize: true,
                scale: minifb::Scale::X1,
                ..WindowOptions::default()
            },
        )?;
        window.set_target_fps(60);
        Ok(Self {
            window,
            scale,
            buf: vec![0; W * H],
        })
    }

    pub fn is_open(&self) -> bool {
        self.window.is_open() && !self.window.is_key_down(Key::Escape)
    }

    /// Convert an RGBA framebuffer into the window's 0RGB buffer and present.
    pub fn present(&mut self, rgba: &[u8]) {
        debug_assert_eq!(rgba.len(), W * H * 4);
        for (dst, src) in self.buf.iter_mut().zip(rgba.chunks_exact(4)) {
            *dst = ((src[0] as u32) << 16) | ((src[1] as u32) << 8) | src[2] as u32;
        }
        let _ = self
            .window
            .update_with_buffer(&self.buf, W * self.scale, H * self.scale);
    }

    pub fn keys(&self) -> Vec<Key> {
        self.window.get_keys()
    }

    /// Keys that transitioned to pressed since the previous frame.
    pub fn keys_pressed(&self) -> Vec<Key> {
        self.window.get_keys_pressed(KeyRepeat::No)
    }

    pub fn is_key_down(&self, key: Key) -> bool {
        self.window.is_key_down(key)
    }

    pub fn scale(&self) -> usize {
        self.scale
    }
}

/// Map a minifb key to the Apple II ASCII code the game expects.
pub fn key_to_ascii(key: Key) -> Option<u8> {
    use Key::*;
    Some(match key {
        A => b'A',
        B => b'B',
        C => b'C',
        D => b'D',
        E => b'E',
        F => b'F',
        G => b'G',
        H => b'H',
        I => b'I',
        J => b'J',
        K => b'K',
        L => b'L',
        M => b'M',
        N => b'N',
        O => b'O',
        P => b'P',
        Q => b'Q',
        R => b'R',
        S => b'S',
        T => b'T',
        U => b'U',
        V => b'V',
        W => b'W',
        X => b'X',
        Y => b'Y',
        Z => b'Z',
        Key0 => b'0',
        Key1 => b'1',
        Key2 => b'2',
        Key3 => b'3',
        Key4 => b'4',
        Key5 => b'5',
        Key6 => b'6',
        Key7 => b'7',
        Key8 => b'8',
        Key9 => b'9',
        Space => b' ',
        Enter => b'\r',
        Escape => 0x1b,
        _ => return None,
    })
}
