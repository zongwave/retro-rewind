//! The tick pipeline. Phases are kept *separate* so each rule can name the JS
//! idiom evidence its own anchor has to match; the order they run in is a
//! convention, not a verified property — see [`Game::tick`].
//! Rules are landed one-per-batch behind golden traces — see specs/gamediff.

use crate::distcell::{DistEvent, DistanceCells};
use crate::domain::{EntityTable, Pad, PadLatch, SceneMode};
use crate::mlayer::{AttrEvent, MotionLayer};
use crate::motion::{Axis, MotionTable, Move, WriteBack};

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
    /// Motion-phase state: rule R-MOVE-1 as a stateful step (see `MotionTable`).
    pub motion: MotionTable,
    /// Attribute-phase state: rule R-FACE-1 as two seven-slot fields (see
    /// [`MotionLayer`]) — the motion layer's routing byte and polar angle.
    pub mlayer: MotionLayer,
    /// Distance-phase state: rule R-DIST-1 as seven parameter bytes (see
    /// [`DistanceCells`]) — the carrier of the motion distance parameter, with no
    /// clock and no station attached to it.
    pub distcell: DistanceCells,
}

impl Game {
    /// Advance one frame. Landed rules: input = R-PAD-1 (`PadLatch::tick`,
    /// anchored cadence phase; play steady state in scope); motion = R-MOVE-1
    /// (`MotionTable::run_pending`, the step queue handed over by the caller);
    /// attribute = R-FACE-1 (`MotionLayer::run_pending`, the handler executions
    /// handed over by the caller, projected onto the two motion-layer fields).
    /// distance = R-DIST-1 (`DistanceCells::run_pending`, the parameter writes and
    /// kernel reads the caller handed over, in delivery order).
    ///
    /// **Phase order is a convention, not a verified property** (say it plainly
    /// because the code invites the opposite reading). The order here is input →
    /// frame counter → motion, chosen because the pad pipeline produces the bits
    /// a move is later explained by and because the frame counter has to name the
    /// frame a step is stamped with before the motion phase stamps it.
    ///
    /// Nothing in this crate can falsify a reordering, and that was measured, not
    /// assumed: running motion before input leaves the entire suite green (P5c15
    /// review, mutation M12), because the two phases share no state on the played
    /// tape — the pad latch writes only `edges`/`history`, the motion table reads
    /// only the moves a caller queued. So this line is **not** evidence that the
    /// original orders its phases this way, and no rule may cite it as such. When
    /// a future rule genuinely couples the phases (a move conditioned on a pad
    /// edge, or a write-back that feeds input state), that rule lands the order as
    /// an observable property with its own golden; until then the order is free to
    /// change and nothing breaks, which is exactly what "unverified" means here.
    ///
    /// Why *this* rule could be wired and the others still cannot: R-MOVE-1 says
    /// what one step contributes given `(slot, theta, dist)`, and every part of
    /// that is golden-verified (`dd2-trace/v3` write-back events, and
    /// `dd2-kernel-grid/v1` over all 65,536 input pairs). What is *not* verified
    /// is the caller, so the caller stayed a parameter: moves arrive as domain
    /// events through [`Game::request_move`], and the motion kernel is
    /// deliberately NOT called here on the model's own initiative: the model
    /// never decides that something should move, only what a move it was
    /// explicitly told about contributes.
    /// TODO(evidence) per phase, in landing order:
    ///   player    — player_slot_scheduler: *when* a slot is dispatched and who
    ///             loads/clears its distance (R-MOVE-2). This is not merely a
    ///             sampling gap: the dispatch routing observables (`$43,x` scan
    ///             selector, `$003C,x` slot gate) are in no trace contract at all,
    ///             so nothing here may invent a schedule (specs/gamediff v3
    ///             limitation 5).
    ///   entities  — slot_state_tick / slot_script_tick: state transitions
    ///             (R-MOVE-3) — transition conditions are not closed yet.
    ///   scripts   — stage spawn tables (recordbuf/scenemode evidence): which row
    ///             a stage plays and what a row *means* is unevidenced, and the
    ///             record-stream channels (P5c9..P5c15) stay machine-level.
    ///   collision — hit/throw rules (pair_* families): the gate/enable/post-gate
    ///             channels prove routine semantics, not who calls them.
    ///   camera    — camera_accum_scroll: not sampled by any contract.
    pub fn tick(&mut self, pad: Pad) {
        self.pad = pad;
        // input phase — R-PAD-1
        self.pad_latch.tick(pad);
        self.frame += 1;
        // motion phase — R-MOVE-1: open a step for every move the caller queued.
        self.motion.run_pending(self.frame);
        // attribute phase — R-FACE-1: project every handler execution the caller
        // handed over onto the routing byte / polar angle the model owns.
        self.mlayer.run_pending();
        // distance phase — R-DIST-1: apply every parameter write the caller handed
        // over and answer every kernel read queued behind it. The order of the three
        // phases is the same unverified convention as above; within this phase the
        // order of the events is not a convention — a read queued after a write must
        // see it, which is what the golden's `@n` line fixes.
        self.distcell.run_pending();
    }

