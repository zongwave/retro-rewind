//! Model-vs-golden differential. Un-#[ignore] per landed rule; each rule
//! batch must leave this file greener, never redder (specs/gamediff).

use double_dragon_ii::domain::{EntityTable, Pad};
use double_dragon_ii::game::Game;
use double_dragon_ii::motion::{displacement, Move};
use double_dragon_ii::trace::{
    default_trace_v2_path, default_trace_v3_path, read_motion_trace, read_trace, Axis, MotionEvent,
};

use std::collections::{BTreeMap, BTreeSet};

/// Anchor frame: last pre-steady-state frame of trace_play1_v2 (stage-entry
/// transition ends at f=3226; the golden shows zero latch error from 3227 on,
/// pipeline frames being odd — see specs/gamediff R-PAD-1 readings).
const ANCHOR: usize = 3226;

/// Rule R-PAD-1: in-play pad edge latch, free-running from a single anchor,
/// diffed against the v2 golden for the whole remainder of the tape.
#[test]
fn model_matches_trace_pad_latch() {
    let rows = read_trace(default_trace_v2_path());
    assert!(rows.len() > ANCHOR + 1000, "v2 golden too short");
    let anchor = &rows[ANCHOR];
    assert!(anchor.pad.is_some(), "anchor row must be v2");

    let mut game = Game::default();
    game.adopt(*anchor);
    // Cadence phase anchoring (documented in specs/gamediff): in this golden
    // the pipeline runs on odd frames, so the frame after the anchor runs it.
    game.pad_latch.pipeline_due = (anchor.frame + 1) % 2 == 1;

    let mut checked = 0usize;
    let mut mismatches = Vec::new();
    for row in &rows[ANCHOR + 1..] {
        let pad_row = row.pad.expect("v2 row");
        // Cadence witness lives inside the latch state itself; the diff below
        // is byte-level only.
        game.pad_latch.tick(Pad(pad_row.inp));
        game.frame += 1;
        // Sample-point semantics: on non-pipeline frames the registers hold,
        // so the model's current bytes are directly comparable each frame.
        let got_edges = game.pad_latch.edges.hardware_byte();
        let got_history = game.pad_latch.history.hardware_byte();
        checked += 1;
        if row.frame >= 3227 && (got_edges != pad_row.e0 || got_history != pad_row.e2) {
            mismatches.push(format!(
                "f{} edges got {:02x} want {:02x} | hist got {:02x} want {:02x}",
                row.frame, got_edges, pad_row.e0, got_history, pad_row.e2
            ));
        }
    }
    assert!(
        checked > 2700,
        "expected >2700 diffed frames, got {checked}"
    );
    assert!(
        mismatches.is_empty(),
        "R-PAD-1 diverged in {} of {} frames; first: {}",
        mismatches.len(),
        checked,
        mismatches[0]
    );
}

/// Golden witness counts of `trace_play1_v3.jsonl` (see
/// `workshop/evidence/p5b6_rmove1_kernel_events.md`). Pinned so a re-recorded
/// golden that silently shrinks or reshapes the evidence fails here instead of
/// quietly testing less than the rule was accepted on.
const KERNEL_ENTRIES: usize = 1623;
const KERNEL_ENTRIES_ZERO_DISTANCE: usize = 712;
const WRITE_BACKS: usize = 1822;

/// Rule R-MOVE-1: the motion kernel's displacement, diffed against *every*
/// observed 24-bit write-back delta in the v3 golden.
///
/// Scope discipline: this asserts only the kernel's numeric law (θ, d → Δ per
/// axis, quadrant sign, `d == 0` contributes nothing). It deliberately does
/// not predict *which* frames the kernel runs on, who loads or clears `d`, or
/// how states change — dispatch timing and parameter lifetime are R-MOVE-2,
/// state transitions are R-MOVE-3, and the non-kernel coordinate writers listed
/// in the evidence document are excluded by construction (the diff is against
/// transform events, not against frame-end coordinate deltas).
///
/// Pairing vs arithmetic: this test consumes each write-back event's own
/// `(slot, theta, dist)` as given input, so it proves the arithmetic only. The
/// claim that a write-back *belongs* to a particular kernel entry with those
/// parameters (slot/param pairing, one `K(d>0)` ⇒ exactly two `T`s) is owned by
/// the JS acceptance tool `tools/motion_verify.js` (P5b6 evidence document).
/// Passing here plus passing there is what backs R-MOVE-1; this test alone does
/// not verify the call/pairing relation.
#[test]
fn model_matches_motion_kernel() {
    let trace = read_motion_trace(default_trace_v3_path());
    assert_eq!(
        trace.rows.len(),
        trace.events.len(),
        "event stream must cover every frame"
    );

    let mut entries = 0usize;
    let mut zero_distance = 0usize;
    let mut write_backs = 0usize;
    let mut mismatches: Vec<String> = Vec::new();
    for (frame, events) in trace.events.iter().enumerate() {
        for event in events {
            match *event {
                MotionEvent::Kernel { dist, .. } => {
                    entries += 1;
                    if dist == 0 {
                        zero_distance += 1;
                    }
                }
                MotionEvent::Transform {
                    slot,
                    axis,
                    sign,
                    theta,
                    dist,
                    delta,
                } => {
                    write_backs += 1;
                    let step = displacement(theta, dist);
                    let model = match axis {
                        Axis::X => step.x,
                        Axis::Y => step.y,
                    };
                    if model != delta {
                        mismatches.push(format!(
                            "f{frame} slot{slot} {:?}{} theta={theta:02x} d={dist} \
                             model={model} observed={delta}",
                            match axis {
                                Axis::X => 'X',
                                Axis::Y => 'Y',
                            },
                            if sign < 0 { '-' } else { '+' },
                        ));
                    }
                }
            }
        }
    }

    assert!(
        mismatches.is_empty(),
        "R-MOVE-1 diverged in {} of {} observed write-backs; first: {}",
        mismatches.len(),
        write_backs,
        mismatches[0]
    );
    assert_eq!(
        (entries, zero_distance, write_backs),
        (KERNEL_ENTRIES, KERNEL_ENTRIES_ZERO_DISTANCE, WRITE_BACKS),
        "v3 golden witness counts moved (expected {} kernel entries, {} of them at d==0, \
         {} write-backs — see the P5b6 evidence document)",
        KERNEL_ENTRIES,
        KERNEL_ENTRIES_ZERO_DISTANCE,
        WRITE_BACKS
    );
    // Every write-back pair belongs to a kernel entry that had work to do:
    // 2 axes per non-early-return entry, no exceptions in the whole tape.
    assert_eq!(
        write_backs,
        2 * (entries - zero_distance),
        "write-backs must be exactly two per dispatched kernel entry"
    );
}

