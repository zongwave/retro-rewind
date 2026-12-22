//! Tick-axis **recomputability** witnesses (specs/gamediff, "P5c17 A2/A3" and the
//! P5c18 addendum). P5c17 measured these numbers with a python script and wrote
//! them into prose; this file makes CI re-measure them on every run, from the
//! same goldens, read-only.
//!
//! Three things are asserted, and each says something different:
//!
//!   * **A refutation.** For every candidate proxy the contract fields offer, its
//!     own reading (frame count **and** inter-frame gap histogram) is pinned, and
//!     it is required to disagree with the forensic authority (P5b10 §2.2: 787
//!     chain-entry frames, gaps `{1:111, 2:562, 3:111, 402:2}`) in **both**
//!     quantities, separately. Green means "these proxies are measurably not the
//!     logical tick axis" — a refutation, never a confirmation.
//!   * **A necessary condition.** Inside the band, the lane-flip *decision input*
//!     that v2 `pad` does carry starts exactly at the five fast/slow segment
//!     boundaries P5b12 §7 tabulates, five times, and nowhere else in the band.
//!     "Necessary" is load-bearing wording: the golden samples `pad` at
//!     **frame end**, while the intervention evidence read that value at the
//!     decision point, so a bit that is set only briefly inside a frame is
//!     invisible here. Turning this into a sufficient check needs the event-level
//!     read of requirement A-4.
//!   * **A reconciliation.** The reads the tick axis still needs (A-1..A-4) are
//!     derived to be absent from the goldens' own JSON keys, so the day sampling
//!     lands the tests go red until the contract table and the requirement table
//!     are both updated.
//!
//! What a green run does **not** prove, and must never be quoted as proving:
//!   * that the golden is a correct recording of the original program (the numbers
//!     are read from it, not checked against it — this file measures the golden, it
//!     does not audit it; identity is P5c16's `golden-manifest.sha256.txt`);
//!   * that the logical tick rhythm works any particular way, that the tick axis is
//!     2 frames, or that any proxy could be repaired into an axis: no tick is
//!     modelled here, `Game::tick()` gains no phase, and nothing is named `R-*`;
//!   * that the authority itself is right: only its **internal** cross-checks and
//!     its agreement with two other published readouts are asserted, never a
//!     recomputation of it (the field that would allow one is requirement A-1).
//!     Two of those three cross-checks are products over a **second station**, and
//!     P5b137 §2/§4 publishes windows where that station and the chain counter are
//!     `115` and `0` at the same time — so `7 x 787 = 5509` and `ring 787` are
//!     cross-document transcription checks inside the authority band, never evidence
//!     that one station drives the other (the leg
//!     `the_scan_ring_and_the_chain_station_are_two_stations_that_decouple` pins the
//!     counterexample so the product cannot be re-promoted by paraphrase);
//!   * that the readings generalise past this band: f3227..5599 is one input tape
//!     (`tape_play1`), and the pad-bit witness is band-scoped **on purpose** —
//!     outside the band the same bit marks other things, which its own test pins;
//!   * that the lane-flip bit's **origin** is anything: "this decision input drives
//!     the fast/slow flip" and "where the input comes from" stay unmerged, exactly
//!     as P5b12 §10 left them;
//!   * that the three look-alike bits are related: `mflg` bit 4 (slot-motion gate),
//!     the lane state bit (not sampled), and `pad` byte 0 bit 4 (flip decision
//!     input) are three different things and are never compared with each other.

use double_dragon_ii::golden_audit::{
    bit_domain, bit_frames_by_slot, bounds_of, byte_pattern_sites, byte_transitions,
    calibre_findings, changed_frames, default_manifest_path, ec_writer_gap_sites,
    frozen_coordinate_frames, gap_histogram, golden_field_keys, log_label, mev_frames,
    nmi_chain_rom_findings, pad_bit_edges, pad_bit_frames, reconcile_axis_reads, resolve,
    return_total, runs_of_consecutive_frames, starve_findings, station_decouple_findings,
    station_gap_delta, tape_key, tick_upstream_findings, tick_upstream_rom_findings,
    tick_writer_gap_sites, AxisFinding, AxisReading, AxisRequirement, AxisRows, ByteTransition,
    ContractField, FarWrapCallSite, MachineStatus, TickAxisCalibre, TickUpstreamArm,
    TickUpstreamFinding, TickUpstreamRun, AXIS_BAND, AXIS_FIELD_CONTRACT, AXIS_OPEN_BAND_FROM,
    AXIS_REQUIREMENTS, AXIS_SLOTS, CHANNELS, EC_WRITER_SITES, FAR_WRAP_CALL_SITES, INC_04A5_BYTES,
    JSR_FAR_WRAP_BYTES, LEGACY_A1_SECOND_WRITER_LOG, MOTION_GATE_BIT, NMI_CHAIN_ROSTERS,
    NMI_CHAIN_RUNS, NMI_CHAIN_VECTORS, PAD_FLIP_BIT, RING_ROW_CONTEST, SCAN_GATE_BIT,
    SCAN_GATE_BIT5, STARVE_WINDOWS, STA_04A5_BYTES, STA_EC_BYTES, TICK_AXIS_AUTHORITY_FRAMES,
    TICK_AXIS_AUTHORITY_GAPS, TICK_AXIS_AUTHORITY_RING_EVENTS, TICK_AXIS_AUTHORITY_SLOT_READS,
    TICK_AXIS_BOOT_PREFIX_LAST_FRAME, TICK_AXIS_CALIBRES, TICK_AXIS_JUMP_FRAMES,
    TICK_AXIS_JUMP_GAPS, TICK_AXIS_RING_WITHOUT_CHAIN, TICK_AXIS_SPLIT_TICKS,
    TICK_AXIS_STATION_GAP_DELTA, TICK_COUNTER_WRITERS, TICK_UPSTREAM_RUNS, VECTOR_TABLE_ALIASES,
};
use double_dragon_ii::golden_audit::{
    cited_evidence_findings, cited_evidence_source_roots, evidence_dir, landed_sha,
    pinfail_arrival_channel_findings, scan_cited_evidence, w4a5_abs_write_sites,
    w4a5_alias_attribution_findings, w4a5_attribution_findings, w4a5_census_findings,
    w4a5_census_rom_findings, w4a5_indexed_store_sites, w4a5_published_alias_classes,
    w4a5_published_alias_findings, W4A5BandCensus, W4A5PublishedAliasFile, W4A5PublishedAliasRow,
    EC_GAP_CLASSIFICATIONS, W4A5_ALIAS_ATTRIBUTION_ROWS, W4A5_ALIAS_PUBLISHED_AS_LOAD,
    W4A5_ALIAS_PUBLISHED_AS_STORE, W4A5_ALIAS_PUBLISHED_ROWS, W4A5_ALIAS_PUBLISHED_WIDE_COUNT,
    W4A5_ALIAS_STORE_MIN_BASE, W4A5_ALIAS_STORE_SITES, W4A5_ALIAS_SUPERSEDED_SHA_ATTR_MD,
    W4A5_ALIAS_SUPERSEDED_SHA_STATIC_JSON, W4A5_ALIAS_SUPERSEDED_SHA_WRITERS_MD,
    W4A5_ALIAS_SUPERSEDED_SITES, W4A5_ALIAS_UNBOUNDED_CANDIDATES, W4A5_BAND_CENSUS,
    W4A5_BOOT_INDIRECT, W4A5_BYTE_RUNS, W4A5_CELL, W4A5_CENSUS_SITES, W4A5_CHECKSUMS_ARTIFACT,
    W4A5_PINFAIL_ARRIVAL_TOTALS, W4A5_PINFAIL_SURVEY_CITES, W4A5_PUBLISHED_BANK_SHIFT,
    W4A5_SHARED_PREAMBLE_BYTES, W4A5_SHARED_PREAMBLE_SITES,
};
use double_dragon_ii::golden_audit::{frames_all_slots_set, frames_any_slot_set};
use double_dragon_ii::golden_audit::{
    hash_file, w4a5_dispatch_aggregate, w4a5_dispatch_findings, w4a5_dispatch_provenance_findings,
    workshop_dir, W4A5DispatchFiles, W4A5_DISPATCHER_FILE, W4A5_DISPATCHER_SCHEMA,
    W4A5_DISPATCH_AGGREGATE, W4A5_DISPATCH_DEPTH_CAP, W4A5_DISPATCH_HOST_BYTES,
    W4A5_DISPATCH_HOST_PHYS, W4A5_DISPATCH_INDEX_TARGET_MAP, W4A5_DISPATCH_NMI_LANDED_CELLS,
    W4A5_DISPATCH_NOOP_INDEX, W4A5_DISPATCH_NOOP_SET_CELL, W4A5_DISPATCH_NOOP_TARGET,
    W4A5_DISPATCH_ROWS, W4A5_DISPATCH_SELECTOR_BYTES, W4A5_DISPATCH_SELECTOR_PHYS,
    W4A5_DISPATCH_SET_FLOOR, W4A5_DISPATCH_TABLE_BASE_PHYS, W4A5_DISPATCH_TABLE_ENTRIES,
    W4A5_DISPATCH_TABLE_PRECEDING_BYTE, W4A5_DISPATCH_TARGETS_FILE, W4A5_DISPATCH_TARGETS_SCHEMA,
};
use double_dragon_ii::golden_audit::{
    superseded_revision_findings, w4a5_family_call_count_findings, w4a5_family_channel_findings,
    w4a5_family_entry_funnel_findings, w4a5_gate12_findings, withdrawn_claim_findings,
    withdrawn_claim_texts, W4A5FamilyFile, W4A5Gate12File, W4A5JsrAttrFile, WithdrawnClaimRule,
    W4A5_ATTR_ARCHIVE_ARTIFACT, W4A5_FAMILY_ALIAS_SITES, W4A5_FAMILY_CALL_ROWS,
    W4A5_FAMILY_ENTRY_FUNNEL, W4A5_FAMILY_ENTRY_KEYS, W4A5_FAMILY_FILE, W4A5_FAMILY_FUNNEL_EQUAL,
    W4A5_FAMILY_FUNNEL_STRICT, W4A5_FAMILY_FUNNEL_ZERO, W4A5_FAMILY_HEAD_NOT_CALLS,
    W4A5_FAMILY_POST_LABEL_TRAP, W4A5_FAMILY_POST_SUM_INFLATED, W4A5_FAMILY_SCHEMA,
    W4A5_FAMILY_SPAN, W4A5_GATE12_ENTRY_PREV, W4A5_GATE12_FILE, W4A5_GATE12_NOT_TAKEN_A_VALUES,
    W4A5_GATE12_ROWS, W4A5_GATE12_TAKEN_A_VALUES, W4A5_GATE12_WRITER_ONLY_VALUES,
    W4A5_JSR_ATTR_FILE, W4A5_JSR_POST_KEYS, W4A5_JSR_SITE_KEYS, WITHDRAWN_CLAIM_RULES,
};
use double_dragon_ii::prgimage::{default_prg_image_path, read_prg_image, PrgImage};
use double_dragon_ii::trace::{default_trace_path, default_trace_v2_path, default_trace_v3_path};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

/// The two goldens the witnesses measure, parsed once for the whole binary.
struct Live {
    v2: AxisRows,
    v3: AxisRows,
    band2: Vec<double_dragon_ii::golden_audit::AxisRow>,
    band3: Vec<double_dragon_ii::golden_audit::AxisRow>,
    open2: Vec<double_dragon_ii::golden_audit::AxisRow>,
    all2: Vec<double_dragon_ii::golden_audit::AxisRow>,
}

static LIVE: OnceLock<Live> = OnceLock::new();

fn live() -> &'static Live {
    LIVE.get_or_init(|| {
        let v2 = AxisRows::read(&default_trace_v2_path()).expect("the v2 golden is readable");
        let v3 = AxisRows::read(&default_trace_v3_path()).expect("the v3 golden is readable");
        let open2 = v2.open_band();
        let all2 = v2.rows.clone();
        Live {
            band2: v2.band(),
            band3: v3.band(),
            open2,
            all2,
            v2,
            v3,
        }
    })
}

/// The live key sets, one per tier, in contract order.
fn live_keys() -> [BTreeSet<String>; 3] {
    [
        golden_field_keys(&default_trace_path()).expect("the v1 golden is readable"),
        golden_field_keys(&default_trace_v2_path()).expect("the v2 golden is readable"),
        golden_field_keys(&default_trace_v3_path()).expect("the v3 golden is readable"),
    ]
}

fn live_data(keys: &[BTreeSet<String>; 3]) -> Vec<(&'static str, &BTreeSet<String>)> {
    vec![("v1", &keys[0]), ("v2", &keys[1]), ("v3", &keys[2])]
}

fn gaps(pairs: &[(u64, usize)]) -> BTreeMap<u64, usize> {
    pairs.iter().copied().collect()
}

fn findings_of(findings: &[AxisFinding], class: fn(&AxisFinding) -> bool) -> Vec<String> {
    findings
        .iter()
        .filter(|finding| class(finding))
        .map(AxisFinding::describe)
        .collect()
}

fn is_unregistered_key(finding: &AxisFinding) -> bool {
    matches!(finding, AxisFinding::KeyInDataNotRegistered { .. })
}
fn is_absent_field(finding: &AxisFinding) -> bool {
    matches!(finding, AxisFinding::RegisteredKeyAbsentFromData { .. })
}
fn is_missing_tier(finding: &AxisFinding) -> bool {
    matches!(finding, AxisFinding::TierWithoutData { .. })
}
fn is_unknown_claim(finding: &AxisFinding) -> bool {
    matches!(finding, AxisFinding::ClaimNamesUnknownRequirement { .. })
}
fn is_table_disagreement(finding: &AxisFinding) -> bool {
    matches!(
        finding,
        AxisFinding::RequirementRowDisagreesWithContract { .. }
    )
}
fn is_double_owner(finding: &AxisFinding) -> bool {
    matches!(finding, AxisFinding::RequirementClaimedByTwoFields { .. })
}
fn is_orphan_requirement_key(finding: &AxisFinding) -> bool {
    matches!(finding, AxisFinding::RequirementNamesAbsentKey { .. })
}
fn is_authority(finding: &AxisFinding) -> bool {
    matches!(
        finding,
        AxisFinding::AuthorityGapCountInconsistent { .. }
            | AxisFinding::AuthorityGapTableMalformed
            | AxisFinding::AuthoritySlotReadCountInconsistent { .. }
            | AxisFinding::AuthorityEventCountInconsistent { .. }
    )
}

// ---------------------------------------------------------------------------
// The band the published numbers belong to
// ---------------------------------------------------------------------------

/// Every reading below is quoted for a specific frame band; a witness that
/// silently measured a different band would still print plausible numbers. This
/// pins the band itself, and that the goldens are longer than it.
#[test]
fn the_bands_hold_the_frames_the_readings_were_quoted_for() {
    let live = live();
    assert!(
        live.v2.rows.len() >= 4000 && live.v3.rows.len() >= 4000,
        "the goldens shrank to {} / {} rows: the band test below cannot mean anything",
        live.v2.rows.len(),
        live.v3.rows.len()
    );
    assert_eq!(live.band2.len(), 2373, "v2 rows inside {AXIS_BAND:?}");
    assert_eq!(live.band3.len(), 2373, "v3 rows inside {AXIS_BAND:?}");
    assert_eq!(live.band2.first().map(|r| r.frame), Some(3227));
    assert_eq!(live.band2.last().map(|r| r.frame), Some(5599));
    assert_eq!(live.band3.first().map(|r| r.frame), Some(3227));
    assert_eq!(live.band3.last().map(|r| r.frame), Some(5599));
    assert!(
        live.band2.len() < live.v2.rows.len(),
        "the band is not a band if it covers the whole tape"
    );
    // The pad-bit witness deliberately has no upper bound (P5b12 §7 runs to
    // f5999); pin how much wider that band is.
    assert_eq!(
        live.open2.len(),
        2773,
        "v2 rows at or after {AXIS_OPEN_BAND_FROM}"
    );
}

/// This file measures goldens through the helpers P5c16 registered and pinned,
/// so its numbers are tied to the identity audit rather than to a path somebody
/// typed again.
#[test]
fn the_axis_witnesses_read_pinned_channels() {
    let pinned = [
        ("trace::default_trace_path", "trace_play1.jsonl"),
        ("trace::default_trace_v2_path", "trace_play1_v2.jsonl"),
        ("trace::default_trace_v3_path", "trace_play1_v3.jsonl"),
    ];
    assert!(pinned.len() >= 3);
    assert!(CHANNELS.len() >= 24);
    for (helper, file) in pinned {
        assert!(
            CHANNELS
                .iter()
                .any(|channel| channel.helper == helper && channel.file == file),
            "`{helper}` is not registered as reading {file}: an unpinned golden"
        );
        assert_eq!(
            resolve(helper)
                .and_then(|path| Some(path.file_name()?.to_owned()))
                .map(|name| name.to_string_lossy().into_owned())
                .as_deref(),
            Some(file),
            "`{helper}` no longer points at the file the inventory names"
        );
    }
    assert!(default_manifest_path().is_file());
}

// ---------------------------------------------------------------------------
// Refutation: no contract field is the logical tick axis
// ---------------------------------------------------------------------------

/// `mflg` bit 4 (`$0730,x`, the slot-motion gate) is set in **every** frame of
/// the band: a signal with no negative sample cannot select 787 frames out of
/// 2373, so it carries no tick information at all. Pinned with both counts
/// deliberately: `any` slot answers 2373, `all seven` slots answers 0.
///
/// Proves: the field is band-constant, and the any/all distinction is measured.
/// Does not prove: that the motion gate is always open for a *reason*, nor
/// anything about the tick axis beyond "this field does not identify it".
#[test]
fn mflg_bit4_carries_no_information_on_this_band() {
    let band = &live().band2;
    let any = frames_any_slot_set(band, |row| row.mflg(), MOTION_GATE_BIT);
    let all = frames_all_slots_set(band, |row| row.mflg(), MOTION_GATE_BIT);
    assert_eq!(any.len(), 2373, "frames with mflg bit 4 set in any slot");
    assert_eq!(
        all.len(),
        0,
        "frames with mflg bit 4 set in all seven slots"
    );
    assert_eq!(
        any.len(),
        band.len(),
        "an every-frame signal cannot be a tick axis: nothing is left out"
    );
    let reading = AxisReading::from_frames(&any);
    assert_eq!(reading.gaps, gaps(&[(1, 2372)]));
    assert!(
        !reading.count_matches_authority() && !reading.gaps_match_authority(),
        "an every-frame signal must disagree with the authority, and it does not"
    );
}

/// `beat` (`$07C8,x`) changes on 1490 of the 2373 frames, with a gap histogram
/// dominated by 1: it moves almost every frame, so it is on a different axis from
/// a tick counter that fires roughly every second frame.
#[test]
fn beat_changes_are_not_the_tick_axis() {
    let changed = changed_frames(&live().band2, |row| row.beat());
    assert!(
        changed.len() >= 500,
        "only {} changed frames",
        changed.len()
    );
    let reading = AxisReading::from_frames(&changed);
    assert_eq!(reading.frames, 1490, "frames where beat changed");
    assert_eq!(
        reading.gaps,
        gaps(&[(1, 1480), (2, 6), (77, 1), (401, 2)]),
        "beat's interval distribution"
    );
    assert!(
        !reading.count_matches_authority(),
        "beat's frame count ({}) must stay clear of the authority's {}",
        reading.frames,
        TICK_AXIS_AUTHORITY_FRAMES
    );
    assert!(
        !reading.gaps_match_authority(),
        "beat's gap histogram must stay clear of the authority's"
    );
}

/// `sflg` bit 5 (`$0728,x`) is set on 152 frames whose typical spacing is 10–11
/// frames: a slower beat, again not the tick axis.
#[test]
fn sflg_bit5_is_not_the_tick_axis() {
    let set = frames_any_slot_set(&live().band2, |row| row.sflg(), 1 << 5);
    assert!(set.len() >= 100, "only {} frames", set.len());
    let reading = AxisReading::from_frames(&set);
    assert_eq!(
        reading.frames, 152,
        "frames with sflg bit 5 set in any slot"
    );
    assert_eq!(
        reading.gaps,
        gaps(&[(5, 8), (6, 5), (10, 26), (11, 110), (406, 1), (411, 1)]),
        "sflg's interval distribution"
    );
    assert!(!reading.count_matches_authority());
    assert!(!reading.gaps_match_authority());
}

/// Neither `mev` stream is the tick axis either: 964 frames carry a kernel event
/// and 881 of them a kernel entry, and **both** disagree with the authority in
/// both quantities. The reason is structural and stays stated: an event stream
/// only covers frames where the kernel ran, and its chains cross frame numbers, so
/// it cannot enumerate ticks whose distance parameter was zero.
#[test]
fn mev_streams_are_not_the_tick_axis() {
    let band = &live().band3;
    let any = AxisReading::from_frames(&mev_frames(band, false));
    let kernel = AxisReading::from_frames(&mev_frames(band, true));
    assert!(any.frames >= 500 && kernel.frames >= 500);
    assert_eq!(any.frames, 964, "frames with a non-empty mev stream");
    assert_eq!(
        any.gaps,
        gaps(&[(1, 424), (2, 470), (3, 66), (6, 1), (402, 2)])
    );
    assert_eq!(
        kernel.frames, 881,
        "frames whose mev stream holds a K event"
    );
    assert_eq!(
        kernel.gaps,
        gaps(&[(1, 290), (2, 489), (3, 98), (6, 1), (402, 2)])
    );
    for reading in [&any, &kernel] {
        assert!(
            !reading.count_matches_authority(),
            "mev's frame count ({}) must stay clear of the authority's {}",
            reading.frames,
            TICK_AXIS_AUTHORITY_FRAMES
        );
        assert!(
            !reading.gaps_match_authority(),
            "mev's gap histogram must stay clear of the authority's"
        );
    }
    assert!(
        kernel.frames < any.frames,
        "K-events should be a strict subset here, or the two readings collapsed"
    );
}

/// "Seven slots did not move this frame" is a **proxy**, not a judgement: it
/// selects 1702 frames, and a slow-lane frame where every distance parameter is
/// zero looks exactly like a frame the tick never reached. Pinned anyway, so a
/// future re-recording that changes the proxy changes this test rather than a
/// paragraph.
#[test]
fn frozen_coordinates_are_a_proxy_not_an_axis() {
    let frozen = frozen_coordinate_frames(&live().band2);
    assert!(frozen.len() >= 1000, "only {} frozen frames", frozen.len());
    let reading = AxisReading::from_frames(&frozen);
    assert_eq!(
        reading.frames, 1702,
        "frames where no traced coordinate moved"
    );
    assert_eq!(
        reading.gaps,
        gaps(&[
            (1, 1309),
            (2, 264),
            (3, 61),
            (4, 44),
            (5, 9),
            (6, 3),
            (7, 2),
            (8, 4),
            (9, 1),
            (11, 1),
            (12, 1),
            (17, 2)
        ]),
        "frozen-coordinate interval distribution"
    );
    assert!(!reading.count_matches_authority());
    assert!(!reading.gaps_match_authority());
}

/// The contrast itself, in one place: the authority's two numbers against all six
/// candidate readings, both directions, and the requirement that the candidates
/// are not merely different from the authority but different from each other —
/// otherwise "refuted" could mean "all six are the same wrong thing".
#[test]
fn no_proxy_reproduces_either_authority_reading() {
    let live = live();
    let authority = AxisReading::authority();
    assert_eq!(authority.frames, 787);
    assert_eq!(
        authority.gaps,
        gaps(&[(1, 111), (2, 562), (3, 111), (402, 2)])
    );
    let candidates = [
        (
            "mflg every frame",
            AxisReading::from_frames(&frames_any_slot_set(
                &live.band2,
                |row| row.mflg(),
                MOTION_GATE_BIT,
            )),
        ),
        (
            "beat change",
            AxisReading::from_frames(&changed_frames(&live.band2, |row| row.beat())),
        ),
        (
            "sflg bit 5",
            AxisReading::from_frames(&frames_any_slot_set(&live.band2, |row| row.sflg(), 1 << 5)),
        ),
        (
            "mev non-empty",
            AxisReading::from_frames(&mev_frames(&live.band3, false)),
        ),
        (
            "mev with K",
            AxisReading::from_frames(&mev_frames(&live.band3, true)),
        ),
        (
            "frozen coordinates",
            AxisReading::from_frames(&frozen_coordinate_frames(&live.band2)),
        ),
    ];
    assert!(candidates.len() >= 6);
    let mut counts = Vec::new();
    for (name, reading) in &candidates {
        assert!(
            reading.frames != authority.frames,
            "{name} now matches the authority's frame count: the refutation is dead"
        );
        assert_ne!(
            reading.gaps, authority.gaps,
            "{name} now reproduces the authority's interval distribution"
        );
        counts.push(reading.frames);
    }
    for (index, count) in counts.iter().enumerate() {
        for other in &counts[index + 1..] {
            assert_ne!(count, other, "two candidates collapsed onto one count");
        }
    }
}

