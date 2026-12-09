//! The tick pipeline. Phases are ordered to match the verified JS frame
//! order; each phase names the JS idiom evidence its future rule must match.
//! Rules are landed one-per-batch behind golden traces — see specs/gamediff.

use crate::domain::{EntityTable, Pad, SceneMode};

#[derive(Debug, Default)]
pub struct Game {
    pub frame: u64,
    /// Fresh model starts in PLAY; pre-boot UNINITIALISED only appears via `adopt`.
    pub mode: SceneMode,
    pub entities: EntityTable,
    /// Last pad applied, exposed for phase rules and tests.
    pub pad: Pad,
}

impl Game {
    /// Advance one frame. Batch 1 (skeleton): counters only.
    /// TODO(evidence) per phase, in landing order:
    ///   input     — pad latch (idiom/input family)
    ///   player    — player_slot_scheduler + slot_motion_tick
    ///   entities  — slot_state_tick / slot_script_tick
    ///   scripts   — stage spawn tables (recordbuf/scenemode evidence)
    ///   collision — hit/throw rules (pair_* families)
    ///   camera    — camera_accum_scroll
    pub fn tick(&mut self, pad: Pad) {
        self.pad = pad;
        self.frame += 1;
    }

    /// Adopt one sampled trace row as authoritative state (diff harness:
    /// the model may be re-anchored to the golden until it stands on its own).
    pub fn adopt(&mut self, row: crate::trace::TraceRow) {
        self.frame = row.frame;
        self.mode = row.mode;
        self.entities = row.entities;
    }
}
