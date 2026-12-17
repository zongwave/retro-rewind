//! P5c25 — the routing-index channels (`rt` / `rd` / `rw`), measured here rather
//! than quoted.
//!
//! One question, one answer: **is the frame-end routing-index byte the value the
//! dispatch site saw?** The forensic line's P5b66 offered it as such. This file
//! recomputes the answer from the golden this crate already reads, and the answer
//! is no — on band 0's window 324 of 2,361 dispatch reads end the frame holding a
//! different byte, 94 of them a different handler. The reads are not wrong: the
//! byte was written again after the read, and the write channel names the write
//! every time. So `rt` is a frame-end projection and may not be used as the
//! residency key R-PARAM-1 would need.
//!
//! Four layers, and they do not stand in for each other:
//!
//! 1. **the pinned reading** — every count over the window, each one floored so a
//!    silent shrink to zero cannot pass as agreement;
//! 2. **the two laws** — the read holds the byte in force at its own instant
//!    (P5b56, zero violations over four bands), and every frame-end difference has
//!    an author in the write channel. Both are re-measured here on the band this
//!    crate owns;
//! 3. **the published write census** — recomputed site by site against
//!    [`INDEX_SITE_CENSUS`], with the three disagreement classes kept apart;
//! 4. **planted fixtures and live mutations** — each class has a planted case that
//!    fires it alone, and each law has a mutation of the real band that fires it,
//!    so none of the silence above is structural.
//!
//! What nothing here proves, stated once and meant throughout:
//!
//! * that the golden is a faithful recording — these are internal relations
//!   between channels of one file, and a coherent forgery passes all of them;
//! * that any of the three requirement rows A-5/A-6/A-7 is closed: opening the
//!   payloads proves what they are *not*, which is not a diff a rule can be
//!   reconciled against ([`double_dragon_ii::golden_audit::PARAM_REQUIREMENTS`],
//!   which still says `None`, and a test below keeps it that way);
//! * anything about bands 1/2/3 — only band 0's tape has a golden in `tapes/`, and
//!   the four-band readings quoted in comments are citations of the forensic
//!   line's documents, not measurements of this crate;
//! * why any write happened: no site label in this file is read as a cause, and no
//!   handler, state or intent is named by one.

use double_dragon_ii::golden_audit::{
    index_census_findings, index_channel_findings, index_channel_measures, index_site_counts,
    IndexFinding, IndexMeasures, IndexSiteCount, INDEX_SITE_CENSUS, PARAM_REQUIREMENTS,
};
use double_dragon_ii::trace::{
    default_trace_v6_path, read_index_channel, DispatchRead, IndexChannel, IndexRow, IndexWrite,
};
use std::sync::OnceLock;

/// Band 0's window start, the same cut [`double_dragon_ii::golden_audit::AXIS_BAND`]
/// uses for every other band-0 reading in this crate.
const BAND_FROM: u64 = 3227;

/// The v6 golden, read once for the whole suite.
fn live() -> &'static IndexChannel {
    static LIVE: OnceLock<IndexChannel> = OnceLock::new();
    LIVE.get_or_init(|| read_index_channel(default_trace_v6_path()))
}

/// The window's measures, computed once.
fn window() -> &'static IndexMeasures {
    static M: OnceLock<IndexMeasures> = OnceLock::new();
    M.get_or_init(|| index_channel_measures(&live().rows, BAND_FROM))
}

fn kept<T: std::fmt::Debug>(findings: &[T], pick: fn(&T) -> bool) -> Vec<String> {
    findings
        .iter()
        .filter(|f| pick(f))
        .map(|f| format!("{f:?}"))
        .collect()
}

fn is_unauthored(f: &IndexFinding) -> bool {
    matches!(f, IndexFinding::FrameEndMismatchWithoutAuthor { .. })
}

fn is_wrong_author(f: &IndexFinding) -> bool {
    matches!(f, IndexFinding::FrameEndAuthorDisagrees { .. })
}

fn is_stale(f: &IndexFinding) -> bool {
    matches!(f, IndexFinding::DispatchReadStale { .. })
}

fn is_shape(f: &IndexFinding) -> bool {
    matches!(f, IndexFinding::SplitWithoutLateEdge { .. })
}

fn is_new_site(f: &IndexFinding) -> bool {
    matches!(f, IndexFinding::SiteAbsentFromCensus { .. })
}

fn is_count(f: &IndexFinding) -> bool {
    matches!(f, IndexFinding::SiteWriteCountDiffers { .. })
}

fn is_absent_site(f: &IndexFinding) -> bool {
    matches!(f, IndexFinding::CensusSiteAbsentFromBand { .. })
}

// ---------------------------------------------------------------------------
// 1. the pinned reading of the window
// ---------------------------------------------------------------------------

/// Every count of the window, pinned. The floors and the equalities together are
/// the whole point: an equality alone would also be satisfied by a window that
/// reads nothing.
#[test]
fn the_window_measures_match_the_pinned_reading() {
    let m = window();
    assert_eq!(m.buckets, 2_773, "frame buckets from f3227");
    assert!(
        m.reads >= 2_000,
        "only {} reads: the floor is gone",
        m.reads
    );
    assert_eq!(m.reads, 2_361, "dispatch reads in the window");
    assert_eq!(m.frame_end_equal, 2_037);
    assert_eq!(m.frame_end_mismatch, 324);
    assert_eq!(m.frame_end_mismatch_low7, 94);
    assert_eq!(m.edge_set_after_read, 227);
    assert_eq!(m.edge_gone_after_read, 92);
    assert_eq!(m.identity_change_only, 5);
    assert_eq!(m.comparable_reads, 324);
    assert_eq!(m.stale_reads, 0);
    assert_eq!(m.order_none, 2_037);
    assert_eq!(m.order_read_first, 316);
    assert_eq!(m.order_split, 8);
    assert_eq!(m.order_read_last, 0);
    assert_eq!(m.writes, 476);
    assert_eq!(m.write_sites, 35);
    // The bit-7 forms are a partition of the mismatches, and the low-seven split
    // is a second cut of the same 324: 89 of the 94 arrive with bit 7 dropped and
    // 5 with the bit low on both sides.
    assert_eq!(
        m.edge_set_after_read + m.edge_gone_after_read + m.identity_change_only,
        m.frame_end_mismatch
    );
    assert_eq!(m.frame_end_equal + m.frame_end_mismatch, m.reads);
    assert_eq!(
        m.order_none + m.order_read_first + m.order_split + m.order_read_last,
        m.reads
    );
}

/// The claim this batch exists for: the frame-end byte is **not** the dispatch
/// value, and the difference is not just the initialised bit — it reaches the
/// handler identity. A future batch that pins `rt` as the decision-time key
/// contradicts this test.
#[test]
fn the_frame_end_byte_is_not_the_dispatch_value() {
    let m = window();
    assert!(
        m.frame_end_mismatch > 0,
        "the refutation needs at least one frame-end difference"
    );
    assert!(
        m.frame_end_mismatch_low7 > 0,
        "bit 7 alone would leave the handler identity intact; the low seven bits \
         must differ somewhere for the equivalence to be unsafe"
    );
    assert_eq!(m.frame_end_mismatch, 324);
    assert_eq!(m.frame_end_mismatch_low7, 94);
    // The offered equivalence would be wrong on 13.7% of the window's reads, and
    // on 4.0% of them in a way that changes which handler was chosen. Both floors
    // are here so a drift towards "close enough" cannot pass as agreement.
    assert!(
        m.frame_end_mismatch * 100 > m.reads * 13,
        "{} of {} is not the 13% this file documents",
        m.frame_end_mismatch,
        m.reads
    );
    assert!(
        m.frame_end_mismatch_low7 * 100 > m.reads * 3,
        "{} of {} does not reach the 3% of identity changes documented",
        m.frame_end_mismatch_low7,
        m.reads
    );
}

/// Two independent partitions of the same reads land on the same cut: the reads
/// whose slot was never written in the bucket are exactly the reads whose
/// frame-end byte matches. That is the write channel being complete about this
/// byte, and it is the reason the mismatch count can be read as "the program kept
/// writing" rather than as "the recorder dropped something".
#[test]
fn the_two_partitions_of_the_reads_agree_exactly() {
    let m = window();
    assert_eq!(
        m.frame_end_equal, m.order_none,
        "a read with no same-bucket write should end the frame as it read"
    );
    assert_eq!(
        m.frame_end_mismatch, m.comparable_reads,
        "every frame-end difference should have a same-bucket write to point at"
    );
}

// ---------------------------------------------------------------------------
// 2. the two laws
// ---------------------------------------------------------------------------

/// Every frame-end difference has an author: a later same-slot write in the same
/// bucket whose post byte *is* the frame-end byte. Zero findings, 324 chances.
#[test]
fn every_frame_end_difference_has_an_author() {
    let m = window();
    assert!(
        m.frame_end_mismatch >= 300,
        "the sample floor is what makes the silence mean anything: {}",
        m.frame_end_mismatch
    );
    let findings = index_channel_findings(&live().rows, BAND_FROM);
    assert_eq!(
        kept(&findings, is_unauthored),
        Vec::<String>::new(),
        "a frame-end byte nobody wrote"
    );
    assert_eq!(
        kept(&findings, is_wrong_author),
        Vec::<String>::new(),
        "the bucket's last write does not end where the frame ends"
    );
}

