//! P5c55: **what an equal `pre == post` row is worth depends on the form of the
//! write that made it** — measured on both sides, because the two possibilities
//! differ by a factor of five on one of these bytes and by nothing at all on the
//! other.
//!
//! Three things are checked and nothing else:
//!
//!   1. every recorded write into the angle window `$030F..$0315` is a store on
//!      all three bands, so the bus-write count `tests/model_vs_trace.rs` (L3)
//!      pins differs from a changed-value count only by genuine equal rewrites
//!      ([`window_census_matches_the_published_row()`]` and
//!      [`equal_rows_in_the_angle_window_are_equal_stores()`]);
//!   2. the same classifier run against a byte that *does* have a
//!      read-modify-write writer answers non-zero, and the producer's own counters
//!      account for the read-backs exactly ([`the_classifier_is_not_blind()`] and
//!      [`the_read_backs_account_for_their_share_of_the_bus()`]) — without this leg,
//!      "0 read-modify-write writes" would be equally consistent with a classifier
//!      that always says no;
//!   3. the counts describing one byte on one tape are not interchangeable
//!      ([`five_counts_one_byte_no_two_of_them_are_the_same_thing()`]);
//!   4. a frame-end sample of a byte is not the ledger of writes to it, in either
//!      direction ([`a_frame_end_sample_is_not_a_write_ledger()`]) - the forensic
//!      line's P5b114 wording, measured on a byte both sides hold.
//!
//! Scope, stated before any number: three bands of the forensic line's channels
//! (`p89`/`p111`), whole bands rather than a frame window, and byte addresses
//! throughout — no slot, no station semantics, no schedule. Nothing here is an
//! input to a rule: `Game::tick()` reads none of it, `R-PAD-1` is untouched by it,
//! and `R-MOVE-2`/`R-MOVE-3` stay unnamed. A read-modify-write writer to the angle
//! window outside these three bands is **not** excluded by this file.

use double_dragon_ii::angletable::{
    census_forms, default_theta_bind_2p_path, default_theta_bind_advl4_path,
    default_theta_bind_play_l12_path, read_bind_channel, write_form, BindChannel, WriteForm,
    BIND_SCHEMA,
};
use double_dragon_ii::e0_channel::{
    default_e0_channel_advl4_path, default_e0_channel_fuzz_long_path,
    default_e0_channel_play1_path, read_e0_channel, E0Channel, BAND_ADVL4, BAND_FUZZ_LONG,
    BAND_PLAY1, E0_CHANNEL_SCHEMA,
};
use double_dragon_ii::golden_audit::{ANGLE_WINDOW_WRITE_FORM_ROWS, E0_WRITE_FORM_ROWS};
use double_dragon_ii::trace::{default_trace_v2_path, read_trace};
use std::path::PathBuf;
use std::sync::OnceLock;

fn bind(band: &str) -> &'static BindChannel {
    static ADS: OnceLock<Vec<BindChannel>> = OnceLock::new();
    let all = ADS.get_or_init(|| {
        [
            default_theta_bind_advl4_path(),
            default_theta_bind_play_l12_path(),
            default_theta_bind_2p_path(),
        ]
        .iter()
        .map(read_bind_channel)
        .collect()
    });
    all.iter()
        .find(|c| c.meta.tape == band)
        .unwrap_or_else(|| panic!("{band}: bind channel absent"))
}

fn e0(band: &str) -> &'static E0Channel {
    static ADS: OnceLock<Vec<E0Channel>> = OnceLock::new();
    let all = ADS.get_or_init(|| {
        [
            default_e0_channel_play1_path(),
            default_e0_channel_advl4_path(),
            default_e0_channel_fuzz_long_path(),
        ]
        .iter()
        .map(read_e0_channel)
        .collect()
    });
    all.iter()
        .find(|c| c.meta.tape == band)
        .unwrap_or_else(|| panic!("{band}: e0 channel absent"))
}

