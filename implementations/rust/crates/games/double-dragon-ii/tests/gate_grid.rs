//! Machine-level law of the distance gate `$B210` against `dd2-gate-grid/v1`
//! and its live sibling `dd2-gate-live/v1`.
//!
//! No `R-*` name appears in this file, and none should be added. The gate
//! compares sixteen-bit zero-page pairs. Of P5b34's three-way question only the
//! first half has an answer, and only at comparison time: P5b36 showed the last
//! writer of every operand cell is `record8`, which licenses one name and no
//! more (see the module doc). Whose distance it is and when `$B210` runs stay
//! unevidenced, and the P5b34 ruling is explicit that "准不准比" is
//! machine-level filter semantics. What is claimed here is only that
//! [`double_dragon_ii::gate`] reproduces the machine's verdict — the `$05`
//! bitmap, the return carry, the negate-branch count and the write-back
//! direction — over the domain the producer executed, and nothing may be quoted
//! from it as a gameplay rule.
//!
//! Producer and contract: `workshop/tools/gate_grid.js`,
//! `specs/gamediff/README.md` (dd2-gate-grid/v1).

use double_dragon_ii::gate::{self, Code, LEGS};
use double_dragon_ii::gate_grid::{
    default_gate_grid_path, default_gate_live_path, read_gate_grid, read_gate_live,
    WIDEST_THRESHOLD,
};

/// Golden-shape guard: the file must carry the domain the contract declares, or
/// every test below quietly compares less than it claims.
#[test]
fn grid_declares_the_domain_it_claims() {
    let grid = read_gate_grid(default_gate_grid_path());
    assert_eq!(grid.head.contract, "dd2-gate-grid/v1");
    assert!(
        !grid.head.sampled,
        "a sampled run must never be committed as golden"
    );
    assert_eq!(grid.head.rom_md5.len(), 32, "the ROM image is named");
    assert_eq!(grid.head.entry, 0xb210);
    assert!(
        grid.head.span_lo <= 0xb210 && grid.head.span_hi >= 0xb343,
        "the recorded span must cover the routine and both exits"
    );
    assert_eq!(grid.head.negate_sub, 0xb344);
    assert_eq!(
        (grid.head.exit_allow, grid.head.exit_block),
        (0xb341, 0xb343)
    );
    assert!(grid.alphabet_ok(), "code alphabet drifted");
    assert_eq!(grid.head.gates_fail, 0, "the producer's own gates failed");
    assert_eq!(grid.head.gates_pass, 15);
    assert_eq!(grid.head.pass_threshold, 0x40);
    assert_eq!(grid.head.seg_bits, vec![1, 2, 4]);
    assert_eq!(grid.head.code_names.len(), 4);
    // Six tables of the full δ domain, six full near-band crossings, the
    // 1,024-shape composition layer and the 192 write-back cases.
    assert_eq!(grid.col255.len(), 6);
    for t in &grid.col255 {
        assert_eq!(t.points, 1 << 16, "{} must cover every δ", t.leg);
    }
    assert_eq!(grid.near.len(), 6);
    for n in &grid.near {
        assert_eq!(n.rows, 511, "{} near band", n.leg);
    }
    assert_eq!(grid.comp.len(), 1024);
    assert_eq!(grid.wbd.len(), 192);
    // The producer's own point count is machine data: if a reader ever silently
    // drops a table, this is the number that moves first.
    assert!(grid.head.executed > 4_000_000);
    assert_eq!(grid.head.step_classes, 36, "path-class count drifted");
}