/// The read holds the byte in force at its own instant — the post of the last
/// earlier write, or the pre of the bucket's first when none precedes it. P5b56
/// measured 3,354 samples across four bands with zero violations; these are the
/// 324 comparable samples of the window this crate reads.
#[test]
fn the_dispatch_read_holds_the_byte_of_its_own_instant() {
    let m = window();
    assert!(
        m.comparable_reads >= 300,
        "no sample, no law: {}",
        m.comparable_reads
    );
    assert_eq!(m.stale_reads, 0, "a read holding a byte it should not hold");
    assert_eq!(
        kept(&index_channel_findings(&live().rows, BAND_FROM), is_stale),
        Vec::<String>::new()
    );
}

/// The split shape P5b55 corrected to — write the low seven, the dispatch reads
/// that value, then bit 7 gets set — still has that shape in all eight cases, and
/// the count is floored because eight is small enough to vanish by accident.
#[test]
fn the_split_shape_still_sets_bit_seven_after_the_read() {
    let m = window();
    assert_eq!(m.order_split, 8, "the split sample is the whole claim");
    assert_eq!(
        kept(&index_channel_findings(&live().rows, BAND_FROM), is_shape),
        Vec::<String>::new(),
        "a split bucket where nothing after the read sets bit 7"
    );
}

/// The whole band, including the boot frames before the window: the published
/// whole-band counts, so that "324 in the window" and "329 in the band" cannot be
/// quoted as the same number.
#[test]
fn the_whole_band_reads_as_the_published_counts() {
    let all = index_channel_measures(&live().rows, 0);
    assert_eq!(all.buckets, 6_000);
    assert_eq!(all.reads, 2_479, "P5b56 pins rd = 2479 for the band");
    assert_eq!(all.order_none, 2_150, "P5b56's C21 none");
    assert_eq!(all.order_read_first, 320, "P5b56's C21 before (read first)");
    assert_eq!(all.order_split, 9, "P5b56's C21 mid");
    assert_eq!(all.order_read_last, 0, "P5b56's C21 after");
    assert_eq!(all.comparable_reads, 329, "P5b56's C25 comparable sample");
    assert_eq!(all.stale_reads, 0, "P5b56's C25 violations");
    assert_eq!(all.writes, 500, "P5b54 pins rw = 500 for the band");
    assert!(
        all.reads > window().reads,
        "the window must be a strict slice of the band, not another name for it"
    );
    assert_eq!(all.write_sites, 42, "seven sites appear only before f3227");
}

// ---------------------------------------------------------------------------
// 2b. which bit-7 values the dispatch site actually reads (P5b75 §3's population)
// ---------------------------------------------------------------------------

/// The population P5b75 §3 needs to make its point: reads taken at this station
/// with bit 7 **low** are routed anyway, so this chain does not qualify on the
/// bit. Pinned on both cuts — 237 of 2,479 over the tape, 233 of 2,361 inside the
/// window — and floored as a minority: a count of zero would refute nothing, and a
/// count equal to the reads would mean this channel never sees the bit set, which
/// would make every bit-7 measurement in this file vacuous.
///
/// What this does **not** witness: that those 237 reads reached a handler. Routing
/// is P5b75's reading from brackets this crate cannot open (no 6502 scanner, by
/// standing ruling); what is measured here is only that the reads exist and carry
/// the bit low, which is the half a channel can show on its own.
#[test]
fn reads_taken_with_bit7_clear_are_a_minority_of_the_channel() {
    let all = index_channel_measures(&live().rows, 0);
    assert_eq!(all.reads_bit7_clear, 237, "P5b75 §3, band 0, whole tape");
    assert_eq!(
        window().reads_bit7_clear,
        233,
        "the same cut inside the window"
    );
    assert!(all.reads_bit7_clear > 0, "a zero count refutes nothing");
    assert!(
        all.reads_bit7_clear * 2 < all.reads,
        "{} of {} is not a minority: the channel would be all one bit value, and \
         the bit-7 mismatch classes above would be reading noise",
        all.reads_bit7_clear,
        all.reads
    );
    // Six of them sit before the window, which is also why the register cites the
    // whole-tape number: the two cuts are different populations.
    assert!(
        all.reads_bit7_clear > window().reads_bit7_clear,
        "the window cut swallowed the whole-tape difference"
    );
}

/// Every low-seven value this channel holds appears under **both** bit-7 values:
/// 20 distinct values, 20 seen both ways over the tape, and 19/19 inside the
/// window. On this chain the bit does not narrow the domain.
///
/// The contrast is a citation, not a measurement: P5b75 §2 counts the same shape
/// for the other chain and gets 4/4/5/5 per band, because there the bit is what
/// qualifies a read for routing. This crate has no events for that chain (see the
/// blind-spot register in `tests/attribution_audit.rs`), so the two counts are not
/// two views of one quantity and must never be averaged, minuted, or restated as
/// "how often the bit is set".
#[test]
fn every_low_seven_value_here_appears_under_both_bit7_values() {
    let all = index_channel_measures(&live().rows, 0);
    assert_eq!(all.low7_distinct, 20, "low-seven values this channel holds");
    assert_eq!(
        all.low7_seen_under_both_bit7, all.low7_distinct,
        "the domain statement is no longer 'every value': the bit narrows it here"
    );
    assert_eq!(
        window().low7_distinct,
        19,
        "inside the window one value drops out"
    );
    assert_eq!(
        window().low7_seen_under_both_bit7,
        window().low7_distinct,
        "and the window cut stops covering every value"
    );
    assert!(
        all.low7_distinct > 1,
        "one value could be seen both ways by luck"
    );
}

/// The two counters above are contingent on data, not on how they are written: a
/// fixture whose reads all carry the bit set gives zero for both, and a fixture
/// where one value appears only with the bit set gives a smaller "both" count than
/// the denominator. Without this, "every value seen under both bit-7 values" could
/// be an artefact of counting the same read twice.
#[test]
fn the_bit7_counters_can_move_on_a_fixture() {
    let set_only = vec![row(10, &[(0, 0x14)], vec![read(0, 0x94, 1)], vec![])];
    let m = index_channel_measures(&set_only, 0);
    assert_eq!(m.reads_bit7_clear, 0, "one read, bit set");
    assert_eq!(m.low7_distinct, 1, "the value is still counted");
    assert_eq!(
        m.low7_seen_under_both_bit7, 0,
        "but only under one bit value"
    );

    let both = vec![
        row(10, &[(0, 0x14)], vec![read(0, 0x94, 1)], vec![]),
        row(11, &[(0, 0x14)], vec![read(0, 0x14, 2)], vec![]),
        row(12, &[(0, 0x2a)], vec![read(0, 0x2a, 3)], vec![]),
    ];
    let m = index_channel_measures(&both, 0);
    assert_eq!(m.reads_bit7_clear, 2);
    assert_eq!(m.low7_distinct, 2);
    assert_eq!(
        m.low7_seen_under_both_bit7, 1,
        "0x14 appears both ways, 0x2a only with the bit low"
    );
}

// ---------------------------------------------------------------------------
// 2c. what the reader does with a slot past the table (the bound's wiring leg)
// ---------------------------------------------------------------------------

/// A per-process scratch directory that deletes itself, panic included. Same shape
/// as the one in `tests/param_identity.rs`: a mutated copy of a golden is a copy,
/// never the file under `tapes/`.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("dd2-idx-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp scratch dir");
        Self(dir)
    }

    fn path(&self, name: &str) -> std::path::PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// One v6 line with `rd` naming slot `slot`; `rt` must carry one byte per modelled
/// slot, which is what makes the seven-entry frame-end array a real boundary.
fn line_naming(slot: u8) -> String {
    format!(
        r#"{{"f":3300,"rt":"{}","rd":"R{}:14@7","rw":"","we":""}}"#,
        "00".repeat(7),
        slot
    )
}

/// Control leg: a slot inside the table reads through the same copy path, so the
/// leg below fails on the slot and not on the fixture.
#[test]
fn a_slot_inside_the_table_reads_from_a_written_copy() {
    let scratch = Scratch::new("inside");
    let path = scratch.path("inside.jsonl");
    std::fs::write(&path, line_naming(6)).expect("write copy");
    let channel = read_index_channel(&path);
    assert_eq!(channel.rows.len(), 1, "one bucket");
    assert_eq!(index_channel_measures(&channel.rows, 0).reads, 1);
}

/// Wiring leg for the bound in `trace::event_slot`: a routing-index token naming a
/// slot past the table stops the reader instead of folding it into a modelled slot.
/// This is the opposite failure mode from the kernel channel, which *reports*
/// over-wide slots (`KernelReadReport::out_of_model`, witnessed in
/// `tests/distance_channel_state.rs`), and the difference is deliberate: P5b74 §4
/// measured these two families' writers inside slots 0..6 on all four bands with
/// zero prehistory, while P5b72 measured the kernel's own index reaching 7/12/56.
/// A wider golden must not be able to reinterpret one as the other silently — if
/// that day comes, the decision belongs in front of a human, here.
#[test]
#[should_panic(expected = "names slot 7")]
fn an_index_token_naming_a_slot_past_the_table_stops_the_reader() {
    let scratch = Scratch::new("past");
    let path = scratch.path("past.jsonl");
    std::fs::write(&path, line_naming(7)).expect("write copy");
    let _ = read_index_channel(&path);
}