/// Pinned shape of the motion phase on `trace_play1_v3.jsonl`. The closure
/// census (911 = 773 + 138) is the same census `tools/motion_verify.js` reports
/// (P5b6 §2); the model reproduces it here from the event stream alone, which
/// cross-checks the *shape* of the pairing, not its independence — see "what this
/// does not prove" on the test below.
///
/// Kernel entries before the anchor frame: three early returns on f=3225 and
/// nothing else, which is what lets the motion table start with nothing in
/// flight (asserted below, right where the table is built).
const EARLY_RETURNS_BEFORE_ANCHOR: usize = 3;
const STEPS_CLOSED: usize = 911;
const STEPS_CLOSED_IN_ONE_FRAME: usize = 773;
const STEPS_CUT_BY_A_FRAME_BOUNDARY: usize = 138;

/// R-MOVE-1's **tick wiring**: the model's motion phase runs free over the whole
/// steady-state tape, fed only the tape's *kernel-entry* events, and is diffed
/// against two things it is never given — the tape's *write-back* deltas and the
/// tape's integer position fields.
///
/// What the model owns here (and what the existing
/// [`model_matches_motion_kernel`] deliberately does not exercise): per-slot
/// 24-bit position accumulators, the in-flight-step discipline, and the frame
/// bookkeeping. Input is `(slot, theta, dist)` from a `K` event; output is what
/// the model says the machine writes, checked against the `T` events of the same
/// tape. The two are different sampled fields, and the positions are a third.
///
/// Gate 1 (zero mismatch, event level): every `T` write-back on the tape must be
/// answerable by the step the model has open **for that slot** — no orphan, no
/// axis handed over twice, one X and one Y per dispatched step — and the
/// component and the arm the model names must equal the observation. Note the
/// parameters come from the `K` event here, not from the `T` event: a slot or
/// parameter crossing between the two fields would show up as a refusal or a
/// mismatch.
///
/// Gate 2 (zero mismatch, state level): anchored **once** at the last
/// pre-steady-state frame, the model's accumulators are then moved only by its
/// own write-backs, and their integer projection must equal the v1 fields
/// (`y16`) for every occupied slot in every later frame whose boundary did not
/// cut a step. 8181 sampled slot-frames over 2773 frames — a wrong coefficient,
/// sign, shift, fold rule, accumulation order or projection end drifts
/// immediately and never comes back.
///
/// Why a frame whose boundary cuts a step is skipped (and only those): the golden
/// buckets a `T` event at the frame its `rts` ran in, while the frame-end sample
/// shows the write-back as soon as the `sta` ran (v3 limitation 1). The tape's
/// one Y-channel case is f3269/slot2 — the `X−` lands in f3269's sample while
/// its `Y−` is bucketed in f3270 — and a step in flight is exactly the condition
/// the model itself can see, so the exclusion is derived from the model's state,
/// not from the diff. It costs 138 of 8319 slot-frames, and `cut == cross` below
/// pins that it is used once per crossing step and never more.
///
/// The X channel is **registered, not gated**: `$00A4,x` — the LSB of the 24-bit
/// X accumulator — is shared with the proven walk-animation tail, so the golden's
/// `x16` drifts away from any kernel-only model (v3 limitation 2, P5b6 §4). The
/// pinned numbers below are that contamination measured on this tape; they are
/// pinned so nobody can quietly promote frame-end X differencing to a criterion,
/// and so a re-recorded golden that changes shape fails here.
///
/// What this does **not** prove:
/// * **dispatch timing** — the model is told which slot moves on which frame by
///   feeding it the tape's own kernel entries. That the tape's schedule is what
///   the original scheduler produces is R-MOVE-2 and is not established here (or
///   anywhere else yet; its observables are not in the contract).
/// * **parameter lifetime** — who loads/clears `dist`, and whether `ang`/`dist`
///   at frame end are the values the kernel used: R-MOVE-2, not asserted.
/// * **the K↔T pairing itself** — which write-back belongs to which kernel entry
///   is owned by `tools/motion_verify.js` (P5b6). The `param` counter below
///   re-derives the pairing's *shape* (a `T` agrees with the step the model holds
///   open for that slot); it is a cross-check on one tape, not a second witness.
/// * **two-cartridge / two-player independence** — nothing here samples a second
///   pad or a second slot set, so nothing here says anything about it.
/// * **walking as a game behaviour** — no rule here decides that "the player
///   walked"; the tape's `mode`/`st` fields are not asserted against anything.
#[test]
fn model_runs_the_motion_phase() {
    let trace = read_motion_trace(default_trace_v3_path());
    assert!(
        trace.rows.len() > ANCHOR + 1000,
        "v3 golden too short for a motion diff"
    );
    assert_eq!(trace.rows.len(), trace.events.len());

    // The motion table starts empty, which is only legitimate because no kernel
    // entry before the anchor has work to do (d == 0 returns before any write).
    let mut early_before_anchor = 0usize;
    for (i, events) in trace.events.iter().enumerate().take(ANCHOR + 1) {
        for event in events {
            if let MotionEvent::Kernel { dist, slot, .. } = *event {
                assert_eq!(
                    dist, 0,
                    "f{i} dispatches slot {slot} before the anchor: the empty start is no longer safe"
                );
                early_before_anchor += 1;
            }
        }
    }
    assert_eq!(early_before_anchor, EARLY_RETURNS_BEFORE_ANCHOR);

    let mut game = Game::default();
    game.adopt(trace.rows[ANCHOR]);
    game.adopt_motion(&trace, ANCHOR);
    for slot in 0..EntityTable::COUNT {
        assert!(
            !game.motion.in_flight(slot),
            "slot {slot} starts with no step in flight"
        );
    }

    let mut driven = 0usize;
    let mut observed_write_backs = 0usize;
    let mut refused: Vec<String> = Vec::new();
    let mut param_unmatched: Vec<String> = Vec::new();
    let mut arm_mismatches: Vec<String> = Vec::new();
    let mut delta_mismatches: Vec<String> = Vec::new();
    let mut spans: Vec<u64> = Vec::new();
    let mut closed = 0usize;
    let mut same_frame = 0usize;
    let mut crossed = 0usize;
    let mut positions_compared = 0usize;
    let mut boundaries_cut = 0usize;
    let mut unoccupied_skips = 0usize;
    let mut y_mismatches: Vec<String> = Vec::new();
    let mut x_mismatches = 0usize;
    let mut x_first: [Option<(u64, i32)>; EntityTable::COUNT] = [None; EntityTable::COUNT];

    for i in ANCHOR + 1..trace.rows.len() {
        let row = &trace.rows[i];
        // The tape's kernel entries become domain events, in stream order.
        for event in &trace.events[i] {
            if let MotionEvent::Kernel { slot, theta, dist } = *event {
                game.request_move(Move {
                    slot: slot as usize,
                    theta,
                    dist,
                });
            }
        }
        game.tick(Pad(row.pad.expect("v3 rows carry the tape bits").inp));
        assert_eq!(game.frame, row.frame, "the tick must name the frame it ran");
        driven += 1;

        // The tape's write-backs are the observations the model must answer for,
        // in execution-stream order (v3 limitation 6: never bucket by frame).
        for event in &trace.events[i] {
            let MotionEvent::Transform {
                slot,
                axis,
                sign,
                theta,
                dist,
                delta,
            } = *event
            else {
                continue;
            };
            observed_write_backs += 1;
            let Some(wb) = game.write_back(slot as usize, axis.into()) else {
                refused.push(format!(
                    "f{} slot{slot} wrote {axis:?} {theta:02x}/{dist} but the model had no step owing it",
                    row.frame
                ));
                continue;
            };
            if wb.step.theta != theta || wb.step.dist != dist {
                param_unmatched.push(format!(
                    "f{} slot{slot} {axis:?}: observation says {theta:02x}/{dist}, the in-flight step says {:02x}/{}",
                    row.frame, wb.step.theta, wb.step.dist
                ));
            }
            if wb.arm != sign {
                arm_mismatches.push(format!(
                    "f{} slot{slot} {axis:?} {:02x}/{dist}: model arm {:+}, tape arm {:+}",
                    row.frame, wb.step.theta, wb.arm, sign
                ));
            }
            if wb.delta != delta {
                delta_mismatches.push(format!(
                    "f{} slot{slot} {axis:?} {:02x}/{dist}: model {}, tape {delta}",
                    row.frame, wb.step.theta, wb.delta
                ));
            }
            if wb.closes_step {
                closed += 1;
                spans.push(wb.spanned_frames);
                match wb.spanned_frames {
                    1 => same_frame += 1,
                    _ => crossed += 1,
                }
            }
        }

        // Free-running state: the accumulators moved only through the model's own
        // write-backs since the single anchor, so their integer projection is a
        // claim about a frame the model was never given.
        for slot in 0..EntityTable::COUNT {
            if game.motion.in_flight(slot) {
                boundaries_cut += 1;
                continue;
            }
            let tracked = row.entities.slots[slot];
            if !tracked.occupied {
                unoccupied_skips += 1;
                continue;
            }
            let got = game.motion.position(slot).traced();
            positions_compared += 1;
            if got.y != tracked.pos.y {
                y_mismatches.push(format!(
                    "f{} slot{slot}: model y16 {:04x}, tape {:04x} (off {})",
                    row.frame,
                    got.y,
                    tracked.pos.y,
                    got.y as i32 - tracked.pos.y as i32
                ));
            }
            if got.x != tracked.pos.x && x_first[slot].is_none() {
                x_first[slot] = Some((row.frame, got.x as i32 - tracked.pos.x as i32));
            }
            if got.x != tracked.pos.x {
                x_mismatches += 1;
            }
        }
    }

    // ---- gate 1: the event channel, zero mismatch -------------------------
    assert!(
        refused.is_empty(),
        "the model owed write-backs it never scheduled ({} of {}); first: {}",
        refused.len(),
        observed_write_backs,
        refused[0]
    );
    assert!(
        param_unmatched.is_empty(),
        "a write-back disagreed with the step in flight for its slot ({}); first: {}",
        param_unmatched.len(),
        param_unmatched[0]
    );
    assert!(
        arm_mismatches.is_empty(),
        "the quadrant arm the model predicts disagreed with the tape ({}); first: {}",
        arm_mismatches.len(),
        arm_mismatches[0]
    );
    assert!(
        delta_mismatches.is_empty(),
        "R-MOVE-1's tick wiring diverged from the tape ({} of {} write-backs); first: {}",
        delta_mismatches.len(),
        observed_write_backs,
        delta_mismatches[0]
    );
    assert_eq!(
        spans.iter().copied().max(),
        Some(2),
        "no step on this tape may span more than two frames (v3 limitation 1)"
    );

    // ---- gate 2: the free-running position channel, zero mismatch ---------
    assert!(
        positions_compared > 8000,
        "expected a >8000 slot-frame position sample, got {positions_compared}"
    );
    assert!(
        driven > 2700,
        "expected the whole steady-state window to be driven, got {driven} frames"
    );
    assert!(
        y_mismatches.is_empty(),
        "the model's free-running y16 left the golden in {} of {} slot-frames; first: {}",
        y_mismatches.len(),
        positions_compared,
        y_mismatches[0]
    );

    // ---- witness censuses: pinned so a reshaped golden fails here ---------
    let counts = game.motion.counts();
    assert_eq!(
        (counts.moves, counts.zero_distance, counts.steps, counts.write_backs),
        (
            (KERNEL_ENTRIES - EARLY_RETURNS_BEFORE_ANCHOR) as u32,
            (KERNEL_ENTRIES_ZERO_DISTANCE - EARLY_RETURNS_BEFORE_ANCHOR) as u32,
            (KERNEL_ENTRIES - KERNEL_ENTRIES_ZERO_DISTANCE) as u32,
            WRITE_BACKS as u32
        ),
        "the motion phase consumed a different shape of work than P5b6 recorded          (whole-tape kernel entries minus the {EARLY_RETURNS_BEFORE_ANCHOR} early returns          that sit before the anchor frame)"
    );
    assert_eq!(counts.refused_write_backs, 0, "the model never refused");
    assert_eq!(
        counts.stale_steps_closed, 0,
        "no slot ever got a second dispatch while a step was still open"
    );
    assert_eq!(
        (closed, same_frame, crossed),
        (
            STEPS_CLOSED,
            STEPS_CLOSED_IN_ONE_FRAME,
            STEPS_CUT_BY_A_FRAME_BOUNDARY
        ),
        "step-closure census moved (see P5b6 §2)"
    );
    assert_eq!(
        observed_write_backs,
        closed * 2,
        "every closed step answered for exactly one X and one Y"
    );
    assert_eq!(
        boundaries_cut, crossed,
        "the state-derived exclusion must fire exactly once per crossing step"
    );
    assert_eq!(
        positions_compared + boundaries_cut + unoccupied_skips,
        driven * EntityTable::COUNT,
        "the position sample must account for every driven slot-frame"
    );
    assert_eq!(
        unoccupied_skips, 11092,
        "only slots 0, 2 and 3 are occupied anywhere in the steady window; if that          changed the sample below is a different sample"
    );

    // ---- registration, NOT a gate: the X projection is contaminated -------
    // `$00A4,x` is the walk animation's accumulator tail as well as the kernel's
    // X LSB, so the golden's x16 leaves any kernel-only model behind and stays
    // away. First divergence per slot, and the total, measured on this tape.
    let first: Vec<(usize, u64, i32)> = (0..EntityTable::COUNT)
        .filter_map(|s| x_first[s].map(|(f, d)| (s, f, d)))
        .collect();
    assert_eq!(
        first,
        vec![(0, 3433, 1), (2, 3453, 8), (3, 3277, 8)],
        "the documented X contamination changed shape (v3 limitation 2 / P5b6 §4)"
    );
    assert_eq!(
        x_mismatches, 6848,
        "X slot-frames the kernel-only model no longer explains: the frame-end X \
         projection is not a usable criterion, and this count is its witness"
    );
}