/// The authority leg is a **citation**, so the only thing checkable here is that
/// the citation is internally sound and agrees with the two other published
/// readouts of the same object. Pinned as three separate arithmetic facts rather
/// than as "this constant equals itself".
///
/// Proves: the transcribed numbers are mutually consistent — the gap table accounts
/// for `count - 1` entries, `7 x 787` equals the published slot-scan count, and a
/// second document counts 787 ring laps over the same window. All three are checks
/// **between transcriptions**; the two products reach across stations, and the
/// station they reach to is the scan ring, not a driver of it. Does not prove the
/// tick axis is 787 frames — that claim belongs to P5b10, and this crate cannot
/// recompute it (requirement A-1). See
/// [`the_scan_ring_and_the_chain_station_are_two_stations_that_decouple`] for what
/// the second station does when the chain counter reads zero.
#[test]
fn the_authority_leg_is_cross_checked_not_self_referential() {
    let named: usize = TICK_AXIS_AUTHORITY_GAPS
        .iter()
        .map(|(_, count)| count)
        .sum();
    assert_eq!(
        named + 1,
        TICK_AXIS_AUTHORITY_FRAMES,
        "a gap table over n entries names n - 1 gaps"
    );
    assert_eq!(
        TICK_AXIS_AUTHORITY_FRAMES * 7,
        TICK_AXIS_AUTHORITY_SLOT_READS,
        "the published slot-scan count must tie to the entry count"
    );
    assert_eq!(
        TICK_AXIS_AUTHORITY_FRAMES, TICK_AXIS_AUTHORITY_RING_EVENTS,
        "the second document counts a different station's events: equal on this band only"
    );
    assert!(
        TICK_AXIS_AUTHORITY_FRAMES <= live().band2.len(),
        "the authority's entries must fit inside the band they are compared in"
    );
    let findings = reconcile_axis_reads(
        &live_data(&live_keys()),
        AXIS_FIELD_CONTRACT,
        AXIS_REQUIREMENTS,
        TICK_AXIS_CALIBRES,
        TICK_AXIS_STATION_GAP_DELTA,
        TICK_AXIS_SPLIT_TICKS,
    );
    assert!(
        findings_of(&findings, is_authority).is_empty(),
        "authority cross-checks failed: {:?}",
        findings_of(&findings, is_authority)
    );
}

// ---------------------------------------------------------------------------
// The one thing the golden does carry: the flip decision input
// ---------------------------------------------------------------------------

/// The five fast/slow segment boundaries of P5b12 §7 (slow f3225..3999, paused
/// f4001..4399, slow f4401..4799, paused f4801..5199, slow f5201..5599, paused
/// f5601..5999).
const SEGMENT_BOUNDARIES: [u64; 5] = [4001, 4401, 4801, 5201, 5601];

/// **Necessary-condition check only.** Inside the open band, `pad` byte 0 bit 4 —
/// the lane-flip decision input — is 1 on exactly ten frames, in five runs of two
/// that begin exactly at [`SEGMENT_BOUNDARIES`], the byte is exactly `$10` on
/// every one of them, and the bit flips five times up and five times down.
///
/// Proves: within the band, a flip cannot have happened at a frame boundary whose
/// frame-end snapshot does not show this bit, and cannot have happened more than
/// five times. This is the golden-side half of P5b12 §9's E4 sample (pre = `$10`).
///
/// Does **not** prove: that the frame-end snapshot equals the decision-instant
/// readout — the intervention evidence reads the value at the decision point, and a
/// bit set only briefly inside a frame leaves no trace here (that is requirement
/// A-4). Does not prove the bit **causes** the flip (that is P5b12's intervention
/// evidence, not a golden reading), and says nothing about where the bit comes from.
#[test]
fn pad_bit4_matches_the_segment_boundaries_as_a_necessary_condition() {
    let open = &live().open2;
    let set = pad_bit_frames(open, PAD_FLIP_BIT);
    assert!(set.len() >= 10, "only {set:?} frames carry the flip bit");
    assert_eq!(
        set,
        vec![4001, 4002, 4401, 4402, 4801, 4802, 5201, 5202, 5601, 5602],
        "frames whose frame-end pad byte shows bit 4"
    );
    let runs = runs_of_consecutive_frames(&set);
    assert_eq!(runs.len(), 5, "five flips, five runs");
    assert!(runs.iter().all(|(_, length)| *length == 2));
    let starts: Vec<u64> = runs.iter().map(|(start, _)| *start).collect();
    assert_eq!(
        starts, SEGMENT_BOUNDARIES,
        "the bit must start exactly at the segment boundaries"
    );
    let wrong_byte: Vec<u64> = open
        .iter()
        .filter(|row| row.pad0 & PAD_FLIP_BIT != 0 && row.pad0 != PAD_FLIP_BIT)
        .map(|row| row.frame)
        .collect();
    assert_eq!(
        wrong_byte,
        Vec::<u64>::new(),
        "the whole byte is $10 on these frames; other bits appear nowhere"
    );
    let (rising, falling) = pad_bit_edges(open, PAD_FLIP_BIT);
    assert_eq!(rising, SEGMENT_BOUNDARIES.to_vec());
    assert_eq!(falling, vec![4003, 4403, 4803, 5203, 5603]);
}

/// The band scoping above is load-bearing, and this is its witness: the **same
/// bit** over the whole tape also lights up at f0/f1 (bus-reset junk), at f1300,
/// across f2700..2714 and at f3200 — none of which is a segment boundary. So the
/// alignment is a property of the band, not of the bit, and nobody may quote it as
/// "bit 4 marks segment boundaries" in general.
#[test]
fn pad_bit4_alignment_is_band_scoped() {
    let all = &live().all2;
    let set = pad_bit_frames(all, PAD_FLIP_BIT);
    assert!(set.len() >= 29);
    assert_eq!(set.len(), 29, "whole-tape frames showing the flip bit");
    let extra: Vec<u64> = live()
        .open2
        .iter()
        .filter(|row| row.pad0 & PAD_FLIP_BIT != 0)
        .filter(|row| {
            !SEGMENT_BOUNDARIES.contains(&row.frame)
                && !SEGMENT_BOUNDARIES.contains(&(row.frame - 1))
        })
        .map(|row| row.frame)
        .collect();
    assert_eq!(
        extra,
        Vec::<u64>::new(),
        "inside the band nothing else carries the bit"
    );
    let (rising, falling) = pad_bit_edges(all, PAD_FLIP_BIT);
    assert_eq!(
        rising,
        vec![1300, 2700, 3200, 4001, 4401, 4801, 5201, 5601],
        "three rises precede the band: the alignment does not extend backwards"
    );
    assert_eq!(falling.len(), 9, "the reset-junk run adds one extra fall");
    assert_eq!(rising.len(), 8);
}

// ---------------------------------------------------------------------------
// The reconciliation sentinel: what is still not sampled
// ---------------------------------------------------------------------------

/// Requirements A-1..A-4 are **not** satisfied by any contract field, checked
/// against the keys the goldens themselves carry. This is the consistency witness
/// for the A-1..A-3 reconciliation table in `specs/gamediff`: if someone adds the
/// tick-counter / lane-state / AND-input / decision-instant sampling without
/// updating both tables, this test reddens rather than the requirement quietly
/// becoming stale.
///
/// Proves: the field sets of v1/v2/v3 are exactly the registered ones, nothing
/// claims a requirement, and no requirement claims a field. Does not prove the
/// four requests are the right ones, and does not prove a future field named
/// "tick" measures the tick counter — it checks registration, not semantics.
#[test]
fn the_tick_axis_reads_are_still_unsampled() {
    let keys = live_keys();
    assert_eq!(keys[0].len(), 8, "v1 field count");
    assert_eq!(keys[1].len(), 18, "v2 field count");
    assert_eq!(keys[2].len(), 23, "v3 field count");
    assert_eq!(
        AXIS_FIELD_CONTRACT.len(),
        23,
        "the contract must register them all"
    );
    assert!(AXIS_REQUIREMENTS.len() >= 4);
    let findings = reconcile_axis_reads(
        &live_data(&keys),
        AXIS_FIELD_CONTRACT,
        AXIS_REQUIREMENTS,
        TICK_AXIS_CALIBRES,
        TICK_AXIS_STATION_GAP_DELTA,
        TICK_AXIS_SPLIT_TICKS,
    );
    assert_eq!(
        findings,
        Vec::<AxisFinding>::new(),
        "live reconciliation must be silent"
    );
    assert!(
        AXIS_FIELD_CONTRACT
            .iter()
            .all(|field| field.satisfies.is_none()),
        "a contract field claims to close a requirement: this test's premise is gone"
    );
    assert!(
        AXIS_REQUIREMENTS
            .iter()
            .all(|row| row.satisfied_by.is_none()),
        "a requirement claims to be closed: this test's premise is gone"
    );
    for required in ["mev", "pad", "mflg"] {
        assert!(
            keys[1].contains(required) || keys[2].contains(required),
            "the witnesses read {required:?}, so it must be in the live key set"
        );
    }
}

/// A reconciliation that always returned "silent" would make the test above green
/// forever, so the sentinel's teeth are tested class by class: each way the three
/// tables can come apart fires **its own** finding and nothing else.
fn tiny_contract(v2_field: bool, satisfies: Option<&'static str>) -> Vec<ContractField> {
    let mut fields = vec![
        ContractField {
            tier: "v1",
            key: "f",
            read_by: "x",
            satisfies: None,
        },
        ContractField {
            tier: "v1",
            key: "occ",
            read_by: "x",
            satisfies,
        },
    ];
    if v2_field {
        fields.push(ContractField {
            tier: "v2",
            key: "pad",
            read_by: "x",
            satisfies: None,
        });
    }
    fields
}

fn tiny_requirements(satisfied_by: Option<&'static str>) -> Vec<AxisRequirement> {
    vec![AxisRequirement {
        id: "A-1",
        read: "one byte per frame",
        satisfied_by,
    }]
}

fn keys_of(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_string()).collect()
}

fn tiny_data(v2: bool) -> Vec<(&'static str, BTreeSet<String>)> {
    if v2 {
        vec![
            ("v1", keys_of(&["f", "occ"])),
            ("v2", keys_of(&["f", "occ", "pad"])),
        ]
    } else {
        vec![("v1", keys_of(&["f", "occ"]))]
    }
}

/// Borrowed view of an owned data set, for the synthetic cases.
/// Synthetic aggregate run: station calibres are a clean hand-built pair, so a
/// mutation in the calibre block can never make a class-isolation assertion fail
/// for the wrong reason. The published calibres have their own witnesses, and the
/// live wiring is asserted by the sentinel above.
fn synth_reconcile(
    data: &[(&'static str, &BTreeSet<String>)],
    contract: &[ContractField],
    requirements: &[AxisRequirement],
) -> Vec<AxisFinding> {
    let pair = synth_pair();
    reconcile_axis_reads(data, contract, requirements, &pair, SYNTH_DELTA, 1)
}

fn borrowed<'a>(
    data: &'a [(&'static str, BTreeSet<String>)],
) -> Vec<(&'static str, &'a BTreeSet<String>)> {
    data.iter().map(|(tier, keys)| (*tier, keys)).collect()
}

#[test]
fn the_reconciliation_fires_on_unregistered_data_alone() {
    let data = tiny_data(true);
    let extra = vec![
        ("v1", keys_of(&["f", "occ", "tickc"])),
        ("v2", keys_of(&["f", "occ", "pad"])),
    ];
    let findings = synth_reconcile(
        &borrowed(&extra),
        &tiny_contract(true, None),
        &tiny_requirements(None),
    );
    assert_eq!(findings_of(&findings, is_unregistered_key).len(), 1);
    assert!(findings_of(&findings, is_unregistered_key)[0].contains("tickc"));
    assert_eq!(
        non_authority(&findings).len(),
        1,
        "one class only: {findings:?}"
    );
    let _ = data;
}

#[test]
fn the_reconciliation_fires_on_a_vanished_field_alone() {
    let shrunk = vec![("v1", keys_of(&["f"]))];
    let findings = synth_reconcile(
        &borrowed(&shrunk),
        &tiny_contract(false, None),
        &tiny_requirements(None),
    );
    assert_eq!(findings_of(&findings, is_absent_field).len(), 1);
    assert_eq!(
        non_authority(&findings).len(),
        1,
        "one class only: {findings:?}"
    );
}

#[test]
fn the_reconciliation_fires_on_a_dropped_tier_alone() {
    // The contract registers a v2 field; the caller stopped passing v2 data.
    let findings = synth_reconcile(
        &borrowed(&tiny_data(false)),
        &tiny_contract(true, None),
        &tiny_requirements(None),
    );
    assert_eq!(findings_of(&findings, is_missing_tier).len(), 1);
    assert_eq!(
        non_authority(&findings).len(),
        1,
        "one class only: {findings:?}"
    );
}

/// The exact seam the task asks about: a batch that adds the sampling and updates
/// only **one** of the two tables. Both directions are checked, and in both the
/// reconciliation-table disagreement is the finding.
#[test]
fn the_reconciliation_fires_on_a_half_updated_table_alone() {
    // Field registered as closing A-1, requirement row still says unsampled.
    let findings = synth_reconcile(
        &borrowed(&tiny_data(true)),
        &tiny_contract(true, Some("A-1")),
        &tiny_requirements(None),
    );
    assert_eq!(findings_of(&findings, is_table_disagreement).len(), 1);
    assert_eq!(
        non_authority(&findings).len(),
        1,
        "one class only: {findings:?}"
    );

    // Mirror: requirement row names the key, contract field never claims it.
    let findings = synth_reconcile(
        &borrowed(&tiny_data(true)),
        &tiny_contract(true, None),
        &tiny_requirements(Some("occ")),
    );
    assert_eq!(findings_of(&findings, is_table_disagreement).len(), 1);
    assert_eq!(
        non_authority(&findings).len(),
        1,
        "one class only: {findings:?}"
    );

    // A row naming a key that no tier carries: orphan key plus disagreement.
    let findings = synth_reconcile(
        &borrowed(&tiny_data(true)),
        &tiny_contract(true, None),
        &tiny_requirements(Some("tickc")),
    );
    assert_eq!(findings_of(&findings, is_orphan_requirement_key).len(), 1);
    assert_eq!(findings_of(&findings, is_table_disagreement).len(), 1);
}

#[test]
fn the_reconciliation_fires_on_an_unknown_claim_alone() {
    let findings = synth_reconcile(
        &borrowed(&tiny_data(true)),
        &tiny_contract(true, Some("A-9")),
        &tiny_requirements(None),
    );
    assert_eq!(findings_of(&findings, is_unknown_claim).len(), 1);
    assert_eq!(
        non_authority(&findings).len(),
        1,
        "one class only: {findings:?}"
    );
}

#[test]
fn the_reconciliation_fires_on_double_ownership_alone() {
    let contract = vec![
        ContractField {
            tier: "v1",
            key: "occ",
            read_by: "x",
            satisfies: Some("A-1"),
        },
        ContractField {
            tier: "v1",
            key: "f",
            read_by: "x",
            satisfies: Some("A-1"),
        },
    ];
    let findings = synth_reconcile(
        &borrowed(&tiny_data(false)),
        &contract,
        &tiny_requirements(Some("occ")),
    );
    assert_eq!(findings_of(&findings, is_double_owner).len(), 1);
    assert_eq!(
        non_authority(&findings).len(),
        1,
        "one class only: {findings:?}"
    );
}

// ---------------------------------------------------------------------------
// The $003C,x correction, recomputable in one line
// ---------------------------------------------------------------------------

/// P5c17's correction to v3 limitation 5: v1's `occ` **is** the seven raw bytes of
/// `$003C,x`, so the claim "inside the band this byte is collinear with the slot
/// number" is recomputable from the golden alone. Bit 7 of slots 0, 2, 3 is set on
/// all 2373 frames; bit 7 of slots 1, 4, 5, 6 is clear on all 2373.
///
/// Proves: the collinearity is a property of the pinned golden, so the correction
/// is not a reading somebody has to trust. Does not prove anything about dispatch:
/// bit 7 is one necessary condition of the scan gate passing, the handler selector
/// is still unsampled, R-MOVE-2 stays unnamed, and `Game::tick()` gains nothing.
#[test]
fn occ_bit7_is_collinear_with_the_slot_number() {
    let band = &live().band2;
    let per_slot = bit_frames_by_slot(band, |row| row.occ, SCAN_GATE_BIT);
    assert_eq!(per_slot.len(), 7);
    assert!(band.len() >= 2000);
    for (slot, expected) in per_slot.iter().enumerate() {
        let want = if matches!(slot, 0 | 2 | 3) {
            (band.len(), 0)
        } else {
            (0, band.len())
        };
        assert_eq!(
            *expected, want,
            "slot {slot} bit 7 must follow the slot number"
        );
    }
    let never_set: Vec<usize> = per_slot
        .iter()
        .enumerate()
        .filter(|(_, (set, _))| *set != 0 && *set != band.len())
        .map(|(slot, _)| slot)
        .collect();
    assert_eq!(
        never_set,
        Vec::<usize>::new(),
        "no slot is partly collinear"
    );
}

// ---------------------------------------------------------------------------
// Station calibres: the P5b50 interval reading rules, fixed not guessed
// ---------------------------------------------------------------------------

/// One synthetic station reading, so the calibre class tests never have to edit
/// a published number to prove they have teeth.
fn calibre(
    station: &'static str,
    rti_excluded: bool,
    frames: usize,
    gaps: &'static [(u64, usize)],
) -> TickAxisCalibre {
    TickAxisCalibre {
        station,
        rti_excluded,
        frames,
        gaps,
    }
}

/// Four ticks, three intervals.
const SYNTH_A_GAPS: &[(u64, usize)] = &[(1, 2), (3, 1)];
/// The same four ticks read one frame later at the other station: one interval
/// moved from 1 to 2, which is what one frame-boundary split does.
const SYNTH_B_GAPS: &[(u64, usize)] = &[(1, 1), (2, 1), (3, 1)];
/// The hand-written answer for the pair above: `B - A`.
const SYNTH_DELTA: &[(u64, i64)] = &[(1, -1), (2, 1)];

fn synth_pair() -> Vec<TickAxisCalibre> {
    vec![
        calibre("alpha site", true, 4, SYNTH_A_GAPS),
        calibre("beta site", true, 4, SYNTH_B_GAPS),
    ]
}

fn calibre_tags(findings: &[AxisFinding]) -> Vec<String> {
    findings.iter().map(AxisFinding::describe).collect()
}

/// P5b50 settled the disagreement between the two published interval histograms:
/// same 787 ticks, different observation stations, frame attribution off by at
/// most one. Pinned here as the *relationship*, not as a recomputation: this
/// crate cannot derive either table (P5c17's limit, which P5b50 s10 restates).
///
/// Proves: both calibres state a station and an rti status, both account for
/// 787 ticks internally, both select the same number of ticks, and their tables
/// are **not** equal (so "the station matters" is a measured difference, not a
/// slogan). Does not prove the tick rhythm, which station is "the right one", or
/// anything about the golden: both rows are citations.
#[test]
fn the_two_stations_count_the_same_ticks_and_differ_only_by_attribution() {
    assert!(
        TICK_AXIS_CALIBRES.len() >= 2,
        "one calibre alone cannot express an attribution difference"
    );
    for row in TICK_AXIS_CALIBRES {
        assert!(
            row.rti_excluded,
            "{}: a raw arrival count is not a tick count (the jump site's is 790, three of \
             which are one tick counted twice)",
            row.station
        );
        assert_eq!(
            row.frames, TICK_AXIS_AUTHORITY_FRAMES,
            "{} must select the same 787 ticks",
            row.station
        );
        let named: usize = row.gaps.iter().map(|(_, count)| count).sum();
        assert_eq!(
            named + 1,
            row.frames,
            "{}: gap table accounts for count - 1",
            row.station
        );
    }
    assert_ne!(
        TICK_AXIS_CALIBRES[0].gaps, TICK_AXIS_CALIBRES[1].gaps,
        "both stations publish the same table now: either a correction merged them or the \
         station qualifier is decoration"
    );
    // The registry rows are the published numbers, not somebody's paraphrase.
    assert_eq!(TICK_AXIS_CALIBRES[0].gaps, TICK_AXIS_AUTHORITY_GAPS);
    assert_eq!(TICK_AXIS_CALIBRES[1].gaps, TICK_AXIS_JUMP_GAPS);
    assert_eq!(TICK_AXIS_JUMP_FRAMES, TICK_AXIS_AUTHORITY_FRAMES);
    assert!(
        calibre_findings(
            TICK_AXIS_CALIBRES,
            TICK_AXIS_STATION_GAP_DELTA,
            TICK_AXIS_SPLIT_TICKS
        )
        .is_empty(),
        "live station calibres are not self-consistent"
    );
}

/// The delta between the two published tables, pinned **with its direction**.
/// The two forensic batches write this difference in opposite signs, so a
/// directionless pin would let a sign flip pass as an edit.
///
/// Proves: registered tables give exactly `{1:-1, 2:+2, 3:-1}` for jump-minus-entry
/// and the exact negation the other way, and that the moved intervals are exactly
/// `2 x` the published number of frame-boundary-split ticks. Does not prove the
/// split-tick count itself (that needs the per-tick table, which lives in the
/// forensic line) and does not recompute a single frame number.
#[test]
fn the_published_station_delta_is_pinned_with_its_direction() {
    let entry = &TICK_AXIS_CALIBRES[0];
    let jump = &TICK_AXIS_CALIBRES[1];
    let forward = station_gap_delta(jump.gaps, entry.gaps);
    assert_eq!(
        forward,
        TICK_AXIS_STATION_GAP_DELTA.to_vec(),
        "jump-site minus entry-site must stay exactly the published delta"
    );
    let back = station_gap_delta(entry.gaps, jump.gaps);
    let negated: Vec<(u64, i64)> = forward.iter().map(|(gap, d)| (*gap, -d)).collect();
    assert_eq!(
        back, negated,
        "the reverse reading must be the exact negation"
    );
    assert!(
        !forward.is_empty(),
        "an empty delta means the two tables merged: this test would be a tautology"
    );
    let moves: i64 = forward.iter().map(|(_, d)| d.abs()).sum();
    assert_eq!(
        moves,
        i64::try_from(2 * TICK_AXIS_SPLIT_TICKS).expect("small"),
        "each tick a frame boundary cuts rewrites exactly two intervals"
    );
}

/// P5b50 s10's two qualifiers, as a registration witness rather than prose: every
/// interval claim in this crate carries a station name and an explicit rti status,
/// and there are at least two of them to compare.
///
/// Proves: no interval reading can be added silently unlabelled, and two rows
/// cannot share one label. Does not prove a label is *accurate* — matching a
/// station name to a real observation point is the forensic line's business.
#[test]
fn every_interval_calibre_names_its_station_and_rti_status() {
    assert!(TICK_AXIS_CALIBRES.len() >= 2);
    let mut labels: Vec<&str> = TICK_AXIS_CALIBRES.iter().map(|row| row.station).collect();
    for row in TICK_AXIS_CALIBRES {
        assert!(
            !row.station.trim().is_empty(),
            "calibre at index {} has no station label",
            labels.len()
        );
    }
    labels.sort_unstable();
    let unique = labels.len();
    labels.dedup();
    assert_eq!(
        labels.len(),
        unique,
        "two calibres share one station label: the qualifier distinguishes nothing"
    );
    for row in TICK_AXIS_CALIBRES {
        assert!(
            row.gaps.windows(2).all(|pair| pair[0].0 < pair[1].0)
                && row.gaps.iter().all(|(_, count)| *count > 0),
            "{}: published tables are increasing and non-zero",
            row.station
        );
    }
}

/// The steady-state band this whole file measures is deliberately above the
/// boot/title prefix, where the tick counter does not advance at all.
///
/// Proves: every band constant in this file starts strictly above the last frame
/// of that prefix, so no witness here can be quietly fed boot-prefix ticks.
/// Does not prove what happens inside the prefix, nor that 3227 is the earliest
/// safe frame — only that it is above the published prefix end.
#[test]
fn the_axis_band_sits_above_the_boot_prefix() {
    // Checked against the frames actually measured, not only against the band
    // constants: a band whose first row drifted would otherwise still pass.
    let first_measured = live().band2.first().expect("the band holds rows").frame;
    let first_open = live()
        .open2
        .first()
        .expect("the open band holds rows")
        .frame;
    assert_eq!(first_measured, AXIS_BAND.0);
    assert_eq!(first_open, AXIS_OPEN_BAND_FROM);
    assert!(
        TICK_AXIS_BOOT_PREFIX_LAST_FRAME < first_measured,
        "boot prefix ends at frame {TICK_AXIS_BOOT_PREFIX_LAST_FRAME}, inside the measured band"
    );
    assert!(TICK_AXIS_BOOT_PREFIX_LAST_FRAME < first_open);
    let allowed = i64::try_from(2 * TICK_AXIS_SPLIT_TICKS).expect("small");
    assert!(
        allowed > 0,
        "a zero split count makes the tie check a vacuous zero"
    );
}