// ---------------------------------------------------------------------------
// 3. the published write census
// ---------------------------------------------------------------------------

/// The band's index writes, counted per site, reproduce the published census: no
/// site the table does not carry, no count that moved, no table row absent from
/// the band.
#[test]
fn the_published_site_census_reproduces_from_the_golden() {
    let m = window();
    assert!(m.writes >= 400, "floored first: {}", m.writes);
    assert_eq!(INDEX_SITE_CENSUS.len(), m.write_sites);
    assert_eq!(
        index_census_findings(&live().rows, BAND_FROM, INDEX_SITE_CENSUS),
        Vec::<IndexFinding>::new()
    );
    let total: usize = INDEX_SITE_CENSUS.iter().map(|row| row.writes).sum();
    assert_eq!(
        total, m.writes,
        "the table and the band count different writes"
    );
}

/// The attribution's whole content in one line: the 35 sites split into the
/// head-slot forms and the `sta $45,X` alias family, and every write of the band
/// is one of the four published forms. This is what makes "the index was written
/// by an alias store" a counted fact here instead of an explanation.
#[test]
fn the_census_splits_into_head_slot_and_alias_forms() {
    let mut forms: std::collections::BTreeMap<&str, (usize, usize)> =
        std::collections::BTreeMap::new();
    for row in INDEX_SITE_CENSUS {
        let entry = forms.entry(row.form).or_default();
        entry.0 += 1;
        entry.1 += row.writes;
    }
    let measured = index_site_counts(&live().rows, BAND_FROM);
    for (form, (sites, writes)) in [
        ("sta $43,X", (19usize, 338usize)),
        ("sta $45,X", (14, 115)),
        ("inc $43,X", (1, 12)),
        ("sty $43,X", (1, 11)),
    ] {
        assert_eq!(forms.get(form), Some(&(sites, writes)), "{form}");
        let there = INDEX_SITE_CENSUS
            .iter()
            .filter(|row| row.form == form)
            .map(|row| measured.get(row.site).copied().unwrap_or_default())
            .sum::<usize>();
        assert_eq!(there, writes, "{form}: the band does not supply the count");
    }
    assert_eq!(forms.len(), 4, "a form nobody published joined the band");
}

/// Reading these payloads retires nothing: the three rows the domain side handed
/// back are still open, and a later batch may not close one by pointing at this
/// file. Closing one means an event-level diff against a rule, not a reader.
#[test]
fn opening_the_channels_retires_no_requirement_row() {
    assert!(
        PARAM_REQUIREMENTS
            .iter()
            .all(|row| row.satisfied_by.is_none()),
        "a row closed while what this crate measures is only what a frame-end byte \
         is NOT: the frame-end difference measured here is the reason the residency \
         key is still unsatisfied"
    );
}

// ---------------------------------------------------------------------------
// 4. planted fixtures: every class fires alone
// ---------------------------------------------------------------------------

fn read(slot: u8, byte: u8, ordinal: u64) -> DispatchRead {
    DispatchRead {
        slot,
        byte,
        ordinal,
    }
}

fn write(slot: u8, site: &str, prior: u8, post: u8, ordinal: u64) -> IndexWrite {
    IndexWrite {
        slot,
        site: site.to_string(),
        prior,
        post,
        ordinal,
    }
}

fn row(
    frame: u64,
    slot_bytes: &[(usize, u8)],
    reads: Vec<DispatchRead>,
    writes: Vec<IndexWrite>,
) -> IndexRow {
    let mut frame_end = [0u8; 7];
    for (slot, byte) in slot_bytes {
        frame_end[*slot] = *byte;
    }
    IndexRow {
        frame,
        frame_end,
        reads,
        writes,
    }
}

/// Four buckets, one per [`double_dragon_ii::golden_audit::IndexOrder`] case, and
/// both bit-7 mismatch forms:
///
/// * f10 slot 0 — read only, nothing written: frame ends as read;
/// * f11 slot 1 — low seven written, the read sees it, bit 7 set afterwards;
/// * f12 slot 2 — one store of a fresh byte after the read (`81 → 01`);
/// * f13 slot 3 — written before the read, which sees the new byte.
fn fixture() -> Vec<IndexRow> {
    vec![
        row(10, &[(0, 0x14)], vec![read(0, 0x14, 100)], vec![]),
        row(
            11,
            &[(1, 0x96)],
            vec![read(1, 0x16, 201)],
            vec![
                write(1, "ph$0af90", 0x80, 0x16, 200),
                write(1, "ph$0a02a", 0x16, 0x96, 202),
            ],
        ),
        row(
            12,
            &[(2, 0x01)],
            vec![read(2, 0x81, 301)],
            vec![write(2, "ph$1300e", 0x81, 0x01, 302)],
        ),
        row(
            13,
            &[(3, 0x1a)],
            vec![read(3, 0x1a, 401)],
            vec![write(3, "ph$0af90", 0x00, 0x1a, 400)],
        ),
    ]
}

/// The fixture's census: three sites, four writes.
fn fixture_census() -> Vec<IndexSiteCount> {
    vec![
        IndexSiteCount {
            site: "ph$0af90",
            form: "sta $43,X",
            writes: 2,
        },
        IndexSiteCount {
            site: "ph$0a02a",
            form: "sta $43,X",
            writes: 1,
        },
        IndexSiteCount {
            site: "ph$1300e",
            form: "sta $45,X",
            writes: 1,
        },
    ]
}

/// The permanent empty-mutation self-check: a coherent band is silent, and the
/// fixture is big enough that silence could have been bought by emptiness but is
/// not.
#[test]
fn the_clean_fixture_is_silent() {
    let rows = fixture();
    let m = index_channel_measures(&rows, 10);
    assert_eq!(m.reads, 4);
    assert_eq!(m.frame_end_equal, 2);
    assert_eq!(m.frame_end_mismatch, 2);
    assert_eq!(m.edge_set_after_read, 1);
    assert_eq!(m.edge_gone_after_read, 1);
    assert_eq!(m.identity_change_only, 0);
    assert_eq!(m.frame_end_mismatch_low7, 0);
    assert_eq!(m.comparable_reads, 3);
    assert_eq!(m.order_none, 1);
    assert_eq!(m.order_read_first, 1);
    assert_eq!(m.order_split, 1);
    assert_eq!(m.order_read_last, 1);
    assert_eq!(m.writes, 4);
    assert_eq!(m.write_sites, 3);
    assert_eq!(index_channel_findings(&rows, 10), Vec::new());
    assert_eq!(
        index_census_findings(&rows, 10, &fixture_census()),
        Vec::new()
    );
}

/// Drop the write that authored a frame-end difference: the difference now has no
/// author, and nothing else fires.
#[test]
fn a_frame_end_difference_without_an_author_fires_that_class() {
    let mut rows = fixture();
    rows[1].writes.retain(|w| w.ordinal != 202);
    let findings = index_channel_findings(&rows, 10);
    assert_eq!(
        findings,
        vec![IndexFinding::FrameEndMismatchWithoutAuthor {
            frame: 11,
            slot: 1,
            read: 0x16,
            frame_end: 0x96,
        }]
    );
}

/// Keep the author but move its post: the bucket now ends somewhere else than the
/// frame says.
#[test]
fn a_disagreeing_author_fires_that_class() {
    let mut rows = fixture();
    rows[1].writes[1].post = 0x86;
    assert_eq!(
        index_channel_findings(&rows, 10),
        vec![IndexFinding::FrameEndAuthorDisagrees {
            frame: 11,
            slot: 1,
            frame_end: 0x96,
            last_post: 0x86,
        }]
    );
}

/// Move one read's byte off the value its own instant holds.
#[test]
fn a_stale_dispatch_read_fires_that_class() {
    let mut rows = fixture();
    rows[1].reads[0].byte = 0x17;
    assert_eq!(
        index_channel_findings(&rows, 10),
        vec![IndexFinding::DispatchReadStale {
            frame: 11,
            slot: 1,
            read: 0x17,
            expected: 0x16,
        }]
    );
}

/// A split bucket whose later write does not set bit 7: the frame end follows the
/// write, so only the shape is left.
#[test]
fn a_split_without_the_late_edge_fires_that_class() {
    let mut rows = fixture();
    rows[1].writes[1].post = 0x06;
    rows[1].frame_end[1] = 0x06;
    assert_eq!(
        index_channel_findings(&rows, 10),
        vec![IndexFinding::SplitWithoutLateEdge { frame: 11, slot: 1 }]
    );
}

