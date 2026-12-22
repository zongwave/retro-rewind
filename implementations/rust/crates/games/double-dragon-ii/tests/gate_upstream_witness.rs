//! P5c88: their U3 cross-check (`dd2-p5b165/v1-U3`), recorded as they asked — and re-added by
//! this crate rather than adopted.
//!
//! Their P5b165 attributed the callers of the gate's writer stations (their P5b164 six stations
//! plus the boot fill) and offered one number as a witness: per band, their writers file's
//! `writesMain` equals their upstream file's attributed-event total (`386/4407/7130` for
//! pause/over/bossinj). They asked this crate to register that witness with its definition name
//! and its pin (`evidence/p5b165_gate_upstream.json` sha256
//! 01daa2762d9d5fa0da663543a8aa4b45a2c41fdac5874c11ba65a6f468b57308, joined to
//! `evidence/p5b164_gate_writers.json` sha256
//! 6351c40d256b2dd2d94fc54e9ec0d3d9e3dcc8a6abcbbc7d732ad1d42df83b20).
//!
//! Two legs, because the witness has a wording limit that is easy to lose in transcription:
//!
//!   1. [`their_u3_witness_still_balances_cell_by_cell_across_their_two_files`] re-adds both
//!      files' own columns: band totals, then per station
//!      `attr + outBlock + noJsrFrame + f2f3 == nMain`, then `Σ xs == nMain`. Green means the
//!      two files are mutually consistent as published — it is **their two instruments agreeing
//!      with each other**, and this crate is the reader.
//!   2. [`the_witness_balance_does_not_buy_every_write_a_named_caller`] pins the one cell that
//!      says so: `ph$14164`'s balance is filled entirely by `noJsrFrame`, their own bucket for
//!      "a main-window write with **no JSR frame to attribute**" — 80/986/1518 of the three
//!      bands' totals. A witness that balances through a residual bucket cannot be quoted as
//!      "every write has an attributed caller", and this leg is what stops that drift.
//!
//! Not a rule: nothing here feeds [`double_dragon_ii::Game::tick`]; no `R-MOVE-*` is named.
//! No tape is replayed; both files are transcriptions read from disk.

use double_dragon_ii::golden_audit::{
    evidence_dir, gate_upstream_audit_findings, gate_upstream_unattributed_share,
    GateUpstreamAudit, GATE_UPSTREAM_FILE, GATE_UPSTREAM_SCHEMA,
    GATE_UPSTREAM_UNATTRIBUTED_STATION, GATE_UPSTREAM_WITNESS, GATE_UPSTREAM_WITNESS_TOTALS,
};

fn audit() -> GateUpstreamAudit {
    let dir = evidence_dir();
    GateUpstreamAudit::read(
        &dir.join(GATE_UPSTREAM_FILE.trim_start_matches("evidence/")),
        &dir.join("p5b164_gate_writers.json"),
    )
    .unwrap_or_else(|e| panic!("their upstream/writer pair could not be read as a join: {e}"))
}

#[test]
fn their_u3_witness_still_balances_cell_by_cell_across_their_two_files() {
    let audit = audit();
    assert_eq!(
        audit.schema, GATE_UPSTREAM_SCHEMA,
        "their upstream file changed schema, so the numbers below are a different definition name"
    );
    let findings = gate_upstream_audit_findings(&audit);
    assert!(
        findings.is_empty(),
        "their published files no longer balance the way their {GATE_UPSTREAM_WITNESS} witness \
         was quoted: {findings:?}"
    );
    // The witness totals, restated from what the leg just balanced, so the sentence and the
    // arithmetic cannot drift apart.
    let totals: Vec<(&str, u64)> = GATE_UPSTREAM_WITNESS_TOTALS
        .iter()
        .map(|(band, pinned)| {
            let found = audit
                .bands
                .iter()
                .find(|row| row.band == *band)
                .unwrap_or_else(|| panic!("band {band} left their upstream file"));
            assert_eq!(
                found.writes_main,
                Some(found.evs),
                "band {band}: their writesMain and evs are no longer one number"
            );
            (*band, *pinned)
        })
        .collect();
    assert_eq!(totals, GATE_UPSTREAM_WITNESS_TOTALS.to_vec());
    // boots travels with every band this crate quotes (their own rule, adopted here): bossinj
    // crossed a reset, so its 7130 is a two-boot reading.
    let boots: Vec<(&str, u64)> = audit
        .bands
        .iter()
        .map(|row| (row.band.as_str(), row.boots))
        .collect();
    assert_eq!(
        boots,
        [("bossinj", 2), ("over", 1), ("pause", 1)],
        "a band's boot count moved, so the band is a different object than the one quoted"
    );
}

#[test]
fn the_witness_balance_does_not_buy_every_write_a_named_caller() {
    let audit = audit();
    let shares = gate_upstream_unattributed_share(&audit);
    // Exactly one station, in every band, carries a residual: theirs is honestly bucketed, and
    // that honesty is what makes the witness quotable at all.
    let stations: Vec<&str> = shares
        .iter()
        .map(|(_, station, _)| station.as_str())
        .collect::<Vec<_>>()
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    assert_eq!(
        stations,
        [GATE_UPSTREAM_UNATTRIBUTED_STATION],
        "the residual is no longer confined to the station this file names, so the wording limit \
         below needs re-deriving: {shares:?}"
    );
    let found: Vec<(&str, u64)> = shares
        .iter()
        .map(|(band, _, count)| (band.as_str(), *count))
        .collect();
    assert_eq!(
        found,
        [("bossinj", 1518), ("over", 986), ("pause", 80)],
        "their noJsrFrame bucket moved; re-read their definition before quoting the witness"
    );
    // And the cell that cannot be read as "attributed": for that station every unit of its
    // balance is the residual, so the witness's biggest single cell in `over` is by their own
    // definition a write with no attributed caller.
    for band in &audit.bands {
        let station = band
            .stations
            .iter()
            .find(|row| row.station == GATE_UPSTREAM_UNATTRIBUTED_STATION)
            .unwrap_or_else(|| panic!("band {}: station left the table", band.band));
        assert_eq!(
            (station.attributed, station.out_block, station.f2f3),
            (0, 0, 0),
            "{}: {} now has attributed calls, so the wording limit this leg pins has moved",
            band.band,
            station.station
        );
        assert_eq!(
            station.no_jsr_frame,
            station.writer_main.expect("pinned by the other leg"),
            "{}: the residual no longer fills the whole cell, so re-read before quoting",
            band.band
        );
    }
}