/// The other half of the tick wiring: nothing may move unless a caller ordered
/// it to. Dispatch stays unmodelled (R-MOVE-2/R-MOVE-3 have no golden), so an
/// idle `Game` has to be *strictly* idle — this is what stops the motion phase
/// from quietly growing a schedule of its own once it exists inside `tick`.
#[test]
fn an_idle_game_invents_no_motion() {
    let trace = read_motion_trace(default_trace_v3_path());
    let mut game = Game::default();
    game.adopt(trace.rows[ANCHOR]);
    game.adopt_motion(&trace, ANCHOR);
    let before: Vec<_> = (0..EntityTable::COUNT)
        .map(|s| game.motion.position(s).traced())
        .collect();
    for row in &trace.rows[ANCHOR + 1..ANCHOR + 301] {
        game.tick(Pad(row.pad.expect("v3 rows carry the tape bits").inp));
    }
    let counts = game.motion.counts();
    assert_eq!(
        (
            counts.moves,
            counts.steps,
            counts.write_backs,
            counts.refused_write_backs
        ),
        (0, 0, 0, 0),
        "a tick with no ordered move opened, answered or refused something"
    );
    for (slot, was) in before.iter().enumerate() {
        assert!(
            !game.motion.in_flight(slot),
            "slot {slot} holds a step nobody ordered"
        );
        assert_eq!(
            game.motion.position(slot).traced(),
            *was,
            "slot {slot} moved without being told to"
        );
    }
    assert_eq!(game.frame, trace.rows[ANCHOR].frame + 300);
}

