//! Parameter **identity** — the third witness layer for the motion kernel's inputs.
//!
//! Three layers, deliberately not interchangeable (`specs/gamediff`, P5c20):
//!
//! 1. the JS line's motion verifier witnesses that the **pairing exists** — that
//!    the θ/d a kernel event carries is the pair some frame's bytes held;
//! 2. [`double_dragon_ii::motion`] (R-MOVE-1) witnesses the **numeric law** of a
//!    write-back *given* θ and d: its tests hand the kernel the event's own
//!    parameters and never ask where they came from;
//! 3. this file witnesses the **identity** of those parameters: reading nothing
//!    but the two tapes' raw fields, it recomputes whether the θ and a kernel
//!    event carries are the frame-end `$030F` (angle) / `$0316` (parameter)
//!    bytes of its own slot, walked in the kernel's execution order.
//!
//! Layer 3 is independent of layer 1 by construction: the attribution rule below
//! is written here, over `f`, `mev`, `ang` and `dist` only. No intermediate
//! result of the JS pairing implementation is imported, quoted, or compared to.
//!
//! What this file does **not** prove, in as many words:
//!
//! * it does not prove why the recorder buckets an event the way it does, nor
//!   that a frame-end snapshot is the reading at the decision instant. It is not
//!   (v3 limitation 2), and the residual record pinned below is exactly what
//!   that gap costs;
//! * it does not prove who wrote `$030F`. That byte has no write-event channel,
//!   so "the angle came from the previous frame" is an inference from the frame
//!   end moving in between, not a direct observation;
//! * it does not prove what `d = 5` means, who loads it (open item A-7), or that
//!   any of this is a *rule* rather than an observed regularity of one tape;
//! * it proves no causality: no bit was flipped anywhere.
//!
//! Band scope: the golden is `tape_play1`, 6000 frames. P5c19/P5c20's cited
//! evidence band is f3227..5599 (band 0); the three kernels below that window
//! are reported separately rather than quietly included in a band reading.

use double_dragon_ii::golden_audit::{
    default_manifest_path, hash_file, repo_relative, resolve, Kind, Manifest, AXIS_BAND, CHANNELS,
};
use double_dragon_ii::trace::{
    default_trace_v3_path, default_trace_v6_path, read_flow_trace, read_motion_trace, FlowKernel,
};
use double_dragon_ii::EntityTable;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Slots per frame in every trace tier.
const SLOTS: usize = EntityTable::COUNT;

/// Frames in each golden.
const FRAMES: usize = 6000;

/// Ordinals issued by the v6 recorder across all four event keys.
const ORDINALS: u64 = 7303;

/// Kernel events in the file, and in the cited evidence band.
const KERNELS: usize = 1623;
const KERNELS_BAND0: usize = 1620;

/// Pairings inside the kernel's own bucket / one bucket earlier. The two
/// "22"s are not the same number: 22 events are not explained by their own
/// bucket, 21 of them pair one bucket earlier, and the 22nd is the residual.
const PAIRED_AT_FRAME_END: usize = 1601;
const PAIRED_AT_PREVIOUS: usize = 21;
const THETA_AT_FRAME_END: usize = 1601;
const THETA_AT_PREVIOUS: usize = 22;

/// The same readings inside the cited band f3227..5599. The three kernels below
/// the window sit at f3225: two pair in their own bucket, one (`K0:0000@144`)
/// only pairs one bucket earlier, so dropping them moves the angle count by 2
/// and the pairing count by 1.
const PAIRED_AT_FRAME_END_BAND0: usize = 1599;
const PAIRED_AT_PREVIOUS_BAND0: usize = 20;
const THETA_AT_PREVIOUS_BAND0: usize = 21;

/// How many times the frame-end distance is ambiguous between the two buckets,
/// i.e. how useless the parameter alone is at picking one.
const DISTANCE_AMBIGUOUS: usize = 1484;

/// The one kernel the two-bucket window does not explain, in full.
const RESIDUAL_ORDINAL: u64 = 1835;
const RESIDUAL_FRAME: u64 = 3584;
const RESIDUAL_SLOT: usize = 2;
const RESIDUAL_THETA: u8 = 0x50;
const RESIDUAL_DIST: u8 = 5;
const RESIDUAL_AT_FRAME_END: (u8, u8) = (0x40, 5);
const RESIDUAL_AT_PREVIOUS: (u8, u8) = (0x50, 2);

// ---------------------------------------------------------------------------
// The attribution rule, written here
// ---------------------------------------------------------------------------

/// Frame-end `(angle, parameter)` of one slot at one frame, or `None` when that
/// frame is not sampled. This is the judge's only window onto the snapshot.
type Fields<'a> = &'a dyn Fn(u64, usize) -> Option<(u8, u8)>;

