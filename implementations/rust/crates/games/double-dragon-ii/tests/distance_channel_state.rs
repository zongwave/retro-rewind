//! The distance parameter as the machine holds it: a cell whose content is the
//! last write, which the motion kernel reads and leaves alone.
//!
//! Three witnesses over the same golden, and they are not interchangeable:
//!
//! 1. [`double_dragon_ii::motion`] (R-MOVE-1) and `tests/model_vs_trace.rs` — the
//!    numeric law of a write-back **given** θ and d;
//! 2. `tests/param_identity.rs` — that a kernel event's θ/d match the **frame-end
//!    snapshot** bytes of its slot;
//! 3. this file — that the same event's d is the value the slot's **last write**
//!    produced, recomputed from the write-event channel (`we`) and the `@n` line,
//!    with no snapshot involved at all.
//!
//! Layer 3 matters because the two instruments disagree by two orders of
//! magnitude about how often the parameter moves: the window's 869 writes
//! compress into 166 frame-end-visible changes (P5b53 §3), so a claim about *the
//! write* cannot be checked against a frame-end value, and vice versa. Nothing
//! here imports an intermediate result of the JS verifier.
//!
//! ## What this file does not prove
//!
//! * it does not prove the roster of writing stations is complete — the chain
//!   identity that closes it (P5b53 §3 C7) is the forensic line's reading, cited
//!   here and not re-derived; every "0 exceptions" below is therefore "0
//!   exceptions among hooked events";
//! * it does not prove **why** a handler ran, when the next one will, or what any
//!   loaded value means. `R-MOVE-2`/`R-MOVE-3` stay unnamed and nothing here
//!   reaches [`double_dragon_ii::Game::tick`];
//! * the frame-bucket census (`no_slot_is_solved_twice_in_one_bucket`) is about
//!   the recorder's container, not about execution windows: a window can straddle
//!   two buckets, so it neither implies nor is implied by P5b71's
//!   one-kernel-per-window reading;
//! * the structural leg proves a **shape** (no per-slot distance cell in the
//!   domain layer), which is not a behaviour and not a golden comparison;
//! * band scope: `tape_play1` only. Bands 1/2/3 have no golden in `tapes/`, so
//!   every four-band number quoted below is a citation, never a measurement;
//! * slot scope: the last-write statement is licensed for the seven modelled
//!   slots. Inside this golden's recorded range (`mev` starts at f3225) band 0
//!   calls only ever touch slots {0, 2, 3}, so the boundary below is never
//!   exercised here — and that is a reading of the **recorder's range**, not of
//!   the band: P5b72 measures 20 out-of-roster kernel calls on band 0 itself
//!   (172 across its four bands), sitting in the f<3225 prehistory this tape
//!   does not carry, each with no same-slot writer in the distance family. So a
//!   wider tape must not be read as seven slots, and the reader reports such
//!   calls ([`double_dragon_ii::golden_audit::KernelReadReport::out_of_model`])
//!   instead of indexing a seven-entry table with them.

use double_dragon_ii::golden_audit::{
    distance_cell_findings, distance_home_findings, distance_read_findings, kernel_bucket_census,
    kernel_distance_reads, lifecycle_findings, station_label, write_claim_findings,
    writes_inside_kernel_span, ClaimBasis, DistanceCellFinding, DistanceHomeFinding,
    DistanceReadFinding, KernelBucketCensus, KernelReadGap, LifecycleFinding, LifecycleRow,
    RowStatus, SourceFile, DIST_READ_ROWS, WINDOW_FAMILIES, WRITE_CLAIMS,
};
use double_dragon_ii::trace::{
    default_trace_v6_path, read_flow_trace, read_load_writes, FlowKernel, LoadWrite,
};
use std::sync::OnceLock;

// ---------------------------------------------------------------------------
// Pinned readings (band 0 = tape_play1)
// ---------------------------------------------------------------------------

/// Kernel events in the golden, and inside the cited window f3227..5599.
const KERNELS: usize = 1623;
const KERNELS_WINDOW: usize = 1620;

/// First ordinal of the published window: the first event recorded at f3227.
const WINDOW_FIRST_ORDINAL: u64 = 158;