/// How much of the rule's *input space* the played tape actually exercises
/// (P5c15 review), pinned rather than merely written down.
///
/// Why it is a test and not a sentence: the contract document quotes these
/// numbers, and a document quoting a count the golden no longer produces is the
/// stale-green-string failure this project keeps getting caught by. If a
/// re-recorded tape widens or narrows the input set, this fails and names the
/// document that has to change in the same commit.
///
/// What the numbers mean, so nobody reads event counts as coverage:
/// * **1822 write-backs is an observation density, not a domain.** The tape hands
///   R-MOVE-1 21 distinct `(θ, d)` pairs — 0.032% of the 65,536-pair input space.
/// * The angles are all multiples of `$10`, so only **5 of the 65 quarter-sine
///   table entries** are ever indexed (`φ ∈ {0,16,32,48,64}`, i.e. the pairs
///   `(0,64) (16,48) (32,32) (48,16)`). A wrong byte between those indices cannot
///   be seen on this tape at all — neither gate can see it — while
///   `dd2-kernel-grid/v1` machine-executes all 65,536 pairs and sees every one.
/// * Distances stop at 5, and only slots 0, 2, 3 are ever dispatched.
///
/// That is why the numeric law's coverage witness is the grid channel and this
/// tape is the *integration* witness (real call sequence, real state evolution).
const TAPE_KERNEL_INPUT_PAIRS: usize = 21;
const TAPE_KERNEL_THETAS: usize = 9;
const TAPE_KERNEL_DISTS: usize = 6;
const TAPE_WRITEBACK_INPUT_PAIRS: usize = 18;
const TAPE_TABLE_INDICES_PROBED: usize = 5;

