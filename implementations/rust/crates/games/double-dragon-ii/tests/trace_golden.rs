//! Sanity + contract tests on the dd2-trace/v1 golden itself.
//! These assert properties of the *evidence*; model-vs-golden diff lands
//! per-rule in later batches (see model_vs_trace.rs).

use double_dragon_ii::domain::SceneMode;
use double_dragon_ii::trace::{default_trace_path, default_trace_v2_path, read_trace};

#[test]
fn golden_parses_and_frames_are_monotonic() {
    let rows = read_trace(default_trace_path());
    assert!(
        rows.len() >= 6000,
        "expected >=6000 frames, got {}",
        rows.len()
    );
    for (i, r) in rows.iter().enumerate() {
        assert_eq!(r.frame, i as u64, "frame index gap at {i}");
    }
}

#[test]
fn golden_contains_real_gameplay() {
    let rows = read_trace(default_trace_path());
    let in_game = rows
        .iter()
        .filter(|r| r.mode != SceneMode::UNINITIALISED && r.entities.player().occupied)
        .count();
    assert!(
        in_game > 2000,
        "expected >2000 in-game frames, got {in_game}"
    );

    let mut xs: Vec<u16> = rows
        .iter()
        .filter(|r| r.entities.player().occupied)
        .map(|r| r.entities.player().pos.x)
        .collect();
    xs.dedup();
    assert!(
        xs.len() > 50,
        "player barely moves: {} distinct x",
        xs.len()
    );

    let with_enemy = rows
        .iter()
        .filter(|r| r.entities.active().any(|s| s.id != 0))
        .count();
    assert!(
        with_enemy > 1000,
        "expected >1000 frames with an active entity slot, got {with_enemy}"
    );
}

#[test]
fn slot_state_classes_stay_within_evidenced_range() {
    let rows = read_trace(default_trace_path());
    for r in rows {
        // Pre-boot padding frames are all-0xFF RAM (contract: skip them).
        if r.mode == SceneMode::UNINITIALISED {
            continue;
        }
        for s in r.entities.slots {
            if s.occupied {
                // $6C,x class values 00-0A per slot_classifier, plus the
                // aliased high state bytes 0x83..=0x8A observed in live play
                // (same alias-state family as the b82/b261 state-handler docs).
                // Anything outside both families falsifies our slot mapping.
                assert!(
                    s.state.is_class() || (0x83..=0x8A).contains(&s.state.0),
                    "f{} slot {} state byte {:#04x} outside evidenced set",
                    r.frame,
                    s.id,
                    s.state.0
                );
            }
        }
    }
}

#[test]
fn v2_golden_carries_pad_and_inp_fields() {
    let rows = read_trace(default_trace_v2_path());
    assert_eq!(rows.len(), 6000, "v2 golden frame count");
    for r in &rows {
        let pad = r.pad.expect("every v2 row carries pad fields");
        // 2-player port on this tape is open-bus noise in early frames only;
        // 1P witness: history byte must be pure bit-reversal of tape bits
        // on pipeline frames from the steady-state anchor on (f >= 3227, odd).
        if r.frame >= 3227 && r.frame % 2 == 1 {
            assert_eq!(
                pad.e2,
                pad.inp.reverse_bits(),
                "f{}: $E2 {} != reversed(inp {})",
                r.frame,
                pad.e2,
                pad.inp
            );
        }
    }
    // v1 rows must still parse with pad = None (superset compatibility).
    let v1 = read_trace(default_trace_path());
    assert!(
        v1.iter().all(|r| r.pad.is_none()),
        "v1 golden must not carry pad fields"
    );
}