/// The calibre block is wired into the aggregate, not merely callable: hand the
/// aggregate a clean contract and a broken station pair and the station finding
/// has to come out of it. Without this leg, deleting the wiring line would keep
/// every other test green, which is exactly the dead-wire shape.
#[test]
fn the_aggregate_reports_a_station_calibre_problem() {
    let mut broken = synth_pair();
    broken[1].gaps = SYNTH_A_GAPS; // both stations reading one table
    let findings = reconcile_axis_reads(&[], &[], &[], &broken, SYNTH_DELTA, 1);
    let fired = calibre_tags(&findings);
    assert!(
        fired
            .iter()
            .any(|text| text.contains("same interval table")),
        "the aggregate swallowed the station problem: {fired:?}"
    );
}

/// Class isolation, one class at a time, on synthetic stations: a histogram that
/// moves on one station only fires the delta class.
#[test]
fn a_lone_station_histogram_move_fires_the_delta_class() {
    let findings = calibre_findings(&synth_pair(), &[(1, -1), (2, 2)], 1);
    let fired = calibre_tags(&findings);
    assert_eq!(
        fired.len(),
        1,
        "expected exactly the delta class: {fired:?}"
    );
    assert!(findings
        .iter()
        .all(|f| matches!(f, AxisFinding::StationGapDeltaDiffers { .. })));
}

/// The two stations publishing one merged table fires the identical class (and
/// nothing else, once the expected delta and split count are set to match).
#[test]
fn a_merged_station_table_fires_the_identical_class() {
    let merged = vec![
        calibre("alpha site", true, 4, SYNTH_A_GAPS),
        calibre("beta site", true, 4, SYNTH_A_GAPS),
    ];
    let findings = calibre_findings(&merged, &[], 0);
    let fired = calibre_tags(&findings);
    assert_eq!(
        fired.len(),
        1,
        "expected only the identical class: {fired:?}"
    );
    assert!(findings
        .iter()
        .all(|f| matches!(f, AxisFinding::StationsReadIdentically { .. })));
}

/// An unlabelled station is the exact thing P5b50 s10 forbids.
#[test]
fn a_blank_station_label_fires_the_unlabelled_class() {
    let mut pair = synth_pair();
    pair[0].station = "   ";
    let findings = calibre_findings(&pair, SYNTH_DELTA, 1);
    let fired = calibre_tags(&findings);
    assert_eq!(
        fired.len(),
        1,
        "expected only the unlabelled class: {fired:?}"
    );
    assert!(findings
        .iter()
        .all(|f| matches!(f, AxisFinding::CalibreUnlabelled { .. })));
}

/// Both stations counted one tick higher: internally unsound, yet equal to each
/// other, so only the per-calibre count class may fire.
#[test]
fn a_station_count_slip_fires_the_count_class_alone() {
    let mut pair = synth_pair();
    for row in &mut pair {
        row.frames += 1;
    }
    let findings = calibre_findings(&pair, SYNTH_DELTA, 1);
    let fired = calibre_tags(&findings);
    assert_eq!(fired.len(), 2, "one finding per station: {fired:?}");
    assert!(findings
        .iter()
        .all(|f| matches!(f, AxisFinding::CalibreGapCountInconsistent { .. })));
}

/// The split-tick tie is a real arithmetic tie, not a comment: claim one cut tick
/// and the four moved intervals stop adding up.
#[test]
fn a_split_tick_count_slip_fires_the_tie_class_alone() {
    let findings = calibre_findings(&synth_pair(), SYNTH_DELTA, 3);
    let fired = calibre_tags(&findings);
    assert_eq!(fired.len(), 1, "expected only the tie class: {fired:?}");
    assert!(findings
        .iter()
        .all(|f| matches!(f, AxisFinding::SplitTickTieBroken { .. })));
}

/// A one-row registry would make every cross-station check silently vacuous, so
/// it has to be a finding rather than an empty list.
#[test]
fn a_one_row_registry_fires_the_short_registry_class() {
    let findings = calibre_findings(&synth_pair()[..1], SYNTH_DELTA, 1);
    let fired = calibre_tags(&findings);
    assert_eq!(
        fired.len(),
        1,
        "expected only the registry class: {fired:?}"
    );
    assert!(findings
        .iter()
        .all(|f| matches!(f, AxisFinding::CalibreRegistryTooShort { .. })));
}

// ---------------------------------------------------------------------------
// Permanent vacuity self-check for every counter in this file
// ---------------------------------------------------------------------------

/// The anti-vacuity witness for the whole file: on four hand-built rows whose
/// answers were written down by hand before the code ran, every counter has to
/// produce exactly the hand answer — including the two counters whose live answers
/// differ by design (`any` slot: 3, `all seven`: 1) and the reconciliation over a
/// self-consistent synthetic world, which must stay silent. A counter that
/// silently returned nothing, or a reconcile that always returned empty, dies here
/// rather than making every live assertion above unfalsifiable.
#[test]
fn the_clean_synthetic_axis_readings_are_silent() {
    let row = |frame: u64, mflg: u8, sflg: u8, beat: u8, pad0: u8, x: u8, mev: Option<&str>| {
        double_dragon_ii::golden_audit::AxisRow {
            frame,
            occ: [0; 7],
            mflg: [mflg; 7],
            sflg: [sflg; 7],
            beat: [beat; 7],
            pad0,
            coords: [[x; 7]; 4],
            mev: mev.map(str::to_string),
        }
    };
    let mut rows = vec![
        row(0, 0x10, 0x00, 1, 0x00, 0, None),
        row(1, 0x00, 0x20, 1, 0x10, 1, Some("K0:0000")),
        row(2, 0x10, 0x20, 2, 0x10, 1, Some("T0:X+0000:5")),
        row(4, 0x10, 0x00, 2, 0x00, 1, Some("")),
    ];
    // Two rows must differ in *how many* slots carry the bit, otherwise "any slot"
    // and "all seven slots" could be the same counter and the distinction below
    // would be unfalsifiable.
    rows[0].mflg[1..].fill(0x00); // frame 0: slot 0 only -> any, not all
    rows[2].mflg[2..].fill(0x00); // frame 2: two slots   -> any, not all
                                  // frame 4 keeps all seven -> any and all.

    let any = frames_any_slot_set(&rows, |r| r.mflg(), PAD_FLIP_BIT);
    assert_eq!(any, vec![0, 2, 4], "any-slot counter, in frame numbers");
    assert_eq!(any.len(), 3, "the probe must pick a minority of its rows");
    let all = frames_all_slots_set(&rows, |r| r.mflg(), PAD_FLIP_BIT);
    assert_eq!(
        all,
        vec![4],
        "all-seven counter must not collapse into any-slot"
    );
    assert_eq!(changed_frames(&rows, |r| r.beat()), vec![2]);
    assert_eq!(frozen_coordinate_frames(&rows), vec![2, 4]);
    assert_eq!(
        mev_frames(&rows, false),
        vec![1, 2],
        "an empty stream is not a sample"
    );
    assert_eq!(mev_frames(&rows, true), vec![1]);
    assert_eq!(pad_bit_frames(&rows, PAD_FLIP_BIT), vec![1, 2]);
    assert_eq!(pad_bit_edges(&rows, PAD_FLIP_BIT), (vec![1], vec![4]));
    // The run split needs a gap next to a run, which the probe's own frames do
    // not offer, so feed both branches directly.
    assert_eq!(
        runs_of_consecutive_frames(&[1, 2, 4]),
        vec![(1, 2), (4, 1)],
        "runs must split at a gap and keep a length"
    );
    assert_eq!(gap_histogram(&[0, 2, 4]), gaps(&[(2, 2)]));
    assert_eq!(gap_histogram(&[1, 2, 4]), gaps(&[(1, 1), (2, 1)]));
    let per_slot = bit_frames_by_slot(&rows, |r| r.mflg(), PAD_FLIP_BIT);
    assert_eq!(per_slot[0], (3, 1));
    assert_eq!(per_slot[1], (2, 2), "slot 1 is set on two of the four rows");
    assert_eq!(per_slot[2], (1, 3));
    // A v2-shaped row set (no mev field at all) measures nothing rather than
    // inventing a stream: that is why the mev witnesses pin a v3 count.
    let no_streams: Vec<double_dragon_ii::golden_audit::AxisRow> = rows
        .iter()
        .map(|r| double_dragon_ii::golden_audit::AxisRow { mev: None, ..*r })
        .collect();
    assert_eq!(mev_frames(&no_streams, false), Vec::<u64>::new());

    // The station helpers get the same treatment: hand-built pair, hand-written
    // answers. Without this the whole calibre block could be a no-op that reports
    // "consistent" forever.
    assert_eq!(
        station_gap_delta(SYNTH_B_GAPS, SYNTH_A_GAPS),
        SYNTH_DELTA.to_vec(),
        "the delta helper must produce the hand-written difference, not an empty table"
    );
    assert_eq!(station_gap_delta(SYNTH_A_GAPS, SYNTH_A_GAPS), Vec::new());
    assert_eq!(station_gap_delta(&[], &[]), Vec::new());
    assert!(
        calibre_findings(&synth_pair(), SYNTH_DELTA, 1).is_empty(),
        "a self-consistent synthetic station pair must stay silent"
    );

    let contract = tiny_contract(true, None);
    let requirements = tiny_requirements(None);
    let data = tiny_data(true);
    let findings = synth_reconcile(&borrowed(&data), &contract, &requirements);
    assert_eq!(
        non_authority(&findings),
        Vec::<String>::new(),
        "a consistent synthetic world must stay silent: {:?}",
        findings
    );
}

/// Descriptions of the findings that are not about the authority transcription
/// numbers. The synthetic cases isolate one reconciliation class each, and the
/// authority has its own witness, so a citation slip in a published number must
/// not be what makes a class-isolation assertion fail: that would let a real
/// reconciliation class hide behind an unrelated red.
fn non_authority(findings: &[AxisFinding]) -> Vec<String> {
    findings
        .iter()
        .filter(|finding| !is_authority(finding))
        .map(AxisFinding::describe)
        .collect()
}

/// P5c40 — the bit P5b92 poked has **no samples** on this band outside the rows
/// the machine starts in.
///
/// The forensic line's bit-5 result is L3: a single-variable flip at
/// `ph$0805A`, both directions, on `tape_fuzz_long` and `tape_advL4`. Neither tape
/// has a golden here, so before accepting "we cannot check that" as an excuse this
/// file measures the one band it does have: over 6,000 frames x 7 slots of the v2
/// golden the frame-end `$003C,x` byte takes exactly four values, bit 5 is set on
/// 28 samples, and all 28 fall in the four rows f0..f3 where **every** sampled byte
/// of the row — all seven slots, `mflg`, `sflg`, `beat`, `st`, and `mode` — reads
/// 0xFF, which is the value the emulated RAM resets to and not a value the original
/// program wrote. Inside [`AXIS_BAND`] the count is zero. The v3 file gives the
/// same reading, which is a second reader over the same machine rather than a
/// second machine.
///
/// What this does **not** prove, and the reason it cannot refute anything:
///   * it samples at **frame end**, after `frame()` returns, while the forensic
///     reading is taken at the gate instruction inside the frame — a bit set
///     briefly in between is invisible here. This is the same calibre caveat
///     [`occ_bit7_is_collinear_with_the_slot_number`] carries for `pad`, and it is
///     why the reading is quoted as "no samples on this band", never as "bit 5 is
///     never set";
///   * nothing about bit 5's meaning, writer, or behaviour on the two tapes the
///     experiment ran on (`tests/intervention_audit.rs` section 8 files those
///     readings as citations, and refuses to promote them);
///   * nothing about bit 7, which the neighbouring test pins, nor about any other
///     field of this byte: the four-value domain is `occ` alone.
#[test]
fn occ_bit5_never_leaves_the_reset_rows() {
    let reading = bit_domain(&live().v2.rows, |row| row.occ, SCAN_GATE_BIT5, AXIS_BAND);
    assert_eq!(
        reading.values,
        vec![0x00, 0x80, 0x81, 0xff],
        "the whole byte domain of $003C,x on this band"
    );
    assert_eq!(reading.set_samples, 28, "bit-5 samples over 6000 frames");
    assert_eq!(
        reading.set_frames,
        vec![0, 1, 2, 3],
        "the frames carrying them"
    );
    assert_eq!(
        reading.set_frames, reading.fill_frames,
        "bit 5 appears exactly on the rows where every slot reads 0xFF, so there is \
         no frame where bit 5 is a value the program chose"
    );
    assert_eq!(reading.set_in_band, 0, "zero bit-5 samples inside the band");
    // Second reader: the v3 file, same machine, different field set.
    let again = bit_domain(&live().v3.rows, |row| row.occ, SCAN_GATE_BIT5, AXIS_BAND);
    assert_eq!(reading, again, "v2 and v3 must agree on $003C,x");
    // And the bit this band *does* carry, so the reading above cannot be quietly
    // re-pointed at another bit: bit 7 has samples inside the band, bit 5 has none.
    let bit7 = bit_domain(&live().v2.rows, |row| row.occ, SCAN_GATE_BIT, AXIS_BAND);
    assert!(bit7.set_in_band > 1_000, "bit 7 must stay measurable here");
    assert_eq!(bit7.values, reading.values, "same byte, same domain");
}

/// Shorthand for one pinned frame-end change.
fn tr(frame: u64, from: u8, to: u8) -> ByteTransition {
    ByteTransition { frame, from, to }
}

/// P5c42 — the byte that carries the gate bit is written **once and then left
/// alone** on the one tape this crate has a golden for. The whole seven-slot ledger
/// is nine changes: seven of them are f4 (the 0xFF the emulated RAM starts in going
/// to 0x00, the page fill the program itself performs) and the other two are the
/// byte going occupied, once each, at f20 (slot 2) and f3209 (slot 0). Inside
/// [`AXIS_BAND`] the count is zero on every slot: during play the scan-gate byte is
/// **static** state, not per-frame state.
///
/// Why that deserves a register of its own: [`bit_domain`] above answers "four
/// values", which a per-frame-rewritten byte would answer just as well. The ledger
/// is also the frame-end half of a cross-channel agreement — the forensic line's
/// writer ledger for the same bytes (P5b94 §1-§3) publishes the same shape from the
/// machine side: 26 active writer stations over the field, but slot 0's byte written
/// exactly once (`ph$19609`, `player_spawn_init_95ad`) and then no write until the
/// tape ends, plus one idempotent station re-storing 0x81 over 0x81 several hundred
/// times. The two channels are counted differently (theirs counts bus writes, this
/// one compares frame-end snapshots), so the agreement is a **cross-check, not a
/// proof**: a byte written and rewritten inside one frame leaves no trace here, and
/// no writer station is named by anything this file computes.
///
/// What follows from the reading, and what does not:
///   * a domain model that refreshes a per-slot gate/block flag every frame is
///     modelling a writer that this tape does not have;
///   * "occupied" is never cleared on this tape: apart from the f4 initialisation no
///     change takes bit 7 from 1 to 0, which is the frame-end form of P5b94 §3's
///     "no writer, rather than someone cleared it";
///   * the byte's domain here is `{0x00, 0x80, 0x81, 0xff}` — the bare 0x01 and the
///     0xA0 recorded on the forensic bands never appear. Those last two assertions
///     are **guards on the golden, not teeth on the code**: the pinned domain
///     already implies them, so a mutation that blinds them stays green, and the
///     P5c42 battery files that cell as declared no-teeth instead of counting it;
///   * nothing about *why* the byte holds what it holds, no writer, and no bit-5 or
///     bit-0 condition. `Game::tick()` gains nothing here, and R-MOVE-2/R-MOVE-3
///     stay unnamed.
#[test]
fn the_scan_gate_byte_is_written_once_and_never_touched_in_band() {
    let reading = byte_transitions(&live().v2.rows, |row| row.occ, AXIS_BAND);
    assert_eq!(
        reading.first,
        [0xff; AXIS_SLOTS],
        "the ledger starts on the reset fill, which is why the f4 row counts as a          change and not as an initial value"
    );
    let want: Vec<Vec<ByteTransition>> = vec![
        vec![tr(4, 0xff, 0x00), tr(3_209, 0x00, 0x80)],
        vec![tr(4, 0xff, 0x00)],
        vec![tr(4, 0xff, 0x00), tr(20, 0x00, 0x80), tr(3_209, 0x80, 0x81)],
        vec![tr(4, 0xff, 0x00), tr(3_209, 0x00, 0x81)],
        vec![tr(4, 0xff, 0x00)],
        vec![tr(4, 0xff, 0x00)],
        vec![tr(4, 0xff, 0x00)],
    ];
    assert_eq!(reading.changes, want, "the whole per-slot change ledger");
    assert_eq!(
        reading.in_band, 0,
        "the gate byte is static through the band this crate's model is          differentially tested against"
    );
    // "Occupied is never cleared": the only bit-7 falling edge on the tape is the
    // f4 page fill, which is the emulator's RAM losing its 0xFF, not a decision.
    let cleared: Vec<&ByteTransition> = reading
        .changes
        .iter()
        .flatten()
        .filter(|change| {
            change.frame != 4 && change.from & SCAN_GATE_BIT != 0 && change.to & SCAN_GATE_BIT == 0
        })
        .collect();
    assert!(
        cleared.is_empty(),
        "a cleared gate bit would be a different story: {cleared:?}"
    );
    // Second reader: the v3 file is the same machine recorded with a wider field
    // set, so it has to carry the same ledger.
    let again = byte_transitions(&live().v3.rows, |row| row.occ, AXIS_BAND);
    assert_eq!(reading, again, "v2 and v3 must agree on the $003C,x ledger");
    // The domain, taken from the neighbouring reader so the two cannot drift apart.
    let domain = bit_domain(&live().v2.rows, |row| row.occ, SCAN_GATE_BIT, AXIS_BAND);
    assert_eq!(
        domain.values,
        vec![0x00, 0x80, 0x81, 0xff],
        "four values over 6,000 frames x 7 slots"
    );
    // Declared no-teeth (P5c42 battery T5): the forensic bands recorded 0x01 and
    // 0xA0 for this field, this tape never does. Both follow from the line above,
    // so these two assertions guard the golden, and blinding them is not a caught
    // mutation.
    assert!(
        !domain.values.contains(&0x01),
        "bit 0 on its own never appears on this tape"
    );
    assert!(
        !domain.values.contains(&0xa0),
        "the set-and-stay byte the forensic bands recorded never appears here"
    );
}

/// The chain station and the scan ring are **two stations that can be apart**, and
/// the `7 x` product in the authority leg belongs to the ring side. Four facts, so
/// the paraphrase "the chain drives the slot scan" cannot come back by editing prose
/// instead of data: every published counterexample row still multiplies out on the
/// scan side, every one still carries a **zero** chain counter (so the chain side's
/// own product *fails* — that failure is the actual point of the row), the register
/// still covers more than one band, and no scan-gate row splits a routing alias from
/// the body it jumps into across the kernel bipartition.
///
/// Proves: two published counters that agree on the authority band disagree on three
/// other windows — `ring 115` against `chain 0` (P5b137 §2, sha `6cfd30db`, windows
/// and boot counts carried in each row). Does **not** prove what drives the ring:
/// P5b138 §2 (sha `50365809`) shows both regimes enter the ring from the same call
/// site and attributes the title segment to the tick head being absent, and this
/// crate measured neither claim. It also proves nothing about a tick rhythm, and
/// nothing about the golden — every number here is a transcription.
#[test]
fn the_scan_ring_and_the_chain_station_are_two_stations_that_decouple() {
    assert!(
        station_decouple_findings().is_empty(),
        "station registers drifted: {:?}",
        station_decouple_findings()
    );
    assert!(
        TICK_AXIS_RING_WITHOUT_CHAIN.len() >= 2,
        "one window alone is an artefact: the counterexample needs the band count the batch published"
    );
    let mut bands: Vec<&str> = TICK_AXIS_RING_WITHOUT_CHAIN
        .iter()
        .map(|r| r.band)
        .collect();
    bands.sort_unstable();
    bands.dedup();
    assert_eq!(
        bands.len(),
        TICK_AXIS_RING_WITHOUT_CHAIN.len(),
        "two rows carry the same band and window label: one of them is a duplicate, not a second band"
    );
    for row in TICK_AXIS_RING_WITHOUT_CHAIN {
        assert!(
            row.ring_laps > 0 && row.slot_reads > 0,
            "{}: an all-zero row publishes no counterexample",
            row.band
        );
        assert_eq!(
            row.slot_reads,
            row.ring_laps * AXIS_SLOTS,
            "{}: the scan side's own identity broke, so this row is no longer a scan ring",
            row.band
        );
        assert_eq!(
            row.chain_entries, 0,
            "{}: the chain counter moved off zero, which deletes the counterexample",
            row.band
        );
        assert_ne!(
            row.chain_entries * AXIS_SLOTS,
            row.slot_reads,
            "{}: the chain side's product has to fail here — that is why the authority's 7 x \
             tie is a scan-side identity and not a driver witness",
            row.band
        );
        assert!(
            row.window_declared_in_band_label(),
            "{}: a count without its window and boot count is a different object",
            row.band
        );
    }
    // The alias register stays inside the routing byte's low seven bits, and stays
    // registered: an empty list would silently retire the trip-wire.
    assert!(
        !VECTOR_TABLE_ALIASES.is_empty(),
        "the alias register went empty: the bipartition check no longer checks anything"
    );
    for (alias, target) in VECTOR_TABLE_ALIASES {
        assert!(
            *alias < 128 && *target < 128,
            "alias pair ({alias}, {target}) is outside the seven-bit index space"
        );
        assert_ne!(
            alias, target,
            "an alias of itself states nothing about the routing table"
        );
    }
}

/// What it takes to un-say a contested row, published as a state rather than as a plan.
///
/// The three rows came from an instrument their own line put under challenge on
/// 2026-12-18 (P5b140 §1: the p137 family's `cpu.compiled` hooks are adopted as "the
/// original" by the next boot, so a station counter can go silent after a reset — and a
/// silent counter is exactly what `chain_entries: 0` looks like). That challenge was
/// answered the same day by a repair fork plus a re-run of all three windows (their P5b141
/// §1/§2), so [`RING_ROW_CONTEST`] is withdrawn and every row says
/// [`MachineStatus::Reverified`]. Five teeth keep the withdrawal from being a mood:
///
/// - withdrawal and row flip are one state: no row is still `Contested`, and no challenge
///   may be registered while the rows claim to be clean — both directions are also
///   [`station_decouple_findings`] arms, so a half-change cannot pass either leg;
/// - every clearing citation names a **landed** file at full sha length, because twice
///   that day a prose sha did not match the file or commit it described (a batch quoting
///   `9dd22efe…` for a file whose own checksums line says `9644b113…`, and a section
///   header naming a commit that is not on `main`);
/// - clearing does not erase provenance: each row still cites where the numbers were read
///   from (P5b137 §2, sha prefix `6cfd30db`) **and** the run that cleared it, so a row can
///   be re-cut if that run is itself challenged later;
/// - each clearing citation says something about the boot count of the run it points at —
///   the published number, or that it is not published there — since crossing a reset is
///   exactly what the challenge was about;
/// - each row label still carries its window and its boot count, the discipline that made
///   the challenge answerable in the first place (P5c74's prefix lesson, applied to a row).
///
/// Proves nothing about the numbers themselves: this crate ran no tape, and the answering
/// instrument is the same line's tooling rather than an independent one — what is held
/// here is a citation. The numbers did not move between the challenged run and the clean
/// re-run (115 laps / 805 reads / chain 0 in both), which is why the register was
/// corrected in place instead of deleted. Re-running a multi-boot window with **another**
/// hook tool puts these rows back under the original challenge: register it and flip the
/// rows in the same change. `R-MOVE-2`/`R-MOVE-3` stay unnamed and `Game::tick()` gains
/// nothing.
#[test]
fn a_cleared_row_cites_a_landed_run_and_keeps_its_provenance() {
    assert!(
        RING_ROW_CONTEST.is_none(),
        "a challenge is registered while the rows below claim to be clean: withdrawing the \
         challenge and flipping the rows is one change \
         (StationDecoupleFinding::RowClaimsCleanWhileInstrumentContested)"
    );
    for row in TICK_AXIS_RING_WITHOUT_CHAIN {
        let MachineStatus::Reverified(by) = row.machine else {
            panic!(
                "{}: still marked Contested with no challenge registered — answer the \
                 challenge or re-register it, do not leave a bare flag",
                row.band
            );
        };
        assert!(
            row.machine.clearing_sha().is_some(),
            "{:?}: a cleared row has to name the document that cleared it with a full \
             sha256, not a batch number or a short prefix: {:?}",
            row.band,
            by,
        );
        assert!(
            row.cites.contains("P5b137") && row.cites.contains("6cfd30db"),
            "{}: clearing a row must not erase where the numbers came from ({})",
            row.band,
            row.cites,
        );
        assert!(
            by.contains("P5b141"),
            "{}: the clearing citation does not name the run that cleared it ({:?})",
            row.band,
            by,
        );
        assert!(
            by.contains("boots"),
            "{}: the clearing citation says nothing about the boot count of the run it \
             cites ({:?}) — either name it or say it is not published there, because a \
             window that crosses a reset is a different object",
            row.band,
            by,
        );
        assert!(
            row.window_declared_in_band_label(),
            "{}: a count without its window and boot count is a different object",
            row.band
        );
    }
}