/// The three census classes, one edit each.
#[test]
fn each_census_class_fires_on_its_own_edit() {
    let census = fixture_census();
    // A site the table does not carry.
    let mut added = fixture();
    added[0].writes.push(write(0, "ph$fff0", 0x14, 0x14, 101));
    assert_eq!(
        kept(&index_census_findings(&added, 10, &census), is_new_site),
        vec![format!(
            "{:?}",
            IndexFinding::SiteAbsentFromCensus {
                site: "ph$fff0".to_string(),
                writes: 1,
            }
        )]
    );
    // A count that moved, in **both** directions: the class must not be an
    // under-report detector only, or a census inflated off the golden would pass.
    for (published, expected) in [(3usize, 2usize), (1usize, 2usize)] {
        let mut spoiled = census.clone();
        spoiled[0].writes = published;
        assert_eq!(
            kept(&index_census_findings(&fixture(), 10, &spoiled), is_count),
            vec![format!(
                "{:?}",
                IndexFinding::SiteWriteCountDiffers {
                    site: "ph$0af90",
                    published,
                    measured: expected,
                }
            )],
            "published {published} must disagree with a band that shows {expected}"
        );
    }
    // A row the census carries that the band no longer shows: the site's writes
    // are gone from the golden, not from the table.
    let mut silent = fixture();
    silent[2].writes.clear();
    assert_eq!(
        kept(&index_census_findings(&silent, 10, &census), is_absent_site),
        vec![format!(
            "{:?}",
            IndexFinding::CensusSiteAbsentFromBand {
                site: "ph$1300e",
                writes: 1,
            }
        )],
        "and nothing else: the census half must not report a law problem"
    );
}

// ---------------------------------------------------------------------------
// 5. the live band: each law is load-bearing on real bytes, not just fixtures
// ---------------------------------------------------------------------------

/// One mutation per law, each applied to the real window, each caught by its own
/// class. This is the half the fixture cannot do: it proves the legs are wired to
/// bytes that occur in the golden, not only to bytes I wrote.
#[test]
fn the_live_legs_are_load_bearing() {
    let rows = live().rows.clone();
    // A real frame-end difference with the author removed.
    let (bucket, slot) = live_authored_pair(&rows);
    let frame = rows[bucket].frame;
    let mut orphaned = rows.clone();
    let last = orphaned[bucket]
        .writes
        .iter()
        .rposition(|w| w.slot == slot)
        .expect("the pair has a write");
    orphaned[bucket].writes.remove(last);
    let findings = index_channel_findings(&orphaned, BAND_FROM);
    assert_eq!(
        kept(&findings, is_unauthored),
        vec![format!(
            "{:?}",
            IndexFinding::FrameEndMismatchWithoutAuthor {
                frame,
                slot,
                read: rows[bucket]
                    .reads
                    .iter()
                    .find(|r| r.slot == slot)
                    .unwrap()
                    .byte,
                frame_end: rows[bucket].frame_end[usize::from(slot)],
            }
        )],
        "removing the author of a real difference must fire exactly that"
    );

    // The same pair, author kept but its post moved.
    let mut moved = rows.clone();
    let last = moved[bucket]
        .writes
        .iter()
        .rposition(|w| w.slot == slot)
        .expect("the pair has a write");
    moved[bucket].writes[last].post ^= 0xff;
    let findings = index_channel_findings(&moved, BAND_FROM);
    assert_eq!(kept(&findings, is_wrong_author).len(), 1);
    assert!(kept(&findings, is_unauthored).is_empty());

    // One real split bucket, its bit-7 setter no longer setting the bit.
    let (split_bucket, split_slot) = live_split_pair(&rows);
    let mut unshaped = rows.clone();
    let read_ordinal = unshaped[split_bucket]
        .reads
        .iter()
        .find(|r| r.slot == split_slot)
        .expect("the split has a read")
        .ordinal;
    let setter = unshaped[split_bucket]
        .writes
        .iter()
        .position(|w| w.slot == split_slot && w.ordinal > read_ordinal && w.post & 0x80 != 0)
        .expect("the split sets bit 7 after the read");
    unshaped[split_bucket].writes[setter].post &= 0x7f;
    assert_eq!(
        kept(&index_channel_findings(&unshaped, BAND_FROM), is_shape),
        vec![format!(
            "{:?}",
            IndexFinding::SplitWithoutLateEdge {
                frame: rows[split_bucket].frame,
                slot: split_slot,
            }
        )]
    );

    // One real read moved off the byte its own instant holds.
    let mut stale = rows.clone();
    let mut fired = 0;
    for row in stale.iter_mut() {
        if row.frame < BAND_FROM {
            continue;
        }
        if let Some(first) = row.reads.iter_mut().find(|r| {
            row.writes
                .iter()
                .any(|w| w.slot == r.slot && w.ordinal < r.ordinal)
        }) {
            first.byte ^= 0x01;
            fired += 1;
            break;
        }
    }
    assert_eq!(fired, 1, "the window has reads with a preceding write");
    let findings = index_channel_findings(&stale, BAND_FROM);
    assert_eq!(kept(&findings, is_stale).len(), 1);

    // One real write relabelled onto a site nobody published.
    let mut renamed = rows.clone();
    for row in renamed.iter_mut() {
        if row.frame < BAND_FROM || row.writes.is_empty() {
            continue;
        }
        row.writes[0].site = "ph$fffe".to_string();
        break;
    }
    let census = index_census_findings(&renamed, BAND_FROM, INDEX_SITE_CENSUS);
    assert_eq!(kept(&census, is_new_site).len(), 1);
    assert_eq!(
        kept(&census, is_count).len(),
        1,
        "the old site lost a write"
    );

    // One real site emptied out entirely: the published attribution no longer
    // covers what was measured.
    let emptied: Vec<IndexRow> = live()
        .rows
        .iter()
        .map(|row| IndexRow {
            frame: row.frame,
            frame_end: row.frame_end,
            reads: row.reads.clone(),
            writes: row
                .writes
                .iter()
                .filter(|w| w.site != "ph$181ca")
                .cloned()
                .collect(),
        })
        .collect();
    assert_eq!(
        kept(
            &index_census_findings(&emptied, BAND_FROM, INDEX_SITE_CENSUS),
            is_absent_site
        ),
        vec![format!(
            "{:?}",
            IndexFinding::CensusSiteAbsentFromBand {
                site: "ph$181ca",
                writes: 1,
            }
        )]
    );
}

/// Find a window bucket holding a read whose slot's frame-end byte differs from
/// the read and is authored by a later write. Returns `(bucket index, slot)`.
fn live_authored_pair(rows: &[IndexRow]) -> (usize, u8) {
    for (index, row) in rows.iter().enumerate() {
        if row.frame < BAND_FROM {
            continue;
        }
        for read in &row.reads {
            let end = row.frame_end[usize::from(read.slot)];
            if end == read.byte {
                continue;
            }
            if row
                .writes
                .iter()
                .any(|w| w.slot == read.slot && w.ordinal > read.ordinal && w.post == end)
            {
                return (index, read.slot);
            }
        }
    }
    panic!("no authored frame-end difference in the window: the premise of the batch");
}

/// Find a window bucket whose read has same-slot writes on both sides.
fn live_split_pair(rows: &[IndexRow]) -> (usize, u8) {
    for (index, row) in rows.iter().enumerate() {
        if row.frame < BAND_FROM {
            continue;
        }
        for read in &row.reads {
            let same: Vec<&IndexWrite> =
                row.writes.iter().filter(|w| w.slot == read.slot).collect();
            let before = same.iter().any(|w| w.ordinal < read.ordinal);
            let after = same.iter().any(|w| w.ordinal > read.ordinal);
            if before && after {
                return (index, read.slot);
            }
        }
    }
    panic!("no split bucket in the window: the eight-case shape has vanished");
}

// ===========================================================================
// P5c26 — identity attribution and the load→effect delay.
//
// Two additions, one per P5c26 reading, and neither is a restatement of the layers
// above:
//
// * **who changes the routing identity, site by site.** The write count is dominated
//   by bit-7 actions that preserve the handler (P5b67: 2,301 of 4,867 in-band writes
//   contribute 0 of the 2,379 identity changes). [`INDEX_SITE_IDENTITY`] pins the
//   split per site, so counting a set-site write as a handler change reddens a number
//   rather than passing quietly. The structural half is
//   [`raw_index_consumer_findings`]: outside `trace` and `golden_audit` nothing in the
//   crate even names the byte, so there is no slot in which the two roles could be
//   merged (P5c23, from the other side).
// * **when a load takes effect.** 225 of 227 window loads are read within three frame
//   buckets, one after 402, one never — so "loads take effect immediately" is not a
//   law this crate may hold, and the register rows I-1..I-3 keep it open instead of
//   implicit. The law that *does* hold is cross-bucket: the identity a load installs is
//   what that slot's next dispatch reads, unless a write the channel shows replaced it.
//
// Still not proven here: that the golden is faithful; that any write was a player's
// doing; that a load *should* be read; anything about bands 1/2/3; and any timing rule
// at all — the histogram is a distribution of co-occurrence, exactly as P5b67 says.
// ===========================================================================

