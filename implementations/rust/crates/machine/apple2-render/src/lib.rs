//! `apple2-render` — the Apple II **display and sound facilities**, with no
//! emulator in them.
//!
//! ★【P337】Split out of [`apple2_machine`] for the reason issue #1's
//! 「Rust Domain 脱离硬件模拟器的状态与收尾计划」asks for under 【D5】: the shipped
//! front ends draw a framebuffer and synthesise a WAV from a *RAM image* and a
//! *cycle-stamped toggle stream*. Neither job needs a 6502, a bus, or a ROM, yet
//! both lived in the crate that owns those, so a domain-only build still dragged
//! `mos6502-core` into its dependency graph. Here the two pure halves live
//! instead, and this crate depends on nothing but a font table:
//!
//! * [`video`] — hi-res and text page renderers over a caller-supplied RAM image;
//! * [`audio`] — the 1-bit speaker latch turned into PCM samples.
//!
//! What this crate deliberately does **not** hold: any notion of a CPU, a clock,
//! a bus, a soft switch, or a ROM image. If a function here needs to know what
//! the machine is *doing*, it belongs in [`apple2_machine`] instead.
//!
//! [`apple2_machine`]: ../apple2_machine/index.html

pub mod audio;
pub mod video;