/// The physical PRG image, read once for the binary.
fn rom() -> &'static PrgImage {
    static R: OnceLock<PrgImage> = OnceLock::new();
    R.get_or_init(|| read_prg_image(default_prg_image_path()))
}

/// Their P5b143 five-band tick-upstream ledger, checked against itself.
///
/// Every number in [`TICK_UPSTREAM_RUNS`] is a transcription from their published
/// expect file, so what a green run proves is only that the transcription is *internally*
/// coherent: the four identities close on all five rows, each window label still spans
/// the frame count published for it, and every row still cites a landed file. It proves
/// nothing about the machine — this crate ran no tape, and the numbers stay theirs.
///
/// The arithmetic is worth a leg because it is what carries the two readings this crate
/// actually consumes:
///   * **arrivals are not laps.** `arrivals = ring + re-entry` closes exactly because
///     their §8's two NMI-RTI re-entries are counted once more at the station than in the
///     ring. That is only a station-semantics statement (the hook was reached twice; the
///     ring lapped once) and never "the chain ran twice".
///   * **increments are not ticks.** `writes = 2 x tickinc + boot + load loop` closes,
///     and on the boss row the load-loop share is 1294 of 1295 writes with `tickinc` at
///     zero. So the qualifier on "`$04A5` is a logical tick counter" is arithmetic here,
///     not a hedge: inside a load window the counter moves and no tick happens.
#[test]
fn the_published_tick_upstream_ledgers_add_up() {
    assert_eq!(
        TICK_UPSTREAM_RUNS.len(),
        5,
        "their expect file is five bands wide"
    );
    // Only this leg's arms (see [`TickUpstreamArm`]): the ledger and roster transcription.
    // The byte arms belong to the leg below and the attribution arms to the one after it,
    // so a ledger edit cannot borrow their red and a red here always names its own kind of
    // trouble.
    let findings = tick_upstream_findings();
    let ledger: Vec<&TickUpstreamFinding> = findings
        .iter()
        .filter(|f| f.arm() == TickUpstreamArm::Transcription)
        .collect();
    assert!(
        ledger.is_empty(),
        "their published ledger no longer adds up, so the transcription drifted: {ledger:?}"
    );
    for run in TICK_UPSTREAM_RUNS {
        assert_eq!(
            run.window_span(),
            Some(run.frames_published),
            "{}: window {} does not span the {} frames published for it",
            run.band_key,
            run.window,
            run.frames_published
        );
        assert_eq!(run.ring_residue(), 0, "{}: ring closure", run.band_key);
        assert_eq!(
            run.arrival_residue(),
            0,
            "{}: arrival closure",
            run.band_key
        );
        assert_eq!(run.w4a5_residue(), 0, "{}: $04A5 closure", run.band_key);
        assert_eq!(
            run.head_edge_balance(),
            0,
            "{}: head/tickinc closure",
            run.band_key
        );
    }
    // The head/tickinc difference their headline publishes (fuzzL 1816 / 1815) is
    // accounted for by their own edge-exemption column and by nothing else. Pinning which
    // row it is stops "the two columns agree" and "they differ by one" both being
    // quotable from the same table.
    let asymmetric_edges: Vec<&str> = TICK_UPSTREAM_RUNS
        .iter()
        .filter(|r| r.edge_head_only != r.edge_tickinc_only)
        .map(|r| r.band_key)
        .collect();
    // Arrival-vs-lap semantics has exactly one published witness today; if a second band
    // run reports re-entry, "a station count is an arrival count" gains a witness and this
    // pin has to move with it.
    let reentry_bands: Vec<&str> = TICK_UPSTREAM_RUNS
        .iter()
        .filter(|run| run.nmi_reentry > 0)
        .map(|run| run.band_key)
        .collect();
    assert_eq!(
        reentry_bands,
        vec!["fuzzL"],
        "arrival-vs-lap semantics is demonstrated on exactly one published band-run"
    );
    let skewed_heads: Vec<&str> = TICK_UPSTREAM_RUNS
        .iter()
        .filter(|r| r.head != r.tickinc)
        .map(|r| r.band_key)
        .collect();
    assert_eq!(
        asymmetric_edges, skewed_heads,
        "a head/tickinc difference with no published edge exemption is an unexplained count"
    );
    assert_eq!(
        skewed_heads,
        vec!["fuzzL"],
        "exactly one published row is expected to have the window-edge asymmetry"
    );
    let boss = TICK_UPSTREAM_RUNS
        .iter()
        .find(|r| r.band_key == "boss")
        .expect("boss row");
    assert_eq!(
        boss.tickinc, 0,
        "the boss window's scheduling rows are silent"
    );
    assert_eq!(
        boss.w4a5_from_load_loop, 1294,
        "the load-loop share their §6 publishes"
    );
    assert_eq!(
        boss.w4a5_writes, 1295,
        "their W4a5 count for the boss window"
    );
    assert!(
        boss.w4a5_from_load_loop * 2 > boss.w4a5_writes,
        "the load loop has to be the majority pusher for this row to say anything about \
         load windows at all"
    );
    // A-1's own note spelled the load-loop writer `$F436`; their roster has no fourth
    // station. The reconciliation is that the label is inside the instruction's span.
    let inc_writers: Vec<&str> = TICK_COUNTER_WRITERS
        .iter()
        .filter(|w| w.instr == "INC $04A5")
        .map(|w| w.tail_log)
        .collect();
    assert_eq!(
        inc_writers,
        vec!["$EDF2", "$F437"],
        "the observed roster holds two increments: the tickinc tail and the load-loop tail, \
         so A-1's '$F436' cannot be a third station"
    );
    assert!(
        tick_upstream_findings()
            .iter()
            .all(|f| !matches!(f, TickUpstreamFinding::LegacyWriterLabelOutsideSpan { .. })),
        "{} no longer falls inside a three-byte $04A5 increment's span, so 'same station, \
         different spelling' has stopped being the reconciliation and the A-1 note needs a \
         real answer",
        LEGACY_A1_SECOND_WRITER_LOG
    );
    // Their §7 tail for the main-loop increment is the column that has to agree with a
    // bus station; their §2 skeleton's `$EDF0` does not. Pin which one the register
    // follows, so the skeleton cannot be quietly re-promoted by paraphrase.
    let tickinc = *TICK_COUNTER_WRITERS
        .iter()
        .find(|w| w.tail_log == "$EDF2")
        .expect("tickinc writer");
    assert_eq!(tickinc.start_log, Some("$EDEF"));
    assert_eq!(tickinc.byte_len, 3);
    // Their §2 skeleton's label for the same instruction, quoted rather than paraphrased.
    const SKELETON_LABEL: &str = "$EDF0";
    let start = log_label(tickinc.start_log.unwrap_or_default()).expect("roster start");
    let tail = log_label(tickinc.tail_log).expect("roster tail");
    let skeleton = log_label(SKELETON_LABEL).expect("skeleton label");
    assert_ne!(
        skeleton, start,
        "the skeleton label and the roster start were made equal, which quietly deletes a \
         published disagreement instead of resolving it"
    );
    assert_eq!(
        u32::from(start) + u32::try_from(tickinc.byte_len).unwrap(),
        u32::from(tail),
        "the roster column has to be one instruction long: start plus bytes lands on the \
         published bus station"
    );
    assert_ne!(
        u32::from(skeleton) + u32::try_from(tickinc.byte_len).unwrap(),
        u32::from(tail),
        "the skeleton label now lands on the published station too, so both spellings are \
         being quoted as the same instruction boundary — the exact off-by-one shape their \
         p120b lesson is about"
    );
}

/// The same roster checked against the **bytes the repository carries**, which is where
/// "仅三站" stops being a sentence about somebody else's scanner.
///
/// This is a recomputation over shared bytes, not a second instrument: the crate reads
/// the same 256 KiB image the forensic line recorded. Nothing here is dynamic — a byte
/// pattern is not a decoded instruction and an instruction is not an execution. That
/// distinction is why the second half of the leg pins a **gap** rather than closing one:
/// the ROM holds `$04A5` write patterns that no band ever fired, so their roster's
/// "闭合" is a statement about five windows and this crate may not quote it as a domain.
#[test]
fn the_far_wrap_roster_and_the_writers_are_the_bytes_the_rom_holds() {
    let image = rom();
    assert_eq!(
        image.rom_md5, "b83eaf48d6047101ad604c830ba44e3a",
        "the image this leg reads is not the ROM the goldens were recorded against"
    );
    // Byte and offset arms only. The coherence arms live in the leg above; letting this
    // one answer for both would mean a ledger edit could borrow this leg's red, and then
    // "the bytes moved" and "a transcription drifted" would be the same signal.
    let all = tick_upstream_rom_findings(image);
    let byte_arms: Vec<&TickUpstreamFinding> = all
        .iter()
        .filter(|f| f.arm() == TickUpstreamArm::Bytes)
        .collect();
    assert!(
        byte_arms.is_empty(),
        "the register no longer matches the bytes the repository carries: {byte_arms:?}"
    );
    assert_eq!(
        byte_pattern_sites(image, &JSR_FAR_WRAP_BYTES),
        FAR_WRAP_CALL_SITES
            .iter()
            .map(|s| s.jsr_phys)
            .collect::<Vec<u32>>(),
        "their §1's exhaustiveness claim (three sites) no longer matches the image, so the \
         ring's driver roster is neither theirs nor the bytes' — do not quote either"
    );
    for site in FAR_WRAP_CALL_SITES {
        // `spelling_ok` (ret == jsr + 3) is deliberately **not** re-asked here: it compares
        // two labels and no byte, so it is leg A's kind of claim and it already arrives as
        // `TickUpstreamFinding::SiteSpelling`. This leg asks only label-against-byte
        // questions, so a ret label that drifts reddens exactly one leg.
        assert!(
            site.coordinate_ok(),
            "{} / ph${:05x}: the logical and physical labels no longer name the same byte",
            site.jsr_log,
            site.jsr_phys
        );
        assert_eq!(
            image.window::<3>(site.jsr_phys),
            JSR_FAR_WRAP_BYTES,
            "ph${:05x} is not the JSR the roster claims",
            site.jsr_phys
        );
    }
    let main_loop_sites: Vec<&FarWrapCallSite> = FAR_WRAP_CALL_SITES
        .iter()
        .filter(|s| s.reaches_tick_head)
        .collect();
    assert_eq!(
        main_loop_sites.len(),
        1,
        "the dichotomy that explains a silent chain station is 'on the tick-head path or \
         not'; two sites on it would blur it"
    );
    assert_eq!(main_loop_sites[0].jsr_log, "$EDC0");
    // The gap: patterns the ROM holds, stations the bands fired at.
    let (unobserved_inc, sta_sites) = tick_writer_gap_sites(image);
    assert_eq!(
        unobserved_inc,
        vec![0x1_f349],
        "the byte-pattern/inc observation gap moved: either a band now fires a third \
         increment (their roster's wording has to move with it) or the ROM image moved \
         (this crate's pin is stale) — either way 'the counter has two pushers' is now \
         the wrong sentence to quote"
    );
    assert_eq!(
        sta_sites.len(),
        5,
        "the ROM's `STA $04A5` occurrences moved; five bands never fired one, and that \
         negative reading is scoped to those bands, not to the ROM"
    );
    let observed: Vec<u32> = TICK_COUNTER_WRITERS
        .iter()
        .filter(|w| w.instr == "INC $04A5")
        .filter_map(|w| log_label(w.start_log.unwrap_or_default()))
        .map(|start| u32::from(start) + 0x1_0000)
        .collect();
    let patterns = byte_pattern_sites(image, &INC_04A5_BYTES);
    assert_eq!(
        observed.len(),
        2,
        "the observed roster must stay a strict subset of the byte patterns for the \
         two-calibre statement to hold"
    );
    assert!(
        observed.iter().all(|o| patterns.contains(o)) && patterns.len() > observed.len(),
        "the roster {observed:?} is not a strict subset of the patterns {patterns:?}: \
         roster closure and byte patterns are different classes and were merged somewhere"
    );
    assert_eq!(
        observed.len() + unobserved_inc.len(),
        byte_pattern_sites(image, &INC_04A5_BYTES).len(),
        "observed plus unobserved no longer partitions the image's increment occurrences, \
         so 'the roster is a subset of the patterns' is no longer the relation being stated"
    );
    assert_eq!(
        sta_sites,
        byte_pattern_sites(image, &STA_04A5_BYTES),
        "the gap helper's second list is no longer exactly the `STA $04A5` class: the two \
         opcode classes have been merged into one list somewhere"
    );
    assert!(
        sta_sites.iter().all(|site| !observed.contains(site)),
        "a `STA $04A5` occurrence and an observed `INC` station are the same offset, which \
         means the two opcode classes have been conflated somewhere in this register"
    );
}

/// Why a window can show a running scan ring next to a chain station reading zero, and
/// what this crate is **not** entitled to say about its own three rows.
///
/// Their roster has exactly one site on the tick-head path. The two title sites reach the
/// far wrap without passing the tick head or the increment at all (their §4, published
/// for one window by frame-set identity), so "ring runs, chain silent" is a structural
/// consequence of *which site* is driving, not a coincidence and not an instrument
/// artefact. [`RingWithoutChain::driver_sites`] carries that attribution for the three
/// rows, and the finding arms keep it from degenerating into a nameless station or into
/// the one station that would make the silence inexplicable.
///
/// Two limits this leg exists to keep in words:
///   * the attribution is **inferred** for these rows — their frame-set identity is
///     published for the boss title window, not for L06 / play_l12 / advL2 — and this
///     crate ran no tape;
///   * the `115` of these rows and the `114` of their title-loop row are different
///     objects (a lap count against a frame count, and their §4's `114` is a **frame set**
///     compared to another frame set). The sum checked below is a transcription check
///     between two documents that happens to land on the same number; it is not an
///     identity of objects and must never be quoted as reconciling the two quantities.
#[test]
fn the_ring_rows_with_a_silent_chain_station_have_a_structural_reason() {
    // This leg's arms only: the driver attribution. The per-row checks below re-ask the
    // same two questions directly, so a drift shows up whether it travels through the
    // findings list or straight through a row's fields.
    let findings = tick_upstream_findings();
    let attribution: Vec<&TickUpstreamFinding> = findings
        .iter()
        .filter(|f| f.arm() == TickUpstreamArm::Attribution)
        .collect();
    assert!(
        attribution.is_empty(),
        "the ring's driver attribution lost its structural reason: {attribution:?}"
    );
    let boss = TICK_UPSTREAM_RUNS
        .iter()
        .find(|r| r.band_key == "boss")
        .expect("boss row");
    for row in TICK_AXIS_RING_WITHOUT_CHAIN {
        assert!(
            !row.driver_sites.is_empty(),
            "{}: a row whose chain station reads zero names no driver at all, which leaves \
             the silence unexplained instead of published",
            row.band
        );
        for site in row.driver_sites.iter().copied() {
            let known = FAR_WRAP_CALL_SITES
                .iter()
                .find(|known| known.jsr_log == site)
                .unwrap_or_else(|| panic!("{}: driver {site} is not in their roster", row.band));
            assert!(
                !known.reaches_tick_head,
                "{}: driver {site} reaches the tick head, so this row now claims a running \
                 ring with a silent chain station on the very path that would fill it",
                row.band
            );
        }
        assert_eq!(
            row.ring_laps,
            boss.title_loop_frames + boss.title_one_shot,
            "{}: this row's lap count and the boss title window's lap-side columns no \
             longer transcribe the same figure — and even when they do, that is two \
             documents agreeing, never an identity of objects: their s4's 114 is a FRAME \
             count (a frame set compared with another frame set), this row's 115 is a lap \
             count, and 114 is not a lap count of anything",
            row.band
        );
        assert_ne!(
            row.ring_laps, boss.title_loop_frames,
            "{}: a lap count was set equal to a frame count somewhere",
            row.band
        );
    }
    // Coverage trip-wire: their five bands and this crate's three rows share no window,
    // so everything their §8 proves about hook re-entry is outside these rows.
    let covered: Vec<&str> = TICK_AXIS_RING_WITHOUT_CHAIN
        .iter()
        .filter(|row| {
            let label = row.window_label();
            TICK_UPSTREAM_RUNS.iter().any(|run| {
                let tape = run.tape.rsplit('/').next().unwrap_or(run.tape);
                let row_tape = row.band.split_whitespace().next().unwrap_or("");
                Some(run.window) == label && !row_tape.is_empty() && row_tape == tape
            })
        })
        .map(|row| row.band)
        .collect();
    assert_eq!(
        covered,
        Vec::<&str>::new(),
        "a row of this register now sits in a window their tick-upstream ledger also \
         publishes: good — the re-entry reading becomes quotable for it. Until then do NOT \
         write 'no hook re-entry in these windows', which is unpublished here, and note \
         their re-entry reading holds on exactly one published band-run (fuzzL, 2 cases)"
    );
    // Which band-run demonstrates the arrival-vs-lap distinction is a fact about the
    // ledger, not about these rows' attribution, so it is pinned in the transcription leg.
}

#[test]
fn the_published_starvation_windows_are_windows_and_their_two_rows_agree() {
    // This leg's arms only: the transcription and coherence of their P5b145 starvation
    // register. Byte arms (vectors, runs, roster counts, ret == jsr + 3) belong to the leg
    // below, so editing a count here reddens exactly one leg.
    let findings = starve_findings();
    let tr: Vec<&TickUpstreamFinding> = findings
        .iter()
        .filter(|f| f.arm() == TickUpstreamArm::Transcription)
        .collect();
    assert!(
        tr.is_empty(),
        "the starvation register stopped transcribing coherently: {tr:?}"
    );
    assert_eq!(
        STARVE_WINDOWS.len(),
        2,
        "their §2/§3 publishes exactly two starvation windows; a third row would make the \
         cross-band identity a multi-band claim, which is a different statement"
    );

    for row in STARVE_WINDOWS {
        // The label is the object: if `[a,b)` no longer spans the published frame count,
        // then either the window moved or the columns are prefix counts wearing a window's
        // clothing (their own p122 shape).
        let (from, to) = row.window_bounds().unwrap_or_else(|| {
            panic!(
                "{}: window label {} is not a half-open [a,b)",
                row.band_key, row.window
            )
        });
        assert_eq!(
            row.window_span(),
            Some(row.frames_published),
            "{}: window {} no longer spans its published frame count",
            row.band_key,
            row.window
        );
        assert_eq!(
            row.frame_events, row.frames_published,
            "{}: the per-frame row count no longer equals the window span, so these columns \
             are not window-scoped any more and every count in this register has to be \
             re-read as a prefix (their p122 lesson)",
            row.band_key
        );
        assert!(
            u64::try_from(row.run_frames).unwrap_or(u64::MAX) >= to,
            "{}: the harness ran {} frames, which cannot have produced a window ending at {to}",
            row.band_key,
            row.run_frames
        );
        assert_eq!(
            row.resets_in_run, 0,
            "{}: the run crossed {} reset(s), so the columns are no longer single-boot and \
             the cross-boot hook challenge reaches this row",
            row.band_key, row.resets_in_run
        );

        // The four closures, asked directly as well as through the findings list.
        assert_eq!(
            row.escape_closure(),
            0,
            "{}: not every spin left via the fast exit",
            row.band_key
        );
        assert_eq!(
            row.restore_closure(),
            0,
            "{}: the clear/restore pair stopped being one per escape, so a `4 x pla` that \
             ate one frame too many could hide in the total",
            row.band_key
        );
        assert_eq!(
            row.ec_write_closure(),
            0,
            "{}: $EC writes stopped closing against 2 x escapes + arming writes",
            row.band_key
        );
        assert_eq!(
            row.frame_closure(),
            0,
            "{}: the window-scoped check below and this closure disagree",
            row.band_key
        );

        // Every escape frame their loader batch names has to land inside the window whose
        // count it is supposed to explain. This is the one column that distinguishes a
        // window from a prefix at the level of a single event.
        assert_eq!(
            row.escape_frames.len(),
            row.escapes,
            "{}: the escape frame list no longer has one entry per escape",
            row.band_key
        );
        for frame in row.escape_frames {
            assert!(
                frame >= &from && frame < &to,
                "{}: escape at frame {frame} lies outside window {} — a count that includes                  it is a prefix count, not a window count",
                row.band_key,
                row.window
            );
        }
        // The two bands escape from the same three stations in the same order, which is the
        // set half of their §2 cross-band table.
        assert_eq!(
            row.escape_returns,
            STARVE_WINDOWS[0].escape_returns,
            "{}: the per-escape station sequence diverged between the bands; their §2/§6              publishes it as identical once frame numbers are stripped",
            row.band_key
        );

        // Their P5b146 §1 attributes every escape in both windows to stations inside the
        // fifteen-site `JSR $FCD0` roster, and only three of those stations are nonzero.
        // That is a set claim I can check against my own transcribed histogram without
        // re-measuring anything.
        let mut returns: Vec<&str> = row.escape_returns.iter().map(|(addr, _)| *addr).collect();
        returns.sort_unstable();
        assert_eq!(
            returns,
            vec!["$CD29", "$CDBA", "$E217"],
            "{}: the escape return addresses moved off the three stations their spin-upstream \
             batch leaves nonzero",
            row.band_key
        );
        assert_eq!(
            return_total(row.escape_returns),
            row.escapes,
            "{}: the return-address histogram no longer accounts for every escape, so the \
             attribution covers fewer escapes than the window counts",
            row.band_key
        );
    }

    // Cross-band identity as their §5 states it: nine chain-side columns equal, the tenth
    // (`pB7c`) deliberately excluded — and the exclusion is load-bearing, because equality
    // there would mean someone copied a row instead of reading a band.
    let (left, right) = (STARVE_WINDOWS[0], STARVE_WINDOWS[1]);
    let diff = left.cross_band_columns();
    assert_eq!(diff.len(), 9, "the cross-band column list changed shape");
    for ((name, a), (_, b)) in diff.iter().zip(right.cross_band_columns()) {
        assert_eq!(*a, b, "cross-band column {name} differs: {a} vs {b}");
    }
    assert_ne!(
        left.p_b7c_events, right.p_b7c_events,
        "the one column their §5 excludes from the cross-band identity came out equal — \
         that is a merged/copied row, not a second witness"
    );

    // Each starvation window sits inside a tick-upstream window of the **same tape**, which
    // is what lets the escape mechanism and the tick-axis counts describe one stretch of
    // tape rather than two unrelated ones.
    for row in STARVE_WINDOWS {
        let hosts: Vec<&TickUpstreamRun> = TICK_UPSTREAM_RUNS
            .iter()
            .filter(|run| row.contains_run(run))
            .collect();
        assert_eq!(
            hosts.len(),
            1,
            "{}: window {} is contained by {} tick-upstream windows of its tape, expected \
             exactly one; containment is what makes 'the same stretch of tape' checkable",
            row.band_key,
            row.window,
            hosts.len()
        );
        assert_ne!(
            row.window, hosts[0].window,
            "{}: the two registers now publish the same window label, so one of them is a \
             copy of the other",
            row.band_key
        );
    }
}