#[test]
fn tape_input_coverage_is_pinned() {
    let trace = read_motion_trace(default_trace_v3_path());
    let mut kernel_pairs: BTreeSet<(u8, u8)> = BTreeSet::new();
    let mut write_back_pairs: BTreeSet<(u8, u8)> = BTreeSet::new();
    let mut table_indices: BTreeSet<u8> = BTreeSet::new();
    let mut slots: BTreeSet<u8> = BTreeSet::new();
    for events in trace.events.iter() {
        for event in events {
            match *event {
                MotionEvent::Kernel { slot, theta, dist } => {
                    kernel_pairs.insert((theta, dist));
                    slots.insert(slot);
                    // Only a dispatch with work to do reaches the table: `d == 0`
                    // returns at `$9E3F`, before `$9E48` reads anything (R-MOVE-1).
                    if dist != 0 {
                        let phi = theta & 0x3f;
                        table_indices.insert(phi);
                        table_indices.insert(0x40 - phi);
                    }
                }
                MotionEvent::Transform {
                    slot, theta, dist, ..
                } => {
                    write_back_pairs.insert((theta, dist));
                    slots.insert(slot);
                }
            }
        }
    }
    let thetas: BTreeSet<u8> = kernel_pairs.iter().map(|(t, _)| *t).collect();
    let dists: BTreeSet<u8> = kernel_pairs.iter().map(|(_, d)| *d).collect();
    assert_eq!(
        (
            kernel_pairs.len(),
            thetas.len(),
            dists.len(),
            write_back_pairs.len()
        ),
        (
            TAPE_KERNEL_INPUT_PAIRS,
            TAPE_KERNEL_THETAS,
            TAPE_KERNEL_DISTS,
            TAPE_WRITEBACK_INPUT_PAIRS
        ),
        "the played tape's input coverage moved: {} kernel (θ,d) inputs over {} angles and {} \
         distances, {} distinct write-back inputs. The 覆盖面读数 in specs/gamediff \
         (R-MOVE-1 的 tick 接线) quotes exactly these and must be re-measured in the same commit.",
        kernel_pairs.len(),
        thetas.len(),
        dists.len(),
        write_back_pairs.len()
    );
    assert_eq!(
        table_indices.len(),
        TAPE_TABLE_INDICES_PROBED,
        "the tape started probing a different slice of the 65-byte quarter-sine table: {table_indices:?}"
    );
    assert!(
        thetas.iter().all(|t| t % 0x10 == 0),
        "the tape's angles were all multiples of $10; {:?} breaks the table-probe reading above",
        thetas
    );
    assert_eq!(
        dists.iter().max(),
        Some(&5),
        "the largest distance the tape ever dispatches changed; the coverage note says 0..=5"
    );
    assert_eq!(
        slots,
        [0u8, 2, 3].into_iter().collect::<BTreeSet<u8>>(),
        "only slots 0, 2 and 3 are dispatched anywhere on this tape — a fourth slot would make \
         the single-slot-pairing caveats in specs/gamediff a different claim"
    );
}

// TODO(batch: player): re-anchor Game on boot frames, then let rules drive the
// model free-running and assert per-frame equality of player x/y while the
// pad stream is idle (documented rule: slot_motion_tick at rest).
#[test]
#[ignore = "player rules land in later batches (ADR-005 P5)"]
fn model_matches_trace_player_idle() {}

// ---------------------------------------------------------------------------
// R-FACE-1 — the attribute phase. Evidence: `dd2-rowhandler-live/v1` (the
// handler entries the three battle tapes judge) and `dd2-rowhandler-grid/v1`
// (planted contexts, for the two members and both domain boundaries the live
// channel does not exercise). Events are delivered through
// `Game::request_attr_run` -> `Game::tick`; nothing here calls the rule directly.
// Every comparison reads the golden's **machine** word (`mcode`), never the
// producer's model word.
// ---------------------------------------------------------------------------

use double_dragon_ii::mlayer::{AttrEvent, Effect, Field, OffField};
use double_dragon_ii::rowhandler::{plant, plant_eff, CV_SLOTS};
use double_dragon_ii::rowhandler_grid::{
    decode_inp, default_grid_path, default_live_path, read_grid, read_live, stores_of,
};
use double_dragon_ii::Applied;

/// Judged handler entries in the live golden (`head.sum.judged`).
const HANDLER_ENTRIES: usize = 1024;
/// Live legs: the machine's stores, split by the field they landed in. Every one
/// of them is inside the seven-slot domain, which is *why* the off-field legs
/// below run on the grid — live has no `k14` and no wrapping index at all.
const LIVE_STORES_ROUTE: usize = 69;
const LIVE_STORES_ANGLE: usize = 309;
/// `k0` terminators among those entries (L2's denominator).
const LIVE_K0_ENTRIES: usize = 646;
/// Which modelled members the live channel really judges, from `head.sum.perK`.
const LIVE_PER_K: [(u8, usize); 6] = [(0, 646), (5, 2), (6, 64), (12, 285), (13, 24), (15, 3)];

/// The machine's store word as `(address, value)` pairs, in machine order.
fn machine_stores(word: &str) -> Vec<(u16, u8)> {
    stores_of(word).iter().map(|s| (s.ea, s.dv)).collect()
}

/// The model's answer for the events one phase consumed, same shape. Rebuilt
/// from `address()`/`value()` on purpose: the comparison then also checks that
/// the classification did not lose an address or invent one.
fn model_stores(applied: &[Applied]) -> Vec<(u16, u8)> {
    applied
        .iter()
        .flat_map(|a| a.effects.iter().map(|e| (e.address(), e.value())))
        .collect()
}