/// The leg table, read from the golden and compared in both directions. Every
/// cell and station used by the tests below comes from here, not from a
/// conveniently remembered constant.
#[test]
fn leg_table_matches_the_golden_in_both_directions() {
    let grid = read_gate_grid(default_gate_grid_path());
    assert_eq!(grid.leg_table_divergences(), Vec::<String>::new());
    // The one structural exception P5b34 found statically and P5c4 proved over
    // the swept domain: segment 0's first leg names a single cell for both
    // signs, and its `$1B` stores are dead inside that leg.
    assert_eq!(
        LEGS[0].thr_pos, LEGS[0].thr_neg,
        "s0l0 has one threshold cell"
    );
    assert_eq!(grid.head.legs[0].thr_pos, grid.head.legs[0].thr_neg);
    assert_eq!(LEGS[0].dead, &[0x0a, 0x10]);
    for leg in &LEGS[1..] {
        assert!(leg.dead.is_empty(), "{} lists dead writes", leg.id);
        assert_ne!(leg.thr_pos, leg.thr_neg, "{} shares its threshold", leg.id);
    }
    // Segment bit stations are shared by the segment's two legs.
    for seg in 0..3 {
        assert_eq!(
            LEGS[2 * seg].stations.bit,
            LEGS[2 * seg + 1].stations.bit,
            "segment {seg} has two bit stations"
        );
    }
    assert!(gate::table_fits_record());
}

/// L1: the whole δ domain at the widest threshold, recomputed leg by leg.
#[test]
fn the_whole_delta_domain_recomputes() {
    let grid = read_gate_grid(default_gate_grid_path());
    assert_eq!(grid.col255_divergences(), Vec::<String>::new());
    // Machine census: with the widest threshold a leg passes exactly when
    // mag(δ) < 255, i.e. 509 δ per leg; the far band is 65,025 per leg; the 12
    // threshold-band points are mag 254/255 (δ positive and negative).
    let census = grid.col255_census();
    assert_eq!(census[Code::Hit as usize], 6 * 509);
    assert_eq!(census[Code::TooFarHigh as usize], 6 * 65_025);
    assert_eq!(census[Code::TooFarThreshold as usize], 6 * 2);
    assert_eq!(census[Code::NotExecuted as usize], 0);
    assert_eq!(census.iter().sum::<usize>(), 6 * 65_536);
    // Sanity on the law itself, stated as the machine states it: mag(δ) is the
    // two's complement magnitude, and `$8000` maps onto itself.
    assert_eq!(gate::magnitude(0x8000), 0x8000);
    assert_eq!(gate::magnitude(0xffff), 1);
    assert_eq!(gate::verdict(0, WIDEST_THRESHOLD), Code::Hit);
    assert_eq!(gate::verdict(0, 0), Code::TooFarThreshold);
}

/// L3 plus the boundary columns: the near band crossed against all 256
/// thresholds, and the `$ff` column agreeing between the two tables.
#[test]
fn the_near_band_crossing_recomputes() {
    let grid = read_gate_grid(default_gate_grid_path());
    assert_eq!(grid.near_divergences(), Vec::<String>::new());
    let (points, hits) = grid.near_counts();
    assert_eq!(points, 6 * 511 * 256);
    // Σ over the band of (255 − mag): 65,025 per leg. Equal to the far-band
    // count by arithmetic, not by construction — both are pinned machine data.
    assert_eq!(hits, 6 * 65_025);
    assert_eq!(grid.near_band_width(), 511);
    // Boundary witnesses, read out of the machine's own tables.
    for (i, n) in grid.near.iter().enumerate() {
        let at = |d: u16, thr: usize| {
            Code::from_code(n.codes[n.d.iter().position(|&x| x == d).unwrap() * 256 + thr]).unwrap()
        };
        assert_eq!(
            at(0x0000, 0),
            Code::TooFarThreshold,
            "{} mag 0 at thr 0",
            n.leg
        );
        assert_eq!(at(0x0000, 1), Code::Hit, "{} mag 0 at thr 1", n.leg);
        assert_eq!(at(0x00ff, 255), Code::TooFarThreshold, "{} mag 255", n.leg);
        assert_eq!(
            at(0xff01, 1),
            Code::TooFarThreshold,
            "{} mag 255 negative side",
            n.leg
        );
        // mag 256 is outside the band and must land on the high-byte station.
        assert_eq!(
            Code::from_code(grid.col255[i].codes[0x0100]).unwrap(),
            Code::TooFarHigh,
            "{} mag 256",
            n.leg
        );
    }
}