use double_dragon_ii::golden_audit::{
    declared_modules, index_identity_census_findings, index_load_findings, index_load_measures,
    latency_distance, latency_total, latency_within, lifecycle_findings, load_pairs,
    raw_index_consumer_findings, DeadLoad, IdentityFinding, IndexLoadMeasures, IndexSiteIdentity,
    LoadOutcome, RawIndexFinding, RowStatus, IDENTITY_NEUTRAL_INDEX_SITES,
    INDEX_LOAD_LATENCY_FORENSIC, INDEX_LOAD_LATENCY_WINDOW, INDEX_LOAD_ROWS, INDEX_SITE_IDENTITY,
    RAW_INDEX_CONSUMER_MODULES, RAW_INDEX_TYPES,
};
use std::collections::{BTreeMap, BTreeSet};

/// The compiled crate's sources, re-embedded for this suite. A list of paths is
/// exactly the kind of inventory P5c16 stopped trusting, so
/// [`the_snapshot_covers_every_compiled_module`] below pins it against `lib.rs`.
const SNAPSHOT: &[(&str, &str)] = &[
    ("advtail", include_str!("../src/advtail.rs")),
    ("advtail_grid", include_str!("../src/advtail_grid.rs")),
    ("angletable", include_str!("../src/angletable.rs")),
    ("bandprovenance", include_str!("../src/bandprovenance.rs")),
    ("bf_branch", include_str!("../src/bf_branch.rs")),
    (
        "dispatch_channel",
        include_str!("../src/dispatch_channel.rs"),
    ),
    ("distcell", include_str!("../src/distcell.rs")),
    ("domain", include_str!("../src/domain.rs")),
    ("e0_channel", include_str!("../src/e0_channel.rs")),
    ("game", include_str!("../src/game.rs")),
    ("gate", include_str!("../src/gate.rs")),
    ("gate_grid", include_str!("../src/gate_grid.rs")),
    ("golden_audit", include_str!("../src/golden_audit.rs")),
    ("hitgate", include_str!("../src/hitgate.rs")),
    ("hitgate_grid", include_str!("../src/hitgate_grid.rs")),
    ("hookzero", include_str!("../src/hookzero.rs")),
    ("idiomshell", include_str!("../src/idiomshell.rs")),
    ("kernel_callers", include_str!("../src/kernel_callers.rs")),
    ("kernel_grid", include_str!("../src/kernel_grid.rs")),
    ("mlayer", include_str!("../src/mlayer.rs")),
    ("motion", include_str!("../src/motion.rs")),
    ("nest", include_str!("../src/nest.rs")),
    ("nest_grid", include_str!("../src/nest_grid.rs")),
    ("param", include_str!("../src/param.rs")),
    ("postgate", include_str!("../src/postgate.rs")),
    ("postgate_grid", include_str!("../src/postgate_grid.rs")),
    ("predicate_grid", include_str!("../src/predicate_grid.rs")),
    ("prgimage", include_str!("../src/prgimage.rs")),
    ("record", include_str!("../src/record.rs")),
    ("record_grid", include_str!("../src/record_grid.rs")),
    ("ring16", include_str!("../src/ring16.rs")),
    ("rowhandler", include_str!("../src/rowhandler.rs")),
    ("rowhandler_grid", include_str!("../src/rowhandler_grid.rs")),
    ("rowinterp", include_str!("../src/rowinterp.rs")),
    ("rowinterp_grid", include_str!("../src/rowinterp_grid.rs")),
    ("state_pred", include_str!("../src/state_pred.rs")),
    ("state_pred_grid", include_str!("../src/state_pred_grid.rs")),
    ("trace", include_str!("../src/trace.rs")),
    ("trace_lineage", include_str!("../src/trace_lineage.rs")),
];

/// The crate root: it decides which module is compiled at all.
const LIB_SOURCE: &str = include_str!("../src/lib.rs");

/// The window's load measures, computed once.
fn loads() -> &'static IndexLoadMeasures {
    static L: OnceLock<IndexLoadMeasures> = OnceLock::new();
    L.get_or_init(|| index_load_measures(&live().rows, BAND_FROM))
}

fn is_identity_count(f: &IdentityFinding) -> bool {
    matches!(f, IdentityFinding::IdentityChangesDiffer { .. })
}

fn is_identity_new_site(f: &IdentityFinding) -> bool {
    matches!(f, IdentityFinding::IdentitySiteAbsentFromTable { .. })
}

fn is_identity_gone(f: &IdentityFinding) -> bool {
    matches!(f, IdentityFinding::IdentityTableSiteAbsentFromBand { .. })
}

fn is_unexplained(f: &IdentityFinding) -> bool {
    matches!(f, IdentityFinding::LoadEffectUnexplained { .. })
}

/// The window's identity table, per site.
fn fixture_identity() -> Vec<IndexSiteIdentity> {
    vec![
        IndexSiteIdentity {
            site: "ph$0af90",
            identity_changes: 2,
        },
        IndexSiteIdentity {
            site: "ph$0a02a",
            identity_changes: 0,
        },
        IndexSiteIdentity {
            site: "ph$1300e",
            identity_changes: 0,
        },
    ]
}

// ---------------------------------------------------------------------------
// 6. identity attribution: the write count is not an identity count
// ---------------------------------------------------------------------------

/// The per-site identity attribution reproduces from the golden, and the table is
/// neither empty nor a copy of the write count: 227 of 476 window writes change the
/// handler, and the split is per site, not per write.
#[test]
fn the_identity_attribution_reproduces_from_the_golden() {
    let findings = index_identity_census_findings(&live().rows, BAND_FROM, INDEX_SITE_IDENTITY);
    assert_eq!(findings, Vec::new(), "site by site, not in aggregate");
    let published: usize = INDEX_SITE_IDENTITY
        .iter()
        .map(|row| row.identity_changes)
        .sum();
    assert_eq!(published, 227, "the column's own sum");
    assert_eq!(
        published,
        loads().identity_loads,
        "the table's sum must be what the band measures"
    );
    assert_eq!(INDEX_SITE_IDENTITY.len(), INDEX_SITE_CENSUS.len());
    assert_eq!(loads().writes, 476);
    assert!(
        loads().identity_loads >= 200,
        "only {} identity loads: the floor is gone",
        loads().identity_loads
    );
    // Anti-copy: if the table were the write count again, the sites below would each
    // disagree by more than a hundred.
    assert_ne!(
        INDEX_SITE_IDENTITY
            .iter()
            .map(|row| row.identity_changes)
            .collect::<Vec<_>>(),
        INDEX_SITE_CENSUS
            .iter()
            .map(|row| row.writes)
            .collect::<Vec<_>>()
    );
}

/// The three neutral sites write **a lot** and change the handler **never**: 233 of
/// the window's 476 writes, 0 of its 227 identity changes. Both halves are needed —
/// a table of zeros over three sites nobody visits would say nothing, and so would a
/// count of writes with no identity column next to it.
#[test]
fn the_neutral_sites_write_a_lot_and_change_identity_never() {
    let m = loads();
    assert_eq!(m.identity_at_neutral_sites, 0);
    assert_eq!(m.neutral_site_writes, 233, "48.9% of the window's writes");
    assert!(
        m.neutral_site_writes * 4 > m.writes,
        "the point of the class is that these sites are common: {} of {}",
        m.neutral_site_writes,
        m.writes
    );
    for site in IDENTITY_NEUTRAL_INDEX_SITES {
        let pinned = INDEX_SITE_IDENTITY
            .iter()
            .find(|row| row.site == *site)
            .unwrap_or_else(|| panic!("{site} is in the identity table"));
        assert_eq!(pinned.identity_changes, 0, "{site} pins zero changes");
        assert!(
            INDEX_SITE_CENSUS
                .iter()
                .any(|row| row.site == *site && row.writes > 1),
            "{site} must be a site the band actually visits"
        );
    }
    // And the flip side, floored: the sites that do change identity are not empty.
    let changing = INDEX_SITE_IDENTITY
        .iter()
        .filter(|row| row.identity_changes > 0)
        .count();
    assert_eq!(changing, 32, "35 sites, three of them neutral");
}

/// The two tables must describe the same sites, or "the identity attribution agrees"
/// would be a statement about two different sets of sites.
#[test]
fn the_identity_and_write_tables_cover_the_same_sites() {
    let identity: BTreeSet<&str> = INDEX_SITE_IDENTITY.iter().map(|row| row.site).collect();
    let writes: BTreeSet<&str> = INDEX_SITE_CENSUS.iter().map(|row| row.site).collect();
    assert_eq!(identity, writes);
    let counts = index_site_counts(&live().rows, BAND_FROM);
    let measured: BTreeSet<&str> = counts.keys().map(String::as_str).collect();
    assert_eq!(identity, measured, "and both match the band");
}

