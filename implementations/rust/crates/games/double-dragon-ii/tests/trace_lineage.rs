//! Band-0 trace lineage: the six `tapes/trace_play1*.jsonl` goldens, measured
//! against each other rather than quoted from a producer.
//!
//! Proves: the tiers are one recorded run at increasing field depth, so a test
//! that pairs a `v6` event position with a `v3` frame (as
//! `tests/param_identity.rs` does) is joining one execution and not two.
//!
//! Does not prove: that the run is a faithful account of the original program
//! (that claim belongs to the JS producer's evidence documents), that any
//! requirement row is closed by opening these files, or anything about the other
//! three observation bands, which have no golden under `tapes/` at all.
use double_dragon_ii::golden_audit::{hash_file, CHANNELS, EXTRA_AUDITED_FILES};
use double_dragon_ii::trace::{
    default_trace_path, default_trace_v2_path, default_trace_v3_path, default_trace_v4_path,
    default_trace_v5_path, default_trace_v6_path,
};
use double_dragon_ii::trace_lineage::{diff_tiers, field_tree, read_raw_rows, strip_ordinals};
use std::path::PathBuf;

/// The six tiers, shallowest first, with the file each one is.
fn tiers() -> Vec<(&'static str, PathBuf)> {
    vec![
        ("v1", default_trace_path()),
        ("v2", default_trace_v2_path()),
        ("v3", default_trace_v3_path()),
        ("v4", default_trace_v4_path()),
        ("v5", default_trace_v5_path()),
        ("v6", default_trace_v6_path()),
    ]
}

/// Every tier read once, untyped. A reader error is a test failure with the file
/// named, never a skipped tier.
fn read_all() -> Vec<(&'static str, Vec<double_dragon_ii::trace_lineage::RawRow>)> {
    tiers()
        .into_iter()
        .map(|(name, path)| {
            let rows = read_raw_rows(&path)
                .unwrap_or_else(|e| panic!("{name}: cannot read its golden: {e}"));
            (name, rows)
        })
        .collect()
}

fn rows_of<'a>(
    all: &'a [(&'static str, Vec<double_dragon_ii::trace_lineage::RawRow>)],
    name: &str,
) -> &'a [double_dragon_ii::trace_lineage::RawRow] {
    all.iter()
        .find(|(tier, _)| *tier == name)
        .unwrap_or_else(|| panic!("no {name} tier was read"))
        .1
        .as_slice()
}

/// Rows: 6000 per tier, the frame column identical in all six, and equal to the
/// row index. Row alignment is what lets every other leg compare cell by cell
/// instead of guessing which row is which frame.
#[test]
fn all_six_tiers_are_the_same_six_thousand_frames() {
    let all = read_all();
    let reference: Vec<u64> = rows_of(&all, "v1")
        .iter()
        .map(|row| row["f"].as_u64().expect("f is a number"))
        .collect();
    assert_eq!(reference.len(), 6_000, "band-0 rows");
    assert_eq!(reference.first().copied(), Some(0), "first frame");
    assert_eq!(reference.last().copied(), Some(5_999), "last frame");
    assert!(
        reference.iter().enumerate().all(|(i, f)| *f == i as u64),
        "the frame column is not the row index, so positional alignment is unsound"
    );
    for (name, rows) in &all {
        assert_eq!(rows.len(), 6_000, "{name} rows");
        let frames: Vec<u64> = rows
            .iter()
            .map(|row| row["f"].as_u64().expect("f is a number"))
            .collect();
        assert_eq!(frames, reference, "{name} carries a different frame column");
    }
}

