//! P5c44 — the forensic line's dispatch-decision channel (their P5b96) and this
//! crate's own kernel events are two accounts of the same calls on band 0. Lined
//! up, they agree on every field of all 1,623 entries.
//!
//! One question, one answer: **do two independently built collectors describe the
//! same kernel entries?** They do — same count, same slot, same entry frame, same
//! θ, same distance, zero disagreements. That is a witness against *this crate's*
//! pipeline (a dropped event, a slot read off the wrong token, an off-by-one
//! frame), and against *theirs*; it is not a second observation of the machine,
//! because both channels record the same runtime.
//!
//! The second thing this file does is make the frame calibre load-bearing rather
//! than folkloric. A decision row carries five frame numbers; this crate's straddle
//! counts the pair (dispatch read → kernel entry) and its `rd` hook sits on the
//! indirect jump, so the comparable field is `jf`. Pinning all four counts
//! (35 / 30 / 28 / 22) and checking the two definitions **per kernel** means a
//! field swap inside the join reddens here instead of quietly becoming a 13-kernel
//! difference that somebody reads as a real straddle.
//!
//! What nothing here proves:
//!
//! * that the recording is faithful to the original program — both channels are
//!   recordings, and a coherent forgery passes every assert in this file;
//! * why a decision ran a kernel or not (their `不可交`, and R-MOVE-2's open row);
//!   a handler name in this file is a label, never a domain concept;
//! * anything about bands 1/2/3 — only `tape_play1` has a golden on this side, so
//!   the join is one band deep by construction;
//! * that the distance range below is a load set: `5` is a value the kernel was
//!   *seen entered with*, which is a statement about readings, and the
//!   nearest writer station for it on this band (`ph$0826e`) is itself a two-value station
//!   — see `specs/gamediff`, P5c44 §③.

use double_dragon_ii::dispatch_channel::{
    default_dispatch_channel_play1_path, read_dispatch_channel, BAND_PLAY1, CHANNEL_SCHEMA,
};
use double_dragon_ii::golden_audit::{
    kernel_channel_findings, kernel_channel_join, ChannelJoinFinding, KernelChannelJoin,
};
use double_dragon_ii::param::HandlerBlock;
use double_dragon_ii::trace::{
    default_trace_v6_path, read_flow_trace, read_index_channel, FlowTrace, IndexChannel,
};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::OnceLock;

/// sha256 of the channel file this suite reads. Identity, not correctness — see
/// `golden-manifest.sha256.txt`, which carries the same pin and the claim.
const CHANNEL_SHA256: &str = "f69ead6ddacf918fe22d9946858cdb7153aca02dff2887b041e60df812ac12d7";

/// Byte length of the same file, so a re-record cannot hide behind a re-hashed pin.
const CHANNEL_BYTES: u64 = 1_363_765;

/// Kernel entries on band 0, whole tape: the number `tests/param_identity.rs`,
/// `tests/attribution_audit.rs` and their channel meta all publish.
const KERNELS: usize = 1_623;

/// Kernel entries with `d == 0`, pinned by both collectors independently.
const KERNELS_AT_ZERO: usize = 712;

/// This crate's straddle over the kernel set: a kernel whose dispatch read sits in
/// an earlier frame bucket.
const OUR_STRADDLE: usize = 22;

/// Kernel-entry distances, this crate's collector.
fn our_dist() -> BTreeMap<u8, usize> {
    [
        (0u8, 712usize),
        (1, 32),
        (2, 532),
        (3, 112),
        (4, 122),
        (5, 113),
    ]
    .into_iter()
    .collect()
}

/// The channel, read once for the suite.
fn channel() -> &'static double_dragon_ii::dispatch_channel::DispatchChannel {
    static C: OnceLock<double_dragon_ii::dispatch_channel::DispatchChannel> = OnceLock::new();
    C.get_or_init(|| read_dispatch_channel(default_dispatch_channel_play1_path()))
}

/// This crate's kernel events and dispatch reads, read once for the suite.
fn flow() -> &'static FlowTrace {
    static F: OnceLock<FlowTrace> = OnceLock::new();
    F.get_or_init(|| read_flow_trace(default_trace_v6_path()))
}

fn index() -> &'static IndexChannel {
    static I: OnceLock<IndexChannel> = OnceLock::new();
    I.get_or_init(|| read_index_channel(default_trace_v6_path()))
}

/// The join, computed once.
fn join() -> &'static KernelChannelJoin {
    static J: OnceLock<KernelChannelJoin> = OnceLock::new();
    J.get_or_init(|| kernel_channel_join(&flow().kernels, &index().rows, channel()))
}

