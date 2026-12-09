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

pub mod audio;
pub mod bus;
pub mod machine;
pub mod rom;
pub mod video;

// The CPU component now lives in its own crate; re-export it so existing
// paths (`apple2_machine::cpu::Cpu`, `::opcodes::OPS`, `::Bus`) keep working.
pub use mos6502_core::{cpu, opcodes, Bus};

pub use bus::{Apple2Bus, VideoState};
pub use machine::{fnv1a, Apple2, Snapshot, FNV_SEED};
pub use mos6502_core::{Cpu, Mne, Mode};

/// Apple II 6502 clock (Hz).
pub const CPU_HZ: f64 = 1_023_000.0;