/// The kernel event's own frame bucket, or the one before it.
///
/// This is the attribution depth the frame-boundary rule licenses
/// (`p5b50_tick_frame.md`: the boundary can sit inside one logical tick, and the
/// observed split of a tick's stations over buckets is `entry.f - tb.f ∈ {0,1}`).
/// It is an **observation rule**, not a modelled clock: this crate models no
/// tick and connects nothing to [`double_dragon_ii::Game::tick`].
fn attributed(at: Option<(u8, u8)>, theta: u8, dist: u8) -> bool {
    at == Some((theta, dist))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Unpaired {
    ordinal: u64,
    frame: u64,
    slot: usize,
    theta: u8,
    dist: u8,
    at_frame_end: Option<(u8, u8)>,
    at_previous_frame_end: Option<(u8, u8)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Backwards {
    ordinal: u64,
    frame: u64,
    slot: usize,
    /// Bucket attributed to the earlier event of this slot.
    from: u64,
    /// Bucket attributed to the later event, which may not be earlier.
    to: u64,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Finding {
    Unpaired(Unpaired),
    Backwards(Backwards),
}

/// One run of the judge. Every number here is pinned somewhere, and each
/// mutation in the battery below moves exactly one of them.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct Verdict {
    kernels: usize,
    paired_at_frame_end: usize,
    paired_at_previous_frame_end: usize,
    distance_at_frame_end: usize,
    theta_at_frame_end: usize,
    theta_at_previous_frame_end: usize,
    theta_outside_window: usize,
    findings: Vec<Finding>,
}

impl Verdict {
    fn unpaired(&self) -> Vec<&Unpaired> {
        self.findings
            .iter()
            .filter_map(|f| match f {
                Finding::Unpaired(u) => Some(u),
                Finding::Backwards(_) => None,
            })
            .collect()
    }

    fn backwards(&self) -> Vec<&Backwards> {
        self.findings
            .iter()
            .filter_map(|f| match f {
                Finding::Backwards(b) => Some(b),
                Finding::Unpaired(_) => None,
            })
            .collect()
    }
}

/// Walk the kernel events in execution order and ask, for each, whether the
/// pair `(θ, d)` it carries is the pair the slot's frame-end fields held.
///
/// Deliberately **not** bucketed: the input is expected in ascending ordinal,
/// because pairing by frame bucket invents missing counterparts (a long chain
/// crossing a VBlank is cut into two buckets — P5b55/P5b56).
fn judge(fields: Fields<'_>, kernels: &[FlowKernel]) -> Verdict {
    let mut out = Verdict::default();
    let mut last: [Option<u64>; SLOTS] = [None; SLOTS];
    for kernel in kernels {
        let slot = kernel.slot as usize;
        assert!(
            slot < SLOTS,
            "kernel ordinal {} names slot {}",
            kernel.ordinal,
            slot
        );
        out.kernels += 1;
        let now = fields(kernel.frame, slot);
        let before = kernel
            .frame
            .checked_sub(1)
            .and_then(|frame| fields(frame, slot));

        if now == Some((kernel.theta, kernel.dist)) || now.is_some_and(|(_, d)| d == kernel.dist) {
            out.distance_at_frame_end += 1;
        }
        if now.is_some_and(|(a, _)| a == kernel.theta) {
            out.theta_at_frame_end += 1;
        } else if before.is_some_and(|(a, _)| a == kernel.theta) {
            out.theta_at_previous_frame_end += 1;
        } else {
            out.theta_outside_window += 1;
        }

        let chosen = if attributed(now, kernel.theta, kernel.dist) {
            out.paired_at_frame_end += 1;
            Some(kernel.frame)
        } else if attributed(before, kernel.theta, kernel.dist) {
            out.paired_at_previous_frame_end += 1;
            kernel.frame.checked_sub(1)
        } else {
            out.findings.push(Finding::Unpaired(Unpaired {
                ordinal: kernel.ordinal,
                frame: kernel.frame,
                slot,
                theta: kernel.theta,
                dist: kernel.dist,
                at_frame_end: now,
                at_previous_frame_end: before,
            }));
            None
        };

        if let Some(frame) = chosen {
            if let Some(previous) = last[slot] {
                if frame < previous {
                    out.findings.push(Finding::Backwards(Backwards {
                        ordinal: kernel.ordinal,
                        frame: kernel.frame,
                        slot,
                        from: previous,
                        to: frame,
                    }));
                }
            }
            last[slot] = Some(frame);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// The live golden
// ---------------------------------------------------------------------------

struct Live {
    /// v3 frame-end `(angle, parameter)` per slot, keyed by frame.
    snap: BTreeMap<u64, ([u8; SLOTS], [u8; SLOTS])>,
    /// v6 kernel events, ascending ordinal.
    kernels: Vec<FlowKernel>,
    /// Every ordinal v6 issued, from all four event keys, ascending.
    ordinals: Vec<u64>,
}

static LIVE: OnceLock<Live> = OnceLock::new();

fn live() -> &'static Live {
    LIVE.get_or_init(|| {
        let trace = read_motion_trace(default_trace_v3_path());
        let snap = trace
            .rows
            .iter()
            .zip(trace.motion.iter())
            .map(|(row, motion)| (row.frame, (motion.ang, motion.dist)))
            .collect();
        let flow = read_flow_trace(default_trace_v6_path());
        Live {
            snap,
            kernels: flow.kernels,
            ordinals: flow.ordinals,
        }
    })
}

/// The judge's reader over the live snapshot.
fn live_fields() -> impl Fn(u64, usize) -> Option<(u8, u8)> + 'static {
    |frame, slot| {
        live()
            .snap
            .get(&frame)
            .map(|(ang, dist)| (ang[slot], dist[slot]))
    }
}

fn live_verdict() -> Verdict {
    let fields = live_fields();
    judge(&fields, &live().kernels)
}

fn live_verdict_over(kernels: &[FlowKernel]) -> Verdict {
    let fields = live_fields();
    judge(&fields, kernels)
}

/// Re-run the judge over one event to learn which bucket explains it. Derived
/// from the judge itself, so no second copy of the rule exists here.
fn attribution(kernel: &FlowKernel) -> Option<u64> {
    let fields = live_fields();
    let one = judge(&fields, std::slice::from_ref(kernel));
    if one.paired_at_frame_end == 1 {
        Some(kernel.frame)
    } else if one.paired_at_previous_frame_end == 1 {
        kernel.frame.checked_sub(1)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Wiring: the file this file reads is the file the audit pins
// ---------------------------------------------------------------------------

/// The seam every other batch is told about: a new golden reader has to be
/// registered, pinned, and hashed. Deleting the v6 pin, moving the helper, or
/// repointing it at another tier reddens this test and nothing else here.
#[test]
fn the_v6_channel_is_registered_and_pinned() {
    let path = default_trace_v6_path();
    assert_eq!(
        path.file_name().map(|f| f.to_string_lossy().to_string()),
        Some("trace_play1_v6.jsonl".to_string()),
        "the v6 helper no longer names the v6 golden"
    );
    let channels: Vec<_> = CHANNELS
        .iter()
        .filter(|c| c.file == "trace_play1_v6.jsonl")
        .collect();
    assert_eq!(
        channels.len(),
        1,
        "exactly one channel may read the v6 golden, found {}",
        channels.len()
    );
    assert_eq!(
        resolve(channels[0].helper),
        Some(path.clone()),
        "the v6 channel no longer resolves through the helper this test reads"
    );

    let rel = repo_relative(&path);
    let manifest = Manifest::load(&default_manifest_path()).expect("manifest parses");
    let entry = manifest
        .entry(&rel)
        .unwrap_or_else(|| panic!("{rel} is not registered in the manifest"));
    assert_eq!(
        entry.kind,
        Kind::Pinned,
        "a golden this crate opens must be pinned, not merely registered"
    );
    let (digest, bytes) = hash_file(&path).expect("v6 golden readable");
    assert_eq!(entry.sha256, digest, "the pinned v6 digest is stale");
    assert_eq!(
        entry.bytes,
        Some(bytes),
        "the pinned v6 byte count is stale"
    );
    assert!(
        !entry.note.contains("no reader"),
        "the v6 claim still says this crate has no reader: {entry:?}",
    );
}

/// The pairing compares v6 events against **v3** frame-end fields, so the two
/// files have to describe one recording. Two witnesses, both cell-by-cell: the
/// kernel stream is v3's `mev` plus ordinals, and the two fields the judge reads
/// are identical.
#[test]
fn the_v6_kernel_stream_is_the_v3_stream_plus_ordinals() {
    let read = |path: std::path::PathBuf| -> Vec<(u64, String, String, String)> {
        let text = std::fs::read_to_string(path).expect("golden present");
        text.lines()
            .filter(|l| !l.is_empty())
            .map(|line| {
                let v: serde_json::Value = serde_json::from_str(line).expect("valid json line");
                let strip = |stream: &str| -> String {
                    stream
                        .split(';')
                        .filter(|t| !t.is_empty())
                        .map(|t| match t.rfind('@') {
                            Some(at) => &t[..at],
                            None => t,
                        })
                        .collect::<Vec<_>>()
                        .join(";")
                };
                (
                    v["f"].as_u64().expect("f"),
                    strip(v["mev"].as_str().expect("mev")),
                    v["ang"].as_str().expect("ang").to_string(),
                    v["dist"].as_str().expect("dist").to_string(),
                )
            })
            .collect()
    };
    let v3 = read(default_trace_v3_path());
    let v6 = read(default_trace_v6_path());
    assert_eq!((v3.len(), v6.len()), (FRAMES, FRAMES));

    let mev_rows = v3.iter().zip(v6.iter()).filter(|(a, b)| a.1 != b.1).count();
    assert_eq!(
        mev_rows, 0,
        "the kernel events are not the same events in the two tiers"
    );

    let mut cells = 0usize;
    let mut differing = 0usize;
    for (a, b) in v3.iter().zip(v6.iter()) {
        assert_eq!(a.0, b.0, "the two goldens are not frame-aligned");
        for (x, y) in [(a.2.as_str(), b.2.as_str()), (a.3.as_str(), b.3.as_str())] {
            assert_eq!(x.len(), y.len(), "a frame-end field changed width");
            cells += x.len();
            differing += x.chars().zip(y.chars()).filter(|(p, q)| p != q).count();
        }
    }
    assert_eq!(cells, FRAMES * 2 * SLOTS * 2, "unexpected field geometry");
    assert_eq!(
        differing, 0,
        "v6's frame-end fields are not v3's, so the pairing would compare two recordings"
    );
}

/// The judge's order is only meaningful if `@n` is a total order over the hooked
/// events: one counter, no duplicate, no gap. This is the precondition the
/// execution-flow criterion stands on, checked rather than assumed.
#[test]
fn the_ordinal_line_is_a_dense_gap_free_sequence() {
    let expected: Vec<u64> = (1..=ORDINALS).collect();
    assert_eq!(
        live().ordinals.len() as u64,
        ORDINALS,
        "the ordinal line is not the cited length"
    );
    assert_eq!(
        live().ordinals,
        expected,
        "the @n line has a gap or a repeat"
    );
    let pairs = live().ordinals.windows(2).filter(|w| w[1] <= w[0]).count();
    assert_eq!(pairs, 0, "sorted ordinals are not strictly increasing");
}

// ---------------------------------------------------------------------------
// Layer 3 on the golden
// ---------------------------------------------------------------------------

/// The denominator every rate below is read against, pinned rather than implied.
#[test]
fn the_kernel_population_is_pinned() {
    let kernels = &live().kernels;
    assert_eq!(kernels.len(), KERNELS, "the kernel population moved");
    let per_slot: Vec<usize> = (0..SLOTS)
        .map(|slot| kernels.iter().filter(|k| k.slot as usize == slot).count())
        .collect();
    assert_eq!(
        per_slot,
        vec![401, 0, 649, 573, 0, 0, 0],
        "which slots the kernel ran for changed"
    );
    let mut pairs: Vec<(u8, u8)> = kernels.iter().map(|k| (k.theta, k.dist)).collect();
    pairs.sort_unstable();
    pairs.dedup();
    assert_eq!(pairs.len(), 21, "the sampled input pairs changed");
    let zeroed = kernels.iter().filter(|k| k.dist == 0).count();
    assert_eq!(
        zeroed, 712,
        "the early-return share (d = 0) changed: a kernel call is not a displacement"
    );
    let band0 = kernels.iter().filter(|k| k.frame >= AXIS_BAND.0).count();
    assert_eq!(band0, KERNELS_BAND0, "the band-0 kernel count changed");
    let before_window = kernels.iter().filter(|k| k.frame < AXIS_BAND.0).count();
    assert_eq!(before_window, KERNELS - KERNELS_BAND0);
}

/// **d is never in question**: every kernel's parameter is the frame-end
/// `$0316` of its slot in the kernel's own bucket.
#[test]
fn every_kernel_distance_is_its_slots_frame_end_parameter() {
    let verdict = live_verdict();
    assert_eq!(
        verdict.distance_at_frame_end, KERNELS,
        "some kernel's parameter is not its slot's frame-end value"
    );
    assert_eq!(
        verdict.theta_outside_window, 0,
        "an angle escaped the two-bucket window"
    );
}

/// **θ is explained within one bucket**: 1601 in the kernel's own bucket, 22 one
/// bucket earlier, none further out, none absent.
#[test]
fn the_kernel_angle_is_explained_by_the_frame_end_angle_within_one_frame() {
    let verdict = live_verdict();
    assert_eq!(verdict.theta_at_frame_end, THETA_AT_FRAME_END);
    assert_eq!(verdict.theta_at_previous_frame_end, THETA_AT_PREVIOUS);
    assert_eq!(verdict.theta_outside_window, 0);
    assert_eq!(
        verdict.theta_at_frame_end
            + verdict.theta_at_previous_frame_end
            + verdict.theta_outside_window,
        KERNELS,
        "the angle counters are not a partition of the kernel population"
    );
}

/// The pure frame-bucket reading — "the pair must be the event's own frame" — is
/// **refuted**, not merely slightly off: 22 kernels do not satisfy it. This is
/// the leg that gives the window rule its teeth; without a non-zero count here
/// the window would be unobserved ornament.
#[test]
fn the_frame_bucket_accounting_is_refuted_by_22_kernels() {
    let verdict = live_verdict();
    assert_eq!(verdict.paired_at_frame_end, PAIRED_AT_FRAME_END);
    let outside = KERNELS - verdict.paired_at_frame_end;
    assert_eq!(outside, 22, "bucket-only accounting is off by this much");
    assert!(
        outside > 0,
        "a bucket-only reading would fit the whole file, which means this criterion has no witness"
    );
    assert_eq!(verdict.paired_at_previous_frame_end, PAIRED_AT_PREVIOUS);
    assert_eq!(
        outside,
        verdict.paired_at_previous_frame_end + 1,
        "the extra event outside the bucket is the residual: if this changes, say which one"
    );
}

/// The pairing holds for 1622 of 1623 kernels. The one that does not pair is
/// **registered with its whole record**, not averaged away: its angle is the
/// previous bucket's and its parameter is this bucket's, so no single frame
/// explains the pair. That is what "a frame-end snapshot is not the reading at
/// the decision instant" costs, and it is an open item, not a threshold.
#[test]
fn the_pairing_holds_for_every_kernel_but_one() {
    let verdict = live_verdict();
    assert_eq!(
        verdict.paired_at_frame_end + verdict.paired_at_previous_frame_end,
        KERNELS - 1,
        "the pairing coverage moved"
    );
    let unpaired = verdict.unpaired();
    assert_eq!(
        unpaired.len(),
        1,
        "the residual pairing set is no longer one"
    );
    let record = unpaired[0];
    assert_eq!(record.ordinal, RESIDUAL_ORDINAL);
    assert_eq!(record.frame, RESIDUAL_FRAME);
    assert_eq!(record.slot, RESIDUAL_SLOT);
    assert_eq!(record.theta, RESIDUAL_THETA);
    assert_eq!(record.dist, RESIDUAL_DIST);
    assert_eq!(record.at_frame_end, Some(RESIDUAL_AT_FRAME_END));
    assert_eq!(record.at_previous_frame_end, Some(RESIDUAL_AT_PREVIOUS));
    assert_eq!(
        verdict.backwards().len(),
        0,
        "attribution order broke alongside the residual"
    );
}

/// Per slot, the attributed bucket never moves backwards along the execution
/// line. Global monotonicity would be the wrong claim: two slots live on
/// different timelines (measured: 11 apparent "violations" under a global read).
#[test]
fn no_slots_frame_attribution_ever_goes_backwards() {
    let verdict = live_verdict();
    assert_eq!(
        verdict.findings.len(),
        verdict.unpaired().len(),
        "unexpected findings: {:?}",
        verdict.findings
    );
    assert_eq!(verdict.backwards(), Vec::<&Backwards>::new());
    let moving = live()
        .kernels
        .windows(2)
        .filter(|w| w[0].slot == w[1].slot && w[1].frame < w[0].frame)
        .count();
    assert_eq!(
        moving, 0,
        "the execution line itself now runs backwards in frame numbers for some slot"
    );
}

/// Honest limitation, pinned so it cannot be argued away later: for 1484 of the
/// 1623 kernels the parameter holds the same value in both candidate buckets, so
/// the parameter alone identifies no frame. Only the **pair** identifies one.
#[test]
fn the_distance_alone_cannot_pick_the_frame() {
    let mut ambiguous = 0usize;
    for kernel in &live().kernels {
        let slot = kernel.slot as usize;
        let now = live().snap.get(&kernel.frame);
        let before = live().snap.get(&(kernel.frame - 1));
        let same = |side: Option<&([u8; SLOTS], [u8; SLOTS])>| {
            side.is_some_and(|(_, dist)| dist[slot] == kernel.dist)
        };
        if same(now) && same(before) {
            ambiguous += 1;
        }
    }
    assert_eq!(
        ambiguous, DISTANCE_AMBIGUOUS,
        "the parameter's ambiguity share moved: the pair, not the parameter, is what is identified"
    );
    assert!(
        ambiguous > KERNELS / 2,
        "this limitation is being under-reported"
    );
}

/// The cited band is f3227..5599; the three kernels before it are reported, not
/// folded in. The band reading keeps every conclusion above except its three
/// bucket-local kernels.
#[test]
fn the_band0_reading_matches_the_whole_file_except_three_kernels() {
    let kernels: Vec<FlowKernel> = live()
        .kernels
        .iter()
        .filter(|k| (AXIS_BAND.0..=AXIS_BAND.1).contains(&k.frame))
        .copied()
        .collect();
    assert_eq!(kernels.len(), KERNELS_BAND0);
    let verdict = live_verdict_over(&kernels);
    assert_eq!(verdict.distance_at_frame_end, KERNELS_BAND0);
    assert_eq!(verdict.paired_at_frame_end, PAIRED_AT_FRAME_END_BAND0);
    assert_eq!(
        verdict.paired_at_frame_end + verdict.paired_at_previous_frame_end,
        KERNELS_BAND0 - 1
    );
    assert_eq!(verdict.unpaired().len(), 1);
    assert_eq!(verdict.unpaired()[0].ordinal, RESIDUAL_ORDINAL);
    assert_eq!(verdict.backwards().len(), 0);
    assert_eq!(
        verdict.paired_at_previous_frame_end,
        PAIRED_AT_PREVIOUS_BAND0
    );
    assert_eq!(verdict.theta_at_previous_frame_end, THETA_AT_PREVIOUS_BAND0);
    assert_eq!(
        PAIRED_AT_PREVIOUS - PAIRED_AT_PREVIOUS_BAND0,
        1,
        "one pre-window kernel is itself a window case; if that stops being true, say so here"
    );
}

// ---------------------------------------------------------------------------
// Permanent empty-mutation self-check, then the fixture battery
// ---------------------------------------------------------------------------

/// Two sampled frames. Slot 0 supplies both bucket depths, slot 1 a case whose
/// fields are identical in both buckets.
fn fixture_frames() -> BTreeMap<u64, ([u8; SLOTS], [u8; SLOTS])> {
    let mut frames: BTreeMap<u64, ([u8; SLOTS], [u8; SLOTS])> = BTreeMap::new();
    let mut ten = ([0u8; SLOTS], [0u8; SLOTS]);
    ten.0[0] = 0x40;
    ten.1[0] = 3;
    ten.0[1] = 0x10;
    let mut eleven = ([0u8; SLOTS], [0u8; SLOTS]);
    eleven.0[0] = 0x80;
    eleven.1[0] = 4;
    eleven.0[1] = 0x10;
    frames.insert(10, ten);
    frames.insert(11, eleven);
    frames
}

fn fixture_kernel(ordinal: u64, slot: u8, theta: u8, dist: u8) -> FlowKernel {
    FlowKernel {
        frame: 11,
        ordinal,
        slot,
        theta,
        dist,
    }
}

/// Ordinal 1 pairs in the previous bucket (the window leg's only sample), 2 in
/// its own, 3 in both — the ambiguous case.
fn fixture_kernels() -> Vec<FlowKernel> {
    vec![
        fixture_kernel(1, 0, 0x40, 3),
        fixture_kernel(2, 0, 0x80, 4),
        fixture_kernel(3, 1, 0x10, 0),
    ]
}

fn fixture_verdict(kernels: &[FlowKernel]) -> Verdict {
    let frames = fixture_frames();
    let fields = |frame: u64, slot: usize| -> Option<(u8, u8)> {
        frames
            .get(&frame)
            .map(|(ang, dist)| (ang[slot], dist[slot]))
    };
    judge(&fields, kernels)
}

/// The permanent self-check: on a clean fixture the judge is **silent**, and yet
/// the fixture is not trivial — it contains a previous-bucket pairing and a
/// bucket-ambiguous parameter, so silence here is not silence bought by ignoring
/// the window. Every mutation test below starts from these numbers, which is
/// what makes each of them a non-empty mutation.
#[test]
fn the_clean_fixture_is_silent() {
    let verdict = fixture_verdict(&fixture_kernels());
    assert_eq!(verdict.findings, Vec::new(), "a clean fixture spoke");
    assert_eq!(verdict.kernels, 3);
    assert_eq!(verdict.paired_at_frame_end, 2);
    assert_eq!(verdict.paired_at_previous_frame_end, 1);
    assert_eq!(verdict.distance_at_frame_end, 2);
    assert_eq!(verdict.theta_at_frame_end, 2);
    assert_eq!(verdict.theta_at_previous_frame_end, 1);
    assert_eq!(verdict.theta_outside_window, 0);
}

/// Mutation 1 (fixture): a parameter value in neither bucket. The pairing leg
/// moves; both angle counters and the distance counter keep their own readings.
#[test]
fn a_parameter_value_outside_the_window_fires_the_pairing_leg_alone() {
    let clean = fixture_verdict(&fixture_kernels());
    assert_eq!(clean.distance_at_frame_end, 2, "baseline moved");
    assert_eq!(clean.unpaired().len(), 0, "baseline moved");

    let mut kernels = fixture_kernels();
    let before = kernels[1];
    kernels[1].dist = 9;
    assert_ne!(kernels[1].dist, before.dist, "the mutation is a no-op");
    let verdict = fixture_verdict(&kernels);

    assert_eq!(verdict.distance_at_frame_end, 1, "distance leg");
    assert_eq!(verdict.paired_at_frame_end, 1, "pairing leg");
    assert_eq!(verdict.paired_at_previous_frame_end, 1);
    assert_eq!(verdict.theta_at_frame_end, clean.theta_at_frame_end);
    assert_eq!(
        verdict.theta_at_previous_frame_end,
        clean.theta_at_previous_frame_end
    );
    assert_eq!(verdict.theta_outside_window, 0);
    assert_eq!(verdict.unpaired().len(), 1);
    assert_eq!(verdict.unpaired()[0].ordinal, before.ordinal);
    assert_eq!(verdict.backwards().len(), 0);
}

/// Mutation 2 (fixture): an angle in neither bucket. The angle partition is what
/// distinguishes this from mutation 1: `theta_outside_window` exists to say
/// *which half* of the pair escaped, since an escaped angle always escapes the
/// pair as well.
#[test]
fn an_angle_outside_the_window_moves_the_angle_counters_and_the_pairing_leg() {
    let clean = fixture_verdict(&fixture_kernels());
    assert_eq!(clean.theta_at_frame_end, 2, "baseline moved");
    assert_eq!(clean.theta_outside_window, 0, "baseline moved");

    let mut kernels = fixture_kernels();
    kernels[1].theta = 0xC0;
    let verdict = fixture_verdict(&kernels);

    assert_eq!(verdict.theta_at_frame_end, 1, "angle leg");
    assert_eq!(verdict.theta_at_previous_frame_end, 1);
    assert_eq!(verdict.theta_outside_window, 1, "outside-window leg");
    assert_eq!(verdict.paired_at_frame_end, 1, "pairing leg");
    assert_eq!(verdict.distance_at_frame_end, clean.distance_at_frame_end);
    assert_eq!(verdict.unpaired().len(), 1);
}

/// Mutation 3 (fixture): swap two events' ordinals so one slot's attributed
/// buckets run 11 then 10. No counter moves — the order leg has a witness of its
/// own and cannot be substituted for by the counting legs.
#[test]
fn a_reversed_ordinal_order_fires_the_backwards_leg_alone() {
    let clean = fixture_verdict(&fixture_kernels());
    assert_eq!(clean.backwards().len(), 0, "baseline moved");

    let mut kernels = fixture_kernels();
    // The ordinals themselves, not the vector positions: the point is that the
    // recorder issued the two events in the other order.
    kernels[0].ordinal = 2;
    kernels[1].ordinal = 1;
    kernels.sort_by_key(|k| k.ordinal);
    assert_eq!(kernels[0].theta, 0x80, "the swap did not reorder anything");
    let verdict = fixture_verdict(&kernels);

    assert_eq!(verdict.kernels, clean.kernels);
    assert_eq!(verdict.paired_at_frame_end, clean.paired_at_frame_end);
    assert_eq!(
        verdict.paired_at_previous_frame_end,
        clean.paired_at_previous_frame_end
    );
    assert_eq!(verdict.theta_at_frame_end, clean.theta_at_frame_end);
    assert_eq!(verdict.unpaired().len(), 0);
    assert_eq!(
        verdict.backwards(),
        vec![&Backwards {
            ordinal: 2,
            frame: 11,
            slot: 0,
            from: 11,
            to: 10,
        }],
        "the order leg"
    );
}

/// Mutation 4 (fixture): remove the previous-bucket sample. The fixture then
/// holds **no** instance of the window leg, which is how this file knows the leg
/// is being exercised rather than assumed.
#[test]
fn the_fixtures_window_sample_is_load_bearing() {
    let mut kernels = fixture_kernels();
    kernels.remove(0);
    let verdict = fixture_verdict(&kernels);
    assert_eq!(verdict.kernels, 2);
    assert_eq!(
        verdict.paired_at_previous_frame_end, 0,
        "the window leg still has a sample: the fixture no longer matches its own description"
    );
    assert_eq!(verdict.theta_at_previous_frame_end, 0);
    assert_eq!(verdict.unpaired().len(), 0);
}

// ---------------------------------------------------------------------------
// The same battery against the golden, so the pins are known to have teeth
// ---------------------------------------------------------------------------

/// A live kernel whose angle only the previous bucket explains, plus an injected
/// angle that provably matches neither bucket.
fn live_angle_mutation() -> (Vec<FlowKernel>, usize) {
    let fields = live_fields();
    for (index, kernel) in live().kernels.iter().enumerate() {
        if attribution(kernel) != Some(kernel.frame - 1) {
            continue;
        }
        let slot = kernel.slot as usize;
        let now = fields(kernel.frame, slot).expect("the kernel's own frame is sampled");
        let before = fields(kernel.frame - 1, slot).expect("the previous frame is sampled");
        for probe in [
            kernel.theta ^ 0x5A,
            kernel.theta ^ 0xA5,
            kernel.theta ^ 0x96,
        ] {
            if probe != now.0 && probe != before.0 {
                let mut kernels = live().kernels.clone();
                kernels[index].theta = probe;
                return (kernels, index);
            }
        }
    }
    panic!("no live kernel's angle can be moved out of the window: the 22 are not what they claim");
}

/// Mutation 5 (live): move one of the 22 previous-bucket angles out of both
/// buckets. Only one angle moves out of the window and one pairing is lost —
/// which is what pins 22 rather than merely "some".
#[test]
fn moving_one_live_angle_out_of_the_window_is_caught_by_the_angle_leg() {
    let clean = live_verdict();
    assert_eq!(
        clean.theta_at_previous_frame_end, THETA_AT_PREVIOUS,
        "baseline"
    );
    assert_eq!(clean.theta_outside_window, 0, "baseline");

    let (kernels, index) = live_angle_mutation();
    assert_ne!(kernels[index].theta, live().kernels[index].theta);
    let verdict = live_verdict_over(&kernels);

    assert_eq!(verdict.kernels, KERNELS);
    assert_eq!(verdict.theta_at_frame_end, THETA_AT_FRAME_END);
    assert_eq!(
        verdict.theta_at_previous_frame_end,
        THETA_AT_PREVIOUS - 1,
        "angle leg"
    );
    assert_eq!(verdict.theta_outside_window, 1, "outside-window leg");
    assert_eq!(verdict.paired_at_frame_end, PAIRED_AT_FRAME_END);
    assert_eq!(verdict.distance_at_frame_end, KERNELS);
    assert_eq!(verdict.unpaired().len(), 2, "pairing leg");
    assert!(verdict
        .unpaired()
        .iter()
        .any(|u| u.ordinal == live().kernels[index].ordinal));
    assert_eq!(verdict.backwards().len(), 0);
}

/// A live kernel that pairs in its own bucket — not the residual — plus a
/// parameter value provably in neither bucket.
fn live_distance_mutation() -> (Vec<FlowKernel>, usize) {
    let fields = live_fields();
    for (index, kernel) in live().kernels.iter().enumerate() {
        if kernel.ordinal == RESIDUAL_ORDINAL || attribution(kernel) != Some(kernel.frame) {
            continue;
        }
        let slot = kernel.slot as usize;
        let now = fields(kernel.frame, slot).expect("sampled");
        let before = fields(kernel.frame - 1, slot).expect("sampled");
        for probe in [kernel.dist ^ 0x3C, kernel.dist ^ 0xC3, kernel.dist ^ 0x5A] {
            if probe != now.1 && probe != before.1 {
                let mut kernels = live().kernels.clone();
                kernels[index].dist = probe;
                return (kernels, index);
            }
        }
    }
    panic!("no live kernel's parameter can be moved out of the window");
}

/// Mutation 6 (live): move one parameter out of both buckets. Both angle
/// counters survive it, so the pairing leg is proven independent of them.
#[test]
fn moving_one_live_distance_out_of_the_window_is_caught_by_the_pairing_leg() {
    let clean = live_verdict();
    assert_eq!(clean.paired_at_frame_end, PAIRED_AT_FRAME_END, "baseline");
    assert_eq!(clean.unpaired().len(), 1, "baseline");

    let (kernels, index) = live_distance_mutation();
    assert_ne!(kernels[index].dist, live().kernels[index].dist);
    let verdict = live_verdict_over(&kernels);

    assert_eq!(verdict.distance_at_frame_end, KERNELS - 1, "distance leg");
    assert_eq!(
        verdict.paired_at_frame_end,
        PAIRED_AT_FRAME_END - 1,
        "pairing leg"
    );
    assert_eq!(verdict.theta_at_frame_end, THETA_AT_FRAME_END);
    assert_eq!(verdict.theta_at_previous_frame_end, THETA_AT_PREVIOUS);
    assert_eq!(verdict.theta_outside_window, 0);
    assert_eq!(verdict.unpaired().len(), 2, "pairing leg");
    assert_eq!(verdict.backwards().len(), 0);
}

/// Mutation 7 (live): swap the ordinals of a previous-bucket kernel and a later
/// same-slot kernel whose attributed bucket is strictly newer.
fn live_order_mutation() -> (Vec<FlowKernel>, u64) {
    for (index, kernel) in live().kernels.iter().enumerate() {
        let older = match attribution(kernel) {
            Some(frame) if frame + 1 == kernel.frame => frame,
            _ => continue,
        };
        // The neighbour has to be the next event of the same slot: swapping
        // across a third same-slot event would create more than one violation
        // and stop being a single-event mutation.
        let offset = match live().kernels[index + 1..]
            .iter()
            .position(|later| later.slot == kernel.slot)
        {
            Some(offset) => index + 1 + offset,
            None => continue,
        };
        match attribution(&live().kernels[offset]) {
            Some(newer) if newer > older => {}
            _ => continue,
        }
        let mut kernels = live().kernels.clone();
        let moved = kernels[offset].ordinal;
        kernels[offset].ordinal = kernels[index].ordinal;
        kernels[index].ordinal = moved;
        kernels.sort_by_key(|k| k.ordinal);
        let moved_now = kernels
            .iter()
            .position(|k| k.ordinal == moved)
            .expect("present");
        assert!(
            moved_now > index,
            "the swap did not move the attributed-older event later"
        );
        return (kernels, moved);
    }
    panic!("no live slot sequence can be made to run backwards: the order leg has no witness");
}

/// Mutation 8 (live): reverse two events' execution order. No counter moves; the
/// order leg catches it, which is the only way to know that leg is not dead code.
#[test]
fn swapping_two_live_ordinals_of_one_slot_is_caught_by_the_backwards_leg() {
    let clean = live_verdict();
    assert_eq!(clean.backwards().len(), 0, "baseline");

    let (kernels, moved) = live_order_mutation();
    let verdict = live_verdict_over(&kernels);

    assert_eq!(verdict.kernels, KERNELS);
    assert_eq!(verdict.paired_at_frame_end, PAIRED_AT_FRAME_END);
    assert_eq!(verdict.paired_at_previous_frame_end, PAIRED_AT_PREVIOUS);
    assert_eq!(verdict.unpaired().len(), 1, "only the known residual");
    let backwards = verdict.backwards();
    assert_eq!(backwards.len(), 1, "order leg");
    assert_eq!(backwards[0].ordinal, moved);
}

/// Mutation 9 (live): drop the last kernel, i.e. a truncated event stream. The
/// pairing legs stay silent about it by design — the count floor and the ordinal
/// line are the only witnesses. Stating that here keeps nobody from "simplifying"
/// the floor away.
#[test]
fn a_truncated_kernel_stream_is_caught_by_the_sample_floor() {
    let clean = live_verdict();
    assert_eq!(clean.kernels, KERNELS, "baseline");

    let mut kernels = live().kernels.clone();
    let dropped = kernels.pop().expect("non-empty");
    let verdict = live_verdict_over(&kernels);
    assert_eq!(verdict.kernels, KERNELS - 1);
    assert_eq!(
        verdict.unpaired().len(),
        1,
        "the pairing leg noticed the drop: the floor is not the only witness, so update this test"
    );
    assert_ne!(
        verdict.kernels, KERNELS,
        "the floor is what catches a truncation"
    );

    let mut ordinals = live().ordinals.clone();
    ordinals.retain(|n| *n != dropped.ordinal);
    let expected: Vec<u64> = (1..=ORDINALS).collect();
    assert_ne!(
        ordinals, expected,
        "the ordinal line ignored a dropped event"
    );
}

/// A per-process scratch directory that deletes itself, panic included.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("dd2-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp scratch dir");
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Write the mutated bytes to `copy`, read them back through the same reader the
/// golden goes through, and re-run the judge. A function rather than a closure so
/// the panic path still runs the scratch cleanup.
fn replay_mutated_copy(copy: &std::path::Path, mutated: &str) -> std::io::Result<()> {
    std::fs::write(copy, mutated)?;
    let flow = read_flow_trace(copy);
    assert_eq!(flow.kernels.len(), KERNELS, "the copy lost a kernel");
    let verdict = live_verdict_over(&flow.kernels);
    assert_eq!(
        verdict.unpaired().len(),
        0,
        "the rewritten residual still does not pair: {:?}",
        verdict.unpaired()
    );
    // Exactly one record moved buckets; the other 21 window cases are untouched,
    // so this flips the pin without touching the rule.
    assert_eq!(verdict.paired_at_frame_end, PAIRED_AT_FRAME_END + 1);
    assert_eq!(verdict.paired_at_previous_frame_end, PAIRED_AT_PREVIOUS);
    assert_eq!(
        verdict.paired_at_frame_end + verdict.paired_at_previous_frame_end,
        KERNELS
    );
    assert_eq!(verdict.theta_at_frame_end, THETA_AT_FRAME_END + 1);
    assert_eq!(verdict.theta_at_previous_frame_end, THETA_AT_PREVIOUS - 1);
    assert_eq!(verdict.backwards().len(), 0);
    Ok(())
}

/// Mutation 10 (record level): rewrite the residual's angle in a **copy** of the
/// golden so the pair does land in one bucket. If the pin could not be flipped
/// this way, the residual would be an artefact of the reading rather than a
/// property of the bytes. The original is never written to, and its digest is
/// re-checked against the manifest pin at the end.
#[test]
fn rewriting_the_residual_record_in_a_copy_pairs_it() {
    let golden = default_trace_v6_path();
    let text = std::fs::read_to_string(&golden).expect("v6 golden present");
    let token =
        format!("K{RESIDUAL_SLOT}:{RESIDUAL_THETA:02X}{RESIDUAL_DIST:02X}@{RESIDUAL_ORDINAL}");
    let replacement = format!(
        "K{RESIDUAL_SLOT}:{:02X}{RESIDUAL_DIST:02X}@{RESIDUAL_ORDINAL}",
        RESIDUAL_AT_FRAME_END.0
    );
    assert_eq!(
        text.matches(token.as_str()).count(),
        1,
        "the residual token is not uniquely locatable"
    );
    let mutated = text.replacen(token.as_str(), replacement.as_str(), 1);
    assert_ne!(mutated, text, "the mutation is a no-op");

    // Scratch, not cache: written here, read back once, and removed even if the
    // replay below panics. A run that leaks a 3 MB mutated golden into /tmp on
    // failure is a run whose "nothing but the pinned bytes" claim would decay
    // into "whatever /tmp happened to hold", which is the failure mode P5c20's
    // product-binding note registers.
    let scratch = Scratch::new("p5c20");
    let dir = scratch.0.clone();
    let copy = dir.join("trace_play1_v6_mutated.jsonl");
    let outcome = replay_mutated_copy(&copy, &mutated);
    assert!(
        outcome.is_ok(),
        "re-reading the mutated copy failed: {outcome:?}"
    );
    drop(scratch);
    assert!(
        !dir.exists(),
        "the scratch directory survived cleanup: {}",
        dir.display()
    );

    // The bytes in the repository are untouched, so nothing here re-taught the
    // golden what it should say.
    let (digest, _) = hash_file(&golden).expect("v6 golden readable");
    let manifest = Manifest::load(&default_manifest_path()).expect("manifest parses");
    assert_eq!(
        manifest
            .entry(&repo_relative(&golden))
            .expect("v6 registered")
            .sha256,
        digest,
        "the mutation battery left the repository's golden changed"
    );
}