fn kept(findings: &[ChannelJoinFinding], pick: fn(&ChannelJoinFinding) -> bool) -> Vec<String> {
    findings
        .iter()
        .filter(|f| pick(f))
        .map(|f| format!("{f:?}"))
        .collect()
}

fn is_count(f: &ChannelJoinFinding) -> bool {
    matches!(f, ChannelJoinFinding::ChannelKernelCountsDiffer { .. })
}
fn is_field(f: &ChannelJoinFinding) -> bool {
    matches!(f, ChannelJoinFinding::KernelFieldDisagrees { .. })
}
fn is_straddle(f: &ChannelJoinFinding) -> bool {
    matches!(f, ChannelJoinFinding::StraddleDefinitionsDisagree { .. })
}
fn is_dist(f: &ChannelJoinFinding) -> bool {
    matches!(f, ChannelJoinFinding::KernelDistValueSetsDiffer { .. })
}

/// The pin that makes every other number in this file mean what it says.
#[test]
fn the_channel_is_the_bytes_the_manifest_pins() {
    let path = default_dispatch_channel_play1_path();
    let bytes = std::fs::read(&path).expect("the dispatch channel is in the repository");
    assert_eq!(bytes.len() as u64, CHANNEL_BYTES, "channel byte count");
    assert_eq!(
        double_dragon_ii::golden_audit::sha256_hex(&bytes),
        CHANNEL_SHA256,
        "the dispatch channel's identity changed: every count in this file is a \
         reading of these bytes, so a re-record means re-reading them, not editing below"
    );
    let meta = &channel().meta;
    assert_eq!(meta.schema, CHANNEL_SCHEMA);
    assert_eq!(meta.tape, BAND_PLAY1);
    assert_eq!(
        meta.budget, 6_000,
        "their frame budget; a budget is a reading"
    );
    assert_eq!(meta.ticks, 903);
    assert_eq!(meta.ticks_window, 903);
    assert_eq!(meta.vec_table, "$80ca");
    assert_eq!(meta.vec_n, 128);
    assert_eq!(meta.src_sha.len(), 64, "a sha256 of the source stream");
    let counts = [
        ("gateReads", 6_321u64),
        ("gatePass", 2_479),
        ("decisions", 6_321),
        ("rows", 6_321),
        ("kernels", 1_623),
        ("kD0", 712),
        ("T", 1_822),
        ("arms", 911),
        ("handlers", 20),
        ("frameStraddle", 43),
    ];
    for (key, want) in counts {
        assert_eq!(
            meta.counts.get(key).copied(),
            Some(want),
            "meta counts[{key}]"
        );
    }
    // The producer's own kernel count, read off its meta, is the number this crate
    // measures from the golden: the join below has a denominator before it has a
    // comparison.
    assert_eq!(meta.counts["kernels"] as usize, KERNELS);
}

/// The four frame fields of a decision are not interchangeable. The spread is the
/// reading; the equality of two of them with this crate's own count is the law.
#[test]
fn the_five_frame_numbers_are_not_interchangeable() {
    let calibre = channel().kernel_straddle();
    assert_eq!(calibre.kernels, KERNELS);
    assert_eq!(
        calibre.by_gate, 35,
        "gate-read frame against the kernel frame"
    );
    assert_eq!(calibre.by_dispatch, 30);
    assert_eq!(calibre.by_route, 28);
    assert_eq!(calibre.by_jump, OUR_STRADDLE, "the comparable one");
    // Pinned so a swap of fields in the join cannot be mistaken for a coincidence:
    // the four numbers are strictly ordered, and the largest is not comparable.
    assert!(
        calibre.by_gate > calibre.by_dispatch
            && calibre.by_dispatch > calibre.by_route
            && calibre.by_route > calibre.by_jump,
        "expected the four counts to be distinct: {calibre:?}"
    );
    // Their meta counts something else again — decisions cut by a frame boundary,
    // not kernels. Pinning the difference keeps the two quantities apart in writing.
    assert_eq!(channel().meta.counts["frameStraddle"], 43);
}

