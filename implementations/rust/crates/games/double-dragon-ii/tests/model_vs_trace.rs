//! Model-vs-golden differential. Un-#[ignore] per landed rule; each rule
//! batch must leave this file greener, never redder (specs/gamediff).

use double_dragon_ii::domain::Pad;
use double_dragon_ii::game::Game;
use double_dragon_ii::trace::{default_trace_v2_path, read_trace};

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

// TODO(batch: player): re-anchor Game on boot frames, then let rules drive the
// model free-running and assert per-frame equality of player x/y while the
// pad stream is idle (documented rule: slot_motion_tick at rest).
#[test]
#[ignore = "player rules land in later batches (ADR-005 P5)"]
fn model_matches_trace_player_idle() {}
