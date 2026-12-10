//! Double Dragon II — domain model (ADR-005 P5).
//!
//! This crate is *not* a translator. The verified JS semantic layer answers
//! "what does the original program do"; this crate answers "what are the
//! game's scenes, entities, rules and flow", expressed as readable Rust:
//!
//! ```text
//! Game::tick()
//!     ├── input      (pad bits, tape-compatible; R-PAD-1 landed)
//!     ├── player     (slot 0: world position, state class)
//!     ├── entities   (slots 1..6: occupancy, positions, state classes)
//!     ├── scripts    (stage spawn/prop tables — TBD per evidence)
//!     ├── collision  (hit/throw rules — TBD)
//!     ├── camera     (world<->viewport scroll — TBD)
//!     └── render state (consumed by machine crates, not here)
//! ```
//!
//! Verification contract: every rule landed here must reproduce the
//! `dd2-trace` goldens (v1/v2/v3, see `specs/gamediff/README.md`) produced by
//! the zero-ROM JS runtime. No golden, no rule. No ROM at runtime, ever.
//!
//! A second, narrower channel backs the motion law: `dd2-kernel-grid/v1`
//! ([`kernel_grid`]) executes the original routine on the plain 6502 interpreter
//! over the *entire* input domain and this crate re-diffs against it, so the
//! numeric law is total rather than sampled. The two channels are separate
//! evidence and are cited separately in `specs/gamediff/README.md`.
//!
//! A third channel covers a *predicate* routine and stays machine-level on
//! purpose: `dd2-predicate-grid/v1` ([`predicate_grid`]) executes `$B35A` over
//! all 65,536 ring differences and [`ring16`] re-diffs it — but the 4 in that
//! threshold is machine-level filter semantics, so the law gets no `R-*` name
//! and never reaches `Game::tick()` (see the P5b37 ruling quoted in [`ring16`]).
//!
//! A fifth channel covers the *distance gate* and stays machine-level as well:
//! `dd2-gate-grid/v1` ([`gate_grid`]) executes `$B210` — the gate whose three
//! signed comparisons P5b34 read statically — over its collapsible input domain
//! and [`gate`] re-diffs it. Its verdict is filter semantics again, so it gets
//! no `R-*` name and no path into `Game::tick()` either.
//!
//! A fourth channel covers a *state* predicate and stays machine-level too:
//! `dd2-state-predicate-grid/v1` ([`state_pred_grid`]) executes `$B394` — the
//! six-field gate that, per P5b37's funnel reading, rejects far more candidate
//! object pairs than the distance gate does — and [`state_pred`] re-diffs it.
//! Its domain is 2^48, so the channel proves per-field totality times a sampled
//! conjunction rather than an enumeration, and none of the six bytes has any
//! evidenced meaning yet, so this law gets no `R-*` name either.
//!
//! Landed rules: **R-PAD-1** (input edge latch, [`PadLatch`]) and **R-MOVE-1**
//! (motion kernel displacement, [`motion`]; its constants — table, coefficients,
//! quadrant arms and the 24-bit write-back arithmetic — are machine-checked over
//! all 65,536 input pairs by [`kernel_grid`]).
//!
//! Uncertainty policy: addresses/semantics are only asserted where the JS
//! idiom layer or the battle-tested bot reader provides evidence; anything
//! else stays `TODO(evidence)` — never guessed into existence.

pub mod domain;
pub mod game;
pub mod gate;
pub mod gate_grid;
pub mod kernel_grid;
pub mod motion;
pub mod predicate_grid;
pub mod ring16;
pub mod state_pred;
pub mod state_pred_grid;
pub mod trace;

pub use domain::{EntityTable, Pad, PadLatch, SceneMode, Slot, SlotState, WorldPos};
pub use game::Game;
pub use gate::{
    evaluate, leg_delta, leg_threshold, leg_verdict, leg_verdicts, magnitude, verdict, Code, Gate,
    Leg, Stations, INPUT_BYTES, LEGS, SEG_BITS,
};
pub use gate_grid::{GateGrid, GateLive};
pub use kernel_grid::{Arm, GridRow, Head, KernelGrid};
pub use motion::{displacement, Coord24, MotionDelta, SINE_TABLE};
pub use predicate_grid::{Exit, LiveGrid, LiveRecord, PredicateGrid};
pub use ring16::{
    abs_ring_delta16, beyond_threshold, ring_delta16, u16_from_le, RingPredicate, THRESHOLD,
};
pub use state_pred::{Decider, Decision, SlotFields, FIELD_ADDRS};