/// The join's readings, pinned.
#[test]
fn the_two_collectors_describe_the_same_kernel_entries() {
    let join = join();
    assert_eq!(join.ours, KERNELS, "this crate's kernel count");
    assert_eq!(join.theirs, KERNELS, "their kernel count");
    assert_eq!(
        join.slot_mismatch, 0,
        "a slot the two channels disagree about"
    );
    assert_eq!(join.frame_mismatch, 0, "an entry frame they disagree about");
    assert_eq!(join.theta_mismatch, 0, "an angle they disagree about");
    assert_eq!(join.dist_mismatch, 0, "a distance they disagree about");
    assert_eq!(join.our_straddle, OUR_STRADDLE);
    assert_eq!(
        join.straddle_disagree, 0,
        "a kernel this crate counts as straddling a frame boundary that their \
         jf != kf does not, or the other way round"
    );
    assert_eq!(join.straddle_agree, KERNELS);
    assert_eq!(
        join.our_dist,
        our_dist(),
        "the distance range this crate saw"
    );
    assert_eq!(
        join.their_dist,
        our_dist(),
        "the same range, their collector"
    );
    assert_eq!(
        join.our_dist.get(&0).copied().unwrap_or_default(),
        KERNELS_AT_ZERO
    );
    assert_eq!(join.first_field_disagreement, None);
    assert_eq!(join.first_straddle_disagreement, None);
    assert_eq!(
        kernel_channel_findings(&flow().kernels, &index().rows, channel()),
        Vec::new()
    );
}

/// The distance range is a **reading**, not a load set: every constant
/// [`HandlerBlock`] loads sits strictly inside it, and the range carries a value
/// no constant produces. That is the shape P5b96 §3 warns about, pinned here so it
/// cannot be closed by arithmetic later.
#[test]
fn the_distance_the_kernel_reads_is_not_the_load_constant_set() {
    let join = join();
    let seen: Vec<u8> = join.our_dist.keys().copied().collect();
    for constant in HandlerBlock::LOAD_VALUES {
        assert!(
            seen.contains(&constant),
            "load constant {constant} never appears as a distance the kernel read"
        );
    }
    let outside: Vec<u8> = seen
        .iter()
        .copied()
        .filter(|value| !HandlerBlock::LOAD_VALUES.contains(value))
        .collect();
    assert_eq!(outside, vec![0, 5], "values read that no load constant is");
    assert_eq!(
        join.our_dist.get(&5).copied().unwrap_or_default(),
        113,
        "the band's witness for the open end of the range"
    );
    assert!(
        !join.our_dist.contains_key(&7),
        "7 is their advL4 reading, not this band's; a join that found it here would \
         mean one of the two collectors had drifted"
    );
    // The two channels agree on the range as well as entry by entry.
    assert_eq!(join.our_dist, join.their_dist);
}

/// Their band's `mSet`, pinned as a reading with its intersection quoted beside it.
/// The point is the gap between the two, so no future batch can treat one band's
/// motion set as the set.
#[test]
fn the_m_set_is_a_band_reading_not_a_constant() {
    let m_set = &channel().meta.m_set;
    assert_eq!(m_set, &vec![0, 1, 2, 8, 26, 27, 56]);
    // The three-band intersection their P5b96 §2 publishes is a strict subset, and
    // it is not what this band recorded.
    let intersection = [0u8, 1, 2, 27];
    for index in intersection {
        assert!(m_set.contains(&index), "{index} missing from this band");
    }
    assert!(
        intersection.len() < m_set.len(),
        "the intersection may not be pinned as equal to a band's own set"
    );
}

/// Every finding class is reachable, on the real channel: each mutation below is
/// one field of one row, so a class that cannot fire would mean the join is
/// reading something other than what it claims.
#[test]
fn each_disagreement_class_fires_on_its_own_mutation() {
    let base = channel();
    let kernels = &flow().kernels;
    let rows = &index().rows;

    // A lost kernel: the sequences stop being two accounts of the same calls.
    let mut lost = base.clone();
    let victim = lost
        .rows
        .iter_mut()
        .find(|row| row.kernel.is_some())
        .expect("the band has kernel rows");
    victim.kernel = None;
    victim.kernel_frame = None;
    victim.kernel_dist = None;
    victim.kernel_angle = None;
    let findings = kernel_channel_findings(kernels, rows, &lost);
    assert_eq!(
        kept(&findings, is_count),
        vec![format!(
            "{:?}",
            ChannelJoinFinding::ChannelKernelCountsDiffer {
                ours: KERNELS,
                theirs: KERNELS - 1
            }
        )]
    );

    // A slot tag that names another entity.
    let mut other_slot = base.clone();
    let mut flipped = 0;
    for row in &mut other_slot.rows {
        if row.kernel.is_some() {
            row.slot ^= 1;
            flipped += 1;
            break;
        }
    }
    assert_eq!(
        flipped, 1,
        "the fixture must plant exactly one disagreement"
    );
    let findings = kernel_channel_findings(kernels, rows, &other_slot);
    assert_eq!(kept(&findings, is_field).len(), 1, "{findings:?}");
    assert_eq!(
        kernel_channel_join(kernels, rows, &other_slot).slot_mismatch,
        1
    );

    // A distance that one collector invented.
    let mut bad_dist = base.clone();
    for row in &mut bad_dist.rows {
        if row.kernel_dist == Some(0) {
            row.kernel_dist = Some(9);
            break;
        }
    }
    let findings = kernel_channel_findings(kernels, rows, &bad_dist);
    assert_eq!(
        kept(&findings, is_dist),
        vec![format!(
            "{:?}",
            ChannelJoinFinding::KernelDistValueSetsDiffer {
                only_ours: Vec::new(),
                only_theirs: vec![9]
            }
        )]
    );

    // A jump frame that stopped being the kernel's frame: the two straddle
    // definitions no longer describe the same pair of stations.
    let mut bad_jump = base.clone();
    let mut planted = 0;
    for row in &mut bad_jump.rows {
        let Some(frame) = row.kernel_frame else {
            continue;
        };
        if row.jump_frame == Some(frame) {
            row.jump_frame = Some(frame - 1);
            planted += 1;
            break;
        }
    }
    assert_eq!(planted, 1);
    let findings = kernel_channel_findings(kernels, rows, &bad_jump);
    assert_eq!(kept(&findings, is_straddle).len(), 1, "{findings:?}");
    let join = kernel_channel_join(kernels, rows, &bad_jump);
    assert_eq!(join.straddle_disagree, 1);
    assert_eq!(join.straddle_agree, KERNELS - 1);
}

