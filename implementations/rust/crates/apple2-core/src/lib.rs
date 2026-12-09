//! `apple2-core` — a cycle-accurate, reusable Apple II emulator core.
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
pub mod cpu;
pub mod machine;
pub mod opcodes;
pub mod rom;
pub mod video;

pub use bus::{Apple2Bus, Bus, VideoState};
pub use cpu::{Cpu, Mne, Mode};
pub use machine::{fnv1a, Apple2, Snapshot, FNV_SEED};

/// Apple II 6502 clock (Hz).
pub const CPU_HZ: f64 = 1_023_000.0;
