//! Machine-independent Sabotage domain model.
//!
//! This crate deliberately has no dependency on `apple2-machine`,
//! `mos6502-core`, or any ROM image. It describes the game state that the
//! compatibility backend exports and that future native/WASM front ends can
//! consume without carrying an Apple II emulator.
//!
//! Current scope (D1/D2/D3): the snapshot protocol, a read-only mirror and
//! pure rules. A fixed-step tick is added in a later stage, with
//! `sabotage-semantic` kept as the behavioural oracle.

pub mod entities;
pub mod rules;
pub mod score;
pub mod state;

pub use entities::{Bomb, Flier, Para, Shell, Shrapnel};
pub use rules::{
    add_score, adjust_gun_angle, bomb_drop_gate_open, flier_create_gate_open, gun_turn_step,
    para_drop_gate_open, para_pair_collision, shell_hits_bomb, shell_hits_para,
    subtract_score_clamped, x_pixel_mask, x_pixel_to_column,
};
pub use score::{Bcd16, Fixed8x8};
pub use state::{DomainSnapshot, GameState, GROUND_BASELINE, GROUND_COLUMNS, GROUND_STEP};