/// Parameter writes on the `we` channel, whole tape and inside the window.
const WRITES: usize = 879;
const WRITES_WINDOW: usize = 869;
const ROSTER_STATIONS: usize = 19;
const ROSTER_STATIONS_WINDOW: usize = 18;

/// Stations that are actually the value some kernel read.
const EFFECTIVE_STATIONS: usize = 7;

/// Read-to-read stretches with no hooked write between them, how many held their
/// distance, and how many the angle moved across. The last number is the reason
/// the second one is not a tautology about a frozen tape.
const GAPS: usize = 808;
const GAPS_HELD: usize = 808;
const GAPS_ANGLE_MOVED: usize = 14;

/// The full effective-writer census, most frequent first: the halving station,
/// the table load, and five load stations.
const EFFECTIVE_WRITERS: [(&str, usize); EFFECTIVE_STATIONS] = [
    ("ph$081ce", 724),
    ("ph$08204", 612),
    ("ph$0826e", 113),
    ("ph$08e5a", 64),
    ("ph$08812", 48),
    ("ph$087ce", 42),
    ("ph$083db", 20),
];

/// Frame buckets holding a kernel call, and how many of them hold more than one
/// slot's call.
const BUCKETS: usize = 882;
const MULTI_SLOT_BUCKETS: usize = 581;

/// The station behind P5b71's reuse reading: 69 writes, 612 reads.
const TABLE_LOAD_WRITES: usize = 69;
const TABLE_LOAD_READS: usize = 612;

/// Rows this register declares as modelled, pinned by id: the last-write reading
/// belongs to the numeric law (`motion`), and the read-does-not-consume reading
/// belongs to the carrier R-DIST-1 landed (`distcell`).
const MODELLED_ROWS: [&str; 2] = ["D-1", "D-2"];

/// Every row the read register carries, in order. An **open gap must not be able
/// to disappear**: a `Modelled` row cannot be deleted while the register names
/// its item (the test below), but nothing pinned the `Unmodelled` ones, so
/// dropping a row — the register's whole reason for existing — was invisible
/// (P5c39, after P5b91 §3 added a caller-side gap nobody had asked for). Pinned
/// as ids, not as a count, so renumbering cannot pass by keeping the width.
const REGISTER_ROWS: [&str; 9] = [
    "D-1", "D-2", "D-3", "D-4", "D-5", "D-6", "D-7", "D-8", "D-9",
];

/// The motion and parameter sources, the two modules forbidden a distance cell.
const DOMAIN_SNAPSHOT: &[SourceFile] = &[
    ("motion", include_str!("../src/motion.rs")),
    ("param", include_str!("../src/param.rs")),
];

/// The sources a `Modelled` register row may point at. Deliberately wider than
/// [`DOMAIN_SNAPSHOT`]: `R-DIST-1` put the carrier somewhere on purpose, so the
/// register may attribute a row to it, while the shape leg above still forbids
/// that same table inside the motion kernel and the residency rule.
const REGISTER_SNAPSHOT: &[SourceFile] = &[
    ("motion", include_str!("../src/motion.rs")),
    ("param", include_str!("../src/param.rs")),
    (
        "dispatch_channel",
        include_str!("../src/dispatch_channel.rs"),
    ),
    ("distcell", include_str!("../src/distcell.rs")),
];

/// The crate root, because it decides which module is compiled at all.
const LIB_SOURCE: &str = include_str!("../src/lib.rs");

struct Golden {
    kernels: Vec<FlowKernel>,
    writes: Vec<LoadWrite>,
}

fn golden() -> &'static Golden {
    static GOLDEN: OnceLock<Golden> = OnceLock::new();
    GOLDEN.get_or_init(|| {
        let path = default_trace_v6_path();
        Golden {
            kernels: read_flow_trace(&path).kernels,
            writes: read_load_writes(&path),
        }
    })
}

fn window(kernels: &[FlowKernel]) -> Vec<FlowKernel> {
    kernels
        .iter()
        .filter(|k| k.ordinal >= WINDOW_FIRST_ORDINAL)
        .copied()
        .collect()
}

fn kernel(ordinal: u64, frame: u64, slot: u8, theta: u8, dist: u8) -> FlowKernel {
    FlowKernel {
        ordinal,
        frame,
        slot,
        theta,
        dist,
    }
}