/// The identity table's three classes, one edit each, kept apart.
#[test]
fn the_identity_table_classes_fire_on_their_own_edits() {
    let table = fixture_identity();
    // Count moved, in both directions: an under-reporting table must not be the only
    // thing the class can catch.
    for (published, measured) in [(3usize, 2usize), (1usize, 2usize)] {
        let mut spoiled = table.clone();
        spoiled[0].identity_changes = published;
        assert_eq!(
            kept(
                &index_identity_census_findings(&fixture(), 10, &spoiled),
                is_identity_count
            ),
            vec![format!(
                "{:?}",
                IdentityFinding::IdentityChangesDiffer {
                    site: "ph$0af90",
                    published,
                    measured,
                }
            )],
            "published {published} against a band that shows {measured}"
        );
    }
    // Identity changes at a site the table does not carry.
    let mut renamed = fixture();
    renamed[3].writes[0].site = "ph$fff0".to_string();
    assert_eq!(
        kept(
            &index_identity_census_findings(&renamed, 10, &table),
            is_identity_new_site
        ),
        vec![format!(
            "{:?}",
            IdentityFinding::IdentitySiteAbsentFromTable {
                site: "ph$fff0".to_string(),
                measured: 1,
            }
        )]
    );
    // A row that names changes the band no longer shows.
    let mut extra = table.clone();
    extra.push(IndexSiteIdentity {
        site: "ph$1234",
        identity_changes: 3,
    });
    assert_eq!(
        kept(
            &index_identity_census_findings(&fixture(), 10, &extra),
            is_identity_gone
        ),
        vec![format!(
            "{:?}",
            IdentityFinding::IdentityTableSiteAbsentFromBand {
                site: "ph$1234",
                published: 3,
            }
        )],
        "and the other two classes stay quiet"
    );
    assert!(kept(
        &index_identity_census_findings(&fixture(), 10, &extra),
        |f| !is_identity_gone(f)
    )
    .is_empty());
}

// ---------------------------------------------------------------------------
// 7. the load→effect delay, and the law that survives it
// ---------------------------------------------------------------------------

/// The delay, pinned, plus what the pin is not: no upper bound. 225 loads land within
/// three buckets, one at 402, and one has no later dispatch read of its slot in the
/// channel at all — that last one is named
/// rather than absorbed, because "the record ended" is an outcome, not a violation.
#[test]
fn the_load_latency_is_pinned_and_the_tail_is_not_edited_away() {
    let m = loads();
    let pinned: BTreeMap<u64, usize> = INDEX_LOAD_LATENCY_WINDOW.iter().copied().collect();
    assert_eq!(m.latency, pinned, "bucket by bucket");
    assert_eq!(
        m.backwards_pairs, 0,
        "the ordinal line and the buckets agree"
    );
    assert_eq!(latency_within(&m.latency, 3), 225);
    assert_eq!(
        m.latency.get(&0),
        Some(&11),
        "same-bucket reads are the majority of the short cases"
    );
    assert_eq!(m.latency.get(&402), Some(&1), "one long tail, not ten");
    assert_eq!(m.latency.values().sum::<usize>(), 226);
    assert_eq!(m.dead_loads.len(), 1);
    assert_eq!(
        m.dead_loads[0],
        DeadLoad {
            frame: 5599,
            slot: 2,
            site: "ph$0868d".to_string(),
            post: 0x00,
            ordinal: 7300,
        },
        "the last load of the record: the channel records no later dispatch read of its slot"
    );
    assert_eq!(
        m.identity_loads,
        m.latency.values().sum::<usize>() + m.dead_loads.len()
    );

    // The second instrument, quoted: same events, same dead load, same short total,
    // same outlier — and exactly one sample one bucket apart, because P5b67 takes a
    // route's frame at the scan's first station while this crate only has the decision
    // station, and P5b50 proved a frame boundary can sit inside one logical tick.
    let cited_total = latency_total(INDEX_LOAD_LATENCY_FORENSIC);
    assert_eq!(
        cited_total, 226,
        "the cited histogram covers the same loads"
    );
    assert_eq!(
        latency_within(&m.latency, 3),
        INDEX_LOAD_LATENCY_FORENSIC
            .iter()
            .filter(|(bucket, _)| *bucket <= 3)
            .map(|(_, count)| count)
            .sum::<usize>(),
        "both instruments agree that 225 loads land within three buckets"
    );
    assert_eq!(
        latency_distance(&m.latency, INDEX_LOAD_LATENCY_FORENSIC),
        2,
        "the open item is one sample between bucket 1 and bucket 2 (the `$02→$01` edge, \
         candidates f3506 slot 3 and f3602 slot 2, both ph$13217). Zero here means the \
         forensic line published a decision-time frame attribution and the calibre gap \
         closed — that red is this test's retirement signal, and the fix is the \
         attribution, never a wider bucket."
    );
}

/// What does hold across the delay: the identity a load installs is what that slot's
/// next dispatch reads, or a visible write replaced it. Zero unexplained, with the
/// three outcomes counted separately so silence cannot come from an empty set.
#[test]
fn the_load_effect_law_holds_and_each_outcome_is_counted() {
    let m = loads();
    assert_eq!(m.effects_observed, 220);
    assert_eq!(m.effects_superseded, 6);
    assert_eq!(m.effects_unexplained, 0);
    assert_eq!(
        index_load_findings(&live().rows, BAND_FROM),
        Vec::new(),
        "and the law itself reports nothing"
    );
    assert!(
        m.effects_observed >= 200,
        "the law was checked against {} loads",
        m.effects_observed
    );
    assert_eq!(
        m.identity_loads,
        m.effects_observed + m.effects_superseded + m.effects_unexplained + m.dead_loads.len()
    );
}

/// A coherent fixture is silent for the two new layers too, with the counts pinned so
/// the silence cannot be bought by an empty band.
#[test]
fn the_clean_fixture_is_silent_for_identity_and_loads() {
    let rows = fixture();
    let m = index_load_measures(&rows, 10);
    assert_eq!(m.writes, 4);
    assert_eq!(m.identity_loads, 2);
    assert_eq!(m.neutral_writes, 2);
    assert_eq!(m.neutral_site_writes, 1, "ph$0a02a's bit-7 write is here");
    assert_eq!(m.identity_at_neutral_sites, 0);
    assert_eq!(m.latency.values().copied().sum::<usize>(), 2);
    assert_eq!(m.effects_observed, 2);
    assert_eq!(m.effects_superseded, 0);
    assert_eq!(m.effects_unexplained, 0);
    assert_eq!(m.dead_loads, Vec::new());
    assert_eq!(m.backwards_pairs, 0);
    assert_eq!(index_load_findings(&rows, 10), Vec::new());
    assert_eq!(
        index_identity_census_findings(&rows, 10, &fixture_identity()),
        Vec::new()
    );
}

/// The neutral-site counter is a measurement, not a zero written twice: plant a write
/// at one of the three sites that *does* move the low seven bits and the counter
/// answers. Without this case, the live band's `identity_at_neutral_sites == 0` could
/// equally mean "never counted" — the failure mode P5b67 registered as its own headline
/// and P5b67 §6 registered as a zero-witness in its own tool.
#[test]
fn the_neutral_site_counter_is_live_on_a_planted_write() {
    let rows = vec![row(
        40,
        &[(1, 0x13)],
        Vec::new(),
        vec![write(1, "ph$0a02a", 0x12, 0x13, 900)],
    )];
    let m = index_load_measures(&rows, 10);
    assert_eq!(m.neutral_site_writes, 1);
    assert_eq!(m.identity_at_neutral_sites, 1, "the increment is wired");
    assert_eq!(m.identity_loads, 1);
    // And the table class catches the same event from the other side: a site the band
    // shows changing identity where the table pins zero.
    let planted_table = vec![IndexSiteIdentity {
        site: "ph$0a02a",
        identity_changes: 0,
    }];
    assert_eq!(
        index_identity_census_findings(&rows, 10, &planted_table),
        vec![IdentityFinding::IdentityChangesDiffer {
            site: "ph$0a02a",
            published: 0,
            measured: 1,
        }]
    );
}

/// A load installed in one bucket and read in the next, with an identity neither the
/// load nor any write produced: the cross-bucket law fires where the bucket-local
/// laws above are silent, which is what makes it a separate witness rather than a
/// restatement.
#[test]
fn a_load_effect_with_no_author_fires_only_the_new_class() {
    let rows = vec![
        row(
            20,
            &[(4, 0x1b)],
            Vec::new(),
            vec![write(4, "ph$0af90", 0x12, 0x1b, 800)],
        ),
        row(21, &[(4, 0x1c)], vec![read(4, 0x1c, 801)], Vec::new()),
    ];
    assert_eq!(
        index_load_findings(&rows, 10),
        vec![IdentityFinding::LoadEffectUnexplained {
            load_frame: 20,
            load_site: "ph$0af90".to_string(),
            slot: 4,
            loaded: 0x1b,
            read_frame: 21,
            read: 0x1c,
        }]
    );
    assert_eq!(
        index_channel_findings(&rows, 10),
        Vec::new(),
        "the bucket-local laws cannot see this: the load and the read are in \
         different buckets, each internally coherent"
    );
    let m = index_load_measures(&rows, 10);
    assert_eq!(m.effects_unexplained, 1);
    assert_eq!(m.latency.get(&1), Some(&1));
}

