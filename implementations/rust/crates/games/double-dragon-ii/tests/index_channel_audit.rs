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

fn kept(findings: &[IndexFinding], pick: fn(&IndexFinding) -> bool) -> Vec<String> {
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
