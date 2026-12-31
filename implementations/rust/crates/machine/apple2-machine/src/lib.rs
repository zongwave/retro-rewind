//! `apple2-machine` — a cycle-accurate, reusable Apple II emulator core.
//!
//! Design goals:
//! * **Long-term archival**: plain Rust, no generated blobs, ROM loaded by the
//!   caller, deterministic cycle accounting.
//! * **Native offline**: no network or browser dependency.
//! * **Multi-platform reuse**: the same crate powers the native front end and
//!   the WASM build.
//! * **Maintainable**: the CPU/bus/video/audio pieces are independent and
//!   documented; game-specific constants live in game crates.
//!
//! The bus choreography is a direct port of the JavaScript reference core in
//! `sabotage_js/workshop/core/cpu/mos6502.js`, which is validated against
//! jsnes and the Klaus Dormann 6502 test suite.

pub mod bus;
pub mod machine;
pub mod rom;

// ★【P337】`video` and `audio` are the two *pure* halves of this crate — they read a
// RAM image and a cycle-stamped toggle stream, and need no CPU, bus, or ROM. They
// now live in `apple2-render` so a domain-only front end can reach them without
// dragging `mos6502-core` along. Re-exported here because the machine itself
// renders through them and because every existing `apple2_machine::video::` path
// stays valid.
pub use apple2_render::{audio, video};

// The CPU component now lives in its own crate; re-export it so existing
// paths (`apple2_machine::cpu::Cpu`, `::opcodes::OPS`, `::Bus`) keep working.
pub use mos6502_core::{cpu, opcodes, Bus};

pub use bus::{Apple2Bus, VideoState};
pub use machine::{fnv1a, Apple2, Snapshot, FNV_SEED};
pub use mos6502_core::{Cpu, Mne, Mode};

/// Apple II 6502 clock (Hz).
pub const CPU_HZ: f64 = 1_023_000.0;