/// L4 and L2: the far band's threshold irrelevance (which the machine proves by
/// failing at a station that never reads a threshold), and the irrelevant-cell
/// sweeps, including segment 0's first leg where the swept cells are the two
/// dead `$1B` stores.
#[test]
fn the_far_band_and_irrelevant_cells_stay_put() {
    let grid = read_gate_grid(default_gate_grid_path());
    assert_eq!(grid.independence_divergences(), Vec::<String>::new());
    for n in &grid.near {
        let thrs: Vec<u8> = n.far.iter().map(|f| f.threshold).collect();
        assert_eq!(thrs, vec![0, 1, 254], "{} far re-runs", n.leg);
        for s in &n.ind {
            assert_eq!(s.points, 511 * 256, "{} sweep {}", n.leg, s.role);
        }
        // Eight operand bases in the full run (the quick run shrinks this, so
        // the flag is checked rather than assumed).
        assert!(!n.coll.is_empty());
        if !grid.head.sampled {
            assert_eq!(n.coll.len(), 8, "{} δ-collapse bases", n.leg);
        }
    }
    // The dead-write witness is specific to segment 0's first leg.
    let dead_roles: Vec<&str> = grid.near[0].ind.iter().map(|s| s.role.as_str()).collect();
    assert_eq!(dead_roles, vec!["dead$0a", "dead$10"]);
    assert!(grid.head.threshold_rule.contains("$1C"));
    for n in &grid.near[1..] {
        assert!(n.ind.iter().all(|s| !s.role.starts_with("dead")));
    }
}

/// The composition layer: each of the 1,024 shapes is replayed from its own
/// zero-page record through the model, and compared against the machine, the
/// producer's compositional prediction and the injected hit pattern.
#[test]
fn every_composition_shape_replays_from_its_record() {
    let grid = read_gate_grid(default_gate_grid_path());
    assert_eq!(grid.comp_divergences(), Vec::<String>::new());
    let (shapes, blocked) = grid.comp_counts();
    assert_eq!(shapes, 1024);
    assert_eq!(blocked, 686, "blocked shapes");
    assert_eq!(shapes - blocked, 338, "allowed shapes");
    for kind in ["missHi", "missThr"] {
        assert!(
            grid.comp.iter().filter(|c| c.kind == kind).count() == 512,
            "kind {kind} is not evenly represented"
        );
    }
    // A concrete witness from the layer: every segment open and every leg
    // passing must leave all three bits set and take the allow exit.
    let all = grid
        .comp
        .iter()
        .filter(|c| c.gate == 7 && c.pattern == 63)
        .collect::<Vec<_>>();
    assert_eq!(all.len(), 2, "both miss kinds with nothing missing");
    for c in &all {
        assert_eq!((c.bits, c.carry, c.exit.as_str()), (7, 0, "clc"));
    }
    // Writing face stays closed.
    assert!(grid.comp.iter().all(|c| c.write_violations == 0));
}

/// G8: which slot index gets written, and in which direction, per segment.
#[test]
fn the_write_back_direction_is_recomputed() {
    let grid = read_gate_grid(default_gate_grid_path());
    assert_eq!(grid.write_back_divergences(), Vec::<String>::new());
    assert_eq!(grid.reversed_segments(), vec![2]);
    let degenerate = grid.wbd.iter().filter(|w| w.s19 == w.s1a).count();
    assert_eq!(
        degenerate, 24,
        "three segments × eight degenerate index pairs"
    );
    // Every index pair of 0..8 is covered, per segment.
    for seg in 0..3 {
        let cases: Vec<_> = grid.wbd.iter().filter(|w| w.seg == seg).collect();
        assert_eq!(cases.len(), 64);
        let mut pairs = std::collections::BTreeSet::new();
        for c in &cases {
            pairs.insert((c.s19, c.s1a));
        }
        assert_eq!(pairs.len(), 64, "segment {seg} index coverage");
    }
}