fn write(ordinal: u64, slot: u8, site: &str, prior: u8, post: u8) -> LoadWrite {
    LoadWrite {
        ordinal,
        frame: 3227,
        slot,
        site: site.to_string(),
        prior,
        post,
    }
}

// ---------------------------------------------------------------------------
// The measured claim
// ---------------------------------------------------------------------------

/// Every kernel call reads its slot's last written byte: 1623 of 1623 over the
/// whole tape, with no call left untraced and none mismatched.
///
/// Proves the write channel explains the parameter the kernel was handed, on this
/// band, and that the channel is dense enough to leave no kernel unattributed.
/// Proves no causality and no completeness of the station roster.
#[test]
fn every_kernel_read_is_its_slots_last_write() {
    let data = golden();
    assert_eq!(data.kernels.len(), KERNELS, "kernel events");
    assert_eq!(data.writes.len(), WRITES, "parameter writes");
    let report = kernel_distance_reads(&data.kernels, &data.writes);
    assert!(report.untraced.is_empty(), "{:?}", report.untraced);
    assert!(report.mismatches.is_empty(), "{:?}", report.mismatches);
    assert_eq!(report.traced(), KERNELS, "every call accounted for");
    assert_eq!(
        report.writers.iter().map(|(_, hits)| hits).sum::<usize>(),
        KERNELS,
        "the census covers every read"
    );
}

/// The slot range this golden really exercises.
///
/// Kernel calls here land on exactly three of the seven modelled slots, and
/// nothing recorded falls past the roster. Read the scope honestly: the `mev`
/// channel starts at f3225, and P5b72 counts 20 out-of-roster calls on this same
/// band in the prehistory before that point. So the zero below is a statement
/// about the tape's range, and the guard it does not exercise is not decorative
/// — it is what keeps a wider tape from being folded onto seven slots.
#[test]
fn this_band_only_touches_three_of_the_seven_slots() {
    let data = golden();
    let mut slots: Vec<usize> = data.kernels.iter().map(|k| usize::from(k.slot)).collect();
    slots.sort_unstable();
    slots.dedup();
    assert_eq!(slots, vec![0, 2, 3], "kernel slots on this band");
    let mut write_slots: Vec<usize> = data.writes.iter().map(|w| usize::from(w.slot)).collect();
    write_slots.sort_unstable();
    write_slots.dedup();
    assert_eq!(
        write_slots,
        (0..7).collect::<Vec<usize>>(),
        "every modelled slot has a writer, none outside"
    );
    let report = kernel_distance_reads(&data.kernels, &data.writes);
    assert!(report.out_of_model.is_empty(), "{:?}", report.out_of_model);
    assert_eq!(report.out_of_model_writes, 0, "no write past the roster");
}

/// Wiring leg for the scope guard: a call for slot 7 (one of the slots P5b72
/// measures entering the kernel on bands 1/2/3, with no same-slot writer in the
/// distance family) is reported as a scope breach.
///
/// It proves the reader stays total where the model stops — the byte is not
/// folded onto a modelled slot, the seven-slot census stays clean, and the
/// aggregate says so. Proves no behaviour about those slots: with no golden for
/// those bands in `tapes/`, nobody has measured what they do.
#[test]
fn a_kernel_past_the_roster_is_reported_not_folded() {
    let kernels = [kernel(10, 100, 7, 0x40, 3)];
    let writes = [write(9, 7, "ph$0ff00", 0, 3)];
    let report = kernel_distance_reads(&kernels, &writes);
    assert_eq!(report.kernels, 1, "the call is counted");
    assert_eq!(report.out_of_model.len(), 1, "and reported as out of model");
    assert_eq!(report.out_of_model[0].slot, 7, "as slot 7");
    assert_eq!(report.out_of_model_writes, 1, "its write too");
    assert_eq!(report.traced(), 0, "the reading did not reach it");
    assert!(report.untraced.is_empty(), "not folded into untraced");
    assert!(report.mismatches.is_empty(), "not folded into a mismatch");
    assert!(report.gaps.is_empty(), "not folded into a gap");
    assert!(report.writers.is_empty(), "not folded into the census");
    assert_eq!(
        distance_read_findings(&report, &kernels),
        vec![DistanceReadFinding::KernelOutsideModel {
            ordinal: 10,
            slot: 7,
            dist: 3,
        }],
        "loud in the aggregate, alone"
    );
}