#[test]
fn the_nmi_chain_the_starvation_windows_rest_on_is_the_bytes_the_rom_holds() {
    let image = rom();
    assert_eq!(
        image.rom_md5, "b83eaf48d6047101ad604c830ba44e3a",
        "the image this leg reads is not the ROM the goldens were recorded against"
    );
    let chain = nmi_chain_rom_findings(image);
    let byte_arms: Vec<&TickUpstreamFinding> = chain
        .iter()
        .filter(|f| f.arm() == TickUpstreamArm::Bytes)
        .collect();
    assert!(
        byte_arms.is_empty(),
        "the NMI-chain register no longer matches the bytes the repository carries: {byte_arms:?}"
    );

    for (label, vector_phys, target) in NMI_CHAIN_VECTORS {
        assert_eq!(
            u16::from_le_bytes(image.window::<2>(vector_phys)),
            target,
            "the {label} vector no longer points where their §1 says"
        );
    }

    // Runs, pinned to "exactly once, at the published offset". A run that occurs twice is
    // as bad as one that moved: the offset alone would still look right.
    for (label, run, expected) in NMI_CHAIN_RUNS {
        let found = byte_pattern_sites(image, run);
        assert_eq!(
            found,
            vec![expected],
            "{label}: expected this run once at ph${expected:05x}"
        );
    }
    // Why the fast-exit run is as long as it is: its 9-byte head is **not** unique, so a
    // shorter pin would land on two places and the offset would be a coin flip. This is
    // the length-is-the-claim witness, and it is the reason this crate pins runs instead
    // of re-deriving the dispatch table (their §1 carries a bvc-direction self-correction).
    let head = &NMI_CHAIN_RUNS[2].1[..9];
    let head_sites = byte_pattern_sites(image, head);
    assert!(
        head_sites.len() >= 2 && head_sites.contains(&NMI_CHAIN_RUNS[2].2),
        "the fast exit's 9-byte head was supposed to be non-unique; if it became unique the \
         length argument above has to be rewritten rather than left claiming a hazard \
         that no longer exists: {head_sites:?}"
    );

    for (label, bytes, published) in NMI_CHAIN_ROSTERS {
        let found = byte_pattern_sites(image, bytes).len();
        assert_eq!(
            found, published,
            "{label}: byte occurrences moved off their §4 count"
        );
    }

    // The byte half of "the escape returns to its own call site": every transcribed return
    // address is three bytes past an occurrence of its family's JSR.
    for row in STARVE_WINDOWS {
        for (list, pattern) in [
            (row.escape_returns, &[0x20u8, 0xD0, 0xFC][..]),
            (row.nmi_on_returns, &[0x20, 0xAC, 0xFE][..]),
            (row.nmi_off_returns, &[0x20, 0xB8, 0xFE][..]),
        ] {
            let sites = byte_pattern_sites(image, pattern);
            for (ret_log, _) in list {
                let ret = log_label(ret_log).unwrap_or_else(|| {
                    panic!("{}: unparseable return label {ret_log}", row.band_key)
                });
                assert!(
                    sites.contains(&(u32::from(ret) - 3 + 0x1_0000)),
                    "{}: {ret_log} is not three bytes past a call byte of its family",
                    row.band_key
                );
            }
        }
    }

    // The two-calibre shape again: their decoded `$EC` roster is a strict subset of the
    // image's `sta $ec` occurrences, and the leftover is a named list, not a dispute.
    let occurrences = byte_pattern_sites(image, &STA_EC_BYTES);
    for site in EC_WRITER_SITES {
        let log = log_label(site).unwrap_or_else(|| panic!("unparseable roster site {site}"));
        assert!(
            occurrences.contains(&(u32::from(log) + 0x1_0000)),
            "roster site {site} does not sit on `sta $ec`"
        );
    }
    let gap = ec_writer_gap_sites(image);
    assert_eq!(
        occurrences.len(),
        EC_WRITER_SITES.len() + gap.len(),
        "the roster plus the gap no longer accounts for every occurrence of the byte class"
    );
    assert_eq!(
        gap,
        vec![0x4_5e6, 0x1_f427, 0x1_ffce],
        "the byte-class-versus-decoded-roster gap moved: either their scan grew (the roster \
         is then the thing to re-read) or the image moved (this pin is stale). This is NOT a \
         count-versus-list question: 11 occurrences and an 8-site roster are two classes"
    );
}

#[test]
fn the_spin_escape_does_not_reach_the_rows_whose_chain_station_is_silent() {
    // Attribution arms only. Today this leg's job is to keep a named mechanism from being
    // borrowed: the escape explains a missing tick **inside their two windows**, and these
    // three rows are not in those windows.
    let findings = tick_upstream_findings();
    let attribution: Vec<&TickUpstreamFinding> = findings
        .iter()
        .filter(|f| f.arm() == TickUpstreamArm::Attribution)
        .collect();
    assert!(
        attribution.is_empty(),
        "the ring rows' attribution moved, or a row moved next to a starvation window: \
         {attribution:?}"
    );

    // The disjointness, per pair, so the numbers are visible instead of asserted away.
    for row in TICK_AXIS_RING_WITHOUT_CHAIN {
        let label = row
            .window_label()
            .unwrap_or_else(|| panic!("{}: the band label lost its window", row.band));
        // P5c80: this helper once returned `"[26099,27000) "`, one byte too wide. Label
        // comparisons could not see it, and every consumer that *parsed* the label got
        // `None` — which made this leg's own overlap question answer "no overlap" without
        // asking it. Pinned here so the fix cannot silently decay back into a trip-wire
        // that never fires.
        assert!(
            !label.chars().any(char::is_whitespace),
            "{}: window_label() returned {label:?}, which carries whitespace and therefore \
             cannot be parsed into bounds; an unparseable label makes the overlap check below \
             pass for the wrong reason",
            row.band
        );
        for starve in STARVE_WINDOWS {
            let (a, b) = (bounds_of(label), starve.window_bounds());
            let (Some((r_from, r_to)), Some((s_from, s_to))) = (a, b) else {
                panic!("unparseable window pair: {label} vs {}", starve.window);
            };
            let same_tape = row.band.split_whitespace().next() == Some(tape_key(starve.tape));
            assert!(
                !starve.overlaps_row(row),
                "{} window {label} now overlaps {} window {}, which makes the spin escape a \
                 candidate reason for this row's silent chain station — the row's \
                 `driver_sites` may then stop being inferred, but only after the chain \
                 station is measured in the window, not from the overlap",
                row.band,
                starve.band_key,
                starve.window
            );
            if same_tape {
                // Same tape, disjoint: the only way this row could be about the same frames
                // as an escape would be an overlap, so ordering is what to print.
                let order = if r_to <= s_from {
                    "row before"
                } else {
                    "row after"
                };
                assert!(
                    r_to <= s_from || s_to <= r_from,
                    "{} and {} on one tape are neither ordered nor disjoint: {order}",
                    label,
                    starve.window
                );
            }
        }
    }

    // And the rows stay inferred: nothing in this batch turned a document into a
    // measurement, so a row must not silently acquire the tick-head site as its driver.
    for row in TICK_AXIS_RING_WITHOUT_CHAIN {
        assert!(
            row.driver_sites.iter().all(|site| FAR_WRAP_CALL_SITES
                .iter()
                .find(|known| known.jsr_log == *site)
                .is_some_and(|known| !known.reaches_tick_head)),
            "{}: driver_sites now includes the tick-head site, which contradicts this row's \
             own silent chain station",
            row.band
        );
        assert!(
            row.window_declared_in_band_label(),
            "{}: the label lost the window or the boot count, so this row is a bare count \
             from a multi-boot band again",
            row.band
        );
    }
}
#[test]
fn the_nine_band_w4a5_census_closes_on_its_own_columns() {
    // Transcription arms only: their own columns against each other, per band. This leg never
    // reads the ROM and never runs a tape, so green means "the transcription is coherent", not
    // "the machine was measured to do this".
    let census = w4a5_census_findings();
    let transcribing: Vec<&TickUpstreamFinding> = census
        .iter()
        .filter(|f| f.arm() == TickUpstreamArm::Transcription)
        .collect();
    assert!(
        transcribing.is_empty(),
        "the $04A5 census register no longer closes on itself: {transcribing:?}"
    );

    // Nine bands, and nine *separate* rows: the register's whole point is that there is no
    // pooled $04A5 total to quote.
    let keys: BTreeSet<&str> = W4A5_BAND_CENSUS.iter().map(|band| band.band_key).collect();
    assert_eq!(
        keys.len(),
        W4A5_BAND_CENSUS.len(),
        "two band rows now share a key, so per-band citation has become ambiguous"
    );

    for band in W4A5_BAND_CENSUS {
        assert_eq!(
            band.closure_residue(),
            0,
            "{}: total {} is not boot row + sum(multiplicand x arrivals), so the census \
             register and their dynamic totals disagree about one writer somewhere",
            band.band_key,
            band.w4a5_total
        );
        assert_eq!(
            band.census_sum(),
            band.w4a5_total,
            "{}: the published station rows do not add up to the published total",
            band.band_key
        );
        assert!(
            band.boot_row_matches_boots(),
            "{}: the boot row is {}, but the band published {} boot(s); that row is one write \
             per reset, which is the only place this register ties a $04A5 count to a reset",
            band.band_key,
            band.census_at(W4A5_BOOT_INDIRECT.station_phys),
            band.boots
        );
        assert!(
            band.keys_are_registered(),
            "{}: a census station or arrival key is neither the boot station nor three bytes \
             past a registered site, which means this register and their file are keyed \
             differently and counts are silently moving between sites",
            band.band_key
        );
        // Multi-boot discipline (their P5b140 warning, applied to my own citations): a number
        // from a band that reset more than once has to carry its boot count where it is quoted.
        if band.boots > 1 {
            let spelled = match band.boots {
                2 => "two",
                3 => "three",
                _ => "",
            };
            assert!(
                band.boots < 4 && band.cites.contains(spelled),
                "{}: this row resets {} times, so its citation has to name the boot count in \
                 words (the P5b140 cross-boot poisoning warning is about exactly this); cites = \
                 {:?}",
                band.band_key,
                band.boots,
                band.cites
            );
        }
    }

    // The two pinfail rows their §4 prose left out of its list but their expect file carries.
    // Pinned to the **file**, because that is the difference I am reporting to them: prose
    // six bands, file nine.
    let pinfail_of = |key: &str| -> Vec<(&'static str, usize)> {
        W4A5_BAND_CENSUS
            .iter()
            .find(|band| band.band_key == key)
            .unwrap_or_else(|| panic!("no band row {key}"))
            .pinfail
            .into_iter()
            .filter(|(name, _)| !name.is_empty())
            .collect()
    };
    assert_eq!(
        pinfail_of("l12"),
        vec![("pinfail:8ca6", 2_834)],
        "l12's pinfail row is in their expect file but not in their §4 prose list; if this \
         number moved, the prose is the thing that drifted"
    );
    assert_eq!(
        pinfail_of("advL4"),
        vec![("pinfail:8ca6", 238), ("pinfail:91d5", 30)],
        "advL4 carries two pinfail keys in the file and none of them appears in the prose list"
    );
    // Their §3's false reading, kept impossible: bank-2 passings of the same logical address
    // must never land in an arrival column, which is why arrivals are keyed by physical site.
    for band in W4A5_BAND_CENSUS {
        for (phys, label) in [(0x1_8ca3, "ph$18ca3"), (0x1_91d2, "ph$191d2")] {
            let _ = label;
            assert_eq!(
                band.arrival_at(phys),
                0,
                "{}: bank-6 site {label} now shows arrivals while the same logical address is \
                 also reported as a pinfail passing; that is the exact confusion their §3 says \
                 once produced four bogus witnesses",
                band.band_key
            );
        }
    }
}

#[test]
fn the_w4a5_roster_is_the_bytes_the_rom_holds_and_the_boot_writer_stays_outside_the_census() {
    // Byte arms only. The census's blind spot has to be a byte fact in this repository, not a
    // sentence in their ledger: `sta ($04),Y` is not one of the nine absolute-write opcodes, so
    // no scan of theirs could have found the boot clear, and it is nevertheless a writer.
    let image = rom();
    assert_eq!(
        image.rom_md5, "b83eaf48d6047101ad604c830ba44e3a",
        "the image this leg reads is not the ROM the goldens were recorded against"
    );
    let rom_findings = w4a5_census_rom_findings(image);
    let byte_arms: Vec<&TickUpstreamFinding> = rom_findings
        .iter()
        .filter(|f| f.arm() == TickUpstreamArm::Bytes)
        .collect();
    assert!(
        byte_arms.is_empty(),
        "the $04A5 roster no longer matches the bytes the repository carries: {byte_arms:?}"
    );

    // The roster is recomputed, not transcribed: nine absolute writes, same offsets.
    let census = w4a5_abs_write_sites(image);
    let registered: Vec<u32> = W4A5_CENSUS_SITES.iter().map(|site| site.phys).collect();
    assert_eq!(
        census, registered,
        "the image's absolute-write class for $04A5 is no longer their nine sites"
    );
    assert_eq!(census.len(), 9, "their census headline is nine sites");

    assert_eq!(
        image.window::<2>(W4A5_BOOT_INDIRECT.phys),
        W4A5_BOOT_INDIRECT.bytes,
        "ph${:05x} is no longer `sta ($04),Y`, so the indirect-store mechanism behind the \
         census's blind spot is not what this register says it is",
        W4A5_BOOT_INDIRECT.phys
    );
    assert!(
        W4A5_BOOT_INDIRECT.outside_direct_census(),
        "the boot clear's opcode is now inside the nine, so the blind spot this register keeps \
         is gone and the sentence about it has to be rewritten"
    );
    assert!(
        !census.contains(&W4A5_BOOT_INDIRECT.phys),
        "ph${:05x} appeared in a direct-opcode census, which contradicts the mechanism this \
         register documents",
        W4A5_BOOT_INDIRECT.phys
    );
    assert!(
        W4A5_BOOT_INDIRECT.span_ok(),
        "the boot station is no longer ph+2, so the census's station convention moved"
    );

    // Runs pinned to "exactly once, at the published offset" — occurrence twice is as bad as
    // moved, because the offset alone would still look right.
    for (label, run, expected) in W4A5_BYTE_RUNS {
        let found = byte_pattern_sites(image, run);
        assert_eq!(
            found,
            vec![expected],
            "{label}: expected this run once at ph${expected:05x}"
        );
    }

    // The shared preamble, and the reason it matters: two of its three copies are identical for
    // eighteen bytes and both contain an `INC $04A5`, so the byte class cannot separate the
    // wait loop from the load ring — only the branch after the increment can. Pinning this
    // stops anyone (including a future me) from reading "INC $04A5 at ph$1f349" as an identity
    // for the wait loop.
    let preamble = byte_pattern_sites(image, &W4A5_SHARED_PREAMBLE_BYTES);
    assert_eq!(
        preamble,
        W4A5_SHARED_PREAMBLE_SITES.to_vec(),
        "the NMI-arming preamble moved off its three sites"
    );
    assert_eq!(
        image.window::<18>(0x1_f33a),
        image.window::<18>(0x1_f425),
        "the wait loop and the load ring were supposed to share an eighteen-byte prologue; if \
         that stopped being true the byte class got stronger and the caveat above is stale"
    );
    assert_eq!(
        0x1_f349 - 0x1_f33a,
        0x1_f434 - 0x1_f425,
        "the two increments are no longer at the same offset inside their shared prologue"
    );

    // Alias face, stated as a reading with its window rather than as a roster.
    let (loads, stores) = w4a5_published_alias_classes(image);
    assert_eq!(
        (loads, stores),
        (W4A5_ALIAS_PUBLISHED_AS_LOAD, W4A5_ALIAS_PUBLISHED_AS_STORE),
        "the twenty published alias candidates are no longer nineteen loads plus one store in \
         the image; that reading is what keeps 'alias class, zero hits' from being read as \
         'no writer came from the alias class'"
    );
    let mine = w4a5_indexed_store_sites(image, W4A5_CELL, W4A5_ALIAS_STORE_MIN_BASE);
    assert_eq!(
        mine.len(),
        W4A5_ALIAS_STORE_SITES.len(),
        "this crate's own indexed-store set moved: {mine:?}"
    );
    for (found, pinned) in mine.iter().zip(W4A5_ALIAS_STORE_SITES) {
        assert_eq!(
            (
                found.phys,
                found.opcode,
                found.base,
                found.index,
                found.reach
            ),
            (
                pinned.phys,
                pinned.opcode,
                pinned.base,
                pinned.index,
                pinned.reach
            ),
            "indexed-store candidate ph${:05x} no longer matches the register",
            pinned.phys
        );
    }
    let shared: Vec<u32> = mine
        .iter()
        .map(|site| site.phys)
        .filter(|phys| W4A5_ALIAS_SUPERSEDED_SITES.contains(phys))
        .collect();
    assert_eq!(
        shared,
        vec![0x3_f9dd],
        "this crate's store set and their **superseded** twenty published alias rows are \
         supposed to be disjoint except for ph$3f9dd; their current eight rows are a different \
         list and are checked by \
         `their_republished_alias_table_and_my_store_register_are_still_the_same_eight_sites`"
    );
    let unbounded = w4a5_indexed_store_sites(image, W4A5_CELL, 0).len();
    assert_eq!(
        unbounded, W4A5_ALIAS_UNBOUNDED_CANDIDATES,
        "the windowless indexed-store class moved, so the number that gives 'the alias class' \
         its meaning without a window is stale"
    );
    assert!(
        unbounded > mine.len(),
        "the window stopped narrowing anything, which means 'the alias class' is no longer a \
         claim that needs a window attached"
    );

    // Their §6's answer to my P5c80 question, checked against the gap rather than against prose.
    let gap = ec_writer_gap_sites(image);
    for (phys, label, classification, _) in EC_GAP_CLASSIFICATIONS {
        assert!(
            gap.contains(&phys),
            "{label} is classified as {classification} but is no longer in the gap between the \
             `sta $ec` byte class and their eight-site roster: {gap:?}"
        );
    }
}

#[test]
fn attributing_the_wait_loop_counter_buys_the_beat_axis_nothing() {
    // Attribution arms only, plus the reading that makes this batch a subtraction: naming what
    // ph$1f349 *is* removes a candidate beat source and adds nothing to my axis.
    let image = rom();
    let attributed = w4a5_attribution_findings(image);
    let attribution: Vec<&TickUpstreamFinding> = attributed
        .iter()
        .filter(|f| f.arm() == TickUpstreamArm::Attribution)
        .collect();
    assert!(
        attribution.is_empty(),
        "the wait-loop counter was promoted to a writer row, or an abstained value lost the \
         only witness it had: {attribution:?}"
    );

    // The negative reading, per band and by name: nine bands, zero arrivals at the wait loop.
    let mut named = Vec::new();
    for band in W4A5_BAND_CENSUS {
        assert_eq!(
            band.arrival_at(0x1_f349),
            0,
            "{}: the wait-loop increment has now been observed, so 'not a beat source' is no \
             longer a nine-band zero reading and needs re-arguing",
            band.band_key
        );
        named.push(band.band_key);
    }
    assert_eq!(
        named,
        vec!["play1", "l12", "advL4", "boss", "fuzzL", "menu", "pause", "over", "script"],
        "the nine bands are the ones their P5b147 published; a renamed row means the citation \
         below points at a different table"
    );

    // The loop's own arithmetic, so the attribution is checkable from the image: the increment
    // sits four bytes into the run whose head is ph$1f345, and the loop's last byte is a `beq`
    // whose displacement lands back on that head.
    let (label, run, head) = W4A5_BYTE_RUNS[0];
    assert_eq!(head, 0x1_f345, "{label}: the wait-loop head moved");
    assert_eq!(
        &run[4..7],
        &INC_04A5_BYTES[..],
        "{label}: the increment inside the loop is no longer INC $04A5"
    );
    assert_eq!(
        head + 4,
        0x1_f349,
        "the census site is not the loop's increment"
    );
    assert_eq!(
        run[run.len() - 2],
        0xF0,
        "expected a beq as the loop's last branch"
    );
    // The branch's own address is head + len - 2, so the instruction after it is head + len,
    // and its target is that plus the signed displacement.
    let after_branch = i64::from(head) + i64::from(run.len() as u32);
    let target = after_branch + i64::from(run[run.len() - 1]) - 256;
    assert_eq!(
        target,
        i64::from(head),
        "the loop no longer branches back onto its own head, so these bytes do not make \
         ph$1f349 a spin counter"
    );

    // And it is still not one of my three observed writers.
    let (unobserved_inc, _sta_sites) = tick_writer_gap_sites(image);
    assert_eq!(
        TICK_COUNTER_WRITERS.len(),
        3,
        "the writer roster grew; ph$1f349 must not be added to it on the strength of this batch"
    );
    assert!(
        unobserved_inc.contains(&0x1_f349),
        "the wait-loop increment left the unobserved class without any band ever firing it"
    );

    // The row whose witnesses do not close: three bands fire it, the walker abstains on its
    // value, and the immediate two bytes before it follows an RTS. One bus reading plus one
    // linear adjacency is a coincidence worth recording, not two legs.
    let observers = W4A5BandCensus::bands_observing_site(0x1_92c2);
    let mut sorted = observers.clone();
    sorted.sort_unstable();
    assert_eq!(
        sorted,
        vec!["advL4", "boss", "l12"],
        "ph$192c2's band witnesses moved; its value proof still abstains, so this list is the \
         only thing that says the byte pattern runs"
    );
    let abstained = W4A5_CENSUS_SITES
        .iter()
        .find(|site| site.phys == 0x1_92c2)
        .unwrap_or_else(|| panic!("ph$192c2 left the roster"));
    assert!(
        abstained.static_value.is_none() && !abstained.in_range,
        "their walker's abstention on ph$192c2 became a proof; then the linear-adjacency note \
         above has to be deleted, not left beside a proof"
    );
    assert_eq!(
        image.window::<2>(0x1_92bf),
        [0x60, 0xA9],
        "the byte before the #$40 immediate is supposed to be an RTS: that is why this crate \
         calls the immediate linear adjacency instead of a basic block"
    );

    // What the batch did not buy: A-1 is still open, and an attributed counter is not a
    // sampled field.
    let a1 = AXIS_REQUIREMENTS
        .iter()
        .find(|row| row.id == "A-1")
        .unwrap_or_else(|| panic!("A-1 left the axis requirements"));
    assert!(
        a1.satisfied_by.is_none(),
        "A-1 was closed by attributing a writer instead of by sampling the field"
    );
}

/// The evidence files this crate cites by full sha, in the citation form
/// [`scan_cited_evidence`] reads. The list is here so that **adding or dropping a
/// citation is a deliberate edit**: a leg that only asserted "no findings" would go
/// quietly green if a citation lost its hash, its path, or its whole sentence.
const CITED_EVIDENCE_FILES: [&str; 22] = [
    "evidence/p5b137_multiboot_paramlife.md",
    "evidence/p5b138_ring_caller.md",
    "evidence/p5b139_gate_probe.md",
    "evidence/p5b140_c1_writer.md",
    "evidence/p5b141_bootclean.md",
    "evidence/p5b143_tick_upstream.md",
    "evidence/p5b145_expect.json",
    "evidence/p5b145_nmi_chain.md",
    "evidence/p5b146_spin_loader.md",
    "evidence/p5b147_expect.json",
    "evidence/p5b147_w4a5_static.json",
    "evidence/p5b147_w4a5_writers.md",
    "evidence/p5b152_alias_attr.md",
    "evidence/p5b154_pinfail_survey.json",
    "evidence/p5b155_family_y.json",
    "evidence/p5b156_jsr_attr.json",
    "evidence/p5b157_gate12.json",
    "evidence/p5b158_dispatcher.json",
    "evidence/p5b159_targets.json",
    "evidence/p5b163_gate.json",
    "evidence/p5b164_gate_writers.json",
    "evidence/p5b165_gate_upstream.json",
];

/// Cited files this checkout does not have. This working tree's `HEAD` predates these
/// five commits while their successors were copied in beside it, so the files are in the
/// repository and not on this disk; every one of the five was checked against
/// `git show origin/main:<path>` and matches the citation, and the strict form of this
/// leg — `cargo run -p double-dragon-ii --example check_cited_evidence`, no exemptions —
/// is what a fresh checkout and a worktree cut at `origin/main` are required to pass.
/// The list excuses **absence** only: it cannot excuse a hash that differs, because the
/// hash is compared whenever the file can be opened, and it is keyed by name, so a
/// renamed or misspelled path still lands in `CitedEvidenceUnresolvable`.
const CITED_EVIDENCE_STALE_CHECKOUT_ABSENT: [&str; 5] = [
    "evidence/p5b137_multiboot_paramlife.md",
    "evidence/p5b138_ring_caller.md",
    "evidence/p5b139_gate_probe.md",
    "evidence/p5b140_c1_writer.md",
    "evidence/p5b141_bootclean.md",
];