/// The frame-end `$E0` change count on this crate's own v2 golden: how many
/// consecutive frame pairs found a byte differing from the frame before.
fn frame_end_e0_changes() -> (u64, u64) {
    let rows = read_trace(default_trace_v2_path());
    let mut comparisons = 0u64;
    let mut changes = 0u64;
    let mut prior: Option<u8> = None;
    for row in &rows {
        let Some(pad) = row.pad else { continue };
        if let Some(p) = prior {
            comparisons += 1;
            if p != pad.e0 {
                changes += 1;
            }
        }
        prior = Some(pad.e0);
    }
    (comparisons, changes)
}

// ---------------------------------------------------------------------------
// 1. the classifier, on a fixture: which way does it fail?
// ---------------------------------------------------------------------------

/// The classifier reads one mnemonic token, so the interesting question is not
/// whether it is clever but **which direction it errs**. Every case below that the
/// classifier could plausibly get wrong is one where a wrong answer would make the
/// angle-window claim louder, not quieter: an unexpected form must land in
/// `ReadModifyWrite` or `Other`, both of which the census publishes.
#[test]
fn the_classifier_classifies_the_fixture_and_fails_loud() {
    let store_cases = [
        "sta $0316,X",
        "sta ($4),Y",
        "sta $030f",
        "stx $e1",
        "sty $d0",
    ];
    let rmw_cases = [
        "rol $e0",
        "inc $43,X",
        "dec $0316",
        "asl $81,y",
        "ror $fe",
        "lsr $77,x",
    ];
    for case in store_cases {
        assert_eq!(write_form(case), WriteForm::Store, "{case}");
    }
    for case in rmw_cases {
        assert_eq!(write_form(case), WriteForm::ReadModifyWrite, "{case}");
    }
    for case in ["", "  ", "tax", "lda $030f", "nop"] {
        assert_eq!(write_form(case), WriteForm::Other, "{case:?}");
    }

    // The documented bias, as a leg: an accumulator shift is not a memory write at
    // all, and is still classed as read-modify-write. That errs towards reporting a
    // read-back where there is none, which reddens a count instead of hiding one.
    assert_eq!(write_form("lsr a"), WriteForm::ReadModifyWrite);
    // Case of the mnemonic is the producer's to choose, ours to ignore.
    assert_eq!(write_form("ROL $e0"), WriteForm::ReadModifyWrite);
    assert_eq!(write_form("STA $E0,X"), WriteForm::Store);

    // Census arithmetic: equal-value rows split by form, and no row is counted
    // twice or dropped.
    let rows = [
        Fixture("sta $0316,X", 3, 3), // an equal store
        Fixture("rol $e0", 3, 3),     // an equal read-back
        Fixture("rol $e0", 3, 7),     // the carrying write of that same execution
        Fixture("whatever", 1, 2),    // an unclassified form
    ];
    let census = census_forms(rows.iter());
    assert_eq!(census.rows, 4);
    assert_eq!(census.store, 1);
    assert_eq!(census.read_modify_write, 2);
    assert_eq!(census.other, 1);
    assert_eq!(census.equal_value, 2);
    assert_eq!(census.equal_from_read_modify_write, 1);
    assert!(!census.is_single_form());
    assert_eq!(
        census.mnemonics.first().map(|(m, _)| m.as_str()),
        Some("rol")
    );
}