/// The expected addition list as owned strings, so a comparison cannot succeed by
/// accident of one side being `&str` and the other `String`.
fn expected(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

/// Field counts 8/18/23/26/27/27, one tree per tier, each step only adding the
/// pinned keys, and `v5`/`v6` carrying the same 27. A rename between tiers would
/// show up here as a removal, not as a mismatch.
#[test]
fn the_field_trees_only_grow_and_the_additions_are_named() {
    let all = read_all();
    let trees: Vec<(&str, Vec<String>)> = all
        .iter()
        .map(|(name, rows)| {
            let tree = field_tree(rows).unwrap_or_else(|e| panic!("{name}: {e}"));
            (*name, tree)
        })
        .collect();
    let counts: Vec<usize> = trees.iter().map(|(_, tree)| tree.len()).collect();
    assert_eq!(counts, vec![8, 18, 23, 26, 27, 27], "field count per tier");
    let added = |from: usize, to: usize| -> Vec<String> {
        let lower: std::collections::BTreeSet<String> = trees[from].1.iter().cloned().collect();
        let upper: std::collections::BTreeSet<String> = trees[to].1.iter().cloned().collect();
        assert!(
            lower.is_subset(&upper),
            "{} loses field(s) in {}: {:?}",
            trees[from].0,
            trees[to].0,
            lower.difference(&upper).collect::<Vec<_>>()
        );
        upper.difference(&lower).cloned().collect()
    };
    assert_eq!(
        added(0, 1),
        expected(&["$420", "beat", "inp", "mflg", "pad", "pad2", "sacc", "sflg", "smag", "step"]),
        "v1 -> v2 additions"
    );
    assert_eq!(
        added(1, 2),
        expected(&["ang", "dist", "mev", "xfrac", "y3"]),
        "v2 -> v3 additions"
    );
    assert_eq!(
        added(2, 3),
        expected(&["rd", "rt", "we"]),
        "v3 -> v4 additions"
    );
    assert_eq!(added(3, 4), expected(&["rw"]), "v4 -> v5 additions");
    assert!(added(4, 5).is_empty(), "v5 -> v6 adds no field");
}

/// Every adjacent pair except `v5`/`v6` agrees on **every** shared cell: 48,000 /
/// 108,000 / 138,000 / 156,000 compared cells, zero differences. That is the
/// lineage statement — a deeper tier re-records the shallower tier's bytes.
#[test]
fn each_deeper_tier_repeats_the_shallower_one_exactly() {
    let all = read_all();
    let pairs = [
        ("v1", "v2", 8, 48_000),
        ("v2", "v3", 18, 108_000),
        ("v3", "v4", 23, 138_000),
        ("v4", "v5", 26, 156_000),
    ];
    for (lower, higher, shared, cells) in pairs {
        let diff = diff_tiers(rows_of(&all, lower), rows_of(&all, higher));
        assert_eq!(diff.shared, shared, "{lower} -> {higher} shared fields");
        assert_eq!(diff.cells, cells, "{lower} -> {higher} cells compared");
        assert_eq!(
            diff.mismatch, 0,
            "{lower} -> {higher} differs in {} cell(s), first {:?}",
            diff.mismatch, diff.first
        );
        assert!(
            diff.by_key.is_empty(),
            "{lower} -> {higher} per-field counts"
        );
    }
}

/// The whole difference between the two deepest tiers is the event ordinal: 2,940
/// of 162,000 cells, confined to the four event keys in the pinned amounts, and
/// zero once each event token's trailing `@<digits>` is removed. The raw half is
/// what keeps the second half from being vacuous.
#[test]
fn v6_is_v5_plus_the_event_ordinal_and_nothing_else() {
    let all = read_all();
    let raw = diff_tiers(rows_of(&all, "v5"), rows_of(&all, "v6"));
    assert_eq!(raw.shared, 27, "shared fields");
    assert_eq!(raw.cells, 162_000, "cells compared");
    assert_eq!(raw.mismatch, 2_940, "cells differing before stripping");
    assert_eq!(
        raw.by_key,
        vec![
            ("mev".to_string(), 965usize),
            ("rd".to_string(), 1_025),
            ("rw".to_string(), 405),
            ("we".to_string(), 545),
        ],
        "every differing cell must sit on an event key"
    );
    let mut higher: Vec<double_dragon_ii::trace_lineage::RawRow> = rows_of(&all, "v6").to_vec();
    let stripped = strip_ordinals(&mut higher);
    let after = diff_tiers(rows_of(&all, "v5"), &higher);
    assert_eq!(after.mismatch, 0, "after stripping: {:?}", after.first);
    assert!(
        after.by_key.is_empty(),
        "after stripping: {:?}",
        after.by_key
    );
    assert_eq!(stripped, 7_303, "event tokens carrying an ordinal in v6");
}

/// Stripping is neither a no-op nor a sweep: it removes 7,303 tokens from `v6`,
/// removes nothing from `v5` (so it cannot be deleting a difference that the
/// shallower tier happens not to have), and removes nothing a second time.
#[test]
fn the_ordinal_strip_is_exactly_the_size_it_claims() {
    let all = read_all();
    let mut v6: Vec<double_dragon_ii::trace_lineage::RawRow> = rows_of(&all, "v6").to_vec();
    let first = strip_ordinals(&mut v6);
    assert_eq!(first, 7_303, "first pass");
    assert_eq!(
        strip_ordinals(&mut v6),
        0,
        "a second pass still finds ordinals"
    );
    let mut v5: Vec<double_dragon_ii::trace_lineage::RawRow> = rows_of(&all, "v5").to_vec();
    assert_eq!(
        strip_ordinals(&mut v5),
        0,
        "v5 carries an ordinal-shaped token, so the strip is not keyed to v6 alone"
    );
    for row in &v6 {
        for key in double_dragon_ii::trace_lineage::ORDINAL_KEYS {
            let text = row[key].as_str().expect("an event key is a string");
            assert!(
                !text.contains('@'),
                "{key} still carries an '@' after stripping: {text}"
            );
        }
    }
}

/// The identity is not a property of neighbours only: with the ordinal removed,
/// `v6` also repeats `v4`, `v3`, `v2` and `v1` exactly on their shared trees, and
/// `v1` already agrees with `v6` untouched because `v1` samples no event key.
#[test]
fn the_deepest_tier_repeats_every_shallower_one() {
    let all = read_all();
    let mut v6: Vec<double_dragon_ii::trace_lineage::RawRow> = rows_of(&all, "v6").to_vec();
    strip_ordinals(&mut v6);
    for (lower, shared, cells) in [
        ("v1", 8, 48_000),
        ("v2", 18, 108_000),
        ("v3", 23, 138_000),
        ("v4", 26, 156_000),
        ("v5", 27, 162_000),
    ] {
        let diff = diff_tiers(rows_of(&all, lower), &v6);
        assert_eq!(diff.shared, shared, "{lower} -> v6 shared fields");
        assert_eq!(diff.cells, cells, "{lower} -> v6 cells compared");
        assert_eq!(diff.mismatch, 0, "{lower} -> v6: {:?}", diff.first);
    }
    let untouched = diff_tiers(rows_of(&all, "v1"), rows_of(&all, "v6"));
    assert_eq!(untouched.mismatch, 0, "v1 samples no event key");
}

/// Six different files, not one file copied six times: otherwise every cell
/// comparison above would be an identity statement about a byte string.
#[test]
fn the_six_tiers_are_six_distinct_files() {
    let mut seen: Vec<(String, String)> = Vec::new();
    for (name, path) in tiers() {
        let (sha, bytes) = hash_file(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
        for (other, other_sha) in &seen {
            assert_ne!(sha, *other_sha, "{name} and {other} are byte-identical");
        }
        println!("{name} {sha} {bytes}");
        seen.push((name.to_string(), sha));
    }
    assert_eq!(seen.len(), 6);
}

/// Opening a file is not sampling the read a requirement row asks for. `v4` and
/// `v5` are read and pinned here for one reason — tier identity — and the
/// requirement tables still say every requested read is unsatisfied. This leg is
/// the guard against a later reader treating "v4 has a reader now" as "A-5 is
/// closed".
#[test]
fn a_reader_for_tier_identity_closes_no_requirement() {
    for file in ["trace_play1_v4.jsonl", "trace_play1_v5.jsonl"] {
        let channel = CHANNELS
            .iter()
            .find(|channel| channel.file == file)
            .unwrap_or_else(|| panic!("{file} is not registered as a channel"));
        assert!(
            channel.reader.contains("tests/trace_lineage.rs"),
            "{file} is registered to a reader this batch did not write"
        );
        assert!(
            !EXTRA_AUDITED_FILES
                .iter()
                .any(|allow| allow.ends_with(file)),
            "{file} sits in the audited tapes directory and needs no allow-list"
        );
    }
    assert!(
        double_dragon_ii::golden_audit::AXIS_REQUIREMENTS
            .iter()
            .all(|row| row.satisfied_by.is_none()),
        "a tick-axis read claims to be closed by a tier-identity reader"
    );
    assert!(
        double_dragon_ii::golden_audit::PARAM_REQUIREMENTS
            .iter()
            .all(|row| row.satisfied_by.is_none()),
        "a parameter read claims to be closed by a tier-identity reader"
    );
}

/// Positive control for the comparator. Every lineage leg above reports *zero*
/// differences, and a comparator that quietly stopped looking would also report
/// zero. So a difference this test fabricates has to come back: one cell, the
/// right field, the right row — and a fabricated cell on an event key has to be
/// seen as readily as one on a scalar field.
#[test]
fn the_comparator_reports_a_difference_it_was_shown() {
    use serde_json::Value;
    let all = read_all();
    let mut mutated: Vec<double_dragon_ii::trace_lineage::RawRow> = rows_of(&all, "v5").to_vec();
    mutated[100].insert("mode".to_string(), Value::from(7_u64));
    let diff = diff_tiers(rows_of(&all, "v5"), &mutated);
    assert_eq!(diff.mismatch, 1, "a fabricated cell was not counted");
    assert_eq!(diff.by_key, vec![("mode".to_string(), 1usize)]);
    let (row, field, lower, higher) = diff.first.expect("the fabricated difference");
    assert_eq!((row, field.as_str()), (100, "mode"), "wrong cell named");
    assert_eq!(higher, "7", "the higher tier's value is not the one shown");
    assert_ne!(lower, higher, "a reported difference with equal sides");
    mutated[7].insert("mev".to_string(), Value::from("K0:0000;".to_string()));
    let second = diff_tiers(rows_of(&all, "v5"), &mutated);
    assert_eq!(second.mismatch, 2, "an event-key cell was not counted");
    assert_eq!(
        second
            .by_key
            .iter()
            .map(|(key, _)| key.as_str())
            .collect::<Vec<_>>(),
        vec!["mev", "mode"],
        "both fabricated fields must be named"
    );
}
