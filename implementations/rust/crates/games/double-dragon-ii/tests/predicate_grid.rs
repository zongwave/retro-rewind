//! Machine-level law of `$B35A` against `dd2-predicate-grid/v1` and its live
//! sibling `dd2-predicate-live/v1`.
//!
//! This file deliberately does **not** name a rule. The law it pins is the
//! program's own 16-bit ring arithmetic and its "4" is machine-level filter
//! semantics (P5b37), so nothing here may be quoted as a game rule about hit
//! ranges or entity identity. What is claimed, and only this: the model in
//! [`double_dragon_ii::ring16`] reproduces the machine's write-back and its
//! return site for **every** one of the 65,536 ring differences, and for every
//! one of the 12,493 real calls recorded on the authentic layer.
//!
//! Producer and contract: `workshop/tools/predicate_grid.js`,
//! `specs/gamediff/README.md` (dd2-predicate-grid/v1).

use double_dragon_ii::predicate_grid::{
    default_predicate_grid_path, default_predicate_live_path, read_predicate_grid,
    read_predicate_live, Exit, PredicateGrid,
};
use double_dragon_ii::ring16::{
    abs_ring_delta16, ring_delta16, u16_from_le, RingPredicate, THRESHOLD,
};
use double_dragon_ii::trace::{default_trace_v3_path, read_motion_trace};
use double_dragon_ii::{Coord24, EntityTable};

/// Golden-shape guard: the file must carry the domain the contract declares,
/// otherwise every test below quietly compares less than it claims to.
#[test]
fn grid_declares_the_domain_it_claims() {
    let grid = read_predicate_grid(default_predicate_grid_path());
    assert_eq!(grid.rows.len(), 256, "one row per 256 deltas");
    assert_eq!(grid.head.contract, "dd2-predicate-grid/v1");
    assert_eq!(grid.head.routine, "$b35a");
    assert_eq!(grid.head.routine_name, "abs_delta_vs_four");
    assert_eq!(grid.head.bases.len(), 16, "16 rotating operand bases");
    assert_eq!(
        grid.head.operand_bytes,
        vec!["$0092(lo)".to_owned(), "$009b(hi)".to_owned()],
        "the routine subtracts the $92/$9B pair, not the traced y16 pair"
    );
    assert_eq!(
        grid.head.rom_md5.len(),
        32,
        "the golden names the ROM image it was executed from"
    );
    let mut clc = 0usize;
    let mut sec = 0usize;
    let mut zero = 0usize;
    for delta in 0..PredicateGrid::POINTS {
        match grid.exit(delta as u16) {
            Exit::Clc => clc += 1,
            Exit::Sec => sec += 1,
        }
        if grid.abs(delta as u16) == 0 {
            zero += 1;
        }
    }
    assert_eq!(
        (clc, sec),
        (7, 65_529),
        "exit-site witnesses moved (the CLC set is the threshold's extension)"
    );
    assert_eq!(zero, 1, "only δ=0 makes the machine write 0000");
}

/// The headline claim: over the full domain the model's magnitude and carry
/// equal what the machine wrote and how it returned.
#[test]
fn ring_law_matches_the_machine_over_every_delta() {
    let grid = read_predicate_grid(default_predicate_grid_path());
    let bad = grid.model_divergences();
    assert!(
        bad.is_empty(),
        "{} of {} points disagree, first: {}",
        bad.len(),
        PredicateGrid::POINTS,
        bad.first().map(String::as_str).unwrap_or("")
    );
    // Independent restatement of the same claim, without the reader's helper,
    // so a bug in one of the two cannot hide behind the other.
    for delta in 0..PredicateGrid::POINTS as u16 {
        let (y, x) = grid.operands(delta);
        assert_eq!(grid.abs(delta), abs_ring_delta16(y, x), "δ={delta:04x}");
        assert_eq!(grid.abs(delta), RingPredicate::evaluate(y, x).abs);
    }
}

/// Model-free consistency: the exit *site* and the status *bit* are two separate
/// machine observations, and they must tell the same story at every point. If
/// this ever disagrees, the golden's "carry" column is not the routine's result.
#[test]
fn machine_return_site_agrees_with_its_own_carry() {
    let grid = read_predicate_grid(default_predicate_grid_path());
    assert_eq!(
        grid.exit_carry_mismatches(),
        0,
        "exit site and carry column disagree"
    );
}

/// Also model-free: the machine's magnitude is a ring absolute value, so negating
/// the difference may not change it. `δ = $8000` is its own negation, the one
/// fixed point worth pinning because a careless `i32` model would negate it.
#[test]
fn machine_magnitude_is_symmetric_on_the_ring() {
    let grid = read_predicate_grid(default_predicate_grid_path());
    assert_eq!(
        grid.symmetry_violations(),
        0,
        "machine data is not symmetric under δ → −δ"
    );
    assert_eq!(
        ring_delta16(0x8000, 0),
        0x8000,
        "δ=$8000 is its own negation"
    );
    assert_eq!(
        abs_ring_delta16(0x8000, 0),
        0x8000,
        "the machine must not turn $8000 into a negative number"
    );
    assert_eq!(
        grid.abs(0x8000),
        0x8000,
        "the machine agrees at the fixed point"
    );
}