/// The live channel: real calls, replayed from their entry zero-page record,
/// against what the caller read back — plus the cross-file census against the
/// grid golden's own live summary.
#[test]
fn live_calls_replay_to_what_their_callers_saw() {
    let grid = read_gate_grid(default_gate_grid_path());
    let live = read_gate_live(default_gate_live_path());
    assert_eq!(live.contract, "dd2-gate-live/v1");
    assert_eq!(live.sources.len(), 4, "four play tapes");
    assert_eq!(live.divergences(&grid), Vec::<String>::new());
    assert_eq!(live.calls, 1265);
    assert_eq!(live.distinct, 1071);
    assert_eq!(live.records.len(), 1071);
    assert_eq!(live.tapes.len(), 4);
    assert_eq!(live.mismatch_non_int, 0);
    assert_eq!(live.ab_mismatch_non_int, 0);
    let calls: usize = live.tapes.iter().map(|t| t.calls).sum();
    assert_eq!(calls, live.calls);
    let blocked = live.blocked_distinct();
    assert!(
        blocked > 0 && blocked < live.distinct,
        "both verdicts have live witnesses"
    );
    // Every tape contributes negate-branch witnesses, so the second clock is not
    // an empty claim.
    assert!(live.tapes.iter().all(|t| t.ab_events > 0));
    let neg: usize = live.records.iter().map(|r| r.negate_events * r.calls).sum();
    assert!(neg > 0);
}

/// One zero-page byte, two tables. `$1D` is `record::CELLS[0]` (the first record
/// destination cell) *and* the low byte of leg `s1l0`'s B operand
/// (`gate::LEGS[2].b`). This leg pins the address relation between the two
/// tables this crate publishes, so neither module's vocabulary can quietly
/// promote its own role into the byte's identity — the P5c58 correction withdrew
/// the phrase that did exactly that for `$1D:$1E`, which the gate reads as a
/// 16-bit *operand pair* while the writer side counts the same byte as a
/// *record cell*.
///
/// Scope: an address relation between two constant tables in this crate. It
/// proves nothing about who writes the byte, whose distance it holds, or when
/// `$B210` runs, and it is not a gameplay rule.
#[test]
fn the_gate_operand_bytes_and_the_record_cells_are_two_tables_over_one_byte() {
    use double_dragon_ii::record::CELLS;
    use std::collections::BTreeSet;

    // The byte the withdrawn wording was about.
    assert_eq!(LEGS[2].id, "s1l0");
    assert_eq!(CELLS[0], 0x1d);
    assert_eq!(LEGS[2].b, CELLS[0], "one byte, named twice");

    let cells: BTreeSet<u8> = CELLS.iter().copied().collect();
    // An operand is sixteen bits, so both bytes of the pair are in scope.
    let pair = |lo: u8| [lo, lo.wrapping_add(1)];
    let b_side: BTreeSet<u8> = LEGS.iter().flat_map(|l| pair(l.b)).collect();
    let a_side: BTreeSet<u8> = LEGS.iter().flat_map(|l| pair(l.a)).collect();

    assert_eq!(
        b_side,
        BTreeSet::from([0x08, 0x09, 0x0b, 0x0c, 0x1d, 0x1e, 0x20, 0x21]),
        "four distinct B operands, eight bytes"
    );
    assert_eq!(
        a_side,
        BTreeSet::from([0x0e, 0x0f, 0x11, 0x12, 0x23, 0x24, 0x26, 0x27]),
        "four distinct A operands, eight bytes"
    );
    assert!(
        b_side.is_subset(&cells),
        "every B-side operand byte is also a record destination cell"
    );
    assert!(
        a_side.is_disjoint(&cells),
        "no A-side operand byte is one, on this table"
    );

    // Thresholds straddle the split, which is why "the gate reads records" would
    // over-claim: four of the nine threshold cells are record cells, five are not.
    let thr: BTreeSet<u8> = LEGS.iter().flat_map(|l| [l.thr_pos, l.thr_neg]).collect();
    assert_eq!(thr.len(), 9, "six legs, nine distinct threshold cells");
    let shared: BTreeSet<u8> = thr.iter().copied().filter(|c| cells.contains(c)).collect();
    assert_eq!(shared, BTreeSet::from([0x0a, 0x0d, 0x1f, 0x22]));
    assert!(
        !cells.contains(&0x1c),
        "s0l0's both-sign threshold is not a record cell"
    );
}
