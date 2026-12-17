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
    audit_carry_branch_target, audit_routing_domain, default_dispatch_channel_advl4_path,
    default_dispatch_channel_fuzz_long_path, default_dispatch_channel_play1_path,
    published_routing_domain, read_dispatch_channel, routing_target, CarryBranchFinding,
    DispatchChannel, RoutingDomainFinding, BAND_ADVL4, BAND_FUZZ_LONG, BAND_PLAY1,
    CARRY_BRANCH_HANDLER, CARRY_BRANCH_KERNEL_CALLS, CHANNEL_SCHEMA, HANDLER_INDEX_MASK,
    ROUTING_INDEX_CARRY_BRANCH,
};
use double_dragon_ii::golden_audit::{
    kernel_channel_findings, kernel_channel_join, ChannelJoinFinding, KernelChannelJoin,
};
use double_dragon_ii::param::HandlerBlock;
use double_dragon_ii::prgimage::{default_prg_image_path, read_prg_image};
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

/// Per-band frame calibres, `(gate, dispatch, route, jump)`, plus the kernel count
/// each band's own meta publishes.
///
/// Two of these bands have **no golden on this side**, so nothing in this test
/// joins: they are here to make the calibre a *band* reading instead of a play1
/// curiosity, and because on those two bands this crate's `by_gate` reproduces
/// their own cross-tool leg ([`THEIR_X95_PUBLISHED`]) — which is what licenses
/// reading the third band's number off the same ruler.
const BAND_CALIBRES: [(&str, usize, usize, usize, usize, usize); 3] = [
    (BAND_FUZZ_LONG, 715, 23, 21, 20, 10),
    (BAND_ADVL4, 1_461, 27, 24, 21, 15),
    (BAND_PLAY1, 1_623, 35, 30, 28, 22),
];

/// The widest ruler of every published band, as a list of rows rather than a count.
///
/// Pinned as rows on purpose: the loop above could silently stop iterating early and
/// still satisfy every per-band assert it performed, so this list is what makes
/// "all three bands" a checked statement instead of a comment.
const WIDEST_RULER_BY_BAND: [(&str, usize); 3] =
    [(BAND_FUZZ_LONG, 23), (BAND_ADVL4, 27), (BAND_PLAY1, 35)];

/// The two bands their P5b96 judgement instrument actually ran the kernel-frame leg
/// on (`X95.straddle`), read off their own published stdout. **play1 is absent on
/// purpose**: they never ran it there and their reply says they do not endorse a
/// third number, so the 35 above stays this crate's own band-labelled reading and
/// never becomes one of theirs.
const THEIR_X95_PUBLISHED: [(&str, usize); 2] = [(BAND_FUZZ_LONG, 23), (BAND_ADVL4, 27)];

fn band_channel(band: &str) -> DispatchChannel {
    let path = match band {
        BAND_PLAY1 => default_dispatch_channel_play1_path(),
        BAND_ADVL4 => default_dispatch_channel_advl4_path(),
        BAND_FUZZ_LONG => default_dispatch_channel_fuzz_long_path(),
        other => panic!("no channel path registered for band {other}"),
    };
    read_dispatch_channel(path)
}