/// The same readings inside the cited window f3227..5599: 1620 of 1620, and the
/// halving station's share drops from 724 to 721 while nothing else moves.
#[test]
fn the_published_window_carries_the_same_readings() {
    let data = golden();
    let kernels = window(&data.kernels);
    assert_eq!(kernels.len(), KERNELS_WINDOW, "window kernel events");
    assert_eq!(
        data.writes
            .iter()
            .filter(|w| w.ordinal >= WINDOW_FIRST_ORDINAL)
            .count(),
        WRITES_WINDOW,
        "window writes"
    );
    let report = kernel_distance_reads(&kernels, &data.writes);
    assert!(report.untraced.is_empty(), "{:?}", report.untraced);
    assert!(report.mismatches.is_empty(), "{:?}", report.mismatches);
    assert_eq!(report.writers.len(), EFFECTIVE_STATIONS, "seven stations");
    let top_two: Vec<(&str, usize)> = report
        .writers
        .iter()
        .take(2)
        .map(|(site, hits)| (site.as_str(), *hits))
        .collect();
    assert_eq!(
        top_two,
        vec![(EFFECTIVE_WRITERS[0].0, 721), EFFECTIVE_WRITERS[1]],
        "the halving station drops by the three writes before the window"
    );
}

/// One write feeds many reads, which is what "a load is not consumed by the
/// kernel" costs in counting terms: the table-load station wrote 69 times in the
/// window and sits behind 612 reads, and only 7 of the 18 stations that wrote in
/// the window ever become a value a kernel reads.
#[test]
fn one_write_feeds_many_reads() {
    let data = golden();
    let kernels = window(&data.kernels);
    let report = kernel_distance_reads(&kernels, &data.writes);
    let mut unique: Vec<&str> = data
        .writes
        .iter()
        .filter(|w| w.ordinal >= WINDOW_FIRST_ORDINAL)
        .map(|w| w.site.as_str())
        .collect();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), ROSTER_STATIONS_WINDOW, "window roster");
    let table = report
        .writers
        .iter()
        .find(|(site, _)| site == "ph$08204")
        .expect("the table load is an effective writer");
    assert_eq!(table.1, TABLE_LOAD_READS, "reads behind 69 writes");
    assert_eq!(
        data.writes.iter().filter(|w| w.site == "ph$08204").count(),
        TABLE_LOAD_WRITES,
        "its whole-tape write count is its window count"
    );
}

/// The whole-tape census, pinned station by station.
#[test]
fn the_effective_writer_census_is_pinned() {
    let data = golden();
    let report = kernel_distance_reads(&data.kernels, &data.writes);
    let got: Vec<(&str, usize)> = report
        .writers
        .iter()
        .map(|(site, hits)| (site.as_str(), *hits))
        .collect();
    assert_eq!(got, EFFECTIVE_WRITERS.to_vec(), "per-station reads");
    let roster: Vec<&str> = {
        let mut sites: Vec<&str> = data.writes.iter().map(|w| w.site.as_str()).collect();
        sites.sort_unstable();
        sites.dedup();
        sites
    };
    assert_eq!(roster.len(), ROSTER_STATIONS, "whole-tape roster");
}

/// The station P5b70 flags as a cross-family indexed site writes seven times
/// only, all at frame 4, one slot each, every one `ff -> 00`: row L-10's boot
/// fill seen from the write side, and the reason it backs no kernel read.
#[test]
fn the_cross_family_station_is_the_boot_fill() {
    let data = golden();
    let fill: Vec<&LoadWrite> = data
        .writes
        .iter()
        .filter(|w| w.site == "ph$1fd7b")
        .collect();
    assert_eq!(fill.len(), 7, "one write per slot, no more");
    assert!(fill.iter().all(|w| w.frame == 4), "all at frame 4");
    assert!(
        fill.iter().all(|w| (w.prior, w.post) == (0xff, 0x00)),
        "ff -> 00 on every slot"
    );
    assert_eq!(
        fill.iter()
            .map(|w| w.slot)
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        7,
        "all seven slots"
    );
    let report = kernel_distance_reads(&data.kernels, &data.writes);
    assert!(
        !report.writers.iter().any(|(site, _)| site == "ph$1fd7b"),
        "and it is never what a kernel read"
    );
}