/// The threshold is read out of the golden rather than asserted from this crate:
/// the largest write-back answered `CLC` must be `THRESHOLD - 1`, and the
/// smallest answered `SEC` must be `THRESHOLD`.
#[test]
fn threshold_boundary_is_read_out_of_the_machine_data() {
    let grid = read_predicate_grid(default_predicate_grid_path());
    let (max_within, min_beyond) = grid.threshold_window();
    assert_eq!(
        (max_within, min_beyond),
        ((THRESHOLD - 1) as u16, THRESHOLD as u16),
        "the golden's own answers put the boundary somewhere else than $B38D"
    );
    let within = grid.within_threshold();
    assert_eq!(
        within,
        vec![0x0000, 0x0001, 0x0002, 0x0003, 0xfffd, 0xfffe, 0xffff],
        "the CLC set is the ring neighbourhood of zero, ±3 — a range on the ring, \
         not a range on the number line"
    );
}

/// The authentic-layer cross-check: every real call recorded while playing four
/// tapes agrees with the grid at its own δ, with the model recomputed from the
/// operands written in the record, and with its own recorded δ.
#[test]
fn live_calls_match_the_grid_and_the_model() {
    let grid = read_predicate_grid(default_predicate_grid_path());
    let live = read_predicate_live(default_predicate_live_path());
    let bad = live.divergences(&grid);
    assert!(
        bad.is_empty(),
        "{} of {} live calls disagree, first: {}",
        bad.len(),
        live.records.len(),
        bad.first().map(String::as_str).unwrap_or("")
    );
    assert_eq!(
        live.records.len(),
        live.count_by_tape(),
        "per-tape counts must account for every record"
    );
    let mut per: Vec<(String, usize)> = live.tapes.clone();
    per.sort();
    assert_eq!(
        per,
        vec![
            ("2p".to_owned(), 6_277),
            ("advl4".to_owned(), 2_700),
            ("p12".to_owned(), 2_616),
            ("play1".to_owned(), 900),
        ],
        "live witness band moved"
    );
    // Both paths through $B36F must be witnessed by real calls: the recorded
    // operands show how often the machine actually took the complement branch
    // and how often it answered within the threshold.
    let complement = live
        .records
        .iter()
        .filter(|r| ring_delta16(u16_from_le(r.y), u16_from_le(r.x)) & 0x8000 != 0)
        .count();
    let within = live.records.iter().filter(|r| !r.beyond).count();
    assert!(
        complement > 1_000,
        "only {complement} live calls took the negation branch"
    );
    assert!(within > 1_000, "only {within} live calls answered CLC");
    println!(
        "live: {} calls, {complement} negated, {within} within",
        live.records.len()
    );
}

/// The byte-order trap, pinned. The routine subtracts `$0092:$009B` — the *high*
/// pair of the 24-bit Y coordinate — while the trace's `y16` field is the *low*
/// pair `$92:$89`. The two projections are different numbers on real data, so
/// picking the wrong one changes results instead of quietly agreeing.
#[test]
fn the_pair_the_routine_reads_is_the_high_one() {
    let c = Coord24::from_trace_bytes(0x11, 0x22, 0x33); // $89=11 $92=22 $9B=33
    assert_eq!(c.to_low16(), 0x2211, "trace y16 = $92:$89");
    assert_eq!(c.to_high16(), 0x3322, "routine operand = $9B:$92");
    assert_ne!(c.to_low16(), c.to_high16());

    let trace = read_motion_trace(default_trace_v3_path());
    let mut samples = 0usize;
    let mut nonzero = 0usize;
    let mut differ = 0usize;
    for i in 0..trace.rows.len() {
        for s in 0..EntityTable::COUNT {
            let y = trace.coord_y(i, s);
            samples += 1;
            if y.0 == 0 {
                continue; // an empty coordinate projects to zero at both ends
            }
            nonzero += 1;
            if y.to_high16() != y.to_low16() {
                differ += 1;
            }
        }
    }
    assert!(
        samples > 40_000,
        "expected >40k slot projections from the v3 golden, got {samples}"
    );
    assert!(
        nonzero > 10_000,
        "expected >10k live Y coordinates, got {nonzero}"
    );
    assert!(
        differ * 100 > nonzero * 99,
        "the two Y projections agree on {}/{} *occupied* samples — the golden no \
         longer distinguishes the high pair from the traced y16, so this test \
         would not catch a swapped pair",
        nonzero - differ,
        nonzero
    );
    println!(
        "Y projections differ on {differ}/{nonzero} occupied samples; {} of {} \
         samples are empty coordinates, where both projections are zero",
        samples - nonzero,
        samples
    );
}