/// The two branches a live band cannot show right now — a load whose slot never
/// dispatched again, and a pair whose read sits in an *earlier* bucket — so neither
/// silence is structural. The second one matters on its own: without the counter,
/// `saturating_sub` would move that sample into bucket 0 of the pinned histogram.
#[test]
fn a_dead_load_and_a_backwards_pair_fire_their_own_counters() {
    let never_read = vec![row(
        20,
        &[(4, 0x1b)],
        Vec::new(),
        vec![write(4, "ph$0af90", 0x12, 0x1b, 800)],
    )];
    let m = index_load_measures(&never_read, 10);
    assert_eq!(m.dead_loads.len(), 1);
    assert_eq!(m.latency.values().sum::<usize>(), 0);
    assert_eq!(m.effects_unexplained, 0, "a tape ending is not a violation");
    assert_eq!(index_load_findings(&never_read, 10), Vec::new());

    let backwards = vec![
        row(
            30,
            &[(5, 0x22)],
            Vec::new(),
            vec![write(5, "ph$0af90", 0x12, 0x22, 900)],
        ),
        row(29, &[(5, 0x22)], vec![read(5, 0x22, 901)], Vec::new()),
    ];
    let m = index_load_measures(&backwards, 10);
    assert_eq!(
        m.backwards_pairs, 1,
        "the read's bucket precedes the load's"
    );
    assert_eq!(
        m.effects_observed, 1,
        "the pairing still holds, only its frame is nonsense"
    );
}

/// The load legs on real bytes: retarget one installed load so its slot's next read
/// shows something no write produced — that fires the new class and nothing else. And
/// remove one load's later reads: it becomes dead, and no violation appears, because
/// the never-read branch is wired to a counted outcome, not to a law.
#[test]
fn the_live_load_legs_are_load_bearing() {
    // A load the pairing chose — an identity the band really installed and really
    // read — not a write picked by eye.
    let rows = live().rows.clone();
    let pairs = load_pairs(&rows, BAND_FROM);
    let target = pairs
        .iter()
        .find(|pair| pair.outcome == LoadOutcome::Observed && pair.slot == 3)
        .expect("the window installs identities on slot 3");
    let mut mutated = rows.clone();
    let mut touched = 0;
    for bucket in mutated.iter_mut() {
        for write in bucket.writes.iter_mut() {
            if write.ordinal == target.ordinal {
                write.post ^= 0x01;
                touched += 1;
            }
        }
    }
    assert_eq!(touched, 1, "ordinals are unique on the @n line");
    let findings = index_load_findings(&mutated, BAND_FROM);
    assert_eq!(
        kept(&findings, is_unexplained).len(),
        1,
        "one installed identity moved: exactly one load stops explaining its read"
    );
    assert_eq!(
        index_channel_findings(&mutated, BAND_FROM),
        Vec::new(),
        "and the mutation is invisible to the bucket-local laws: the load's own bucket \
         holds no same-slot read after it"
    );

    // The never-read branch, on the band's own dead load: give that slot a dispatch
    // after the load and the counter answers — the load is no longer dead, and what
    // the new read shows decides whether the law is content. Read as installed: no
    // finding; read as somebody else: the one finding, on a real load.
    let dead = loads().dead_loads[0].clone();
    let mut revived = rows.clone();
    revived.push(row(
        5600,
        &[(dead.slot as usize, dead.post)],
        vec![read(dead.slot, dead.post, 10_000_000)],
        Vec::new(),
    ));
    let m = index_load_measures(&revived, BAND_FROM);
    assert_eq!(
        m.dead_loads,
        Vec::new(),
        "a later read ends the dead streak"
    );
    assert_eq!(m.effects_observed, loads().effects_observed + 1);
    assert_eq!(m.effects_unexplained, 0);
    assert_eq!(index_load_findings(&revived, BAND_FROM), Vec::new());

    let mut contradicted = rows.clone();
    contradicted.push(row(
        5600,
        &[(dead.slot as usize, 0x7f)],
        vec![read(dead.slot, 0x7f, 10_000_000)],
        Vec::new(),
    ));
    assert_eq!(
        index_load_findings(&contradicted, BAND_FROM),
        vec![IdentityFinding::LoadEffectUnexplained {
            load_frame: dead.frame,
            load_site: dead.site.clone(),
            slot: dead.slot,
            loaded: dead.post & 0x7f,
            read_frame: 5600,
            read: 0x7f,
        }],
        "the band's own dead load, given a contradicting read"
    );
    assert_eq!(
        index_load_measures(&contradicted, BAND_FROM).dead_loads,
        Vec::new()
    );
}

// ---------------------------------------------------------------------------
// 8. the structural half: who is allowed to hold the raw byte at all
// ---------------------------------------------------------------------------

/// Only `trace` (decoder) and `golden_audit` (auditor) name the raw routing-index
/// types. Everything else in the crate — `param`'s residency, `motion`'s arithmetic,
/// `game`'s phases — does not, and that is the load-bearing answer to P5b67's warning:
/// a module that cannot see a bit-7 write cannot count it as a handler change.
#[test]
fn only_the_decoder_and_the_auditor_name_the_raw_index_bytes() {
    let findings = raw_index_consumer_findings(
        SNAPSHOT,
        LIB_SOURCE,
        RAW_INDEX_TYPES,
        RAW_INDEX_CONSUMER_MODULES,
    );
    assert_eq!(findings, Vec::new(), "no other module names the channel");
    assert_eq!(
        RAW_INDEX_CONSUMER_MODULES,
        &["golden_audit", "trace"],
        "widening this list is a deliberate act and belongs in a commit message"
    );
    assert!(RAW_INDEX_TYPES.contains(&"IndexWrite"));
}

/// The scan is not a tautology: a module that starts naming the byte is reported, and
/// a listed consumer that stopped naming it is reported too.
#[test]
fn the_raw_index_consumer_scan_fires_in_both_directions() {
    let planted = [("param", "pub fn hold(w: IndexWrite) -> u8 { w.slot }\n")];
    assert_eq!(
        raw_index_consumer_findings(
            &planted,
            LIB_SOURCE,
            RAW_INDEX_TYPES,
            RAW_INDEX_CONSUMER_MODULES
        ),
        vec![RawIndexFinding::NamedOutsideConsumers {
            module: "param".to_string(),
            name: "IndexWrite",
        }]
    );
    let silent = [("trace", "pub fn nothing() {}\n")];
    assert_eq!(
        raw_index_consumer_findings(
            &silent,
            LIB_SOURCE,
            RAW_INDEX_TYPES,
            RAW_INDEX_CONSUMER_MODULES
        ),
        vec![RawIndexFinding::ConsumerNamesNoRawIndex {
            module: "trace".to_string(),
        }]
    );
    // A module lib.rs does not declare is not compiled, so naming the types there is
    // not a claim about this crate.
    let phantom = [("not_a_module", "pub fn w(x: IndexWrite) {}\n")];
    assert_eq!(
        raw_index_consumer_findings(
            &phantom,
            LIB_SOURCE,
            RAW_INDEX_TYPES,
            RAW_INDEX_CONSUMER_MODULES
        ),
        Vec::new()
    );
}

/// This suite's snapshot is a handwritten list, which is the shape P5c16 rejected;
/// pinned against `lib.rs`, a module added to the crate without joining the list
/// reddens this test instead of escaping the scan.
#[test]
fn the_snapshot_covers_every_compiled_module() {
    let snapped: BTreeSet<&str> = SNAPSHOT.iter().map(|(module, _)| *module).collect();
    let declared: BTreeSet<String> = declared_modules(LIB_SOURCE).into_iter().collect();
    let declared_names: BTreeSet<&str> = declared.iter().map(String::as_str).collect();
    assert_eq!(
        snapped,
        declared_names,
        "snapshot {} modules, lib.rs declares {}",
        snapped.len(),
        declared_names.len()
    );
    assert!(snapped.len() >= 26);
}

// ---------------------------------------------------------------------------
// 9. the register: the delay stays open rather than becoming an assumption
// ---------------------------------------------------------------------------

/// The routing index's open rows are well-formed, every one of them still open, and
/// opening these channels still retires no requirement row.
#[test]
fn the_load_register_is_wellformed_and_stays_open() {
    assert_eq!(
        lifecycle_findings(INDEX_LOAD_ROWS, SNAPSHOT, LIB_SOURCE),
        Vec::new(),
        "rows point at things that exist and name a checkable exit"
    );
    assert_eq!(INDEX_LOAD_ROWS.len(), 3);
    for row in INDEX_LOAD_ROWS {
        assert!(
            matches!(row.status, RowStatus::Unmodelled { .. }),
            "{} crossed the modelling line; the evidence for that belongs in the commit \
             message, not in a silent edit",
            row.id
        );
    }
    assert!(PARAM_REQUIREMENTS
        .iter()
        .all(|row| row.satisfied_by.is_none()));
}

// ===========================================================================
// P5c43 — the dispatch read names the slot the kernel runs for.
//
// P5b95's §2 is a station-level claim: the last write of the target-slot register
// before a kernel entry comes from the dispatch station or the stack-restore
// station, and their dispatch→kernel pairing is 715/715 and 1461/1461. This crate
// has no channel for that register, but the v6 golden carries two *samples* of it —
// `rd` at the dispatch site, `mev`'s `K` at the kernel entry — so what can be
// measured here is the weaker, third-tape form of the same identity: the dispatch
// read immediately before a call names that call's slot. 1623 of 1623 on band 0.
//
// Read [`double_dragon_ii::golden_audit::kernel_slot_handoff`]'s calibre note
// before treating any zero below as evidence about writers or about the dispatch
// condition. Nothing here says when a kernel runs, which is R-MOVE-2's open row,
// and the two planted classes exist because band 0's own file cannot reach them.
// ===========================================================================