/// No write of the parameter comes from a station inside the kernel's own span,
/// so the kernel reads the cell and does not write it back.
///
/// A negative witness with a stated limit: it sees hooked writes only, so its
/// strength is the roster's completeness, which this crate cites (P5b53 §3 C7)
/// rather than proves.
#[test]
fn no_station_inside_the_kernel_span_writes_the_parameter() {
    let data = golden();
    assert!(
        writes_inside_kernel_span(&data.writes).is_empty(),
        "{:?}",
        writes_inside_kernel_span(&data.writes)
            .iter()
            .map(|w| (&w.site, w.ordinal))
            .collect::<Vec<_>>()
    );
}

/// The kernel is not frozen by the leg above: the angle, which has no write
/// channel, moves across 14 of the very stretches where the distance never moved.
#[test]
fn distance_holds_across_gaps_that_have_no_write() {
    let data = golden();
    let report = kernel_distance_reads(&data.kernels, &data.writes);
    assert_eq!(report.gaps.len(), GAPS, "read-to-read gaps");
    assert_eq!(
        report.held_gaps(),
        GAPS_HELD,
        "distance held across all of them"
    );
    assert_eq!(
        report.angle_moved_gaps(),
        GAPS_ANGLE_MOVED,
        "the same gaps are not still in general"
    );
    assert!(
        report.gaps.iter().all(|gap| gap.from < gap.to),
        "gaps are ordered on the @n line"
    );
}

/// The recorder's container: no slot is solved twice inside one bucket, while
/// 581 buckets hold more than one slot's call.
///
/// Deliberately **not** P5b71's one-per-window reading, and pinned as its own
/// weaker statement (`DIST_READ_ROWS` row `D-5`).
#[test]
fn no_slot_is_solved_twice_in_one_bucket() {
    let data = golden();
    let census = kernel_bucket_census(&data.kernels);
    assert_eq!(
        census,
        KernelBucketCensus {
            buckets: BUCKETS,
            max_per_slot: 1,
            slot_repeats: 0,
            multi_slot_buckets: MULTI_SLOT_BUCKETS,
        },
        "bucket census"
    );
}

// ---------------------------------------------------------------------------
// Each leg fires on its own edit, and one leg stays silent on purpose
// ---------------------------------------------------------------------------

/// A kernel with no prior write lands in `untraced` and nowhere else.
#[test]
fn an_untraced_kernel_fires_the_untraced_leg_alone() {
    let report = kernel_distance_reads(
        &[kernel(10, 100, 2, 0x40, 3), kernel(20, 101, 5, 0x40, 1)],
        &[write(5, 2, "ph$08812", 0, 3)],
    );
    assert_eq!(report.untraced.len(), 1, "the slot-5 call has no writer");
    assert_eq!(report.untraced[0].slot, 5);
    assert!(report.mismatches.is_empty(), "not counted twice");
    assert_eq!(report.traced(), 1);
}

/// A kernel reading something other than the last write's result lands in
/// `mismatches` and nowhere else.
#[test]
fn a_kernel_reading_the_wrong_byte_fires_the_mismatch_leg_alone() {
    let report = kernel_distance_reads(
        &[kernel(10, 100, 2, 0x40, 3)],
        &[write(5, 2, "ph$08812", 0, 4)],
    );
    assert!(report.untraced.is_empty());
    assert_eq!(report.mismatches.len(), 1);
    assert_eq!(report.mismatches[0].written, 4);
    assert_eq!(report.mismatches[0].dist, 3);
    assert_eq!(report.mismatches[0].writer_site, "ph$08812");
    assert_eq!(report.traced(), 0);
}