/// A row the census can read, for the fixture above only.
#[derive(Debug)]
struct Fixture(&'static str, u8, u8);

impl double_dragon_ii::angletable::BusWrite for Fixture {
    fn txt(&self) -> &str {
        self.0
    }
    fn pre(&self) -> u8 {
        self.1
    }
    fn post(&self) -> u8 {
        self.2
    }
}

// ---------------------------------------------------------------------------
// 2. the angle window: one form on three bands
// ---------------------------------------------------------------------------

/// Every field of [`ANGLE_WINDOW_WRITE_FORM_ROWS`] re-measured from the channel.
#[test]
fn window_census_matches_the_published_row() {
    for row in ANGLE_WINDOW_WRITE_FORM_ROWS {
        let c = bind(row.tape);
        assert_eq!(c.meta.schema, BIND_SCHEMA, "{}: schema", row.tape);
        let census = census_forms(c.writes());
        assert_eq!(census.rows, row.rows, "{}: rows", row.tape);
        assert_eq!(census.store, row.store, "{}: store", row.tape);
        assert_eq!(
            census.read_modify_write, row.read_modify_write,
            "{}: read-modify-write",
            row.tape
        );
        assert_eq!(census.other, row.other, "{}: other", row.tape);
        assert_eq!(census.equal_value, row.equal_value, "{}: equal", row.tape);
        assert_eq!(
            census.equal_from_read_modify_write, row.equal_from_read_back,
            "{}: equal rows that are read-backs",
            row.tape
        );
        let seen: Vec<&str> = census.mnemonics.iter().map(|(m, _)| m.as_str()).collect();
        assert_eq!(seen, row.mnemonics, "{}: mnemonics", row.tape);
    }
}

/// The claim itself, plus the population it needs: equal rows exist (so the
/// finding is not "no equal rows, therefore no read-backs") and every one of them
/// is a store.
#[test]
fn equal_rows_in_the_angle_window_are_equal_stores() {
    for row in ANGLE_WINDOW_WRITE_FORM_ROWS {
        let c = bind(row.tape);
        let census = census_forms(c.writes());
        assert!(
            census.equal_value > 0,
            "{}: the window has no equal rows at all, so this leg would prove nothing",
            row.tape
        );
        assert!(
            census.is_single_form(),
            "{}: the window is no longer single-form (store {}, rmw {}, other {})",
            row.tape,
            census.store,
            census.read_modify_write,
            census.other
        );
        assert_eq!(
            census.equal_from_read_modify_write, 0,
            "{}: an equal row here is now partly a read-back, and the bus-write calibre \
             in tests/model_vs_trace.rs L3 has to be restated",
            row.tape
        );
        assert_eq!(
            census.store + census.read_modify_write + census.other,
            census.rows,
            "{}: the three forms do not partition the stream",
            row.tape
        );
    }
}

// ---------------------------------------------------------------------------
// 3. the counterparty: the same classifier on a byte that has a read-modify-write
// ---------------------------------------------------------------------------

/// Without this leg the previous section is unfalsifiable: a classifier that
/// answered [`WriteForm::Store`] to everything would satisfy it.
#[test]
fn the_classifier_is_not_blind() {
    for row in E0_WRITE_FORM_ROWS {
        let c = e0(row.tape);
        assert_eq!(c.meta.schema, E0_CHANNEL_SCHEMA, "{}: schema", row.tape);
        let census = c.flip_forms();
        assert_eq!(census.rows, row.bit4_rows, "{}: rows", row.tape);
        assert_eq!(census.store, row.bit4_rows_store, "{}: store", row.tape);
        assert!(
            census.read_modify_write > 0,
            "{}: the classifier found no read-modify-write writer on a byte whose loader \
             is a rotate - it is blind, and the angle-window zero is worthless",
            row.tape
        );
        assert_eq!(
            census.read_modify_write, row.bit4_rows_read_back_capable,
            "{}: read-modify-write rows",
            row.tape
        );
        assert_eq!(census.other, 0, "{}: unclassified rows", row.tape);
        assert!(
            !census.is_single_form(),
            "{}: a byte written by a rotate came out single-form",
            row.tape
        );
        // The row stream is defined by bit 4, not by the byte changing.
        for flip in &c.flips {
            assert_ne!(
                (flip.pre ^ flip.v) & 0x10,
                0,
                "{}: f{} {} wrote without moving bit 4",
                row.tape,
                flip.frame,
                flip.ip
            );
        }
        assert_eq!(
            c.flips.len() as u64,
            c.station_flip4_total(),
            "{}: row stream and station table disagree on how many bit-4 movers there were",
            row.tape
        );
    }
}

/// The producer's own accounting, re-derived from the counters: one equal bus
/// write per rotate execution, eight rotations per window, and the value-carrying
/// total is what the station table sums to.
#[test]
fn the_read_backs_account_for_their_share_of_the_bus() {
    for row in E0_WRITE_FORM_ROWS {
        let c = e0(row.tape);
        assert!(
            c.gates.iter().all(|g| g.ends_with("=PASS")),
            "{}: gates: {:?}",
            row.tape,
            c.gates
        );
        assert!(
            c.bad.is_empty(),
            "{}: producer reports failures {:?}",
            row.tape,
            c.bad
        );
        assert_eq!(c.meta.frames, row.frames, "{}: frame budget", row.tape);

        assert_eq!(c.counter("W"), row.bus_writes, "{}: W", row.tape);
        assert_eq!(
            c.counter("Wfinal"),
            row.value_carrying,
            "{}: Wfinal",
            row.tape
        );
        assert_eq!(c.counter("Wdummy"), row.read_backs, "{}: Wdummy", row.tape);
        assert_eq!(
            c.counter("W") - c.counter("Wfinal"),
            c.counter("Wdummy"),
            "{}: the equal bus writes are not the difference between total and final",
            row.tape
        );
        for key in ["R1", "R2", "rolF"] {
            assert_eq!(
                c.counter(key),
                c.counter("Wdummy"),
                "{}: {key} no longer equals Wdummy, so the read-back pairing changed",
                row.tape
            );
        }
        assert_eq!(c.windows, row.windows, "{}: win lines counted", row.tape);
        assert_eq!(
            c.counter("windows"),
            c.windows,
            "{}: windows counter vs rows",
            row.tape
        );
        assert_eq!(
            c.counter("rolF"),
            c.windows * 8,
            "{}: one rotate execution is no longer eight per window",
            row.tape
        );
        assert_eq!(
            c.station_fin_total(),
            c.counter("Wfinal"),
            "{}: the station table no longer sums to the value-carrying writes",
            row.tape
        );
        // 44%-and-change of this byte's bus writes are equal and none of them is a
        // rewrite: this is the number the angle window does not have.
        assert!(
            c.counter("Wdummy") * 4 > c.counter("W"),
            "{}: read-backs are no longer a large share of the bus writes ({}/{})",
            row.tape,
            c.counter("Wdummy"),
            c.counter("W")
        );
    }
}

// ---------------------------------------------------------------------------
// 4. the counts of one byte are not one quantity
// ---------------------------------------------------------------------------

/// Seven, actually, on play1: bus writes, value-carrying writes, read-backs,
/// rotate executions, latch windows, bit-4 rows, and the frame-end view this
/// crate has from its own golden. The last is the smallest by three orders of
/// magnitude and is the only one `dd2-trace` can see.
#[test]
fn five_counts_one_byte_no_two_of_them_are_the_same_thing() {
    let row = E0_WRITE_FORM_ROWS
        .iter()
        .find(|r| r.tape == double_dragon_ii::e0_channel::BAND_PLAY1)
        .expect("play1 row published");
    let c = e0(double_dragon_ii::e0_channel::BAND_PLAY1);

    let (comparisons, changes) = frame_end_e0_changes();
    assert_eq!(
        row.frame_end_visible,
        Some(changes),
        "the frame-end reading published for play1 no longer matches the golden"
    );
    assert_eq!(
        changes, 74,
        "frame-end visibility of the input byte moved off 74: either the golden moved or \
         the sampling assumption in this file did"
    );
    let counts = [
        ("bus writes", c.counter("W")),
        ("value-carrying", c.counter("Wfinal")),
        ("read-backs", c.counter("Wdummy")),
        ("rotate executions", c.counter("rolF")),
        ("latch windows", c.windows),
        ("bit-4 rows", c.flips.len() as u64),
        ("frame-end changes", changes),
    ];
    let distinct: std::collections::BTreeSet<u64> = counts.iter().map(|(_, v)| *v).collect();
    // Exactly one pair coincides, and it coincides **because the producer's own
    // identity says so**: rotate executions and read-backs are one mechanism under
    // two names (their `Wdummy == rolF`). Six distinct numbers among seven labels,
    // with the collapse named - not seven numbers a reader may trade freely.
    assert_eq!(
        distinct.len(),
        6,
        "the seven labels now name {distinct:?}: a count moved or two more collapsed, and \
         the pairing above is no longer the only legitimate coincidence"
    );
    for (left, left_value) in counts {
        for (right, right_value) in counts {
            if left_value != right_value || left == right {
                continue;
            }
            assert!(
                (left == "read-backs" && right == "rotate executions")
                    || (left == "rotate executions" && right == "read-backs"),
                "{left} and {right} became the same number, which no identity licenses"
            );
        }
    }
    assert!(
        changes < c.flips.len() as u64,
        "the frame-end view can no longer see fewer changes than there were bit-4 writes, \
         so the two instruments stopped being different instruments"
    );
    assert_eq!(
        comparisons,
        read_trace(default_trace_v2_path()).len() as u64 - 1,
        "every v2 frame pair must be compared, or the frame-end count means nothing"
    );

    // The asymmetry is a fact about instruments, not about bytes: the two bands
    // without a golden on this side must stay `None`, never a borrowed zero.
    for other in E0_WRITE_FORM_ROWS.iter().filter(|r| r.tape != row.tape) {
        assert_eq!(
            other.frame_end_visible, None,
            "{}: a frame-end reading appeared on a band with no dd2-trace golden",
            other.tape
        );
    }
}

/// The two streams must stay two streams: the byte they describe and the stations
/// that write them do not overlap, so a census that merged them would be a
/// different claim than either row makes.
#[test]
fn the_two_streams_share_no_station() {
    let window_sites: std::collections::BTreeSet<String> = ANGLE_WINDOW_WRITE_FORM_ROWS
        .iter()
        .flat_map(|r| bind(r.tape).writes().map(|w| w.ip.clone()))
        .collect();
    let e0_sites: std::collections::BTreeSet<String> = E0_WRITE_FORM_ROWS
        .iter()
        .flat_map(|r| e0(r.tape).flips.iter().map(|f| f.ip.clone()))
        .collect();
    let shared: Vec<&String> = window_sites
        .iter()
        .filter(|s| e0_sites.contains(*s))
        .collect();
    assert_eq!(
        shared,
        Vec::<&String>::new(),
        "a station now writes both the angle window and the input byte, so the two \
         censuses are no longer independent readings"
    );
    // And the window census still contains no rotate anywhere, which is the single
    // fact the whole batch rests on, stated once without a table around it.
    for row in ANGLE_WINDOW_WRITE_FORM_ROWS {
        for write in bind(row.tape).writes() {
            assert_ne!(
                write_form(&write.txt),
                WriteForm::ReadModifyWrite,
                "{}: f{} {} is a read-modify-write write to the angle window",
                row.tape,
                write.frame,
                write.ip
            );
        }
    }
}

/// Reading the channels is only meaningful if the files are the ones the manifest
/// pins; this names the paths so a red leg is not mistaken for a changed machine.
#[test]
fn the_paths_are_the_published_ones() {
    let named: Vec<PathBuf> = vec![
        default_theta_bind_advl4_path(),
        default_theta_bind_play_l12_path(),
        default_theta_bind_2p_path(),
        default_e0_channel_play1_path(),
        default_e0_channel_advl4_path(),
        default_e0_channel_fuzz_long_path(),
    ];
    let names: Vec<String> = named
        .iter()
        .map(|p| {
            p.file_name()
                .expect("a channel helper names a file")
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(
        names,
        vec![
            "p89_theta_bind_tape_advL4.jsonl",
            "p89_theta_bind_tape_play_l12.jsonl",
            "p89_theta_bind_tape_2p.jsonl",
            "p111_e0_channel_tape_play1.jsonl",
            "p111_e0_channel_tape_advL4.jsonl",
            "p111_e0_channel_tape_fuzz_long.jsonl",
        ],
        "a helper stopped naming the file the manifest pins"
    );
}

// ---------------------------------------------------------------------------
// 5. a frame-end sample is a different instrument than a write ledger
// ---------------------------------------------------------------------------

/// Group the producer's per-write ledger by frame: `(rows, frames touched,
/// frames whose toggle count is even, the busiest frame)`.
///
/// Every row in that ledger **moves** bit 4 (`pre` and `v` differ in that bit), so
/// a frame holding an even number of rows ends with bit 4 exactly where the frame
/// began. This is the shape that makes the two instruments non-interchangeable:
/// to a reader that samples the byte at frame boundaries, such a frame is
/// indistinguishable from a frame in which nothing touched the bit at all.
fn bit4_ledger_by_frame(c: &E0Channel) -> (u64, usize, usize, usize) {
    let mut per_frame: std::collections::BTreeMap<u64, usize> = std::collections::BTreeMap::new();
    for flip in &c.flips {
        *per_frame.entry(flip.frame).or_insert(0) += 1;
    }
    let rows: usize = per_frame.values().sum();
    let even = per_frame.values().filter(|count| *count % 2 == 0).count();
    (
        rows as u64,
        per_frame.len(),
        even,
        per_frame.values().copied().max().unwrap_or_default(),
    )
}

/// The forensic line's P5b114 wording — "a frame-end reading is not a decision
/// station" — measured on a byte we both hold. It fails in **both** directions,
/// so neither instrument can be repaired into the other by rescaling.
///
/// * Under-reporting, measured here: on `tape_play1` the ledger has 161
///   bit-4-moving writes spread over 80 frames, and 63 of those 80 frames
///   (78.8%) hold an even number of them — for those frames a frame-end sample of
///   bit 4 says "nothing happened" no matter what the station did.
/// * Over-reporting, published by them for `$D1`: four frames end with `$D1 >= 3`
///   while the station that tests the gate ran zero times. A frame-end condition
///   can be satisfied without the decision ever being taken.
///
/// Caveat that keeps this honest: the frame-end column of this file counts the
/// **whole byte**, so an even number of bit-4 toggles does not force a frame to
/// be invisible — other bits can still make the byte differ. What the numbers
/// license is only "the two counts are different populations", never "74 of the
/// 161 writes were seen".
/// Per band: `(rows, frames touched, frames whose toggles cancel, the busiest
/// frame)`. Measured from the channels, pinned so a re-recording moves the table
/// rather than the wording.
const BIT4_LEDGER: [(&str, u64, usize, usize, usize); 3] = [
    (BAND_PLAY1, 161, 80, 63, 4),
    (BAND_ADVL4, 669, 302, 295, 6),
    (BAND_FUZZ_LONG, 2_221, 747, 598, 9),
];

#[test]
fn a_frame_end_sample_is_not_a_write_ledger() {
    for (band, rows, touched, even, busiest) in BIT4_LEDGER {
        let c = e0(band);
        assert_eq!(
            (rows, touched, even, busiest),
            bit4_ledger_by_frame(c),
            "{band}: the bit-4 ledger grouped by frame moved"
        );
        assert_eq!(
            rows,
            c.flips.len() as u64,
            "{band}: every row belongs to a frame"
        );
        assert!(
            even * 2 > touched,
            "{band}: the blind-to-bit-4 case is no longer the majority ({even} of {touched} \
             frames), so this leg's wording has to be re-derived"
        );
        assert!(
            (touched as u64) < rows,
            "{band}: the ledger is no longer finer-grained than the frame, so frame and \
             station have collapsed into one instrument"
        );
    }
    // The frame-end instrument exists on one band only (the other two have no
    // `dd2-trace` golden here), so the cross-instrument part is play1-scoped.
    let (rows, touched, cancelling, _) = bit4_ledger_by_frame(e0(BAND_PLAY1));

    let (comparisons, changes) = frame_end_e0_changes();
    assert_eq!(
        (comparisons, changes),
        (5_999, 74),
        "the frame-end reading of $E0 on our own golden moved"
    );
    assert!(
        changes < touched as u64,
        "a frame-end sample now sees at least as many changed frames as the ledger \
         touched ({changes} vs {touched}): one of the two instruments changed"
    );

    // Four populations, four numbers: writes, frames touched, frames where those
    // writes cancel on bit 4, frames where our byte differs. Nothing may be
    // divided or multiplied to get from one to another.
    let distinct: std::collections::BTreeSet<u64> =
        [rows, touched as u64, cancelling as u64, changes]
            .into_iter()
            .collect();
    assert_eq!(
        distinct.len(),
        4,
        "two of {{rows, frames touched, cancelling frames, frame-end changes}} became \
        the same number: {distinct:?}"
    );
}
