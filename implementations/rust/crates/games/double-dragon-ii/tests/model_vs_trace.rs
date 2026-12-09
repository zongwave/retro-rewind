//! Model-vs-golden differential. Un-#[ignore] per landed rule; each rule
//! batch must leave this file greener, never redder (specs/gamediff).

use double_dragon_ii::domain::Pad;
use double_dragon_ii::game::Game;
use double_dragon_ii::motion::displacement;
use double_dragon_ii::trace::{
    default_trace_v2_path, default_trace_v3_path, read_motion_trace, read_trace, Axis, MotionEvent,
};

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

// TODO(batch: player): re-anchor Game on boot frames, then let rules drive the
// model free-running and assert per-frame equality of player x/y while the
// pad stream is idle (documented rule: slot_motion_tick at rest).
#[test]
#[ignore = "player rules land in later batches (ADR-005 P5)"]
fn model_matches_trace_player_idle() {}