/// The join is not an accident of the whole-tape cut: trimming the channel to a
/// prefix keeps the identity, so the agreement is per-kernel and not an artefact of
/// matching totals.
#[test]
fn a_shortened_channel_still_agrees_with_the_prefix_of_our_kernels() {
    let trimmed = {
        let mut cut = channel().clone();
        let keep = 400;
        let mut seen = 0;
        let last = cut
            .rows
            .iter()
            .position(|row| {
                if row.kernel.is_some() {
                    seen += 1;
                }
                seen == keep
            })
            .expect("the band has enough kernel rows");
        cut.rows.truncate(last + 1);
        cut
    };
    let join = kernel_channel_join(&flow().kernels, &index().rows, &trimmed);
    assert_eq!(join.ours, KERNELS, "this side is not trimmed");
    assert_eq!(join.theirs, 400);
    // Positional pairing over a prefix compares the first 400 calls, and all four
    // fields still agree: the surplus of this side is reported by the count, not
    // hidden by an index.
    for (field, count) in [
        ("slot", join.slot_mismatch),
        ("frame", join.frame_mismatch),
        ("theta", join.theta_mismatch),
        ("dist", join.dist_mismatch),
    ] {
        assert_eq!(count, 0, "{field} over the prefix");
    }
    let findings = kernel_channel_findings(&flow().kernels, &index().rows, &trimmed);
    assert_eq!(kept(&findings, is_count).len(), 1);
    assert_eq!(kept(&findings, is_field), Vec::<String>::new());
}

/// Scratch directory for the reader's refusal legs.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "dd2-dispatch-channel-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos())
                .unwrap_or_default()
        ));
        std::fs::create_dir_all(&dir).expect("scratch directory");
        Self(dir)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The real file's first two lines, which is all a refusal leg needs.
fn head_lines() -> (String, String) {
    static HEAD: OnceLock<(String, String)> = OnceLock::new();
    HEAD.get_or_init(|| {
        let text = std::fs::read_to_string(default_dispatch_channel_play1_path())
            .expect("the dispatch channel is in the repository");
        let mut lines = text.lines().map(str::to_string);
        let meta = lines.next().expect("a meta line");
        (meta, lines.next().expect("a row line"))
    })
    .clone()
}

/// The reader's refusals. Without these legs the reader's strictness is a comment:
/// every count in this file is a pinned number, and a reader that quietly accepted
/// another contract or lost a row would shrink one.
#[test]
#[should_panic(expected = "schema")]
fn a_channel_under_another_schema_stops_the_reader() {
    let (meta, row) = head_lines();
    let scratch = Scratch::new("schema");
    let path = scratch.path("wrong-schema.jsonl");
    let meta = meta.replace(CHANNEL_SCHEMA, "dd2-dispatch-decision/v2");
    std::fs::write(&path, format!("{meta}\n{row}\n")).expect("write fixture");
    let _ = read_dispatch_channel(&path);
}

/// The row line has no ordinal of its own, so the count the meta published is the
/// only check available that a row was not dropped.
#[test]
#[should_panic(expected = "rows on disk differ")]
fn a_row_line_short_of_the_meta_count_stops_the_reader() {
    let (meta, row) = head_lines();
    let scratch = Scratch::new("count");
    let path = scratch.path("one-row.jsonl");
    std::fs::write(&path, format!("{meta}\n{row}\n")).expect("write fixture");
    let _ = read_dispatch_channel(&path);
}