/// The four rulers exist on every band they published, in the same strict order,
/// and where they ran their own version of the widest one this crate lands on the
/// same number.
///
/// Proves the calibre is a band reading (three different quadruples, so no band may
/// stand in for another), and that this crate's reader computes what their
/// judgement instrument computes — same hook pair, same counting rule — on the two
/// bands where both exist. Proves nothing about the two bands it cannot join: no
/// golden on this side means no slot / theta / distance claim for them, and the
/// play1 number in `by_gate` is cited nowhere but here.
#[test]
fn the_frame_calibres_are_a_per_band_reading_not_a_play1_curiosity() {
    let mut computed = Vec::new();
    for (band, kernels, gate, dispatch, route, jump) in BAND_CALIBRES {
        let channel = band_channel(band);
        assert_eq!(channel.meta.schema, CHANNEL_SCHEMA, "{band} schema");
        assert_eq!(channel.meta.tape, band, "the file named by one band's path");
        let calibre = channel.kernel_straddle();
        assert_eq!(
            calibre.kernels, kernels,
            "{band}: kernels counted from rows"
        );
        assert_eq!(
            channel.meta.counts["kernels"] as usize, kernels,
            "{band}: the producer's own count agrees with the rows"
        );
        assert_eq!(
            (
                calibre.by_gate,
                calibre.by_dispatch,
                calibre.by_route,
                calibre.by_jump
            ),
            (gate, dispatch, route, jump),
            "{band} calibres"
        );
        assert!(
            calibre.by_gate > calibre.by_dispatch
                && calibre.by_dispatch > calibre.by_route
                && calibre.by_route > calibre.by_jump,
            "{band}: the four rulers stopped being distinct, so a field swap could              hide behind a coincidence: {calibre:?}"
        );
        computed.push((band, calibre.by_gate));
    }

    // Same ruler, both instruments, on the two bands they ran it.
    for (band, published) in THEIR_X95_PUBLISHED {
        let mine = computed
            .iter()
            .find(|(name, _)| *name == band)
            .unwrap_or_else(|| panic!("{band} missing from the measured series"))
            .1;
        assert_eq!(
            mine, published,
            "{band}: by_gate against their X95.straddle"
        );
    }

    // The series itself, row for row: this is the leg that a band quietly dropping
    // out of the loop cannot pass.
    assert_eq!(
        computed,
        WIDEST_RULER_BY_BAND.to_vec(),
        "the widest ruler, band by band — a missing row means a band stopped being read, \
         and a changed row means one band was allowed to stand in for another"
    );

    // And the third band stays theirs-not-run rather than quietly becoming a
    // third published number.
    assert!(
        !THEIR_X95_PUBLISHED.iter().any(|(band, _)| *band == BAND_PLAY1),
        "they never ran the kernel-frame leg on play1; if that changes, the pin          above gains a row and this guard moves with it"
    );
    assert_eq!(
        THEIR_X95_PUBLISHED.len(),
        2,
        "the cited set shrank or grew; a single-row citation is not a definition check"
    );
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

// ---------------------------------------------------------------------------
// P5c68: the routing-index byte's own domain, and the static side of index $23
// ---------------------------------------------------------------------------

/// Every published band closes its own pinned routing-index domain: no byte added,
/// none dropped, no row carrying the byte the forensic line's carry branch writes
/// (`sta $43,x,#$23` in `mode_gate_8507`'s C=1 exit), `ix` always `raw & $7F`, and an
/// index recorded exactly for the rows the gate let through.
///
/// The four `passed` counts below are also the cross-tool leg: they are the same
/// gate-pass numbers their P5b96 channel published (1483 / 2197 / 2479), reached
/// here by counting rows instead of reading their `counts` block.
#[test]
fn every_band_closes_its_own_routing_index_domain() {
    let expected: [(&str, usize, usize, usize); 3] = [
        (BAND_FUZZ_LONG, 1483, 1483, 41),
        (BAND_ADVL4, 2197, 2197, 53),
        (BAND_PLAY1, 2479, 2479, 40),
    ];
    for (band, passed, with_index, domain) in expected {
        let channel = band_channel(band);
        let found = channel.routing_domain();
        assert_eq!(
            audit_routing_domain(&channel),
            Vec::new(),
            "band {band}: routing-domain findings"
        );
        assert_eq!(found.passed, passed, "band {band}: gate-passed rows");
        assert_eq!(
            found.with_index, with_index,
            "band {band}: rows with an index"
        );
        assert_eq!(
            found.raw_domain.len(),
            domain,
            "band {band}: distinct routing indices"
        );
        assert_eq!(
            found.carry_branch_rows, 0,
            "band {band}: the carry-branch byte is unobserved on this band"
        );
        assert_eq!(
            published_routing_domain(band).map(<[u8]>::len),
            Some(domain),
            "band {band}: pinned domain length must match the recording"
        );
    }
}

/// The three domains are three different sets, so no band may stand in for another
/// and nobody may quote a union: `41 / 53 / 40` bytes with bytes unique to each.
#[test]
fn the_three_domains_are_not_one_domain_repeated() {
    let domains: Vec<(String, Vec<u8>)> = [BAND_FUZZ_LONG, BAND_ADVL4, BAND_PLAY1]
        .into_iter()
        .map(|b| {
            let d = band_channel(b).routing_domain();
            (d.band, d.raw_domain)
        })
        .collect();
    for (a, b) in [(0, 1), (0, 2), (1, 2)] {
        assert_ne!(
            domains[a].1, domains[b].1,
            "{} and {} would share one domain",
            domains[a].0, domains[b].0
        );
        let only_a: Vec<u8> = domains[a]
            .1
            .iter()
            .copied()
            .filter(|x| !domains[b].1.contains(x))
            .collect();
        assert!(
            !only_a.is_empty(),
            "{} has no byte that {} lacks: the sets are not band-local",
            domains[a].0,
            domains[b].0
        );
    }
    let shared: Vec<u8> = domains[0]
        .1
        .iter()
        .copied()
        .filter(|x| domains[1].1.contains(x) && domains[2].1.contains(x))
        .collect();
    assert!(
        !shared.contains(&ROUTING_INDEX_CARRY_BRANCH),
        "the carry-branch byte is in the shared part: the reading it falsifies is gone"
    );
}

/// The domain leg has teeth: the first row that carries `$23` is refused rather than
/// absorbed, and it is refused twice — once as the byte the reading was about, once
/// as a domain that moved.
#[test]
fn the_first_carry_branch_row_is_refused_rather_than_absorbed() {
    let mut channel = band_channel(BAND_PLAY1);
    let rows_before = channel.routing_domain().carry_branch_rows;
    assert_eq!(rows_before, 0);
    let victim = channel
        .rows
        .iter_mut()
        .find(|row| row.index_raw.is_some())
        .expect("play1 has dispatched rows");
    let lost = victim.index_raw.expect("checked above");
    victim.index_raw = Some(ROUTING_INDEX_CARRY_BRANCH);
    victim.index7 = Some(ROUTING_INDEX_CARRY_BRANCH & 0x7f);
    let findings = audit_routing_domain(&channel);
    assert!(
        findings.iter().any(
            |f| matches!(f, RoutingDomainFinding::CarryBranchObserved { rows, .. } if *rows == 1)
        ),
        "a $23 row did not raise the carry-branch finding: {findings:?}"
    );
    assert!(
        findings.iter().any(
            |f| matches!(f, RoutingDomainFinding::DomainDrifted { extra, missing, .. }
            if extra == &vec![ROUTING_INDEX_CARRY_BRANCH] && missing.contains(&lost))
        ),
        "the same row did not move the domain: {findings:?}"
    );
}

/// `ix == raw & $7F` is a checked equality, not an assumption borrowed from the
/// producer's field names.
#[test]
fn a_table_index_outside_the_low_seven_bits_is_refused() {
    let mut channel = band_channel(BAND_ADVL4);
    assert_eq!(audit_routing_domain(&channel), Vec::new());
    let victim = channel
        .rows
        .iter_mut()
        .find(|row| row.index7.is_some())
        .expect("advL4 has dispatched rows");
    victim.index7 = Some(victim.index7.expect("checked above") | 0x80);
    assert!(
        audit_routing_domain(&channel)
            .iter()
            .any(|f| matches!(f, RoutingDomainFinding::MaskNotLowSevenBits { .. })),
        "an ix with bit 7 set did not raise the mask finding"
    );
}

/// An index recorded on a row the gate did not let through stops the domain from
/// being "the domain of dispatched rows", which is what every sentence about it
/// claims.
#[test]
fn an_index_on_an_unpassed_row_stops_being_a_dispatch_domain() {
    let mut channel = band_channel(BAND_FUZZ_LONG);
    let victim = channel
        .rows
        .iter_mut()
        .find(|row| !row.passed)
        .expect("fuzz_long has unpassed gate reads");
    victim.index_raw = Some(0x12);
    victim.index7 = Some(0x12);
    assert!(
        audit_routing_domain(&channel)
            .iter()
            .any(|f| matches!(f, RoutingDomainFinding::IndexWithoutPass { .. })),
        "an index without a gate pass went unremarked"
    );
}

/// The static side, recomputed from the image this repository carries: index `$23`
/// resolves to `$89E0`, and that handler's own span contains three `JSR` sites, one
/// of which is the motion kernel entry.
///
/// ★ Both halves of the sentence are load-bearing. Their P5b127 correction is that
/// this handler is **absent from every band's observed `M` set** while being
/// **statically full of kernel calls** — so "`$23` dispatches to something with no
/// motion tail" is unsupported, and the reason it never produced a kernel event in
/// the published bands is that it was never observed there at all. Observed-set and
/// possible-value stay two names; this test is where the two are held side by side.
#[test]
fn the_carry_branch_target_statics_a_kernel_call_it_was_never_observed_running() {
    let image = read_prg_image(default_prg_image_path());
    assert_eq!(
        audit_carry_branch_target(&image),
        Vec::new(),
        "static leg findings"
    );
    assert_eq!(
        routing_target(&image, ROUTING_INDEX_CARRY_BRANCH),
        CARRY_BRANCH_HANDLER
    );
    assert!(
        CARRY_BRANCH_KERNEL_CALLS
            .iter()
            .any(|(_, target)| *target == 0x9e38),
        "the pinned call sites no longer include the kernel entry this crate hooks"
    );
    for band in [BAND_FUZZ_LONG, BAND_ADVL4, BAND_PLAY1] {
        let m = band_channel(band).meta.m_set;
        let index = ROUTING_INDEX_CARRY_BRANCH & HANDLER_INDEX_MASK;
        assert_eq!(index, 35);
        assert!(
            !m.contains(&index),
            "band {band}: the handler is now inside the observed set, so the \
             \u{201c}never observed\u{201d} half of this sentence needs re-reading"
        );
    }
    // Their corrected table row, verified rather than copied.
    for (index, target) in [
        (0u8, 0x81cau16),
        (1, 0x81f2),
        (2, 0x825c),
        (8, 0x83ad),
        (26, 0x87bf),
        (27, 0x8803),
        (35, 0x89e0),
        (56, 0x8e4c),
    ] {
        assert_eq!(
            routing_target(&image, index),
            target,
            "routing vector table entry {index}"
        );
    }
}

/// ... and that static leg can go red: moving the kernel `JSR` inside the handler is
/// caught, which is what makes the sentence above a reading rather than a comment.
#[test]
fn a_moved_kernel_call_inside_that_handler_is_caught() {
    let mut image = read_prg_image(default_prg_image_path());
    let (phys, _) = CARRY_BRANCH_KERNEL_CALLS
        .iter()
        .find(|(_, target)| *target == 0x9e38)
        .expect("kernel call site pinned");
    let at = *phys as usize;
    image.bytes[at + 1] ^= 0xff;
    assert!(
        audit_carry_branch_target(&image)
            .iter()
            .any(|f| matches!(f, CarryBranchFinding::CallSiteMoved { phys: p, expected: 0x9e38, .. } if *p == *phys)),
        "a moved JSR $9E38 went unremarked"
    );
}