/// Their alias table as it stands after their P5b151 regeneration, against the store
/// register this crate derives from the ROM.
///
/// The leg is a **Bytes** leg: every assertion below is arithmetic on the repository's
/// own image plus the fields of their file, and it ran no tape.
///
/// What green does **not** mean: that two instruments measured the same thing. Their
/// generator was fixed after reading this crate's P5c81 finding, so the eight-row
/// agreement is **adoption**, and adoption is not independent confirmation. The reason to
/// hold their rows anyway is the reverse direction: their `mn`/`base`/`reach` columns are
/// claims about bytes, and the image is where those claims are either true or false.
#[test]
fn their_republished_alias_table_and_my_store_register_are_still_the_same_eight_sites() {
    let path = evidence_dir().join("p5b147_w4a5_static.json");
    let file = W4A5PublishedAliasFile::read(&path).unwrap_or_else(|e| {
        panic!(
            "{}: their published alias table could not be read: {e}",
            path.display()
        )
    });
    let image = rom();
    let recomputed = w4a5_indexed_store_sites(image, W4A5_CELL, 0).len();
    let byte_arms: Vec<TickUpstreamFinding> = w4a5_published_alias_findings(&file, recomputed)
        .into_iter()
        .filter(|f| f.arm() == TickUpstreamArm::Bytes)
        .collect();
    assert!(
        byte_arms.is_empty(),
        "their published alias face no longer says what this crate registered: {byte_arms:?}"
    );
    assert_eq!(
        file.rows.len(),
        W4A5_ALIAS_PUBLISHED_ROWS.len(),
        "their table is no longer the eight rows registered here: {:?}",
        file.rows.iter().map(|r| r.phys).collect::<Vec<_>>()
    );

    // Their columns against the image itself, row by row. A `mn` that does not match the
    // opcode at its own offset is the exact defect their P5b151 fixed, so the check is
    // written to catch it in either direction: their table drifting, or the ROM moving.
    let expected_opcode = |mn: &str, form: &str| -> Option<u8> {
        match (mn, form) {
            ("STA", "abs,Y") => Some(0x99),
            ("STX", "abs,Y") => Some(0x9E),
            ("STY", "abs,Y") => Some(0x9C),
            ("ASL", "abs,X RMW") => Some(0x1E),
            ("LSR", "abs,X RMW") => Some(0x5E),
            ("ROL", "abs,X RMW") => Some(0x3E),
            ("ROR", "abs,X RMW") => Some(0x7E),
            ("INC", "abs,X RMW") => Some(0xFE),
            ("DEC", "abs,X RMW") => Some(0xDE),
            _ => None,
        }
    };
    for row in &file.rows {
        let opcode = image.window::<1>(row.phys)[0];
        assert_eq!(
            expected_opcode(&row.mnemonic, &row.form),
            Some(opcode),
            "their table labels ph${:05x} `{}` `{}` but the image holds opcode {:02x} there",
            row.phys,
            row.mnemonic,
            row.form,
            opcode
        );
        let base = u16::from_le_bytes(image.window::<2>(row.phys + 1));
        assert_eq!(
            base, row.base,
            "ph${:05x} is claimed to index base ${:04x} but its operand bytes read ${:04x}",
            row.phys, row.base, base
        );
        assert_eq!(
            W4A5_CELL - u16::from(row.reach),
            base,
            "ph${:05x}: their reach ${:02x} does not index $04A5 from base ${:04x}",
            row.phys,
            row.reach,
            base
        );
        assert_eq!(
            row.bank,
            row.phys >> W4A5_PUBLISHED_BANK_SHIFT,
            "ph${:05x}: their bank column is {} while ph >> {W4A5_PUBLISHED_BANK_SHIFT} is {} — \
             their `bank` is the 16 KiB block number, never this crate's 8 KiB file-order slot",
            row.phys,
            row.bank,
            row.phys >> W4A5_PUBLISHED_BANK_SHIFT
        );
    }

    // Both wide counts, and why their agreement is boring arithmetic rather than a second
    // witness: same rule, same image, two files.
    assert_eq!(
        file.wide_count, W4A5_ALIAS_PUBLISHED_WIDE_COUNT,
        "their whole-image alias count is no longer the registered number"
    );
    assert_eq!(
        recomputed, file.wide_count,
        "this crate's own windowless recomputation ({recomputed}) no longer matches the \
         {} their file publishes — the rule or the image moved, and '261 is a scan count, \
         not a candidate ceiling' needs rereading either way",
        file.wide_count
    );

    // The superseded twenty-row reading stays a reading of the ROM, not of a deleted file:
    // those offsets are still nineteen loads plus one store, whoever published them.
    let (loads, stores) = w4a5_published_alias_classes(image);
    assert_eq!(
        (loads, stores),
        (W4A5_ALIAS_PUBLISHED_AS_LOAD, W4A5_ALIAS_PUBLISHED_AS_STORE),
        "the superseded twenty offsets are no longer nineteen loads plus one store, so the \
         reading this crate keeps as history needs re-deriving"
    );
    let superseded_stores: Vec<u32> = W4A5_ALIAS_SUPERSEDED_SITES
        .into_iter()
        .filter(|phys| W4A5_INDEXED_STORE_OPCODES_FOR_TEST.contains(&image.window::<1>(*phys)[0]))
        .collect();
    assert_eq!(
        superseded_stores,
        vec![0x3_f9dd],
        "the superseded table's one store-shaped offset moved; that single row is the only \
         point where their old twenty rows and this crate's eight sites ever met"
    );
}

/// The opcodes that make an indexed **store** family, repeated here so the leg above can
/// ask its own question of the image instead of borrowing the library's constant.
const W4A5_INDEXED_STORE_OPCODES_FOR_TEST: [u8; 10] =
    [0x99, 0x9D, 0x9E, 0x9C, 0x1E, 0x3E, 0x5E, 0x7E, 0xDE, 0xFE];

/// Every `evidence/<file> sha256 <hex>` citation in this crate, hashed against the tree.
///
/// This is the leg that should have reddened when their P5b151 regenerated a file this
/// crate quotes. It did not exist, and `landed_sha` — which this crate's own prose
/// described as a check that "stops a string that is not on the remote" — only counted hex
/// digits. The overclaim is corrected in `specs/gamediff/README.md`; the leg is the fix.
///
/// **Transcription** arms only: nothing here reads the ROM, and nothing here re-measures
/// a reading. It checks that a citation names a file and that the file's current bytes are
/// the bytes named.
#[test]
fn the_evidence_citations_in_this_crate_point_at_the_bytes_on_disk() {
    let scan = scan_cited_evidence(&cited_evidence_source_roots());
    // A scan that finds nothing is a finding (`CitedEvidencePinListEmpty`), so the hash check
    // runs *first*: it is the empty pin list that makes a leg like this one vacuous, and it has
    // to be the thing that goes red.
    let findings: Vec<TickUpstreamFinding> =
        cited_evidence_findings(&scan, &CITED_EVIDENCE_STALE_CHECKOUT_ABSENT)
            .into_iter()
            .filter(|f| f.arm() == TickUpstreamArm::Transcription)
            .collect();
    assert!(
        findings.is_empty(),
        "a citation in this crate no longer points at the bytes on disk: {findings:?}"
    );
    let files: BTreeSet<&str> = scan.pins.iter().map(|pin| pin.file.as_str()).collect();
    let expected: BTreeSet<&str> = CITED_EVIDENCE_FILES.into_iter().collect();
    assert_eq!(
        files,
        expected,
        "the set of evidence files this crate cites by full sha is no longer what is listed \
         here ({} pins found): a citation was added, dropped, or lost its hash",
        scan.pins.len()
    );
    // An exemption may only excuse a citation this crate actually makes. A name nobody cites
    // excuses nothing, and it silently stops covering the file it was written for.
    for absent in CITED_EVIDENCE_STALE_CHECKOUT_ABSENT {
        assert!(
            expected.contains(absent),
            "the stale-checkout exemption names {absent}, which this crate does not cite by \
             full sha, so it excuses nothing and stops covering what it was written for",
        );
    }
    assert!(
        scan.truncated.is_empty(),
        "a citation names evidence with something shorter than a full sha256: {:?}",
        scan.truncated
    );

    // The superseded revisions' archive lines are **not** asserted here. P5c83 moved them to
    // `the_superseded_alias_revisions_are_still_archived_by_name_and_never_pinned_live`, which
    // owns the three archived hashes together with the rule that a historical value never
    // becomes a live pin — one file, one owner leg.

    // Their attribution register: rows this crate carries, each with a landed citation.
    let attribution = w4a5_alias_attribution_findings();
    assert!(
        attribution.is_empty(),
        "the dd2-alias-attr/v1 classification rows no longer sit on registered sites or \
         lost their citation: {attribution:?}"
    );
    for row in W4A5_ALIAS_ATTRIBUTION_ROWS {
        assert!(
            !row.cites.contains(W4A5_ALIAS_SUPERSEDED_SHA_ATTR_MD),
            "the attribution register is citing their attribution table again under the hash of \
             the revision their P5b154 re-scaled: the rows would then be quoted from a file that \
             no longer exists under that hash",
        );
        let registered = registered_row_of(W4A5_ALIAS_PUBLISHED_ROWS.as_slice(), row.phys);
        assert!(
            registered.is_some_and(|r| !r.in_range),
            "ph${:05x} is classified as {} while the published table registered here still \
             says it is inside a declared code range — the two readings would then \
             contradict each other",
            row.phys,
            row.classification
        );
    }
}

fn registered_row_of(rows: &[W4A5PublishedAliasRow], phys: u32) -> Option<W4A5PublishedAliasRow> {
    rows.iter().find(|row| row.phys == phys).cloned()
}

/// The arrival-channel column of my own nine band rows, summed and compared with the totals
/// their P5b154 survey publishes for the same two keys.
///
/// Read the class name before quoting this: it is a **Transcription** leg. This crate carries
/// the per-band counts transcribed from their P5b147 expect file; their survey recomputes the
/// same counters from the nine run files. Green therefore means *their two artefacts agree
/// through my copy* — a dropped band, a moved key, or a re-scaled column shows up here — and it
/// is **not** a second measurement of the machine. What it buys is the copy check
/// [`W4A5_ALIAS_SUPERSEDED_SHA_ATTR_MD`]'s family cannot do: their re-scaling renamed the very
/// fields the survey reads.
///
/// What green does not buy: any statement about *why* those retirements happen, and any
/// statement that the sites owning the arrival logs executed. The second half is checkable here
/// and is checked; the first half is theirs to attribute and stays theirs.
#[test]
fn the_arrival_channel_column_adds_up_to_their_pinfail_survey() {
    let findings: Vec<TickUpstreamFinding> = pinfail_arrival_channel_findings()
        .into_iter()
        .filter(|f| f.arm() == TickUpstreamArm::Transcription)
        .collect();
    assert!(
        findings.is_empty(),
        "my per-band arrival-channel column no longer sums to the totals their P5b154 survey \
         publishes for the same keys: {findings:?}"
    );
    assert!(
        landed_sha(W4A5_PINFAIL_SURVEY_CITES).is_some(),
        "the survey totals lost their landed citation, so the numbers above are mine alone",
    );

    // A total can stay right while a band moves between keys, so pin the shape too.
    let bands_carrying = |key: &str| -> Vec<&'static str> {
        W4A5_BAND_CENSUS
            .iter()
            .filter(|band| band.pinfail.iter().any(|(name, n)| *n > 0 && *name == key))
            .map(|band| band.band_key)
            .collect()
    };
    let with_8ca6 = bands_carrying("pinfail:8ca6");
    assert_eq!(
        with_8ca6.len(),
        8,
        "their survey says eight bands report a `$8ca6` arrival-channel row \
         (bandsWithPinfail: 8); my register now reports {with_8ca6:?}",
    );
    assert!(
        !with_8ca6.contains(&"script"),
        "the script band is the one row their survey carries without an arrival-channel row, so \
         a reading appearing there means a column moved between bands: {with_8ca6:?}",
    );
    assert_eq!(
        bands_carrying("pinfail:91d5"),
        vec!["advL4"],
        "their survey attributes every `$91d5` retirement to advL4 alone; a second band here is \
         a different reading, not a copy of the same one",
    );
    let total: usize = W4A5_PINFAIL_ARRIVAL_TOTALS
        .iter()
        .map(|(_, published)| published)
        .sum();
    assert_eq!(
        total, 6_847,
        "their totals file publishes pinfailGrandTotal 6847 over the two keys; the register \
         carried here now sums to {total}",
    );

    // The other half of their reading, and the half that is mine to check: the two sites that
    // own those arrival logs show **no** true arrival and no census station in any band, which
    // is exactly what keeps the arrival-channel counts out of the write account.
    for band in W4A5_BAND_CENSUS {
        for (site, station, label) in [
            (0x1_8ca3, 0x1_8ca6, "ph$18ca3"),
            (0x1_91d2, 0x1_91d5, "ph$191d2"),
        ] {
            assert_eq!(
                band.arrival_at(site),
                0,
                "{}: the owner site {label} of an arrival-channel key now shows true arrivals, \
                 so the counts summed above are no longer only false arrivals",
                band.band_key,
            );
            assert_eq!(
                band.census_at(station),
                0,
                "{}: the arrival-channel log {label}+3 has become a census station, which would \
                 mix the two channels their P5b154 ② keeps apart",
                band.band_key,
            );
        }
    }
}

/// One of their artefacts read as text, by repository-relative evidence path.
fn evidence_text(repo_relative: &str) -> String {
    let path = evidence_dir().join(repo_relative.rsplit('/').next().unwrap_or(repo_relative));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: unreadable: {e}", path.display()))
}

fn family_file() -> W4A5FamilyFile {
    let path = evidence_dir().join(
        W4A5_FAMILY_FILE
            .rsplit('/')
            .next()
            .unwrap_or(W4A5_FAMILY_FILE),
    );
    W4A5FamilyFile::read(&path).unwrap_or_else(|e| {
        panic!(
            "{}: their family file could not be read: {e}",
            path.display()
        )
    })
}

fn jsr_attr_file() -> W4A5JsrAttrFile {
    let path = evidence_dir().join(
        W4A5_JSR_ATTR_FILE
            .rsplit('/')
            .next()
            .unwrap_or(W4A5_JSR_ATTR_FILE),
    );
    W4A5JsrAttrFile::read(&path).unwrap_or_else(|e| {
        panic!(
            "{}: their attribution file could not be read: {e}",
            path.display()
        )
    })
}

fn gate12_file() -> W4A5Gate12File {
    let path = evidence_dir().join(
        W4A5_GATE12_FILE
            .rsplit('/')
            .next()
            .unwrap_or(W4A5_GATE12_FILE),
    );
    W4A5Gate12File::read(&path).unwrap_or_else(|e| {
        panic!(
            "{}: their bypass-gate file could not be read: {e}",
            path.display()
        )
    })
}

fn station_of(label: &str) -> Option<u32> {
    u32::from_str_radix(label.trim_start_matches("ph$"), 16).ok()
}

/// Their P5b155 `$04A5` channel against this crate's nine census rows, band by band.
///
/// **Transcription** leg, and the class name is the whole point of the leg: the numbers on
/// both sides are theirs. `W4A5_BAND_CENSUS` is my copy of the `bus.write` census they
/// published in P5b147; `a45` is the same bus-write channel re-summarised in P5b155 with the
/// family overlay applied. Their own `J1` says the two name the same six writers, and says in
/// as many words that this is **one instrument read twice**, not a second instrument. So green
/// here means "my copy still matches their newer column", which is worth having — it is the
/// check that would have caught a dropped band or a re-scaled column — and it means nothing
/// about whether the writers are right.
///
/// What green does **not** buy, and the sentence this leg is most likely to be misquoted for:
/// that the five bank-2 alias candidates cannot write `$04A5`. They were never *observed*
/// writing it, which is a statement about nine recorded tapes. Their `scope` note keeps the
/// `$BE12` direct-call path's `Y` statically unbounded, so the candidates' eligibility is a
/// static possibility that the channel measures zero of — and unobserved is not impossible.
#[test]
fn their_family_channel_and_my_census_rows_name_the_same_writers_band_by_band() {
    let file = family_file();
    assert_eq!(
        file.schema, W4A5_FAMILY_SCHEMA,
        "their family file is no longer the schema this crate read, so every field name the \
         reader uses is about something else",
    );
    let findings: Vec<TickUpstreamFinding> = w4a5_family_channel_findings(&file)
        .into_iter()
        .filter(|f| f.arm() == TickUpstreamArm::Transcription)
        .collect();
    assert!(
        findings.is_empty(),
        "their family channel no longer matches this crate's census rows: {findings:?}",
    );

    // Both directions: a band they dropped is covered by an arm, a band they added would
    // otherwise be measured by nobody.
    let theirs: BTreeSet<&str> = file.bands.iter().map(|band| band.band.as_str()).collect();
    let mine: BTreeSet<&str> = W4A5_BAND_CENSUS.iter().map(|band| band.band_key).collect();
    assert_eq!(
        theirs, mine,
        "the band set their family file covers is no longer the band set this crate carries \
         census rows for",
    );

    // The alias claim, stated positively rather than as an absence of findings: no station in
    // their measured span wrote the cell in any band, and the five candidates do not appear
    // under either of their two spellings (instruction start, and the post-execution PC that
    // is the actual census key).
    let mut span_writers: Vec<(&str, String)> = Vec::new();
    for band in &file.bands {
        for label in band.a45_stations.keys() {
            if let Some(station) = station_of(label) {
                if W4A5_FAMILY_SPAN.0 <= station && station <= W4A5_FAMILY_SPAN.1 {
                    span_writers.push((band.band.as_str(), label.clone()));
                }
            }
        }
    }
    assert!(
        span_writers.is_empty(),
        "a station inside the family span {} wrote $04A5, so the sentence this crate carries \
         about the five bank-2 alias candidates has to be re-derived: {span_writers:?}",
        format_args!(
            "ph${:05x}..ph${:05x}",
            W4A5_FAMILY_SPAN.0, W4A5_FAMILY_SPAN.1
        ),
    );
    for band in &file.bands {
        for site in W4A5_FAMILY_ALIAS_SITES {
            for probe in [site, site + 3] {
                let label = format!("ph${probe:05x}");
                assert!(
                    !band.a45_stations.contains_key(&label),
                    "{}: {label} — one of the five family alias sites, or its post-execution \
                     key — now appears as a $04A5 writer",
                    band.band,
                );
            }
        }
    }

    // Register self-consistency: the five sites the span leg names are the five bank-2 rows of
    // the published alias table, and they are inside the span the file claims.
    for site in W4A5_FAMILY_ALIAS_SITES {
        assert!(
            W4A5_FAMILY_SPAN.0 <= site && site <= W4A5_FAMILY_SPAN.1,
            "ph${site:05x} is registered as a family alias site but sits outside the measured \
             span, so the span test above would not have looked at it",
        );
        assert!(
            W4A5_ALIAS_PUBLISHED_ROWS.iter().any(|row| row.phys == site),
            "ph${site:05x} is registered as a family alias site but is not one of the alias \
             rows this crate publishes",
        );
    }
    assert_eq!(
        W4A5_ALIAS_PUBLISHED_ROWS
            .iter()
            .filter(|row| W4A5_FAMILY_SPAN.0 <= row.phys && row.phys <= W4A5_FAMILY_SPAN.1)
            .count(),
        W4A5_FAMILY_ALIAS_SITES.len(),
        "the alias table's in-span rows and the registered family alias sites are no longer the \
         same count, so 'the family owns the five candidates' needs rewording",
    );

    // The pooled key set — the one place a union is legitimate, because it is a set of station
    // names and not a sum of counts. Their `J1` publishes it as this crate's six-site roster.
    let published_union: BTreeSet<&str> = file
        .bands
        .iter()
        .flat_map(|band| band.a45_stations.keys())
        .map(String::as_str)
        .collect();
    let registered_union: BTreeSet<String> = W4A5_BAND_CENSUS
        .iter()
        .flat_map(|band| band.census.iter())
        .filter(|(phys, _)| *phys != u32::MAX)
        .map(|(phys, _)| format!("ph${phys:05x}"))
        .collect();
    let registered_union: BTreeSet<&str> = registered_union.iter().map(String::as_str).collect();
    assert_eq!(
        published_union, registered_union,
        "the writers their family channel names across nine bands are no longer the six this \
         crate's census names, which is the pooled statement their J1 makes",
    );

    // Their boots column, and the boot-clear station that is supposed to track it. The
    // multi-boot bands are the ones their P5b140 warning attaches a citation requirement to,
    // so the number has to be readable rather than remembered.
    for band in &file.bands {
        let registered = W4A5_BAND_CENSUS
            .iter()
            .find(|row| row.band_key == band.band)
            .unwrap_or_else(|| panic!("{}: no census row", band.band));
        assert_eq!(
            band.boots, registered.boots,
            "{}: their family file says {} boot(s), this crate's census row says {}, so the \
             boot row and the multi-boot citation rule are reading different tapes",
            band.band, band.boots, registered.boots,
        );
        assert_eq!(
            band.a45_stations.get("ph$1fd7d").copied().unwrap_or(0),
            band.boots,
            "{}: the boot-clear station's count on their channel is no longer one per boot",
            band.band,
        );
    }
}

/// Their entry-side funnel: how the family got entered, per band, and what they could name a
/// return for.
///
/// **Transcription** leg again, with one extra discipline that is mine rather than theirs: the
/// head-entry count is *not* a dispatch count, and the `jsr-post` counts are not two
/// measurements of the head. They are taken one instruction past a caller's `JSR $BDFB`, which
/// is a place a program can arrive at without the family ever being entered — which is exactly
/// why two bands publish a sum larger than the head count. This crate registers the shape band
/// by band so that nobody reads `famhead = 110` on the boss tape as "110 attributed calls into
/// the family" or as anything at all about dispatch.
///
/// Their `scope` note is quoted rather than improved on: the entry roster covers the four
/// sites they hooked, and an unhooked indirect entry would not be missing *from this leg* — it
/// would be missing from the file, and the leg would stay green. That is the leg's ceiling,
/// written where it can be read.
#[test]
fn their_family_entry_funnel_never_reports_entries_it_cannot_name_a_return_for() {
    let file = family_file();
    let findings: Vec<TickUpstreamFinding> = w4a5_family_entry_funnel_findings(&file)
        .into_iter()
        .filter(|f| f.arm() == TickUpstreamArm::Transcription)
        .collect();
    assert!(
        findings.is_empty(),
        "their family entry funnel no longer matches this crate's register, or its published \
         shape moved: {findings:?}",
    );

    // Every row has to be quotable, which for this crate means it carries a landed sha.
    for row in W4A5_FAMILY_ENTRY_FUNNEL {
        assert!(
            landed_sha(row.cites).is_some(),
            "{}: the funnel row lost its landed citation, so its numbers are mine alone",
            row.band_key,
        );
    }

    // The shape, band by band, in the direction that costs something and the direction that
    // does not. Both are asserted explicitly so a flip names the band rather than a residue.
    let mut equal: Vec<&str> = Vec::new();
    let mut strict: Vec<&str> = Vec::new();
    let mut zero: Vec<&str> = Vec::new();
    for row in W4A5_FAMILY_ENTRY_FUNNEL {
        let named = row.jsr_post_b085 + row.jsr_post_a341;
        if row.famhead == 0 && named == 0 {
            zero.push(row.band_key);
            continue;
        }
        assert!(
            row.famhead <= named,
            "{}: {} head entries against {} named JSR returns — an unnamed way into the family, \
             which their four-site roster does not cover",
            row.band_key,
            row.famhead,
            named,
        );
        match row.famhead.cmp(&named) {
            std::cmp::Ordering::Equal => equal.push(row.band_key),
            std::cmp::Ordering::Less => strict.push(row.band_key),
            std::cmp::Ordering::Greater => {}
        }
    }
    // Deliberate order: the zero bucket is checked first, because a band filed there is the
    // case where the equality carries no evidence at all, and the message that names the cause
    // is the zero one — checking `equal` first would report the invaded bucket instead.
    assert_eq!(
        zero,
        W4A5_FAMILY_FUNNEL_ZERO.to_vec(),
        "the band where neither the head nor a named return moved is no longer the published \
         one; `0 == 0` belongs in its own bucket, because filing it with the equal bands would \
         let \"the two columns count the same thing\" borrow its evidence from a band where \
         nothing was counted",
    );
    assert_eq!(
        equal,
        W4A5_FAMILY_FUNNEL_EQUAL.to_vec(),
        "the bands whose head count equals their named-return sum are no longer the published \
         six, so 'jsr-post counts the head arrival' would start to look like an identity",
    );
    assert_eq!(
        strict,
        W4A5_FAMILY_FUNNEL_STRICT.to_vec(),
        "the bands where the return sum exceeds the head count are no longer the published two, \
         which is the reading that keeps the two columns from being called the same count",
    );
    let mut accounted: Vec<&str> = equal.clone();
    accounted.extend(strict.iter().copied());
    accounted.extend(zero.iter().copied());
    assert_eq!(
        accounted.len(),
        W4A5_FAMILY_ENTRY_FUNNEL.len(),
        "equal, strict and zero no longer partition the funnel rows, so a band dropped out of \
         the shape check",
    );
    for band in W4A5_BAND_CENSUS.iter().map(|row| row.band_key) {
        assert!(
            accounted.contains(&band),
            "{band}: neither an equal band, a strict band, nor the zero band, so the shape \
             above stopped covering every row",
        );
    }

    // The zero band, and why it is a band reading rather than a statement about the family:
    // their J2 keeps the script tape's `famWriteN` at zero while its load ring still moves, so
    // the family was mapped and never entered there.
    let script = file
        .band("script")
        .unwrap_or_else(|| panic!("their file lost the script band"));
    assert!(
        script.fam_entry.is_empty() && script.a45_stations.values().sum::<usize>() > 0,
        "the script band is the row where the family is never entered while the cell is still \
         written; if that stops being true, 'mapped and never entered' is no longer the reading \
         this crate can use as a decoupling example: {:?}",
        script.fam_entry,
    );

    // The subroutine column is registered for copy-checking and for nothing else, so the
    // nothing-else half has to be visible: no identity above touches it.
    let registered_sub: usize = W4A5_FAMILY_ENTRY_FUNNEL
        .iter()
        .map(|row| row.sub_entry)
        .sum();
    assert!(registered_sub > 0, "the subroutine column was emptied");
    for row in W4A5_FAMILY_ENTRY_FUNNEL {
        let published = file
            .band(row.band_key)
            .and_then(|band| band.fam_entry.get(W4A5_FAMILY_ENTRY_KEYS[1]))
            .copied()
            .unwrap_or(0);
        assert_eq!(
            published, row.sub_entry,
            "{}: the subroutine-entry column moved, which is a reason to reread the row, not a \
             reason to reinterpret the head count",
            row.band_key,
        );
    }
}