/// L1/L2: every judged handler entry, projected through `Game::tick`, answers
/// for the reference machine's store list **element by element** — same length,
/// same order, same addresses, same bytes. `k0` answers for nothing at all.
#[test]
fn model_projects_handler_writes_onto_the_motion_layer() {
    let live = read_live(default_live_path());
    assert_eq!(
        live.rows.len(),
        HANDLER_ENTRIES,
        "the live channel judged a different number of handler entries"
    );

    let mut mismatches: Vec<String> = Vec::new();
    let mut per_k: BTreeMap<u8, usize> = BTreeMap::new();
    let mut k0_entries = 0usize;
    let mut k0_with_stores = 0usize;
    let mut entries_with_stores = 0usize;

    for tape in &live.src_tapes {
        let mut game = Game::default();
        let mut prev_frame = 0u64;
        for row in live.rows.iter().filter(|r| &r.tape == tape) {
            let what = format!("{} #{}", row.tape, row.seq);
            // The channel is a stream: frames never run backwards inside a tape,
            // so the stream order below is the machine's execution order (no
            // frame bucketing anywhere in this diff).
            assert!(
                u64::try_from(row.frame).expect("frame") >= prev_frame,
                "{what}: live rows out of stream order"
            );
            prev_frame = u64::try_from(row.frame).expect("frame");

            let ctx = decode_inp(&row.inp, &what);
            assert_eq!(
                ctx.m, row.m,
                "{what}: the row's member and its packed k disagree"
            );
            game.request_attr_run(AttrEvent::Run {
                entry: row.m,
                // Live calibre: the collector planted `$43,x` at its wrapped
                // address. The grid legs plant with `plant` instead, and the two
                // must not be interchanged (rowhandler::plant_eff's own note).
                window: plant_eff(&ctx),
                // The row's own stream bytes: on this channel `($29)` never sat in
                // RAM, so the machine read them out of the cartridge viewport.
                stream: ctx.stream,
            });
            // The phase runs on the frame the entry was observed on. `frame` is
            // assigned rather than counted because judged entries are sparse: the
            // frames between them have no handler event, and inventing a tick for
            // each would be inventing a schedule.
            game.frame = u64::try_from(row.frame).expect("frame") - 1;
            game.tick(Pad::default());
            assert_eq!(
                u64::try_from(row.frame).expect("frame"),
                game.frame,
                "{what}: the phase ran on the wrong frame"
            );

            let got = model_stores(game.mlayer.last_effects());
            let want = machine_stores(&row.mcode);
            if got != want {
                mismatches.push(format!("{what}: model {got:?} machine {want:?}"));
            }
            *per_k.entry(row.m.k()).or_insert(0) += 1;
            if !got.is_empty() {
                entries_with_stores += 1;
            }
            if row.m.k() == 0 {
                k0_entries += 1;
                if !got.is_empty() {
                    k0_with_stores += 1;
                }
            }
        }
    }

    assert!(
        mismatches.is_empty(),
        "R-FACE-1 diverged from the machine on {} of {} handler entries; first: {}",
        mismatches.len(),
        HANDLER_ENTRIES,
        mismatches[0]
    );
    assert_eq!(
        per_k
            .iter()
            .map(|(k, n)| (*k, *n))
            .collect::<Vec<(u8, usize)>>(),
        LIVE_PER_K.to_vec(),
        "the live channel started judging a different set of members: the grid-only legs below \
         (k14/k16, both domain boundaries) are a coverage claim about exactly this set"
    );
    assert_eq!(
        (k0_entries, k0_with_stores),
        (LIVE_K0_ENTRIES, 0),
        "L2: the terminator consumed {k0_entries} entries and wrote {} of them",
        k0_with_stores
    );
    assert_eq!(
        entries_with_stores,
        HANDLER_ENTRIES - LIVE_K0_ENTRIES,
        "every non-terminator entry writes exactly what its law says"
    );

    // Aggregate over all three tapes, from the phase's own tally.
    let mut tally = double_dragon_ii::FaceCounts::default();
    for tape in &live.src_tapes {
        let mut game = Game::default();
        for row in live.rows.iter().filter(|r| &r.tape == tape) {
            let ctx = decode_inp(&row.inp, &format!("{} #{}", row.tape, row.seq));
            game.request_attr_run(AttrEvent::Run {
                entry: row.m,
                window: plant_eff(&ctx),
                stream: ctx.stream,
            });
            game.tick(Pad::default());
        }
        let c = game.mlayer.counts();
        tally.events += c.events;
        tally.events_k0 += c.events_k0;
        tally.applied += c.applied;
        tally.applied_route += c.applied_route;
        tally.applied_angle += c.applied_angle;
        tally.off_scratch2b += c.off_scratch2b;
        tally.off_scalar_neighbour += c.off_scalar_neighbour;
        tally.off_distance_parameter += c.off_distance_parameter;
        tally.off_index_past_domain += c.off_index_past_domain;
        tally.off_outside += c.off_outside;
    }
    assert_eq!(
        (
            tally.events,
            tally.applied,
            tally.applied_route,
            tally.applied_angle
        ),
        (
            HANDLER_ENTRIES as u32,
            (LIVE_STORES_ROUTE + LIVE_STORES_ANGLE) as u32,
            LIVE_STORES_ROUTE as u32,
            LIVE_STORES_ANGLE as u32
        ),
        "the live split between the two fields moved"
    );
    assert_eq!(
        (
            tally.off_scratch2b,
            tally.off_scalar_neighbour,
            tally.off_distance_parameter,
            tally.off_index_past_domain,
            tally.off_outside
        ),
        (0, 0, 0, 0, 0),
        "the live channel has no off-field write at all (no k14, no wrapping index): if that \
         changed, L6's 'grid-only' scope statement in specs/gamediff is wrong and must be rewritten"
    );

    // L2 also gets stated by the phase's own tally, so the terminator counter is
    // consumed by its leg instead of just existing: deleting the increment in
    // `MotionLayer::run_pending` reddens this leg and nothing else.
    assert_eq!(
        tally.events_k0, LIVE_K0_ENTRIES as u32,
        "the terminator tally moved away from the entries this leg counted by hand"
    );
}

/// L3: **the model is not the only writer of either field**, measured rather than
/// asserted away. For each judged entry, the model's own angle for the slot this
/// execution indexes is compared with the value that entry's window really had at
/// that cell. A mismatch means some writer this model does not model touched the
/// cell in between — which is expected, and the whole point: the leg pins the
/// *counts*, so the module header's "these fields hold what the modelled handlers
/// contributed, not what the machine holds" cannot quietly become a lie in either
/// direction (a golden that stopped having other writers would move the count too).
#[test]
fn the_model_is_not_the_only_writer_of_the_angle() {
    // (matches, mismatches, entries with no prior modelled write) per tape, in
    // `srcTapes` order, measured on this golden.
    const PER_TAPE: [(&str, usize, usize, usize); 3] = [
        ("tape_advL4", 54, 49, 6),
        ("tape_play_l12", 176, 99, 6),
        ("tape_2p", 419, 210, 5),
    ];
    const TOTAL: (usize, usize, usize) = (649, 358, 17);

    let live = read_live(default_live_path());
    // The cell the law reads/writes for the `$11` side of the angle array.
    let angle_cell = CV_SLOTS
        .iter()
        .position(|(_, base, src)| *base == double_dragon_ii::MLAYER_ANGLE_BASE && *src == 11)
        .expect("the angle array must be one of the planted cell slots");

    let mut totals = (0usize, 0usize, 0usize);
    let mut per_tape: Vec<(&str, usize, usize, usize)> = Vec::new();
    let mut outside_domain = 0usize;

    for tape in &live.src_tapes {
        let mut game = Game::default();
        let mut t = (0usize, 0usize, 0usize);
        for row in live.rows.iter().filter(|r| &r.tape == tape) {
            let what = format!("{} #{}", row.tape, row.seq);
            let ctx = decode_inp(&row.inp, &what);
            let slot = usize::from(ctx.x11);
            if let Some(mine) = game.mlayer.angle(slot) {
                if mine == ctx.cv[angle_cell] {
                    t.0 += 1;
                } else {
                    t.1 += 1;
                }
            } else {
                t.2 += 1;
            }
            if slot >= double_dragon_ii::MLAYER_SLOT_COUNT {
                outside_domain += 1;
            }
            game.request_attr_run(AttrEvent::Run {
                entry: row.m,
                window: plant_eff(&ctx),
                stream: ctx.stream,
            });
            game.tick(Pad::default());
            assert_eq!(
                game.mlayer.last_effects().len(),
                1,
                "{what}: one event, one answer"
            );
        }
        totals = (totals.0 + t.0, totals.1 + t.1, totals.2 + t.2);
        per_tape.push((tape.as_str(), t.0, t.1, t.2));
    }

    assert_eq!(
        outside_domain, 0,
        "every judged entry indexed the angle inside the seven-slot domain; the domain-boundary \
         legs run on the grid because live never leaves it"
    );
    assert_eq!(
        per_tape,
        PER_TAPE.to_vec(),
        "the gap between modelled writes and real writes moved"
    );
    assert_eq!(
        totals,
        TOTAL,
        "L3 is a counter, not a gate on zero: {} of {} entries had an unmodelled writer in between",
        totals.1,
        live.rows.len()
    );
}