/// The gap leg is sensitive to a move: two reads with nothing written between
/// them and different distances are a `held == false` gap, not a missing gap.
#[test]
fn a_moved_distance_over_a_gap_is_a_gap_that_did_not_hold() {
    let report = kernel_distance_reads(
        &[kernel(10, 100, 2, 0x40, 3), kernel(20, 101, 2, 0x40, 1)],
        &[write(5, 2, "ph$08812", 0, 3)],
    );
    assert_eq!(
        report.gaps,
        vec![KernelReadGap {
            from: 10,
            to: 20,
            slot: 2,
            held: false,
            angle_moved: false,
        }]
    );
    assert_eq!(
        report.held_gaps(),
        0,
        "the held count is earned, not default"
    );
}

/// A write inside a stretch closes the gap, so the gap set really means "nothing
/// was written in between".
#[test]
fn a_write_between_two_reads_closes_the_gap() {
    let report = kernel_distance_reads(
        &[kernel(10, 100, 2, 0x40, 3), kernel(20, 101, 2, 0x40, 1)],
        &[
            write(5, 2, "ph$08812", 0, 3),
            write(15, 2, "ph$08204", 3, 1),
        ],
    );
    assert!(report.gaps.is_empty(), "{:?}", report.gaps);
    assert!(report.mismatches.is_empty());
}

/// The kernel-span leg is live: a write at a station inside the span is found.
#[test]
fn a_write_from_inside_the_kernel_span_is_found() {
    let writes = [
        write(1, 0, "ph$08204", 0, 2),
        write(2, 0, "ph$09e40", 2, 0),
        write(3, 0, "ph$09f00", 0, 1),
    ];
    let inside = writes_inside_kernel_span(&writes);
    assert_eq!(inside.len(), 1, "one station inside the span");
    assert_eq!(inside[0].site, "ph$09e40");
    assert_eq!(station_label("ph$09e40"), Some(0x09e40));
    assert_eq!(station_label("09e40"), None, "not a label");
}

/// The bucket leg is live: two calls for one slot in one bucket are counted.
#[test]
fn a_second_solve_in_one_bucket_is_counted() {
    let census = kernel_bucket_census(&[
        kernel(1, 100, 2, 0x40, 2),
        kernel(2, 100, 2, 0x40, 1),
        kernel(3, 100, 3, 0x40, 2),
    ]);
    assert_eq!(
        census,
        KernelBucketCensus {
            buckets: 1,
            max_per_slot: 2,
            slot_repeats: 1,
            multi_slot_buckets: 1,
        }
    );
}

/// The domain layer still treats distance as an input value: no slot-indexed byte
/// cell in the motion or parameter module, and no accessor naming one.
#[test]
fn the_domain_layer_holds_no_distance_cell() {
    assert_eq!(distance_cell_findings(DOMAIN_SNAPSHOT), Vec::new());
}

/// The shape leg is live in both of its halves.
#[test]
fn a_cell_or_an_accessor_is_found() {
    let field = (
        "motion",
        "pub struct MotionTable {\n    dist: [u8; crate::EntityTable::COUNT],\n}\n",
    );
    let got = distance_cell_findings(&[field]);
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(matches!(
        got[0],
        DistanceCellFinding::SlotIndexedBytes { .. }
    ));

    let accessor = (
        "param",
        "impl ParamArm {\n    pub fn distance_of(&self, slot: usize) -> u8 { 0 }\n}\n",
    );
    let got = distance_cell_findings(&[accessor]);
    assert_eq!(
        got,
        vec![DistanceCellFinding::DistanceAccessor {
            module: "param".to_string(),
            type_name: "ParamArm".to_string(),
            method: "distance_of".to_string(),
        }]
    );

    assert_eq!(
        distance_cell_findings(&[]),
        vec![DistanceCellFinding::EmptyScan],
        "an empty snapshot is not a clean scan"
    );
}

/// **Permanent vacuity self-check.** A comment that spells the forbidden shape is
/// not a field: prose must keep this leg silent, so it can never be flattered into
/// firing by documentation.
#[test]
fn prose_about_a_cell_keeps_the_shape_leg_silent() {
    let prose = (
        "motion",
        "// a cell would be dist: [u8; crate::EntityTable::COUNT], and\n\
         // a method named `distance_of` would also be one\n\
         pub struct MotionTable;\n",
    );
    assert_eq!(
        distance_cell_findings(&[prose]),
        Vec::new(),
        "documentation is not state"
    );
}