/// The three superseded revisions this crate quotes from still have archive lines that name
/// them, and no historical hash has quietly become a live pin.
///
/// P5c82 registered two archived hashes and one gap: the attribution table's prior revision
/// was rewritten without a line naming its old hash anywhere in their tree, and this crate
/// said so in its own prose instead of pretending the check existed. Their P5b155 ⑤ added the
/// line. This leg closes the gap on their half and keeps the honest limit on mine:
///
/// * **theirs, checked** — the archive line exists, carries the hash, names the file the hash
///   belongs to, and names the commit whose bytes it is;
/// * **mine, documented and not executed** — `git show 1332108:` of that path reproduces the
///   hash on this machine. No test runs git, because a test that shells out measures a
///   checkout's history rather than the repository's content, and shallow clones are exactly
///   where the two differ.
///
/// A historical hash must never turn into a live pin. That is a real failure mode, not a
/// hypothetical: the whole reason these three values exist is that a citation to a superseded
/// revision looks valid and points at bytes nobody can fetch.
#[test]
fn the_superseded_alias_revisions_are_still_archived_by_name_and_never_pinned_live() {
    let checksums = evidence_text(W4A5_CHECKSUMS_ARTIFACT);
    let attr_archive = evidence_text(W4A5_ATTR_ARCHIVE_ARTIFACT);
    let findings = superseded_revision_findings(&checksums, &attr_archive);
    assert!(
        findings.is_empty(),
        "a superseded revision this crate quotes from is no longer archived by a line that \
         names both its hash and its file: {findings:?}",
    );

    let archive_line = attr_archive
        .lines()
        .find(|line| line.contains(W4A5_ALIAS_SUPERSEDED_SHA_ATTR_MD))
        .unwrap_or_else(|| {
            panic!(
                "{} lost the line carrying {}",
                W4A5_ATTR_ARCHIVE_ARTIFACT, W4A5_ALIAS_SUPERSEDED_SHA_ATTR_MD
            )
        });
    assert!(
        archive_line.contains("1332108"),
        "the archive line names the hash but not the commit whose bytes it is, so the line \
         records a value rather than a revision: {archive_line}",
    );

    // No live citation in this crate may name a historical value.
    let scan = scan_cited_evidence(&cited_evidence_source_roots());
    for historical in [
        W4A5_ALIAS_SUPERSEDED_SHA_STATIC_JSON,
        W4A5_ALIAS_SUPERSEDED_SHA_WRITERS_MD,
        W4A5_ALIAS_SUPERSEDED_SHA_ATTR_MD,
    ] {
        for pin in &scan.pins {
            assert_ne!(
                pin.sha256, historical,
                "{} cites evidence under the historical value {historical}, which turns a \
                 superseded revision into a live pin",
                pin.found_in,
            );
        }
    }

    // And the archive file that grows every batch they ship stays unpinned, so this leg cannot
    // start depending on a commit that has not happened yet.
    assert!(
        !scan
            .pins
            .iter()
            .any(|pin| pin.file.ends_with("p5b155_checksums.txt")),
        "the attribution archive file got a live sha citation: pinning a file their next batch \
         appends to makes this crate's leg depend on their calendar",
    );
    assert!(
        !checksums.contains(W4A5_ALIAS_SUPERSEDED_SHA_ATTR_MD)
            || checksums.contains("p5b152_alias_attr.md"),
        "an archived superseded hash is present without naming the file it belongs to",
    );
}

