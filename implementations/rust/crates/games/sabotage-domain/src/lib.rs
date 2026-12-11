//! Machine-independent Sabotage domain model.
//!
//! This crate deliberately has no dependency on `apple2-machine`,
//! `mos6502-core`, or any ROM image. It describes the game state that the
//! compatibility backend exports and that future native/WASM front ends can
//! consume without carrying an Apple II emulator.
//!
//! Current scope (D1/D2): the snapshot protocol and a read-only mirror.
//! Rules and a fixed-step tick are added in later stages, with
//! `sabotage-semantic` kept as the behavioural oracle.

pub mod entities;
pub mod score;
pub mod state;

pub use entities::{Bomb, Flier, Para, Shell, Shrapnel};
pub use score::{Bcd16, Fixed8x8};
pub use state::{DomainSnapshot, GameState, GROUND_BASELINE, GROUND_COLUMNS, GROUND_STEP};