/// The aggregate over the live golden is silent, which is the shape every other
/// audit in this crate reports in.
#[test]
fn the_live_read_audit_is_silent() {
    let data = golden();
    let report = kernel_distance_reads(&data.kernels, &data.writes);
    assert_eq!(
        distance_read_findings(&report, &data.kernels),
        Vec::new(),
        "the chain explains every read on this band"
    );
}

/// Wiring leg, one class per fixture: if a class is removed from
/// [`double_dragon_ii::golden_audit::distance_read_findings`] its own fixture
/// reddens and no other test notices.
#[test]
fn an_unexplained_read_is_reported() {
    let kernels = [kernel(10, 100, 5, 0x40, 1)];
    let report = kernel_distance_reads(&kernels, &[]);
    assert_eq!(
        distance_read_findings(&report, &kernels),
        vec![DistanceReadFinding::KernelUntraced {
            ordinal: 10,
            slot: 5,
            dist: 1,
        }]
    );
}

/// Wiring leg for the second class.
#[test]
fn a_read_that_is_not_the_last_write_is_reported() {
    let kernels = [kernel(10, 100, 2, 0x40, 3)];
    let report = kernel_distance_reads(&kernels, &[write(5, 2, "ph$08812", 0, 4)]);
    assert_eq!(
        distance_read_findings(&report, &kernels),
        vec![DistanceReadFinding::KernelReadMismatch {
            ordinal: 10,
            slot: 2,
            dist: 3,
            written: 4,
            site: "ph$08812".to_string(),
        }]
    );
}

/// Wiring leg for the third class: the gap's end bytes come from the kernel
/// events, not from the report.
///
/// Both classes fire here, and that is the coupling the audit function documents:
/// over a stretch with nothing written, the later call is simultaneously a read
/// that is not the last write's result and the end of a gap that did not hold.
/// The gap class says which stretch of the line has no unhooked writer; the
/// per-event class says which call is unexplained. Deleting the gap class from
/// that function reddens this test and no other.
#[test]
fn a_distance_that_moved_over_a_gap_is_reported() {
    let kernels = [kernel(10, 100, 2, 0x40, 3), kernel(20, 101, 2, 0x40, 1)];
    let report = kernel_distance_reads(&kernels, &[write(5, 2, "ph$08812", 0, 3)]);
    assert_eq!(
        distance_read_findings(&report, &kernels),
        vec![
            DistanceReadFinding::KernelReadMismatch {
                ordinal: 20,
                slot: 2,
                dist: 1,
                written: 3,
                site: "ph$08812".to_string(),
            },
            DistanceReadFinding::DistanceMovedOverGap {
                from: 10,
                to: 20,
                slot: 2,
                before: 3,
                after: 1,
            },
        ]
    );
}

// ---------------------------------------------------------------------------
// The register
// ---------------------------------------------------------------------------

fn lifecycle(rows: &[LifecycleRow]) -> Vec<LifecycleFinding> {
    lifecycle_findings(rows, REGISTER_SNAPSHOT, LIB_SOURCE)
}

/// Silence here is what "these readings are still attributed to something that
/// exists, on a named band, with a named exit" means.
#[test]
fn the_read_register_is_silent_and_wide_enough() {
    let ids: Vec<&str> = DIST_READ_ROWS.iter().map(|row| row.id).collect();
    assert_eq!(
        ids,
        REGISTER_ROWS.to_vec(),
        "the read register's rows, pinned by id: an open gap may not be dropped"
    );
    assert_eq!(lifecycle(DIST_READ_ROWS), Vec::new());
    let modelled: Vec<&str> = DIST_READ_ROWS
        .iter()
        .filter(|row| matches!(row.status, RowStatus::Modelled { .. }))
        .map(|row| row.id)
        .collect();
    assert_eq!(
        modelled,
        MODELLED_ROWS.to_vec(),
        "modelled rows, pinned by id"
    );
}

/// A `Modelled` row whose item has been deleted reddens, so a landed shape cannot
/// be removed while the register still claims it.
#[test]
fn a_dead_modelled_symbol_in_the_read_register_fires() {
    let rows = [LifecycleRow {
        id: "D-x",
        behaviour: "a reading with an item that no longer exists",
        band: "band 0",
        citation: "P5b71 §2",
        status: RowStatus::Modelled {
            by: "motion::NotAMotionItem",
        },
    }];
    assert_eq!(
        lifecycle(&rows),
        vec![LifecycleFinding::ModelledSymbolAbsent {
            id: "D-x",
            symbol: "motion::NotAMotionItem",
        }]
    );
}