use double_dragon_ii::golden_audit::{
    kernel_dispatch_pairing, kernel_slot_handoff, kernel_slot_handoff_findings,
    KernelHandoffFinding, KernelSlotHandoff, PairingMeasure,
};
use double_dragon_ii::trace::{read_flow_trace, FlowKernel, FlowTrace};

/// Kernel calls on the whole tape, the count `tests/param_identity.rs` and
/// `tests/attribution_audit.rs` both pin; the in-band 1,620 is not this cut.
const KERNELS_ALL: usize = 1_623;

/// The tape's kernel events with their ordinals, read once for this section.
fn flow() -> &'static FlowTrace {
    static FLOW: OnceLock<FlowTrace> = OnceLock::new();
    FLOW.get_or_init(|| read_flow_trace(default_trace_v6_path()))
}

/// The whole-tape handoff measures.
fn handoff() -> &'static KernelSlotHandoff {
    static M: OnceLock<KernelSlotHandoff> = OnceLock::new();
    M.get_or_init(|| kernel_slot_handoff(&flow().kernels, &live().rows))
}

/// A kernel call, for the planted fixtures: θ and d play no part in this pairing.
fn call(ordinal: u64, frame: u64, slot: u8) -> FlowKernel {
    FlowKernel {
        frame,
        ordinal,
        slot,
        theta: 0,
        dist: 0,
    }
}

/// Two buckets, each with one dispatch read and one call naming the same slot.
fn handoff_fixture() -> (Vec<FlowKernel>, Vec<IndexRow>) {
    let rows = vec![
        row(10, &[(0, 0x14)], vec![read(0, 0x14, 100)], vec![]),
        row(11, &[(1, 0x16)], vec![read(1, 0x16, 110)], vec![]),
    ];
    (vec![call(101, 10, 0), call(111, 11, 1)], rows)
}

/// The pinned reading: every kernel call sits behind a dispatch read that names its
/// slot, at most one call ever sits behind one read, and the reads without a call
/// are counted rather than assumed away.
#[test]
fn every_kernel_entry_follows_the_dispatch_read_that_named_it() {
    let m = handoff();
    assert_eq!(m.reads, 2_479, "the rd channel this pairing runs over");
    assert_eq!(m.kernels, KERNELS_ALL);
    assert_eq!(
        m.slot_mismatch, 0,
        "a call whose immediately preceding dispatch read named another slot"
    );
    assert_eq!(
        m.orphan_kernels, 0,
        "a call with no dispatch read before it at all"
    );
    assert_eq!(
        m.per_window,
        std::collections::BTreeMap::from([(0, 856), (1, 1_623)]),
        "one dispatch window carrying two calls, or the 856 empty ones moving"
    );
    assert!(
        m.per_window.keys().all(|kernels| *kernels <= 1),
        "at most one motion solve per dispatch action: {:?}",
        m.per_window
    );
    assert_eq!(
        m.gap,
        std::collections::BTreeMap::from([(1, 808), (2, 646), (3, 168), (4, 1)]),
        "the instrument's own interleaving between the two samples of the register"
    );
    assert_eq!(
        m.straddle, 22,
        "paired calls whose read sits in an earlier bucket: a frame boundary cutting one \
         logical tick (P5b50 §4, P5b55 §4)"
    );
    assert_eq!(
        m.per_slot,
        vec![(0, 788, 401), (2, 903, 649), (3, 788, 573)],
        "reads and calls per slot — the two tags agree on which slots the tape visits"
    );
    // Self-consistency: every call is attributed exactly once, and no slot is lost.
    assert_eq!(m.per_window.values().sum::<usize>(), m.reads);
    assert_eq!(m.per_window.values().sum::<usize>(), 2_479);
    assert_eq!(
        m.per_window.get(&1).copied().unwrap_or_default() + m.orphan_kernels,
        m.kernels,
        "calls are either attributed to a read or orphans, never neither"
    );
    assert_eq!(m.per_slot.iter().map(|(_, r, _)| r).sum::<usize>(), m.reads);
    assert_eq!(
        m.per_slot.iter().map(|(_, _, k)| k).sum::<usize>(),
        m.kernels
    );
    assert_eq!(
        m.gap.values().sum::<usize>(),
        m.kernels - m.orphan_kernels,
        "the gap histogram covers every paired call"
    );
    assert_eq!(
        kernel_slot_handoff_findings(&flow().kernels, &live().rows),
        Vec::new()
    );
    // The tape's own order, which is why the orphan class cannot be reached by
    // reordering this file and needs a planted fixture.
    let first_read = live()
        .rows
        .iter()
        .flat_map(|r| r.reads.iter().map(|read| read.ordinal))
        .min()
        .expect("the channel has reads");
    let first_call = flow()
        .kernels
        .first()
        .expect("the tape has kernel calls")
        .ordinal;
    assert_eq!((first_read, first_call), (18, 144));
    assert!(first_read < first_call);
}

/// The 22 calls whose read sits in an earlier bucket are exactly the ones P5c28's
/// same-slot pairing classes as `previous_bucket` — and that agreement is not a
/// coincidence to be admired but an implication: while the identity above holds,
/// the nearest earlier read of the call's own slot **is** the preceding read of any
/// slot, so the two pairings are the same read. Break the identity and these two
/// numbers can part.
#[test]
fn the_two_pairings_of_the_kernel_calls_agree_where_the_identity_holds() {
    let m = handoff();
    let pairing = kernel_dispatch_pairing(&flow().kernels, &live().rows);
    assert_eq!(
        pairing,
        PairingMeasure {
            kernels: KERNELS_ALL,
            same_bucket: 1_601,
            previous_bucket: 22,
            further_bucket: 0,
            without_read: 0,
        }
    );
    assert_eq!(
        m.straddle, pairing.previous_bucket,
        "the same-slot pairing says 22 calls cross one bucket boundary; the \
         any-slot pairing has to agree while the identity holds"
    );
}

/// The clean fixture is silent, so the three classes below cannot be bought by an
/// implementation that always fires or never fires.
#[test]
fn the_handoff_fixture_is_silent() {
    let (kernels, rows) = handoff_fixture();
    assert_eq!(kernel_slot_handoff_findings(&kernels, &rows), Vec::new());
    let m = kernel_slot_handoff(&kernels, &rows);
    assert_eq!(m.per_window.values().sum::<usize>(), 2);
    assert_eq!(m.per_window.get(&1), Some(&2));
    assert_eq!(m.per_slot, vec![(0, 1, 1), (1, 1, 1)]);
}

/// A call whose preceding read names another slot fires that class alone. Without
/// this leg `slot_mismatch` could be computed against a constant and the pinned zero
/// above would still pass — on band 0's golden the class has no live sample, so the
/// fixture is its only teeth.
#[test]
fn a_kernel_whose_preceding_dispatch_read_names_another_slot_fires_that_class() {
    let (_, rows) = handoff_fixture();
    let kernels = vec![call(101, 10, 1)];
    assert_eq!(
        kernel_slot_handoff_findings(&kernels, &rows),
        vec![KernelHandoffFinding::SlotNotNamedByTheDispatch {
            kernel_ordinal: 101,
            kernel_frame: 10,
            kernel_slot: 1,
            read_ordinal: 100,
            read_slot: 0,
        }]
    );
    let m = kernel_slot_handoff(&kernels, &rows);
    assert_eq!((m.slot_mismatch, m.orphan_kernels), (1, 0));
    assert_eq!(m.straddle, 0, "the same bucket: only the slot disagrees");
}

/// A call before the tape's first read fires the orphan class alone.
#[test]
fn a_kernel_before_the_first_dispatch_read_fires_that_class() {
    let (_, rows) = handoff_fixture();
    let kernels = vec![call(50, 9, 0)];
    assert_eq!(
        kernel_slot_handoff_findings(&kernels, &rows),
        vec![KernelHandoffFinding::KernelWithoutPrecedingDispatch {
            ordinal: 50,
            frame: 9,
            slot: 0,
        }]
    );
    let m = kernel_slot_handoff(&kernels, &rows);
    assert_eq!((m.orphan_kernels, m.slot_mismatch, m.kernels), (1, 0, 1));
    assert!(m.gap.is_empty(), "an orphan has no gap to contribute");
}

/// Two calls behind one read fire the window class alone, and land in the
/// histogram the live pin reads.
#[test]
fn a_dispatch_window_with_two_kernel_calls_fires_that_class() {
    let (_, rows) = handoff_fixture();
    let kernels = vec![call(101, 10, 0), call(102, 10, 0)];
    assert_eq!(
        kernel_slot_handoff_findings(&kernels, &rows),
        vec![KernelHandoffFinding::DispatchWindowWithTwoKernels {
            read_ordinal: 100,
            read_slot: 0,
            kernels: 2,
        }]
    );
    let m = kernel_slot_handoff(&kernels, &rows);
    assert_eq!(m.per_window.get(&2), Some(&1));
    assert_eq!(m.per_window.get(&0), Some(&1));
    assert_eq!(m.gap.values().sum::<usize>(), 2);
}
