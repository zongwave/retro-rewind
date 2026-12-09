//! The tick pipeline. Phases are ordered to match the verified JS frame
//! order; each phase names the JS idiom evidence its future rule must match.
//! Rules are landed one-per-batch behind golden traces — see specs/gamediff.

use crate::domain::{EntityTable, Pad, PadLatch, SceneMode};

#[derive(Debug, Default)]
pub struct Game {
    pub frame: u64,
    /// Fresh model starts in PLAY; pre-boot UNINITIALISED only appears via `adopt`.
    pub mode: SceneMode,
    pub entities: EntityTable,
    /// Last pad applied, exposed for phase rules and tests.
    pub pad: Pad,
    /// Input-phase state: rule R-PAD-1 (see `PadLatch` docs, specs/gamediff v2).
    pub pad_latch: PadLatch,
}

impl Game {
    /// Advance one frame. Landed rules: input = R-PAD-1 (`PadLatch::tick`,
    /// anchored cadence phase; play steady state in scope).
    /// TODO(evidence) per phase, in landing order:
    ///   player    — player_slot_scheduler + slot_motion_tick
    ///             (R-MOVE-1 `motion::displacement` is landed as a free
    ///             function but deliberately NOT called here yet: nothing is
    ///             evidenced about *when* the kernel runs for a slot or who
    ///             loads/clears its distance — wiring it before that evidence
    ///             would invent dispatch. See R-MOVE-2/3 in specs/gamediff.)
    ///   entities  — slot_state_tick / slot_script_tick
    ///   scripts   — stage spawn tables (recordbuf/scenemode evidence)
    ///   collision — hit/throw rules (pair_* families)
    ///   camera    — camera_accum_scroll
    pub fn tick(&mut self, pad: Pad) {
        self.pad = pad;
        // input phase — R-PAD-1
        self.pad_latch.tick(pad);
        self.frame += 1;
    }

    /// Adopt one sampled trace row as authoritative state (diff harness:
    /// the model may be re-anchored to the golden until it stands on its own).
    /// v2 rows also re-anchor the pad latch. Cadence phase is machine state
    /// with no single-row witness, so the harness sets
    /// `pad_latch.pipeline_due` explicitly after adopting.
    pub fn adopt(&mut self, row: crate::trace::TraceRow) {
        self.frame = row.frame;
        self.mode = row.mode;
        self.entities = row.entities;
        if let Some(pad) = row.pad {
            self.pad_latch.history = Pad::from_hardware_byte(pad.e2);
            self.pad_latch.edges = Pad::from_hardware_byte(pad.e0);
        }
    }
}