/// The three claim rows this batch adds carry no rule, rest on no ambient
/// reading, and leave the claim register silent.
#[test]
fn the_new_claims_carry_no_rule() {
    let clean = write_claim_findings(WRITE_CLAIMS, WINDOW_FAMILIES);
    assert!(clean.is_empty(), "baseline: {clean:?}");
    let added: Vec<&str> = WRITE_CLAIMS
        .iter()
        .filter(|claim| matches!(claim.id, "W-11" | "W-12" | "W-13"))
        .map(|claim| claim.id)
        .collect();
    assert_eq!(added, vec!["W-11", "W-12", "W-13"], "three new rows");
    for claim in WRITE_CLAIMS.iter().filter(|c| added.contains(&c.id)) {
        assert!(!claim.carries_rule, "{} carries a rule", claim.id);
        assert_ne!(claim.basis, ClaimBasis::AmbientOnly, "{}", claim.id);
        assert!(
            claim.cites.contains("P5b71"),
            "{} cites something else",
            claim.id
        );
    }
    assert!(
        WRITE_CLAIMS
            .iter()
            .any(|c| c.id == "W-12" && c.cites.contains("refutes")),
        "the refuted claim must say it was refuted"
    );
}

// ---------------------------------------------------------------------------
// R-DIST-1's shape half: the carrier has exactly one home
// ---------------------------------------------------------------------------

/// The two shape legs meet here: [`distance_cell_findings`] keeps the table out of
/// the motion kernel and the residency rule, and this one keeps it in exactly one
/// named module. A rule whose state has moved somewhere unnamed is a rule about a
/// variable nobody declared.
#[test]
fn the_carrier_lives_in_exactly_one_named_module() {
    assert_eq!(distance_home_findings(REGISTER_SNAPSHOT), Vec::new());
}

/// Renaming the field away from the parameter's vocabulary reddens the register
/// row that points at the carrier: the rule is claimed by a *named* table, and a
/// carrier with no table is not a carrier.
#[test]
fn a_carrier_without_its_table_fires() {
    let renamed = (
        "distcell",
        "pub struct DistanceCells {\n    held: [Option<u8>; EntityTable::COUNT],\n}\n",
    );
    assert_eq!(
        distance_home_findings(&[renamed]),
        vec![DistanceHomeFinding::CarrierWithoutTable {
            module: "distcell".to_string(),
        }]
    );

    let absent = [("motion", include_str!("../src/motion.rs"))];
    assert_eq!(
        distance_home_findings(&absent),
        vec![DistanceHomeFinding::CarrierNotInSnapshot],
        "an empty scan of the carrier is not a clean one"
    );
}

/// A second slot-indexed byte table naming the parameter, in a module the rule
/// does not own, is reported even when the carrier itself is intact — the failure
/// mode this guards is a copy drifting, not a copy missing.
#[test]
fn a_second_home_fires() {
    let copy = (
        "game",
        "pub struct Game {\n    distance: [Option<u8>; crate::EntityTable::COUNT],\n}\n",
    );
    let carrier = ("distcell", include_str!("../src/distcell.rs"));
    assert_eq!(
        distance_home_findings(&[carrier, copy]),
        vec![DistanceHomeFinding::SecondHome {
            module: "game".to_string(),
            binding: "distance:".to_string(),
        }]
    );
}

/// **Permanent vacuity self-check.** Documentation spelling the forbidden shape is
/// not a table: this leg must stay silent on prose, or it would fire on the very
/// comment that explains the rule.
#[test]
fn prose_about_the_carrier_keeps_the_home_leg_silent() {
    let prose = (
        "audit",
        "// the carrier would be `distance: [Option<u8>; EntityTable::COUNT]`\n\
         pub struct AuditNote;\n",
    );
    assert_eq!(
        distance_home_findings(&[prose]),
        vec![DistanceHomeFinding::CarrierNotInSnapshot],
        "the prose alone must not read as a home, and the missing carrier must \
         still be reported"
    );
}
