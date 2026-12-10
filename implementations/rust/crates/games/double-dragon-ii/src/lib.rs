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
//! A sixth channel covers the record domain's *loader* and stays machine-level
//! as well: `dd2-record-grid/v1` ([`record_grid`]) executes `$B3D8..$B4D1` — the
//! two-level indirection that picks a record row and copies its eight bytes into
//! twelve zero-page cells, which P5c6/P5c7 read statically — point by point over
//! stratified domains, and [`record`] re-diffs it. The loader has no evidenced
//! game meaning yet (who calls it, what the eight columns mean and which entity a
//! group number is all stay open), so it gets no `R-*` name and no path into
//! `Game::tick()` either.
//!
//! Landed rules: **R-PAD-1** (input edge latch, [`PadLatch`]) and **R-MOVE-1**
//! (motion kernel displacement, [`motion`]; its constants — table, coefficients,
//! quadrant arms and the 24-bit write-back arithmetic — are machine-checked over
//! all 65,536 input pairs by [`kernel_grid`]).
//!
//! A seventh channel covers the *enable gate* and stays machine-level like the
//! three, fourth, fifth and sixth ones: `dd2-hitgate-grid/v1`
//! ([`hitgate_grid`]) executes `$B14B..$B20F` — the gate that decides, for one
//! `(slot $19, slot $1A)` pair, whether the hit record may be written and which
//! of three bits of `$04` it sets on the way out — over stratified domains
//! totalling 134,672 points, and [`hitgate`] re-diffs it point by point, paths
//! included; `dd2-hitgate-live/v1` carries the 2,242 distinct entry contexts
//! behind the 8,887 calls of the three real tapes, and the test crate replays
//! those contexts through [`hitgate`] against the *tape's* observed exit rather
//! than against the producer's counters. Which record column consumes bit 0, 1 or 2 and
//! which slot "the player" is for the enemy-side arms stay unevidenced (P5b35
//! §6), so this law gets no `R-*` name and no path into [`Game::tick`] either.
//!
//! An eighth channel covers the two stations *downstream* of that enable gate
//! and stays machine-level like the others: `dd2-postgate-grid/v1`
//! ([`postgate_grid`]) executes `slot_presence_mask_apply` (`$AD9B..$ADC5`) and
//! `dual_slot_emit_stage` (`$ADC6..$AE20`) over stratified domains totalling
//! 134,652 points, and [`postgate`] re-diffs both point by point, node paths
//! included; `dd2-postgate-live/v1` carries the 227 distinct entry contexts
//! behind the 1,896 calls the three real tapes make, and the test crate replays
//! them through [`postgate`] against the *tape's* observed exits. Two readings
//! the machine settled here: the side gate masks only slot numbers `<= 1`
//! (opposite to the idiom header, which is left untouched), and because
//! `$94 & $62 == 0` a point where both legs run annihilates `$04` to zero.
//! Neither routine has an evidenced game meaning yet — who sets `$04`/`$05`,
//! what the three bits are for and what the emitted record row feeds are all
//! open — so neither gets an `R-*` name and neither reaches [`Game::tick`].
//!
//! Uncertainty policy: addresses/semantics are only asserted where the JS
//! idiom layer or the battle-tested bot reader provides evidence; anything
//! else stays `TODO(evidence)` — never guessed into existence.

pub mod domain;
pub mod game;
pub mod gate;
pub mod gate_grid;
pub mod hitgate;
pub mod hitgate_grid;
pub mod kernel_grid;
pub mod motion;
pub mod postgate;
pub mod postgate_grid;
pub mod predicate_grid;
pub mod record;
pub mod record_grid;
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
// `gate` already owns the short names `Gate` and `Exit` at crate root, so the
// seventh channel's types travel under prefixed aliases rather than shadowing
// the distance gate's.
pub use hitgate::{
    judge as judge_hitgate, Exit as HitgateExit, Gate as HitgateGate, Verdict as HitgateVerdict,
    SAME_KIND_REFUSES,
};
pub use hitgate_grid::{
    default_hitgate_grid_path, default_hitgate_live_path, read_hitgate_grid, read_hitgate_live,
    Layer as HitgateLayer, Live as HitgateLive, Replay as HitgateReplay,
};
pub use kernel_grid::{Arm, GridRow, Head, KernelGrid};
pub use motion::{displacement, Coord24, MotionDelta, SINE_TABLE};
pub use postgate::{
    annihilated, arm_of, face_allowed, plant as plant_postgate, presence as presence_law,
    presence_code, side_gate_allows, stage as stage_law, stage_code, Ctx as PostgateCtx,
    Mem as PostgateMem, Presence as PostgatePresence, Stage as PostgateStage, StageExit,
};
pub use postgate_grid::{
    default_postgate_grid_path, default_postgate_live_path, read_postgate_grid, read_postgate_live,
    replay as replay_postgate, Grid as PostgateGrid, Layer as PostgateLayer, Live as PostgateLive,
    LiveRow as PostgateLiveRow, Replay as PostgateReplay,
};
pub use record::{
    alias_cell, index_of, load, resolve, sext_add, Addr, Load, Outcome, Raw, CELLS, ENTRY_FULL,
    ENTRY_LOADER, EXIT_EMPTY, EXIT_LOADED, SENTINEL, SPAN_HI, SPAN_LO, TAB,
};
pub use record_grid::{
    default_record_domain_path, default_record_grid_path, read_record_grid, Class,
    Head as RecordGridHead, RecordGrid, Spec as RecordSpec,
};
pub use ring16::{
    abs_ring_delta16, beyond_threshold, ring_delta16, u16_from_le, RingPredicate, THRESHOLD,
};
pub use state_pred::{Decider, Decision, SlotFields, FIELD_ADDRS};