/// What one machine store word contributes, counted with **this test's own**
/// address ranges. The ranges are written out a second time on purpose: if the
/// legs asked `mlayer` to classify its own projection, a fold bug would agree with
/// itself and the domain boundary would have no witness.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct FaceCensus {
    route: usize,
    angle: usize,
    scratch_2b: usize,
    neighbour: usize,
    distance: usize,
    past_domain: usize,
    outside: usize,
}

/// L4/L6: on the planted channel, where the record-stream pointer sits inside the
/// window so both statements of the law are defined, the projection explains
/// **every** store of all 14,380 points, keeps the two fields at seven slots, and
/// accounts the writes that belong to neither field instead of dropping them.
#[test]
fn the_projection_explains_every_store_without_widening_the_domain() {
    /// The seven-slot ends both arrays reach: `$0043..$0049` and `$030F..$0315`.
    const ROUTE_LO: u16 = 0x0043;
    const ANGLE_LO: u16 = 0x030f;
    const SLOT_END: u16 = 7;
    /// The zero-page control bytes the planted window keeps.
    const NEIGHBOURS: [u16; 7] = [0x000f, 0x0010, 0x0011, 0x0012, 0x0029, 0x002a, 0x002c];
    /// The distance parameter's own seven cells.
    const DIST_LO: u16 = 0x0316;
    /// The angle array as far as an 8-bit index can reach it.
    const ANGLE_BAND_TOP: u16 = 0x030f + 0x00ff;

    fn census_of(word: &str) -> FaceCensus {
        let mut c = FaceCensus::default();
        for (ea, _) in machine_stores(word) {
            if (ROUTE_LO..ROUTE_LO + SLOT_END).contains(&ea) {
                c.route += 1;
            } else if (ANGLE_LO..ANGLE_LO + SLOT_END).contains(&ea) {
                c.angle += 1;
            } else if ea == 0x002b {
                c.scratch_2b += 1;
            } else if NEIGHBOURS.contains(&ea) {
                c.neighbour += 1;
            } else if (DIST_LO..DIST_LO + SLOT_END).contains(&ea) {
                c.distance += 1;
            } else if ea > ANGLE_LO + SLOT_END && ea <= ANGLE_BAND_TOP {
                c.past_domain += 1;
            } else {
                c.outside += 1;
            }
        }
        c
    }

    // Measured on this golden: the machine's own 13,704 stores, by field.
    const MACHINE: FaceCensus = FaceCensus {
        route: 3289,
        angle: 6434,
        scratch_2b: 2258,
        neighbour: 41,
        distance: 28,
        past_domain: 990,
        outside: 664,
    };
    const GRID_POINTS: usize = 14_380;

    let grid = read_grid(default_grid_path());
    let mut game = Game::default();
    let mut points = 0usize;
    let mut mismatches: Vec<String> = Vec::new();
    let mut law_drift: Vec<String> = Vec::new();
    let mut seen = FaceCensus::default();
    let mut machine = FaceCensus::default();
    let mut widest_slot = 0usize;

    for layer in &grid.layers {
        for i in 0..layer.inp.len() {
            let what = format!("{} #{i}", layer.id);
            let ctx = decode_inp(&layer.inp[i], &what);
            let window = plant(&ctx);
            // The three bytes this execution read at ($29),0..2. On this channel the
            // pointer is always inside the window, so they come out of the window
            // itself — which is also what the machine reads, planted or pattern-filled.
            let base = usize::from(u16::from(ctx.p29) | (u16::from(ctx.p2a) << 8));
            let stream = [window.ram[base], window.ram[base + 1], window.ram[base + 2]];
            points += 1;

            // Anti-drift between the two statements of the law. Not new evidence —
            // both are pinned against the machine below — but they must not diverge.
            let by_pointer = double_dragon_ii::rowhandler::store_law(layer.m, &window)
                .into_iter()
                .map(|s| (s.ea, s.dv))
                .collect::<Vec<(u16, u8)>>();
            let by_event = double_dragon_ii::mlayer::write_face(layer.m, &window, &stream);
            if by_pointer != by_event {
                law_drift.push(format!(
                    "{what}: store_law {by_pointer:?} write_face {by_event:?}"
                ));
            }

            game.request_attr_run(AttrEvent::Run {
                entry: layer.m,
                window,
                stream,
            });
            game.tick(Pad::default());
            let applied = game.mlayer.last_effects();
            let got = model_stores(applied);
            let want = machine_stores(&layer.mcodes[i]);
            if got != want {
                mismatches.push(format!("{what}: model {got:?} machine {want:?}"));
            }
            let c = census_of(&layer.mcodes[i]);
            machine.route += c.route;
            machine.angle += c.angle;
            machine.scratch_2b += c.scratch_2b;
            machine.neighbour += c.neighbour;
            machine.distance += c.distance;
            machine.past_domain += c.past_domain;
            machine.outside += c.outside;
            for a in applied {
                for e in &a.effects {
                    // The model's own categories, against the ranges above.
                    match e {
                        Effect::Field(w) => {
                            widest_slot = widest_slot.max(w.slot);
                            match w.field {
                                Field::Route => seen.route += 1,
                                Field::Angle => seen.angle += 1,
                            }
                        }
                        Effect::Off(OffField::Scratch2B(_)) => seen.scratch_2b += 1,
                        Effect::Off(OffField::ScalarNeighbour { .. }) => seen.neighbour += 1,
                        Effect::Off(OffField::DistanceParameter { .. }) => seen.distance += 1,
                        Effect::Off(OffField::IndexPastDomain { .. }) => seen.past_domain += 1,
                        Effect::Off(OffField::Outside { .. }) => seen.outside += 1,
                    }
                }
            }
        }
    }

    let c = game.mlayer.counts();
    assert_eq!(points, GRID_POINTS, "the planted channel changed shape");
    assert_eq!(
        points,
        usize::try_from(game.frame).expect("one tick per point"),
        "every point went through Game::tick, not around it"
    );
    assert!(
        mismatches.is_empty(),
        "the projection failed to explain {} of {} machine store lists; first: {}",
        mismatches.len(),
        points,
        mismatches[0]
    );
    assert!(
        law_drift.is_empty(),
        "the domain statement of the write face drifted from rowhandler::store_law: {}",
        law_drift[0]
    );

    // Both fields stayed at seven slots — the model never grew an eighth.
    assert_eq!(
        (double_dragon_ii::MLAYER_SLOT_COUNT, EntityTable::COUNT),
        (7, 7)
    );
    assert_eq!(widest_slot, 6, "the widest slot the projection ever used");

    // The model's own tally must agree with the machine's, category by category —
    // including the three categories it deliberately does not store.
    assert_eq!(
        seen, MACHINE,
        "the field side of the split moved: model {seen:?} machine {MACHINE:?}"
    );
    assert_eq!(machine, MACHINE, "the machine's own store census moved");
    assert_eq!(
        (
            c.applied_route as usize,
            c.applied_angle as usize,
            c.off_scratch2b as usize,
            c.off_scalar_neighbour as usize,
            c.off_index_past_domain as usize,
            c.off_outside as usize
        ),
        (
            MACHINE.route,
            MACHINE.angle,
            MACHINE.scratch_2b,
            MACHINE.neighbour,
            MACHINE.past_domain,
            MACHINE.outside
        ),
        "L6: writes that are not one of the two fields must be accounted, not dropped"
    );
    assert_eq!(
        c.stores as usize,
        MACHINE.route
            + MACHINE.angle
            + MACHINE.scratch_2b
            + MACHINE.neighbour
            + MACHINE.distance
            + MACHINE.past_domain
            + MACHINE.outside,
        "every store the law produced is either applied or accounted, and nothing is both"
    );
}