/// The four claims somebody withdrew stay out of the text this crate owns.
///
/// The mechanism this leg replaces is memory. A withdrawal that lives in a reply message and a
/// README sentence gets paraphrased back into existence a few batches later, and the paraphrase
/// always reads better than the original because nobody copies the caveat across. Their P5b148
/// lesson applies to claims as much as to registers: **a check that cannot go red is a
/// comment**, so the leg carries a positive control per rule.
///
/// Two honest limits, both of which are why the scope is this crate's own text:
///
/// * the rules see lines, not intent, so they cannot tell an assertion from a negation of that
///   assertion. Their own honest record of one withdrawal — 「本批不主张…」 — would trip the
///   rule that polices it. This crate's discipline is to name a withdrawn claim by its
///   definition name instead of restating it, and that discipline is what is being enforced;
/// * the rules are token-based, because `98`, `a8`, and `7f` occur inside every second sha256.
///   A rule that fired on sha substrings would be switched off inside a batch.
#[test]
fn withdrawn_claims_stay_out_of_the_text_this_crate_owns() {
    let texts = withdrawn_claim_texts();
    let names: Vec<&str> = texts.iter().map(|(name, _)| name.as_str()).collect();
    for expected in [
        "golden_audit.rs",
        "tick_axis_audit.rs",
        "check_cited_evidence.rs",
        "specs/gamediff/README.md",
    ] {
        assert!(
            names.iter().any(|name| name.ends_with(expected)),
            "the withdrawn-claim scan read none of {expected} out of {names:?}, so the leg is \
             checking less text than it claims — a scan with nothing to read passes for free",
        );
    }
    let findings = withdrawn_claim_findings(&texts);
    assert!(
        findings.is_empty(),
        "a withdrawn claim is back in the text this crate owns: {findings:?}",
    );

    // Positive controls. Each fixture is assembled at runtime rather than written as a literal,
    // because the file holding the control is itself scanned: a literal fixture would make the
    // leg red for the wrong reason, and the wrong fix for that is relaxing the rule.
    let bound_value = format!("{}{}", "$7", "f");
    let alias_bound_line = format!("Y = X >> 1 so X's 上界 is {bound_value}");
    assert!(
        WithdrawnClaimRule::AliasXBound.fires(&alias_bound_line),
        "the alias X-bound rule no longer fires on its own fixture, so the leg above is green \
         because the rule is broken, not because the claim is gone",
    );
    let opcode_pair = format!("{}{}", "9", "8");
    let opcode_line = format!("{opcode_pair} = TAY");
    assert!(
        WithdrawnClaimRule::OpcodeMnemonicReversal.fires(&opcode_line),
        "the opcode/mnemonic rule no longer fires on its fixture",
    );
    let channel_name = format!("fam{}", "vis");
    assert!(
        WithdrawnClaimRule::VoidedVisibilityChannel
            .fires(&format!("the v3 {channel_name} channel's nine-band zero")),
        "the voided-channel rule no longer fires on its fixture",
    );
    let caveat = format!("{} external witness", "no");
    let unwitnessed_line = format!("the {} revision has {caveat}", "attr");
    assert!(
        WithdrawnClaimRule::AttrRevisionUnwitnessed.fires(&unwitnessed_line),
        "the archive-caveat rule no longer fires on its fixture",
    );

    // Negative controls, which are what keeps the rules usable: a sha that happens to contain
    // the hex digits, and a rule name that is not a claim.
    let sha_line = format!(
        "evidence/p5b147_w4a5_writers.md sha256 {}{}",
        "3e20274b2effe08d1a477f4adfd1dbbaa99ea294b1c4ee1baae1f2a8ef83c38e", " (archived)"
    );
    for rule in WITHDRAWN_CLAIM_RULES {
        assert!(
            !rule.fires(&sha_line),
            "the {rule:?} rule fires inside a sha256, which is how a rule gets deleted",
        );
    }

    // Every rule has an owner arm: the reason they exist at all.
    for rule in WITHDRAWN_CLAIM_RULES {
        assert!(
            !rule.reason().is_empty(),
            "a withdrawn-claim rule lost its reason, so a failure would name the rule and not \
             the withdrawal",
        );
    }
}
/// Their P5b156 call count is `Σ jsrSites`, which their file also shows equals
/// `famAdj.match` — **not** the sum of the two return-site columns, and **not** the head count.
///
/// **Transcription** leg: every number is their column copied into
/// [`W4A5_FAMILY_CALL_ROWS`] and read back against their file. No tape ran here and no ROM byte
/// was decoded, so green means "this crate's copy still says what their artefact says, and the
/// copy is internally coherent". It is one instrument; the gate leg
/// `their_bypass_gate_channel_and_their_arrival_channel_name_the_same_two_numbers` is a second
/// *channel* of that same instrument, not a second instrument either.
///
/// What green does **not** buy: that any of these numbers is a dispatch count. Their `K4scope`
/// keeps the branch reading short of a meaning for the compared byte, and the `other_entries`
/// row on `boss` — a head arrival whose previous arrival was the NMI handler's `RTI` — is the
/// case where "arrival at the head" and "a call was made" already part company.
#[test]
fn their_family_call_count_is_the_sum_of_named_jsr_sites_not_of_return_sites() {
    let file = jsr_attr_file();
    let findings: Vec<TickUpstreamFinding> = w4a5_family_call_count_findings(&file)
        .into_iter()
        .filter(|f| f.arm() == TickUpstreamArm::Transcription)
        .collect();
    assert!(
        findings.is_empty(),
        "their attribution file no longer matches this crate's call-count register, or one of \
         its identities stopped holding: {findings:?}",
    );

    // Register self-consistency, so a citation of one column cannot quietly become a citation
    // of another. These are the three identities the batch exists to keep apart.
    for row in W4A5_FAMILY_CALL_ROWS {
        assert!(
            landed_sha(row.cites).is_some(),
            "{}: the call-count row lost its landed citation, so its numbers are mine alone",
            row.band_key,
        );
        assert_eq!(
            row.calls,
            row.jsr_site_b082 + row.jsr_site_a341,
            "{}: the call count is no longer the sum of the two named JSR stations, which is \
             the only thing that makes 'calls into the family' quotable",
            row.band_key,
        );
        assert_eq!(
            row.famhead,
            row.calls + row.other_entries,
            "{}: the head count is no longer calls plus unattributed arrivals, so quoting it \
             as calls would be off by exactly the column this assert names",
            row.band_key,
        );
        assert_eq!(
            row.post_b085,
            row.jsr_site_b082 + row.bypass_bcs,
            "{}: the return-site column is no longer JSR returns plus the bypass — the identity \
             that keeps {} return arrivals from being read as {} calls",
            row.band_key,
            row.post_b085,
            row.jsr_site_b082,
        );
        assert_eq!(
            row.post_a344, row.jsr_site_a341,
            "{}: the second return site moved relative to its own JSR station, which is the \
             same column split seen from the other side",
            row.band_key,
        );
    }

    // The two derived lists are derived, not remembered: recompute the shape from the register
    // and demand the published names.
    let head_not_calls: Vec<&'static str> = W4A5_FAMILY_CALL_ROWS
        .iter()
        .filter(|row| row.famhead != row.calls)
        .map(|row| row.band_key)
        .collect();
    assert_eq!(
        head_not_calls,
        W4A5_FAMILY_HEAD_NOT_CALLS.to_vec(),
        "the bands whose head count is not their call count are no longer the published one, so \
         the exception this crate warns about has moved",
    );
    let mut inflated: Vec<(&'static str, usize, usize)> = W4A5_FAMILY_CALL_ROWS
        .iter()
        .map(|row| (row.band_key, row.post_b085 + row.post_a344, row.calls))
        .filter(|(_, sum, calls)| sum > calls)
        .collect();
    let mut published_inflated = W4A5_FAMILY_POST_SUM_INFLATED.to_vec();
    // Order of the pairs says nothing here, so the comparison is order-free; the **members** and
    // both numbers in each pair are what is being checked.
    inflated.sort();
    published_inflated.sort();
    assert_eq!(
        inflated, published_inflated,
        "the bands where the return-site **sum** exceeds the call count are no longer the \
         published two — these are the pairs (128 vs 109, 47 vs 43) that must be quoted together",
    );

    // The absence convention, pinned to the band that proves it: their generator drops a
    // `jsrSites` row rather than publish zero, and `play1` is the band where that happens while
    // the registered value is 0. Any other band losing a row trips the count arms above.
    let play1 = file
        .band("play1")
        .unwrap_or_else(|| panic!("their file lost the play1 band"));
    assert!(
        !play1
            .jsr_site_keys_published
            .contains(&W4A5_JSR_SITE_KEYS[1].to_string()),
        "their play1 row now carries a `jsrsite_ph$a341` entry, so this crate's \
         'absence means zero' convention is no longer the reason that column reads 0 here and \
         needs rereading: {:?}",
        play1.jsr_site_keys_published,
    );
    for row in W4A5_FAMILY_CALL_ROWS {
        let Some(band) = file.band(row.band_key) else {
            continue;
        };
        for (index, registered) in [(0, row.jsr_site_b082), (1, row.jsr_site_a341)] {
            if !band
                .jsr_site_keys_published
                .contains(&W4A5_JSR_SITE_KEYS[index].to_string())
            {
                assert_eq!(
                    registered, 0,
                    "{}: their file omits {} but this crate registers {registered} for it, so a \
                     dropped row is now being read as a call that never happened",
                    row.band_key, W4A5_JSR_SITE_KEYS[index],
                );
            }
        }
    }

    // The label trap, joined by name rather than by hope: the second return site is spelled
    // after the **station** in their P5b155 file and after the **return address** in P5b156.
    let family = family_file();
    for row in W4A5_FAMILY_CALL_ROWS {
        let Some(calls) = file.band(row.band_key) else {
            continue;
        };
        let Some(fam) = family.band(row.band_key) else {
            continue;
        };
        for (key_155, key_156) in W4A5_FAMILY_POST_LABEL_TRAP {
            let published_155 = fam.fam_entry.get(key_155).copied().unwrap_or_default();
            let published_156 = calls.posts.get(key_156).copied().unwrap_or_default();
            assert_eq!(
                published_155, published_156,
                "{}: the same return-site column read under its two spellings no longer agrees \
                 ({} = {published_155} in P5b155, {} = {published_156} in P5b156), so the \
                 cross-file join this crate performs is joining different columns",
                row.band_key, key_155, key_156,
            );
        }
    }
    // And the trap is still a trap, checked in their bytes rather than in my reader's whitelist:
    // the same column is spelled after the **station** in one file and after the **return
    // address** in the other, so a join on identical key names would have looked for a name their
    // newer file does not use at all.
    let text_156 = evidence_text(W4A5_JSR_ATTR_FILE);
    let text_155 = evidence_text(W4A5_FAMILY_FILE);
    assert!(
        !text_156.contains(W4A5_FAMILY_ENTRY_KEYS[3]),
        "their P5b156 file now carries the {} spelling too, so the two files no longer disagree \
         about the name and [`W4A5_FAMILY_POST_LABEL_TRAP`] needs rereading",
        W4A5_FAMILY_ENTRY_KEYS[3],
    );
    assert!(
        text_156.contains(W4A5_JSR_POST_KEYS[1]) && text_155.contains(W4A5_FAMILY_ENTRY_KEYS[3]),
        "the two spellings this crate maps between are no longer each present in the file they \
         came from ({} missing from P5b156, or {} missing from P5b155), so the join this leg \
         performs is no longer the join their artefacts ask for",
        W4A5_JSR_POST_KEYS[1],
        W4A5_FAMILY_ENTRY_KEYS[3],
    );
    // The map itself has to keep the two spellings apart; collapsing the pair to a name-equality
    // join is the mistake, so the pair being distinct is the thing that goes red.
    let (spelled_155, spelled_156) = W4A5_FAMILY_POST_LABEL_TRAP[1];
    assert_ne!(
        spelled_155, spelled_156,
        "the second return site is mapped name-to-name, which is exactly the join that reads \
         boss's 34 as absent: {spelled_155} / {spelled_156}",
    );
    let boss = file
        .band("boss")
        .unwrap_or_else(|| panic!("their file lost the boss band"));
    assert_eq!(
        boss.posts
            .get(W4A5_JSR_POST_KEYS[1])
            .copied()
            .unwrap_or_default(),
        34,
        "the boss band's second return site is the number this leg uses to show what a \
         name-equality join would have thrown away; it moved",
    );
}

/// Two channels of their instrument, read as two channels: the bypass gate (P5b157, sampling
/// the accumulator at the comparison and classifying the branch outcome) and the arrival
/// adjacency (P5b156, classifying what preceded an arrival at the return site) name **the same
/// two numbers** — `taken` = `bypassBCS`, `notTaken` = the `ph$b082` JSR station.
///
/// **Transcription** leg. Read the class name before quoting the agreement: two channels of one
/// instrument agreeing retires an arithmetic slip, not a measurement. Both files are theirs,
/// both were produced by their harness, and this crate only carries copies.
///
/// What green does **not** buy: a meaning for the compared byte. The register keeps the gate's
/// value domain and the writers' value domain in **two columns** on purpose
/// ([`W4A5_GATE12_WRITER_ONLY_VALUES`]); merging them is how a fragment reading turns into a
/// statement about the game's state. Their letter leaves the byte's domain outside this fragment
/// unjudged, and this leg keeps it unjudged.
#[test]
fn their_bypass_gate_channel_and_their_arrival_channel_name_the_same_two_numbers() {
    let gate = gate12_file();
    let calls = jsr_attr_file();
    let findings: Vec<TickUpstreamFinding> = w4a5_gate12_findings(&gate, &calls)
        .into_iter()
        .filter(|f| f.arm() == TickUpstreamArm::Transcription)
        .collect();
    assert!(
        findings.is_empty(),
        "their bypass-gate file no longer matches this crate's register, stopped balancing, or \
         stopped agreeing with the arrival channel: {findings:?}",
    );

    for row in W4A5_GATE12_ROWS {
        assert!(
            landed_sha(row.cites).is_some(),
            "{}: the gate row lost its landed citation, so its numbers are mine alone",
            row.band_key,
        );
        let band = gate
            .band(row.band_key)
            .unwrap_or_else(|| panic!("their gate file lost the {} band", row.band_key));
        // The window, because a citation of a count owes the window it was taken over, and the
        // boot count, because their P5b140 rule attaches a citation duty to it.
        assert_eq!(
            band.frames, row.frames,
            "{}: the counted window moved",
            row.band_key
        );
        assert_eq!(
            band.boots, row.boots,
            "{}: the boot count moved",
            row.band_key
        );
        // The gate balances on its own, so `taken + notTaken` is a partition of the samples and
        // not a pair of independently drifting columns.
        assert_eq!(
            band.entry, band.gate,
            "{}: {} fragment entries against {} samples at the comparison — an entry that is \
             not a sample, which is the shape that turns 'the gate never disagreed' into a \
             statement about a different population",
            row.band_key, band.entry, band.gate,
        );
        assert_eq!(
            band.gate,
            band.taken + band.not_taken + band.other_outcome,
            "{}: the two outcome columns no longer partition the samples",
            row.band_key,
        );
        assert_eq!(
            band.gate_a_hist.values().sum::<usize>(),
            band.gate,
            "{}: the accumulator histogram no longer counts the same samples as the gate",
            row.band_key,
        );
        // The one reading that lets the compared operand be **named** at all, and only inside
        // this window.
        assert_eq!(
            band.accumulator_mismatch, 0,
            "{}: the accumulator disagreed with the zero-page byte at {} of {} samples, so \
             inside this window that cell can no longer be named as the operand",
            row.band_key, band.accumulator_mismatch, band.gate,
        );
        assert_eq!(
            band.entry_prev,
            vec![W4A5_GATE12_ENTRY_PREV.to_string()],
            "{}: the fragment gained or lost an in-edge, so 'the single jump-table entry' is no \
             longer the shape their file publishes",
            row.band_key,
        );
        // Two columns stay two columns.
        for value in band
            .gate_a_hist
            .keys()
            .chain(band.taken_a_hist.keys())
            .chain(band.not_taken_a_hist.keys())
        {
            assert!(
                !W4A5_GATE12_WRITER_ONLY_VALUES.contains(&value.as_str()),
                "{}: a shape this crate keeps in the writer-only column ({}) appeared at the \
                 gate, which merges the byte's domain with the fragment's",
                row.band_key,
                value,
            );
        }
        for value in band.taken_a_hist.keys() {
            assert!(
                W4A5_GATE12_TAKEN_A_VALUES.contains(&value.as_str()),
                "{}: the taken side showed accumulator value {} , which this crate has never \
                 registered as a reading from that side",
                row.band_key,
                value,
            );
        }
        for value in band.not_taken_a_hist.keys() {
            assert!(
                W4A5_GATE12_NOT_TAKEN_A_VALUES.contains(&value.as_str()),
                "{}: the not-taken side showed accumulator value {} , which this crate has never \
                 registered as a reading from that side",
                row.band_key,
                value,
            );
        }
    }

    // The cross-channel pin, stated in the leg as well as in the arms, because this is the one
    // thing their letter offers this crate and the one thing easiest to over-read.
    for row in W4A5_GATE12_ROWS {
        let band = gate
            .band(row.band_key)
            .unwrap_or_else(|| panic!("their gate file lost the {} band", row.band_key));
        let calls = calls
            .band(row.band_key)
            .unwrap_or_else(|| panic!("their attribution file lost the {} band", row.band_key));
        let site = calls
            .jsr_sites
            .get(W4A5_JSR_SITE_KEYS[0])
            .copied()
            .unwrap_or_default();
        assert_eq!(
            band.taken, calls.bypass_bcs,
            "{}: the gate counted {} bypass outcomes and the arrival channel counted {} — the \
             two channels of one instrument now name different numbers",
            row.band_key, band.taken, calls.bypass_bcs,
        );
        assert_eq!(
            band.not_taken, site,
            "{}: the gate counted {} fall-throughs and the arrival channel counted {} arrivals \
             at the JSR station",
            row.band_key, band.not_taken, site,
        );
    }

    // `pause` is their zero-bypass control, and the reason this leg keeps a band where the
    // interesting number is zero: an agreement that only shows up where counts are large has
    // not been tested.
    let pause = gate
        .band("pause")
        .unwrap_or_else(|| panic!("their gate file lost the pause control band"));
    assert_eq!(pause.taken, 0, "pause is the zero-bypass control");
    assert_eq!(
        pause.not_taken, pause.gate,
        "pause is the band where every sample fell through, so its agreement is the degenerate \
         kind and has to be labelled as such when quoted"
    );

    // The writer rosters are **not** the same across bands, and the difference is registered as
    // a band reading with no explanation attached: the two bank-7 stations appear on `boss` and
    // `over` and not on `pause`. Why is outside this leg.
    let roster = |band: &str| -> Vec<String> {
        gate.band(band)
            .map(|b| b.writers.clone())
            .unwrap_or_default()
    };
    let boss_roster = roster("boss");
    let pause_roster = roster("pause");
    assert!(
        boss_roster.len() > pause_roster.len()
            && pause_roster
                .iter()
                .all(|station| boss_roster.contains(station)),
        "the writer roster shape across bands changed, so the subset relation this crate \
         registers by name is no longer the reading: boss {boss_roster:?} / pause {pause_roster:?}",
    );
    for station in ["ph$1d205", "ph$1d21f"] {
        assert!(
            boss_roster.contains(&station.to_string())
                && !pause_roster.contains(&station.to_string()),
            "{station} changed which bands publish it, which is a different reading and needs \
             rereading before it is quoted",
        );
    }
}
/// Their P5b158 dispatcher file and their P5b159 landing file, read as **one** value.
///
/// They are read together because the interesting fact is a per-cell relation between them: a
/// reader that handed back two separate values would let a caller join two band sets that never
/// came from the same pair of files.
fn dispatch_files() -> W4A5DispatchFiles {
    let dir = evidence_dir();
    let dispatcher = dir.join(
        W4A5_DISPATCHER_FILE
            .rsplit('/')
            .next()
            .unwrap_or(W4A5_DISPATCHER_FILE),
    );
    let targets = dir.join(
        W4A5_DISPATCH_TARGETS_FILE
            .rsplit('/')
            .next()
            .unwrap_or(W4A5_DISPATCH_TARGETS_FILE),
    );
    W4A5DispatchFiles::read(&dispatcher, &targets)
        .unwrap_or_else(|e| panic!("their two dispatch files could not be read together: {e}"))
}

/// Two ledgers of the same dispatches from one instrument, differing where an NMI landed — and
/// nowhere else.
///
/// Their P5b158 counted every arrival at a jump-table target; their P5b159 opened an interval at
/// each landing and closed it with a JSR/RTS depth model. Their P5b159 sentence `L1` claims the
/// per-landing counts are "逐落点笔数与 p158 派发器逐格相等". They are not, on `boss`, in exactly
/// two cells, and those cells are where that band's two NMI preemptions sit: the dispatcher counts
/// a landing whose interval never opened, because their `pendTgt` is deliberately left pending
/// across the interrupt. The law this crate pins is therefore
/// `dispatcherHist[target] == intervalEvents[target] + nmiLandedAt[target]` with
/// `Σ nmiLandedAt == the band's nmi count`.
///
/// **Transcription** leg: both files are theirs, both came from their harness, and this crate
/// carries copies. What green does **not** buy: that an interval is a routine, that a landing is
/// a called function, or any meaning for a preemption beyond "an NMI arrived between the dispatch
/// and the landing". It also does not buy the delta being *attributable* to a specific frame —
/// their file publishes the band total, not a frame list, and this crate does not invent one.
#[test]
fn their_dispatch_ledger_and_their_landing_ledger_differ_only_where_an_nmi_landed() {
    let files = dispatch_files();
    assert_eq!(
        files.dispatcher_schema, W4A5_DISPATCHER_SCHEMA,
        "this leg reads the dispatcher columns out of a file that no longer calls itself {}",
        W4A5_DISPATCHER_SCHEMA,
    );
    assert_eq!(
        files.targets_schema, W4A5_DISPATCH_TARGETS_SCHEMA,
        "this leg reads the interval ledger out of a file that no longer calls itself {}",
        W4A5_DISPATCH_TARGETS_SCHEMA,
    );
    let findings: Vec<TickUpstreamFinding> = w4a5_dispatch_findings(&files)
        .into_iter()
        .filter(|f| f.arm() == TickUpstreamArm::Transcription)
        .collect();
    assert!(
        findings.is_empty(),
        "their two dispatch files no longer match this crate's register, stopped balancing, or \
         stopped differing only where an NMI landed: {findings:?}",
    );

    for row in W4A5_DISPATCH_ROWS {
        assert!(
            landed_sha(row.cites).is_some(),
            "{}: the dispatch row lost its landed citation, so its numbers are mine alone",
            row.band_key,
        );
        let band = files
            .band(row.band_key)
            .unwrap_or_else(|| panic!("their dispatch files lost the {} band", row.band_key));
        // A citation of a count owes the window it was taken over, and the boot count, because
        // their own rule attaches a citation duty to it.
        assert_eq!(
            band.frames, row.frames,
            "{}: the counted window moved",
            row.band_key
        );
        assert_eq!(
            band.boots, row.boots,
            "{}: the boot count moved",
            row.band_key
        );
        assert_eq!(
            band.landed_ok + band.nmi_preempted + band.other_landed,
            band.dispatches,
            "{}: the three successor columns no longer cover the {} dispatches",
            row.band_key,
            band.dispatches,
        );
        // Intervals open on the landed side only. This is the half of the law that makes the
        // other half a difference rather than a coincidence.
        assert_eq!(
            band.opened, band.landed_ok,
            "{}: {} intervals opened against {} landed dispatches, so the interval ledger is no \
             longer opening one per landing",
            row.band_key, band.opened, band.landed_ok,
        );
        assert_eq!(
            band.closed, band.opened,
            "{}: {} intervals opened and {} closed",
            row.band_key, band.opened, band.closed,
        );
        assert!(
            band.closed_at_boot <= band.boots.saturating_sub(1),
            "{}: {} intervals were cut by a reset, which {} boot(s) cannot account for",
            row.band_key,
            band.closed_at_boot,
            band.boots,
        );

        // The per-cell relation, restated here so the leg fails with the story attached rather
        // than with a variant name.
        let mut delta_total = 0;
        let mut delta_cells: Vec<String> = Vec::new();
        for (target, dispatched) in &band.landing_hist {
            let events = band
                .cells
                .iter()
                .find(|cell| cell.target == *target)
                .map_or(0, |cell| cell.events);
            assert!(
                dispatched >= &events,
                "{}: landing {} opened {} intervals but the dispatcher counted only {} arrivals, \
                 which is the impossible direction",
                row.band_key,
                target,
                events,
                dispatched,
            );
            let delta = dispatched - events;
            delta_total += delta;
            if delta > 0 {
                delta_cells.push(target.clone());
            }
        }
        assert_eq!(
            delta_total, band.nmi_preempted,
            "{}: the two files differ by {} landings and the band published {} preemptions, so \
             the difference between the two counts is no longer fully explained by the NMIs",
            row.band_key, delta_total, band.nmi_preempted,
        );
        let registered: Vec<String> = W4A5_DISPATCH_NMI_LANDED_CELLS
            .iter()
            .filter(|(band_key, _)| *band_key == row.band_key)
            .map(|(_, target)| (*target).to_owned())
            .collect();
        assert_eq!(
            delta_cells, registered,
            "{}: the deltas sit at {delta_cells:?} and this crate registers {registered:?}; the \
             same total arrived at by a different story needs rereading before it is quoted",
            row.band_key,
        );
    }

    // Their `L1` sentence is true on two of three bands and false on the third in two cells. The
    // zero case is stated on purpose: a leg that only exercised the exception would not notice a
    // band where the two counts silently drifted apart.
    let over = files
        .band("over")
        .unwrap_or_else(|| panic!("their dispatch files lost the over control band"));
    assert_eq!(
        over.nmi_preempted, 0,
        "over is the zero-preemption control band"
    );
    for cell in &over.cells {
        assert_eq!(
            over.landing_hist
                .get(&cell.target)
                .copied()
                .unwrap_or_default(),
            cell.events,
            "over is the band where 逐格相等 actually holds, and it stopped holding at {}",
            cell.target,
        );
    }
    // Both of the boss band's preemptions are accounted for one per cell, which is the shape a
    // reader would otherwise summarise as "roughly two landings missing somewhere".
    let boss = files
        .band("boss")
        .unwrap_or_else(|| panic!("their dispatch files lost the boss band"));
    let deltas: Vec<(String, usize)> = boss
        .cells
        .iter()
        .filter_map(|cell| {
            boss.landing_hist
                .get(&cell.target)
                .map(|dispatched| (cell.target.clone(), dispatched - cell.events))
        })
        .filter(|(_, delta)| *delta > 0)
        .collect();
    assert_eq!(
        deltas,
        W4A5_DISPATCH_NMI_LANDED_CELLS
            .iter()
            .map(|(_, target)| ((*target).to_owned(), 1usize))
            .collect::<Vec<(String, usize)>>(),
        "the boss band's two preemptions no longer show up as one missing landing in each of two \
         cells, which is the reading this crate registers by name",
    );
}

/// Their depth model's closure reasons partition every interval, only the no-op landing ever
/// hands control back, and the aggregate this crate registers is derived from those buckets
/// rather than typed in.
///
/// **Transcription** leg, and the class name is load-bearing: the buckets are what *their* model
/// gives up on, not properties of the program. `dispatch-inside` means the interval reached the
/// dispatcher again and `cap` means it reached 400 instructions; their own scope note says the
/// pair "只说明收口理由，不说明该例程有无返回语义", and this crate quotes them no more than that.
///
/// What green does **not** buy: a name for any landing, for the selector byte, or for the host
/// fragment; and it does not buy the withdrawn figure — their code commit message for the
/// landing batch said `dispatch-inside(2808)` and their own HANDOFF corrects it to **2807**, so
/// this leg asserts the typo is not what the file's cells add up to. It also does not buy
/// `setSize` as "what this routine wrote": an interval crosses the landing's static start by
/// falling through, which is why the shared floor below is registered as a *shape* and nothing
/// more.
#[test]
fn their_dispatch_depth_buckets_partition_every_interval_and_only_the_noop_target_returns() {
    let files = dispatch_files();
    let (derived, reason_columns) = w4a5_dispatch_aggregate(&files);
    assert!(
        reason_columns > 0,
        "no landing carried a closure reason, so the split below was derived from an empty sample"
    );
    assert_eq!(
        derived, W4A5_DISPATCH_AGGREGATE,
        "the closure split derived from their landing file is no longer the split this crate \
         registers: derived {derived:?} / registered {W4A5_DISPATCH_AGGREGATE:?}",
    );
    assert_eq!(
        derived.dispatch_inside + derived.cap + derived.rts,
        derived.sample,
        "the three registered buckets no longer partition the intervals that opened",
    );
    assert_eq!(
        derived.dispatch_inside + derived.cap,
        2923,
        "their letter's arithmetic (dispatch-inside + cap = 2923 of the non-returning closures) \
         no longer holds on the file's own cells",
    );
    assert_eq!(
        derived.sample, 3988,
        "the interval total their two files add up to moved, so every citation of the split in \
         this crate's prose needs rereading",
    );
    assert_ne!(
        derived.dispatch_inside, 2808,
        "the withdrawn 2808 from their commit message is now what the file says; their HANDOFF \
         correction to 2807 has to be re-argued before anything quotes this split again"
    );

    for row in W4A5_DISPATCH_ROWS {
        let band = files
            .band(row.band_key)
            .unwrap_or_else(|| panic!("their dispatch files lost the {} band", row.band_key));
        for cell in &band.cells {
            let total: usize = cell.reason.values().sum();
            assert_eq!(
                total, cell.events,
                "{}: landing {} closed {} of its {} intervals by the registered reasons, so the \
                 aggregate above would be sampling the buckets rather than partitioning them",
                row.band_key, cell.target, total, cell.events,
            );
            let rts = cell.reason.get("rts").copied().unwrap_or_default();
            if cell.target == W4A5_DISPATCH_NOOP_TARGET {
                // The one landing this crate can point at by selector rather than by name, and
                // the only one whose one-instruction shape could even be misread as ownership.
                assert_eq!(
                    rts, cell.events,
                    "{}: the no-op landing {} no longer hands back on every interval",
                    row.band_key, cell.target,
                );
                assert_eq!(
                    (cell.single_instruction, cell.max_ins, cell.set_size),
                    (cell.events, 1, 1),
                    "{}: the no-op landing is no longer one instruction with a one-cell set, so \
                     the selector `$00` no longer identifies that shape",
                    row.band_key,
                );
                assert_eq!(
                    cell.set_min, W4A5_DISPATCH_NOOP_SET_CELL,
                    "{}: the no-op landing's single cell moved",
                    row.band_key,
                );
            } else {
                assert_eq!(
                    rts, 0,
                    "{}: landing {} handed control back {} time(s), so 'of the twelve landings, \
                     one returns and eleven do not' is no longer the reading",
                    row.band_key, cell.target, rts,
                );
                assert_eq!(
                    cell.set_min, W4A5_DISPATCH_SET_FLOOR,
                    "{}: landing {}'s execution set no longer bottoms at the shared cell {}, so \
                     the shape that forbids reading `setSize` as ownership is a different shape",
                    row.band_key, cell.target, W4A5_DISPATCH_SET_FLOOR,
                );
            }
            let cap_bucket = cell.reason.get("cap").copied().unwrap_or_default();
            assert_eq!(
                cap_bucket > 0,
                cell.max_ins >= W4A5_DISPATCH_DEPTH_CAP,
                "{}: landing {} has a {}-interval `cap` bucket and a longest interval of {} \
                 instructions, so the bucket would count intervals their model never ran out of \
                 patience on",
                row.band_key,
                cell.target,
                cap_bucket,
                cell.max_ins,
            );
            assert!(
                cell.max_ins <= W4A5_DISPATCH_DEPTH_CAP,
                "{}: landing {} measured an interval of {} instructions past the {}-instruction \
                 ceiling this crate registers",
                row.band_key,
                cell.target,
                cell.max_ins,
                W4A5_DISPATCH_DEPTH_CAP,
            );
        }
    }

    // Bands stay bands. `pause` never selected two of the twelve indices, so it has ten landings
    // where the other two bands have twelve; unioning the three would erase the only reading in
    // this pair of files that is not a total.
    let boss = files
        .band("boss")
        .unwrap_or_else(|| panic!("their dispatch files lost the boss band"));
    let pause = files
        .band("pause")
        .unwrap_or_else(|| panic!("their dispatch files lost the pause band"));
    assert!(
        pause.cells.len() < boss.cells.len(),
        "pause now has as many landings as boss, so the band-not-unioned rule this crate states \
         when quoting either count has nothing left to state about: boss {} / pause {}",
        boss.cells.len(),
        pause.cells.len(),
    );
    for index in ["0a", "0c"] {
        assert!(
            !pause.y_hist.contains_key(index) && boss.y_hist.contains_key(index),
            "index {index} changed which bands dispatch with it, which is a different reading \
             than the one cited as 'pause selected ten of the twelve'"
        );
    }
    // The map is one map, and the selector `$00` still names the returning landing in both files.
    for (index, target) in W4A5_DISPATCH_INDEX_TARGET_MAP {
        if !boss.y_hist.contains_key(index) {
            continue;
        }
        let opened_at = boss
            .cells
            .iter()
            .find(|cell| cell.target == target)
            .map(|cell| cell.events);
        assert!(
            opened_at.is_some(),
            "index {index} was dispatched with on boss but the interval ledger opened nothing at              {target}",
        );
    }
    let noop = boss
        .cells
        .iter()
        .find(|cell| cell.target == W4A5_DISPATCH_NOOP_TARGET)
        .unwrap_or_else(|| panic!("the boss band lost the no-op landing"));
    assert_eq!(
        boss.y_hist
            .get(W4A5_DISPATCH_NOOP_INDEX)
            .copied()
            .unwrap_or_default(),
        noop.events,
        "the selector `$00` no longer counts the same thing in the dispatch histogram as the \
         no-op landing counts in the interval ledger",
    );
}

/// The provenance their landing file claims for itself still resolves to the bytes on disk — and
/// stays a reading instead of quietly becoming a pin.
///
/// **Transcription** leg. Their file names the tool that generated it, the summarizer that
/// published it, the dispatcher file it is pinned to, and the three tapes it replayed. This
/// crate checks those claims *as claims*: their tools and tapes are theirs to regenerate, and
/// pinning them would hang this crate's legs on their editor — the same rule this crate applies
/// to their checksum booklets. Note what that leaves on this crate's own hook: their `tapeSha`
/// values are **16-hex prefixes**, so they can never satisfy the citation form
/// `evidence/<file> sha256 <64 hex>` that this crate's scanner reads, and a prefix that grew into
/// a pin would be a pin on a file this crate does not read.
///
/// What green does **not** buy: that the named tool produced the file (this crate does not run
/// their generator), or that the tape bytes are a correct recording of anything.
#[test]
fn their_dispatch_provenance_names_bytes_that_are_still_on_disk() {
    let files = dispatch_files();
    let findings: Vec<TickUpstreamFinding> = w4a5_dispatch_provenance_findings(&files)
        .into_iter()
        .filter(|f| f.arm() == TickUpstreamArm::Transcription)
        .collect();
    assert!(
        findings.is_empty(),
        "their landing file's own provenance no longer resolves to the bytes on disk: \
         {findings:?}",
    );

    // The claim set is exactly what this crate read: four file identities plus a tape path and a
    // tape prefix per band. A new key would mean the file started claiming something this leg does
    // not look at, which is how a provenance block becomes decorative.
    let mut claimed: Vec<&str> = files.provenance.keys().map(String::as_str).collect();
    claimed.sort_unstable();
    assert_eq!(
        claimed,
        vec!["p158FileSha", "producer", "producerSha", "summarizerSha"],
        "their provenance block's file-level keys moved, so this leg is checking a smaller claim \
         set than the file makes",
    );
    let claim_bands: BTreeSet<&str> = files
        .tape_claims
        .keys()
        .filter_map(|key| key.split('.').next())
        .collect();
    assert_eq!(
        claim_bands,
        BTreeSet::from(["boss", "over", "pause"]),
        "their provenance block names a different set of bands than the three the counts come from",
    );
    assert_eq!(
        files.tape_claims.len(),
        2 * claim_bands.len(),
        "their provenance block stopped naming exactly a tape and a tape hash per band",
    );

    // The tape hashes stay prefixes: 16 hex, never 64. That is the difference between a reading
    // and a claim on this crate's hook, and it is the difference their own file draws.
    for (key, value) in &files.tape_claims {
        if key.ends_with(".tapeSha") {
            assert_eq!(
                value.len(),
                16,
                "{key} is no longer the 16-hex prefix form this crate registers as a reading, so \
                 it would have to be re-argued as a pin before anything read it",
            );
            assert!(
                value.chars().all(|c| c.is_ascii_hexdigit()),
                "{key} is not hex: {value}",
            );
        }
    }

    // Resolve each claim a second time, in this leg, rather than trusting the library's path
    // rules: the same claim checked by two code paths is the cheapest second witness available
    // here, and their P5b154 lesson is that one instrument read twice is not one.
    let workshop = workshop_dir();
    let evidence = evidence_dir();
    for (key, path) in [
        ("generator", workshop.join("tools/p159_targets.js")),
        ("summarizer", workshop.join("tools/p159_summarize.js")),
        (
            "the dispatcher file it pins itself to",
            evidence.join("p5b158_dispatcher.json"),
        ),
    ] {
        let (actual, _) = hash_file(&path).unwrap_or_else(|e| panic!("{key} is not on disk: {e}"));
        assert_eq!(actual.len(), 64, "{key}: hash_file returned a short digest");
    }
    for (band, tape) in [
        ("boss", "p5b113_tape_bossinj_s3.json"),
        ("over", "tape_gameover.json"),
        ("pause", "tape_pause.json"),
    ] {
        let claimed = files
            .tape_claims
            .get(&format!("{band}.tapeSha"))
            .cloned()
            .unwrap_or_default();
        let path = if band == "boss" {
            evidence.join(tape)
        } else {
            workshop.join("tapes").join(tape)
        };
        let (actual, _) =
            hash_file(&path).unwrap_or_else(|e| panic!("{band}: tape {tape} is not on disk: {e}"));
        assert!(
            actual.starts_with(&claimed),
            "{band}: the tape their file names no longer starts with the prefix it claims \
             (claimed {claimed}, actual {actual})",
        );
    }

    // And the discipline, in the direction that can only be checked from here: none of the six
    // names above is a live pin in this crate's sources, and every live pin is an evidence file.
    let scan = scan_cited_evidence(&cited_evidence_source_roots());
    let cited: BTreeSet<&str> = scan.pins.iter().map(|pin| pin.file.as_str()).collect();
    for file in cited.clone() {
        assert!(
            file.starts_with("evidence/"),
            "this crate pins {file}, which is not an evidence file: their tools and tapes are \
             theirs to regenerate and must not hold this crate's legs",
        );
    }
    for name in [
        "p159_targets.js",
        "p159_summarize.js",
        "p5b113_tape_bossinj_s3.json",
        "tape_gameover.json",
        "tape_pause.json",
    ] {
        assert!(
            !cited.iter().any(|file| file.ends_with(name)),
            "this crate now pins {name}, which is a file its own provenance discipline keeps as a \
             reading",
        );
    }
    // The two files this batch added are cited by full sha, which is what makes their numbers
    // citable at all.
    for file in [W4A5_DISPATCHER_FILE, W4A5_DISPATCH_TARGETS_FILE] {
        assert!(
            cited.contains(file),
            "{file} is read by three legs and cited by none, so its numbers are mine alone",
        );
    }
}

/// The dispatch table, its host, its selector, and every landing's first byte, asked **of the ROM
/// image** instead of of their file.
///
/// Every other leg in this batch is Transcription: my copy of their numbers against their numbers.
/// This one is the exception, and the reason the batch is worth landing. [`PrgImage`] reads the
/// 256 KiB physical image out of the tape golden's own `t:"prg"` line, so the twelve items this
/// crate registers, the twenty items their file declares, the host's thirteen bytes, the
/// selector's six, and the byte in front of the table are all answered without opening their
/// summary. Their `table.host`／`table.selector` columns carry the same bytes and their
/// `byteSource` field says its own two channels are their in-tape tool and their summarizer, so
/// this image read is the third channel and the only one that does not run their code.
///
/// What green does **not** buy: that the table is a dispatch table in any semantic sense (their
/// scope note leaves the selector byte's meaning unproven), a name for a landing, or that the
/// fragment is entered only through this host. It buys that the addresses the two ledgers quote are
/// addresses in the ROM, and that the table starts where they say it starts.
#[test]
fn their_published_landing_map_and_first_bytes_are_what_the_rom_image_holds() {
    let files = dispatch_files();
    let image = rom();
    assert_eq!(
        image.window::<13>(W4A5_DISPATCH_HOST_PHYS),
        W4A5_DISPATCH_HOST_BYTES,
        "the host fragment no longer holds the thirteen bytes this crate reads off the image, so \
         the table geometry the two ledgers are quoted against is not the geometry in the ROM",
    );
    assert_eq!(
        image.window::<6>(W4A5_DISPATCH_SELECTOR_PHYS),
        W4A5_DISPATCH_SELECTOR_BYTES,
        "the selector ahead of the host moved. 'Y is the record's first byte shifted left' is only \
         ever a reason the histogram keys come out even, but it is the only reason this crate has \
         for that, and it needs rereading before any histogram key is quoted as an index",
    );
    assert_eq!(
        image.window::<1>(W4A5_DISPATCH_TABLE_BASE_PHYS - 1)[0],
        W4A5_DISPATCH_TABLE_PRECEDING_BYTE,
        "the byte in front of the table stopped being the high operand byte of the host's \
         JMP ($002B), so where the table starts is a different claim than the one their \
         self-correction landed",
    );
    // The twelve entries this crate registers, reconstructed from the item bytes themselves.
    for (index, target) in W4A5_DISPATCH_INDEX_TARGET_MAP {
        let y = u32::from_str_radix(index, 16)
            .unwrap_or_else(|e| panic!("the registered index {index} is not hex: {e}"));
        let item = image.window::<2>(W4A5_DISPATCH_TABLE_BASE_PHYS + y);
        let found = format!("${:04x}", u16::from_le_bytes(item));
        assert_eq!(
            found, *target,
            "index {index} reads {found} out of the image's own item bytes and this crate \
             registers {target}",
        );
    }
    // Their file's own declared items, which is more than anyone ever dispatched with: that gap is
    // what makes the twelve observed indices a **selection** rather than the table.
    assert_eq!(
        files.table.len(),
        W4A5_DISPATCH_TABLE_ENTRIES,
        "their dispatcher declares {} items and this leg reads {}; the declared-past-observed \
         shape is the only thing separating 'twelve indices were used' from 'the table has twelve \
         items'",
        files.table.len(),
        W4A5_DISPATCH_TABLE_ENTRIES,
    );
    for (y_text, target) in &files.table {
        let y = u32::from_str_radix(y_text, 16)
            .unwrap_or_else(|e| panic!("their table's Y {y_text} is not hex: {e}"));
        let item = image.window::<2>(W4A5_DISPATCH_TABLE_BASE_PHYS + y);
        let found = format!("${:04x}", u16::from_le_bytes(item));
        assert_eq!(
            found, *target,
            "their table's own {y_text} item lands on {target} and the image holds {found}",
        );
    }
    // A landing's first byte is the one static column their file publishes that this crate reads,
    // and it is the column that lets the no-op landing be called a return at all. Read on the band
    // with the most landings; the other two bands would only repeat it.
    let boss = files
        .band("boss")
        .unwrap_or_else(|| panic!("their dispatch files lost the boss band"));
    for cell in &boss.cells {
        let phys = u32::from_str_radix(cell.target.trim_start_matches('$'), 16)
            .unwrap_or_else(|e| panic!("landing {} is not a hex address: {e}", cell.target));
        let found = format!("${:02x}", image.window::<1>(phys)[0]);
        assert_eq!(
            found, cell.first_byte,
            "landing {} holds {found} in the image and their file publishes {}; the byte that \
             stands for 'this landing is a return' is the one byte here that cannot be a \
             transcription",
            cell.target, cell.first_byte,
        );
    }
    assert_eq!(
        image.window::<1>(0x0_ae9d)[0],
        0x60,
        "the no-op landing's first byte is no longer RTS, so the one landing this crate can name \
         by what it does has to be renamed by someone with a reading"
    );
}
