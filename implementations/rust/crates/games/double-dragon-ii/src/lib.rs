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
//! Landed rules: **R-PAD-1** (input edge latch, [`PadLatch`]) and **R-MOVE-1**
//! (motion kernel displacement, [`motion`]).
//!
//! Uncertainty policy: addresses/semantics are only asserted where the JS
//! idiom layer or the battle-tested bot reader provides evidence; anything
//! else stays `TODO(evidence)` — never guessed into existence.

pub mod domain;
pub mod game;
pub mod motion;
pub mod trace;

pub use domain::{EntityTable, Pad, PadLatch, SceneMode, Slot, SlotState, WorldPos};
pub use game::Game;
pub use motion::{displacement, MotionDelta, SINE_TABLE};