    /// Hand a domain event to the attribute phase: *this handler execution ran,
    /// on this memory window*. Consumed by the next [`Game::tick`].
    ///
    /// Same boundary as [`Game::request_move`], and for the same reason: which
    /// table member a slot is routed onto, and when, is dispatch — unlanded, with
    /// no golden — so it stays the caller's. What the model answers is only "what
    /// this execution contributes to `$0043+s` and `$030F+s`, and what it wrote
    /// elsewhere". An [`AttrEvent::Unmodeled`] entry is refused rather than
    /// guessed at, and the angle is deliberately **not** fed to
    /// [`Game::request_move`]: doing that would have the model deciding when
    /// something moves.
    pub fn request_attr_run(&mut self, event: AttrEvent) {
        self.mlayer.queue(event);
    }

    /// Hand a domain event to the motion phase: *this slot is ordered to move by
    /// polar (`theta`, `dist`)*. Consumed by the next [`Game::tick`].
    ///
    /// This is deliberately an *input* the caller supplies. Which slot, which
    /// frame and where the angle/distance came from is R-MOVE-2/R-MOVE-3 and has
    /// no golden; a caller that wants to claim those has to bring its own
    /// evidence, not ask this crate to guess.
    pub fn request_move(&mut self, m: Move) {
        self.motion.queue(m);
    }

    /// Hand a domain event to the distance phase: *the parameter byte for this slot
    /// became this value*, or *the kernel read this slot*. Consumed by the next
    /// [`Game::tick`], in queue order.
    ///
    /// Same boundary as [`Game::request_move`], and again the *timing* is why: which
    /// frame writes the byte, from which station, with which value is R-MOVE-2's open
    /// seat (specs/gamediff `PARAM_LIFECYCLE_ROWS` / `DIST_READ_ROWS` keep those rows
    /// open), so they stay the caller's. What the model answers is only "what byte does
    /// this slot hold at the instant the kernel looked", and reading it consumes
    /// nothing.
    pub fn queue_distance(&mut self, event: DistEvent) {
        self.distcell.queue(event);
    }

    /// The parameter byte the model holds for a slot, after the last distance phase.
    /// `None` means the caller has not handed over a write for that slot yet — not
    /// that the byte is zero.
    #[must_use]
    pub fn distance(&self, slot: usize) -> Option<u8> {
        self.distcell.value(slot)
    }

    /// The domain's answer to **R-LOAD-1**: given the direction nibble a slot is
    /// carrying, which polar angle does a load produce, and which kind of angle
    /// is it ([`crate::angletable::LoadOrigin`]).
    ///
    /// A pure query, deliberately **not** a phase: `tick` never calls it, nothing
    /// in the model stores its result, and no slot's angle lives in the model at
    /// all (P5c37 ① records why the angle's carrier stays a gap). It is here, on
    /// the same facade the caller already uses, for one reason: so that the law is
    /// the domain's answer rather than a table a caller keeps next to the model —
    /// and so the differential has exactly one door to walk through.
    ///
    /// The caller still owns whether a load happens, for which slot, and when;
    /// `R-MOVE-2`/`R-MOVE-3` remain unnamed here as elsewhere.
    #[must_use]
    pub fn angle_for_direction_code(&self, code: u8) -> crate::angletable::LoadedAngle {
        crate::angletable::angle_for_direction_code(code)
    }

    /// Hand over one axis of a slot's in-flight step, advancing the model's own
    /// position accumulator by the component the rule computes. `None` means the
    /// model never scheduled that write-back.
    pub fn write_back(&mut self, slot: usize, axis: Axis) -> Option<WriteBack> {
        self.motion.write_back(slot, axis)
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

    /// Anchor the motion phase's position accumulators from one v3 row
    /// (v3 is where the third byte of each coordinate is sampled, so this is the
    /// only contract the accumulators can be anchored from). Harness-only, same
    /// discipline as [`Game::adopt`]: anchor once, then free-run.
    pub fn adopt_motion(&mut self, trace: &crate::trace::MotionTrace, i: usize) {
        for slot in 0..EntityTable::COUNT {
            self.motion
                .set_position(slot, trace.coord_x(i, slot), trace.coord_y(i, slot));
        }
    }
}