/// L5: the members this batch has no witness for are **refused**, not folded onto
/// the terminator. The refused indices come out of the golden's own table
/// partition (`head.families.arith` / `.nest` / `.foreign`), so this is not a list
/// this test invented. There is no golden for these indices — the leg pins this
/// crate's own folding discipline, and nothing more.
#[test]
fn a_member_without_a_witness_is_refused_and_contributes_nothing() {
    let grid = read_grid(default_grid_path());
    let unmodeled: Vec<u8> = grid
        .families
        .arith
        .iter()
        .chain(grid.families.nest.iter())
        .chain(grid.families.foreign.iter())
        .copied()
        .collect();
    let modeled: Vec<u8> = grid.units.iter().map(|u| u.m.k()).collect();
    assert!(
        unmodeled.iter().all(|k| !modeled.contains(k)),
        "the golden's refused families overlap the members this rule models: {unmodeled:?} vs {modeled:?}"
    );
    assert!(
        !unmodeled.is_empty(),
        "the table partition stopped naming the families this batch stays out of"
    );

    let mut game = Game::default();
    for k in &unmodeled {
        game.request_attr_run(AttrEvent::Unmodeled { k: *k });
    }
    game.tick(Pad::default());

    let c = game.mlayer.counts();
    assert_eq!(
        (c.events, c.refused_entry, c.stores, c.applied),
        (unmodeled.len() as u32, unmodeled.len() as u32, 0, 0),
        "a refused entry must be counted once and contribute no store"
    );
    assert!(
        game.mlayer.last_effects().is_empty(),
        "a refused entry must not even produce an answer to read"
    );
    for slot in 0..EntityTable::COUNT {
        assert_eq!(game.mlayer.route(slot), None, "slot {slot} routing byte");
        assert_eq!(game.mlayer.angle(slot), None, "slot {slot} angle");
    }
}

/// L7: the phase has no schedule of its own. Between two handler entries the real
/// tapes leave frames empty; a phase with nothing handed to it has to leave both
/// fields exactly where they were, or the wiring would have smuggled a dispatcher
/// in behind the rule.
#[test]
fn an_idle_attribute_phase_writes_nothing() {
    let live = read_live(default_live_path());
    let tape = &live.src_tapes[2];
    let rows: Vec<_> = live.rows.iter().filter(|r| &r.tape == tape).collect();
    assert!(
        rows.len() > 100,
        "expected a busy tape, {tape} has {}",
        rows.len()
    );

    let mut game = Game::default();
    for row in rows.iter().take(40) {
        let ctx = decode_inp(&row.inp, &format!("{} #{}", row.tape, row.seq));
        game.request_attr_run(AttrEvent::Run {
            entry: row.m,
            window: plant_eff(&ctx),
            stream: ctx.stream,
        });
        game.tick(Pad::default());
    }
    let before: Vec<(Option<u8>, Option<u8>)> = (0..EntityTable::COUNT)
        .map(|s| (game.mlayer.route(s), game.mlayer.angle(s)))
        .collect();
    let counts_before = game.mlayer.counts();
    assert!(
        before
            .iter()
            .any(|cell| cell.0.is_some() || cell.1.is_some()),
        "40 handler entries wrote nothing at all: the phase is not running"
    );

    for _ in 0..300 {
        game.tick(Pad::default());
    }
    let after: Vec<(Option<u8>, Option<u8>)> = (0..EntityTable::COUNT)
        .map(|s| (game.mlayer.route(s), game.mlayer.angle(s)))
        .collect();
    assert_eq!(before, after, "an idle attribute phase moved a field");
    assert_eq!(
        game.mlayer.counts(),
        counts_before,
        "an idle attribute phase tallied work it was never handed"
    );
}
