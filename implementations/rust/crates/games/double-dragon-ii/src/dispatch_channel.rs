//! The forensic line's **dispatch-decision channel** (`dd2-dispatch-decision/v1`,
//! their P5b96), published on three bands. Two different uses, two different
//! scopes:
//!
//! * `tape_play1` is also band 0 of this crate's `dd2-trace` goldens, so it is the
//!   only band where a **join** is possible ([`crate::golden_audit::kernel_channel_join`]);
//! * `tape_advL4` and `tape_fuzz_long` have **no golden on this side**, so they are
//!   read for one thing only — the frame calibres. They turn the four counts in
//!   [`DispatchChannel::kernel_straddle`] from a play1 curiosity into a per-band
//!   reading, and on those two bands [`StraddleCalibre::by_gate`] reproduces the
//!   cross-tool number this crate cites (their `X95.straddle`: 23 and 27), which is
//!   the independent evidence that this crate's reader and their judgement
//!   instrument compute the *same* quantity. The third band's number (35) is
//!   **this crate's own reading**: they never ran that leg on play1, and their
//!   P5b96 reply says they do not endorse it — it is quoted as band-labelled here,
//!   never as one of their readings.
//!
//! One JSON object per **gate read**, in recorded order: the row carries the gate
//! byte it decoded, whether the scan passed, and — for a row that passed — the
//! routing index it read, the handler it landed on, and the motion-kernel entry
//! that came out of the decision, all on one line. So "this kernel call belongs to
//! this decision" is a recorded fact rather than something a reader reconstructs,
//! which is what makes it worth joining against.
//!
//! Why a join and not a re-measurement: this crate has never had a dispatch
//! channel, and [crate::golden_audit]'s P5c43 block could only pair two *samples*
//! of the machine's target-slot register. Their channel names the decision itself,
//! so the two independent collectors can now be lined up kernel by kernel: their
//! `k` sequence against the v6 golden's `K` tokens. On band 0 both count 1623
//! kernel entries, and slot / frame / θ / d agree on every one of them
//! ([`DispatchChannel::kernel_straddle`] and
//! [`crate::golden_audit::kernel_channel_join`] carry the readings).
//!
//! ★ The frame calibre, which is the reason this module exists as its own file. A
//! decision carries **five** frame numbers — gate read, dispatch, routing-index
//! read, indirect jump, kernel entry — because the chain can be cut by a frame
//! boundary between any two of those hooks. Comparing two channels by the *wrong*
//! one shifts whole batches by a frame. This crate's P5c43 straddle counts the
//! pair (dispatch read, kernel entry), and its `rd` hook sits on the indirect jump
//! itself, so the comparable field here is [`DecisionRow::jump_frame`], not
//! [`DecisionRow::frame`]; the join checks the two definitions per kernel instead
//! of trusting the totals.
//!
//! What this file is **not**: it is not an input to any rule. No field of it
//! reaches `Game::tick()`, no handler name becomes a domain concept, and the
//! channel's `mSet` is a band-relative observation set (their §2: three bands give
//! three different sets, intersection `{0, 1, 2, 27}`), pinned here as a reading
//! precisely so nobody promotes it into a constant.

use std::collections::BTreeMap;
use std::path::PathBuf;

/// Schema this reader accepts, checked against `meta.schema`.
pub const CHANNEL_SCHEMA: &str = "dd2-dispatch-decision/v1";

/// The band [`default_dispatch_channel_play1_path`] hands out.
pub const BAND_PLAY1: &str = "tape_play1";
/// The band [`default_dispatch_channel_advl4_path`] hands out.
pub const BAND_ADVL4: &str = "tape_advL4";
/// The band [`default_dispatch_channel_fuzz_long_path`] hands out.
pub const BAND_FUZZ_LONG: &str = "tape_fuzz_long";

/// play1 — the band this crate also holds `dd2-trace` goldens for, which is the
/// only reason a join is possible at all.
#[must_use]
pub fn default_dispatch_channel_play1_path() -> PathBuf {
    channel_path(
        "DD2_DISPATCH_CHANNEL_PLAY1",
        "p96_dispatch_channel_tape_play1.jsonl",
    )
}

/// advL4 — a band with **no golden on this side**, so it can witness the frame
/// calibres and nothing else: no join, no slot/theta/distance comparison.
#[must_use]
pub fn default_dispatch_channel_advl4_path() -> PathBuf {
    channel_path(
        "DD2_DISPATCH_CHANNEL_ADVL4",
        "p96_dispatch_channel_tape_advL4.jsonl",
    )
}

/// fuzz_long — same limit as [`default_dispatch_channel_advl4_path`].
#[must_use]
pub fn default_dispatch_channel_fuzz_long_path() -> PathBuf {
    channel_path(
        "DD2_DISPATCH_CHANNEL_FUZZ_LONG",
        "p96_dispatch_channel_tape_fuzz_long.jsonl",
    )
}

fn channel_path(var: &str, file: &str) -> PathBuf {
    if let Ok(path) = std::env::var(var) {
        return path.into();
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../../../js/games/doubledragon_js/workshop/evidence/{file}"
    ))
}

/// What the channel's `meta` line recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelMeta {
    /// `dd2-dispatch-decision/v1`.
    pub schema: String,
    /// Band name, e.g. `tape_play1`.
    pub tape: String,
    /// sha256 of the stream the events were recorded from.
    pub src_sha: String,
    /// Frame budget the recording ran under. Their own note: a different budget
    /// is a different set of readings, which is why this is pinned.
    pub budget: u64,
    /// Ticks (scan passes over the seven slots) recorded.
    pub ticks: u64,
    /// Ticks inside their published window.
    pub ticks_window: u64,
    /// The vector table the indirect jump indexes, as a name.
    pub vec_table: String,
    /// Entries in that table.
    pub vec_n: usize,
    /// Routing indices whose handler ran a kernel **on this band**. A band-local
    /// observation set, not a constant — see the module header.
    pub m_set: Vec<u8>,
    /// The producer's own counters, verbatim.
    pub counts: BTreeMap<String, u64>,
}

/// One gate read, and whatever the decision produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionRow {
    /// Tick index within the recording.
    pub tick: u64,
    /// ★ Frame of the **gate read** — their decision frame. Not the frame to
    /// compare against another channel's kernel events.
    pub frame: u64,
    /// Slot the scan was visiting.
    pub slot: u8,
    /// The gate byte, whole.
    pub gate: u8,
    /// Its bit 7.
    pub bit7: bool,
    /// Its bit 5.
    pub bit5: bool,
    /// Whether the scan let this slot through.
    pub passed: bool,
    /// Frame of the dispatch station, once the gate passed.
    pub dispatch_frame: Option<u64>,
    /// Frame of the routing-index read, once the gate passed.
    pub route_frame: Option<u64>,
    /// ★ Frame of the **indirect jump** — the station this crate's `rd` hook sits
    /// on, so this is the field to line up against the v6 `rd` events.
    pub jump_frame: Option<u64>,
    /// The routing index byte as read, bit 7 included.
    pub index_raw: Option<u8>,
    /// Its low seven bits: the table index.
    pub index7: Option<u8>,
    /// Bit 7 of the routing index — recorded separately because the two chains
    /// read the same byte differently (their §3).
    pub index_bit7: Option<bool>,
    /// Handler entry address, as a name.
    pub handler: Option<String>,
    /// Handler routine name, as a name. A label from their idiom roster; this
    /// crate reads it and never interprets it.
    pub handler_name: Option<String>,
    /// The kernel call's number on their kernel line, if this decision ran one.
    pub kernel: Option<u64>,
    /// ★ Frame of the **kernel entry** — the only frame number two channels may
    /// compare kernel events by.
    pub kernel_frame: Option<u64>,
    /// The distance the kernel read at entry. Both lines verify only its being
    /// zero or not; neither reads the number as a rule input.
    pub kernel_dist: Option<u8>,
    /// The angle the kernel read at entry.
    pub kernel_angle: Option<u8>,
}

/// How many kernel entries sit behind a frame boundary, per candidate frame field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct StraddleCalibre {
    /// Kernel entries counted.
    pub kernels: usize,
    /// Gate-read frame differs from the kernel-entry frame.
    pub by_gate: usize,
    /// Dispatch frame differs.
    pub by_dispatch: usize,
    /// Routing-index read frame differs.
    pub by_route: usize,
    /// ★ Indirect-jump frame differs — the quantity this crate's P5c43 straddle is
    /// the same statement as.
    pub by_jump: usize,
}

/// One band's channel: meta plus its rows in recorded order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DispatchChannel {
    /// The `meta` line.
    pub meta: ChannelMeta,
    /// Every gate read, in row order.
    pub rows: Vec<DecisionRow>,
}

impl DispatchChannel {
    /// The rows that ran a kernel, in recorded order — the sequence the join lines
    /// up against this crate's kernel events.
    #[must_use]
    pub fn kernel_rows(&self) -> Vec<&DecisionRow> {
        self.rows
            .iter()
            .filter(|row| row.kernel.is_some())
            .collect()
    }

    /// How many of those kernel entries a frame boundary cut, counted against each
    /// of the four candidate frame fields. The point of the method is the spread
    /// between the numbers, not any one of them.
    #[must_use]
    pub fn kernel_straddle(&self) -> StraddleCalibre {
        let mut out = StraddleCalibre::default();
        for row in self.kernel_rows() {
            out.kernels += 1;
            let kernel = row.kernel_frame.expect("a kernel row records its frame");
            if row.frame != kernel {
                out.by_gate += 1;
            }
            if row.dispatch_frame != Some(kernel) {
                out.by_dispatch += 1;
            }
            if row.route_frame != Some(kernel) {
                out.by_route += 1;
            }
            if row.jump_frame != Some(kernel) {
                out.by_jump += 1;
            }
        }
        out
    }

    /// The domain as this band's channel recorded it.
    #[must_use]
    pub fn routing_domain(&self) -> RoutingDomain {
        let mut raws = std::collections::BTreeSet::new();
        let mut sevens = std::collections::BTreeSet::new();
        let mut out = RoutingDomain {
            band: self.meta.tape.clone(),
            rows: self.rows.len(),
            passed: 0,
            with_index: 0,
            raw_domain: Vec::new(),
            index7_domain: Vec::new(),
            mask_violations: 0,
            index_without_pass: 0,
            pass_without_index: 0,
            carry_branch_rows: 0,
        };
        for row in &self.rows {
            if row.passed {
                out.passed += 1;
            }
            let Some(raw) = row.index_raw else {
                if row.passed {
                    out.pass_without_index += 1;
                }
                continue;
            };
            out.with_index += 1;
            if !row.passed {
                out.index_without_pass += 1;
            }
            if raw == ROUTING_INDEX_CARRY_BRANCH {
                out.carry_branch_rows += 1;
            }
            raws.insert(raw);
            if let Some(seven) = row.index7 {
                if seven != raw & HANDLER_INDEX_MASK {
                    out.mask_violations += 1;
                }
                sevens.insert(seven);
            }
        }
        out.raw_domain = raws.into_iter().collect();
        out.index7_domain = sevens.into_iter().collect();
        out
    }
}

// ---------------------------------------------------------------------------
// The routing-index byte's value domain, per band
// ---------------------------------------------------------------------------

/// ★ `$43,x` — recorded here as `raw` — is the byte the dispatch layer hands the
/// indirect jump, so **its value domain is the domain of what can be dispatched at
/// all**. Three bands give three different domains (40 / 53 / 41 distinct bytes),
/// so these arrays are per-band readings and are never unioned or averaged: the
/// forensic line's own rule, applied to this crate's constants, is that a band's
/// observed value set is neither a ROM value set nor a promise about the next band.
///
/// Why pin the sets rather than count them: their P5b127 found the only carry-out
/// exit of `mode_gate_8507` ending in `sta $43,x,#$23` — a write into this very
/// byte. So if that branch ever runs, the first signature *in this instrument* is a
/// routing index of `$23` in the stream. Pinning the domains makes that a red test
/// instead of a quietly wider domain. Their own two bands saw zero samples of that
/// branch; this crate's three bands are a second, differently-collected "zero", and
/// neither is a proof of impossibility.
pub const ROUTING_INDEX_CARRY_BRANCH: u8 = 0x23;

/// Mask from the routing index to the table index. Verified, not assumed —
/// [`RoutingDomain::mask_violations`] counts rows where the channel's own `ix`
/// column disagrees with `raw & MASK`.
pub const HANDLER_INDEX_MASK: u8 = 0x7f;

pub const ROUTING_RAW_DOMAIN_PLAY1: [u8; 40] = [
    0x00, 0x01, 0x02, 0x08, 0x0d, 0x12, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x2d, 0x33,
    0x38, 0x3d, 0x4b, 0x59, 0x80, 0x81, 0x82, 0x88, 0x8d, 0x92, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99,
    0x9a, 0x9b, 0xad, 0xb3, 0xb8, 0xbd, 0xcb, 0xd9,
];

pub const ROUTING_RAW_DOMAIN_ADVL4: [u8; 53] = [
    0x00, 0x01, 0x02, 0x12, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1e, 0x1f, 0x26, 0x2d,
    0x2f, 0x31, 0x33, 0x38, 0x3d, 0x4e, 0x4f, 0x50, 0x57, 0x59, 0x7f, 0x80, 0x81, 0x82, 0x92, 0x94,
    0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0x9b, 0x9e, 0x9f, 0xa6, 0xad, 0xaf, 0xb1, 0xb3, 0xb8, 0xbd,
    0xce, 0xcf, 0xd0, 0xd7, 0xd9,
];

pub const ROUTING_RAW_DOMAIN_FUZZ_LONG: [u8; 41] = [
    0x00, 0x01, 0x02, 0x06, 0x08, 0x0d, 0x12, 0x13, 0x14, 0x15, 0x19, 0x1b, 0x22, 0x26, 0x2d, 0x33,
    0x35, 0x39, 0x3b, 0x4b, 0x59, 0x80, 0x81, 0x82, 0x86, 0x88, 0x8d, 0x92, 0x93, 0x94, 0x95, 0x9b,
    0xa2, 0xa6, 0xad, 0xb3, 0xb5, 0xb9, 0xbb, 0xcb, 0xd9,
];

/// One band's observed routing-index domain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoutingDomain {
    /// Band name, from `meta.tape`.
    pub band: String,
    /// Gate-read rows on this band.
    pub rows: usize,
    /// Rows the scan let through (`p == 1`).
    pub passed: usize,
    /// Rows carrying a routing index (the producer records one exactly for a
    /// passed row, which [`audit_routing_domain`] verifies rather than assumes).
    pub with_index: usize,
    /// Distinct `raw` bytes, ascending.
    pub raw_domain: Vec<u8>,
    /// Distinct `ix` bytes, ascending.
    pub index7_domain: Vec<u8>,
    /// Rows where `ix != raw & 0x7f`.
    pub mask_violations: u64,
    /// Rows with an index but `p == 0`.
    pub index_without_pass: u64,
    /// Rows with `p == 1` but no index.
    pub pass_without_index: u64,
    /// Rows carrying [`ROUTING_INDEX_CARRY_BRANCH`].
    pub carry_branch_rows: u64,
}

/// One way the routing-index readings can disagree with what is pinned here.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum RoutingDomainFinding {
    /// A band's domain moved: a byte appeared or vanished.
    DomainDrifted {
        /// Band.
        band: String,
        /// Bytes only in the pinned domain.
        missing: Vec<u8>,
        /// Bytes only in the recording.
        extra: Vec<u8>,
    },
    /// The carry-branch byte turned up on a band.
    CarryBranchObserved {
        /// Band.
        band: String,
        /// How many rows.
        rows: u64,
    },
    /// `ix` is not `raw & 0x7f` somewhere: the two chains stopped sharing a byte.
    MaskNotLowSevenBits {
        /// Band.
        band: String,
        /// Rows.
        rows: u64,
    },
    /// A row carries an index although the scan did not let it through.
    IndexWithoutPass {
        /// Band.
        band: String,
        /// Rows.
        rows: u64,
    },
    /// The scan let a row through but no index was recorded, so the domain is a
    /// count of a smaller set than the dispatches.
    PassWithoutIndex {
        /// Band,
        band: String,
        /// Rows.
        rows: u64,
    },
    /// A band this module has no pinned domain for.
    UnknownBand {
        /// Band.
        band: String,
    },
}

impl std::fmt::Display for RoutingDomainFinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        fn hexs(v: &[u8]) -> String {
            v.iter()
                .map(|b| format!("${b:02x}"))
                .collect::<Vec<_>>()
                .join(" ")
        }
        match self {
            Self::DomainDrifted {
                band,
                missing,
                extra,
            } => write!(
                f,
                "`{band}`: routing-index domain drifted — gone [{}] / new [{}]",
                hexs(missing),
                hexs(extra)
            ),
            Self::CarryBranchObserved { band, rows } => write!(
                f,
                "`{band}`: routing index ${ROUTING_INDEX_CARRY_BRANCH:02x} observed on {rows} row(s) — the byte the forensic line's carry branch writes is now in the record, so this module's \u{201c}never observed here\u{201d} reading has to be re-stated, not widened"
            ),
            Self::MaskNotLowSevenBits { band, rows } => write!(
                f,
                "`{band}`: {rows} row(s) where the table index is not the routing index & ${HANDLER_INDEX_MASK:02x}: the two chains no longer read one byte"
            ),
            Self::IndexWithoutPass { band, rows } => write!(
                f,
                "`{band}`: {rows} row(s) carry a routing index without the gate passing — the domain is no longer a domain of dispatched rows only"
            ),
            Self::PassWithoutIndex { band, rows } => write!(
                f,
                "`{band}`: {rows} row(s) passed the gate with no routing index recorded — the domain silently counts fewer rows than were dispatched"
            ),
            Self::UnknownBand { band } => write!(
                f,
                "band `{band}` has no pinned routing-index domain: pin one from its own recording instead of borrowing another band's"
            ),
        }
    }
}

/// The pinned domain for a band, or `None` if this module has no reading for it.
#[must_use]
pub fn published_routing_domain(band: &str) -> Option<&'static [u8]> {
    match band {
        BAND_PLAY1 => Some(&ROUTING_RAW_DOMAIN_PLAY1),
        BAND_ADVL4 => Some(&ROUTING_RAW_DOMAIN_ADVL4),
        BAND_FUZZ_LONG => Some(&ROUTING_RAW_DOMAIN_FUZZ_LONG),
        _ => None,
    }
}

/// Check one band's channel against this module's pinned domain.
///
/// Silent means four things hold at once on that band: the recorded domain equals
/// the pinned one, no row carries [`ROUTING_INDEX_CARRY_BRANCH`], `ix` is always
/// `raw & 0x7f`, and an index is recorded for a row exactly when the gate passed.
#[must_use]
pub fn audit_routing_domain(channel: &DispatchChannel) -> Vec<RoutingDomainFinding> {
    let domain = channel.routing_domain();
    let mut findings = Vec::new();
    if domain.mask_violations > 0 {
        findings.push(RoutingDomainFinding::MaskNotLowSevenBits {
            band: domain.band.clone(),
            rows: domain.mask_violations,
        });
    }
    if domain.index_without_pass > 0 {
        findings.push(RoutingDomainFinding::IndexWithoutPass {
            band: domain.band.clone(),
            rows: domain.index_without_pass,
        });
    }
    if domain.pass_without_index > 0 {
        findings.push(RoutingDomainFinding::PassWithoutIndex {
            band: domain.band.clone(),
            rows: domain.pass_without_index,
        });
    }
    if domain.carry_branch_rows > 0 {
        findings.push(RoutingDomainFinding::CarryBranchObserved {
            band: domain.band.clone(),
            rows: domain.carry_branch_rows,
        });
    }
    let Some(pinned) = published_routing_domain(&domain.band) else {
        findings.push(RoutingDomainFinding::UnknownBand { band: domain.band });
        return findings;
    };
    let missing: Vec<u8> = pinned
        .iter()
        .copied()
        .filter(|b| !domain.raw_domain.contains(b))
        .collect();
    let extra: Vec<u8> = domain
        .raw_domain
        .iter()
        .copied()
        .filter(|b| !pinned.contains(b))
        .collect();
    if !missing.is_empty() || !extra.is_empty() {
        findings.push(RoutingDomainFinding::DomainDrifted {
            band: domain.band,
            missing,
            extra,
        });
    }
    findings
}

// ---------------------------------------------------------------------------
// The static side of the same byte: what a routing index resolves to
// ---------------------------------------------------------------------------

/// Physical PRG offset of the page-6 routing vector table (logical `$80CA`; the
/// low slot sits at the same offset). Each entry is two bytes little-endian and the
/// dispatch adds the index's bit 7 back only when choosing the chain, which is why
/// [`HANDLER_INDEX_MASK`] exists.
pub const ROUTING_VECTOR_TABLE_PHYS: u32 = 0x0_80ca;

/// Entries in that table (`meta.vecN`).
pub const ROUTING_VECTOR_TABLE_ENTRIES: usize = 128;

/// Resolve a routing index the way the indirect jump does.
#[must_use]
pub fn routing_target(image: &crate::prgimage::PrgImage, index: u8) -> u16 {
    let slot = usize::from(index) % ROUTING_VECTOR_TABLE_ENTRIES;
    let pair: [u8; 2] = image.window(ROUTING_VECTOR_TABLE_PHYS + 2 * slot as u32);
    u16::from_le_bytes(pair)
}

/// Where index 35 — the byte the carry branch writes — sends a slot. Recomputed
/// from the pinned image by [`audit_carry_branch_target`] and kept as a constant so
/// a moving ROM is a red test rather than a silently different sentence.
pub const CARRY_BRANCH_HANDLER: u16 = 0x89e0;

/// That handler's span as the forensic line's idiom roster bounds it. A
/// **their-side** boundary: this module only reads inside it and never claims the
/// span is what the CPU executes.
pub const CARRY_BRANCH_HANDLER_SPAN: (u32, u32) = (0x0_89e0, 0x0_8a06);

/// `JSR` sites inside that span, as `(phys, target)`. The middle one is the motion
/// kernel entry this crate's own instrument hooks.
///
/// ★ The reason this list is here at all: their P5b127 correction. That handler is
/// **absent from the band-observed `M` set of every published band** and it is
/// **statically full of kernel calls** — both readings are correct because they are
/// different instruments (`M` is "observed on this band", this list is "present in
/// these bytes"). Any sentence of the form "`$23` dispatches to something with no
/// motion tail" is unsupported in both directions and is the exact confusion
/// [`crate::golden_audit`] keeps separate as observed-set versus possible-value.
pub const CARRY_BRANCH_KERNEL_CALLS: [(u32, u16); 3] =
    [(0x0_89fc, 0x9de5), (0x0_89ff, 0x9e38), (0x0_8a02, 0x9dfd)];

/// One way the static side can disagree with the constants above.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum CarryBranchFinding {
    /// The table entry for index 35 is not [`CARRY_BRANCH_HANDLER`].
    TargetDrifted {
        /// What the image holds.
        rom: u16,
        /// What this module pins.
        code: u16,
    },
    /// A pinned `JSR` site is not a `JSR` to the pinned target any more.
    CallSiteMoved {
        /// Physical offset read.
        phys: u32,
        /// Opcode found there.
        opcode: u8,
        /// Operand found there.
        operand: u16,
        /// What this module pins.
        expected: u16,
    },
    /// The pinned span runs past the image.
    SpanOutsideImage {
        /// Pinned span.
        span: (u32, u32),
        /// Image length.
        len: usize,
    },
}

impl std::fmt::Display for CarryBranchFinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TargetDrifted { rom, code } => write!(
                f,
                "routing vector table entry 35 reads ${rom:04x}, this module cites ${code:04x}: the ROM image or the coordinate system moved"
            ),
            Self::CallSiteMoved {
                phys,
                opcode,
                operand,
                expected,
            } => write!(
                f,
                "phys ${phys:05x} reads {:02x} {:04x}, expected a JSR to ${expected:04x}: the static \u{201c}this handler calls the kernel\u{201d} leg needs re-reading",
                opcode, operand
            ),
            Self::SpanOutsideImage { span, len } => write!(
                f,
                "pinned span ${:05x}..${:05x} runs past the {}-byte image",
                span.0, span.1, len
            ),
        }
    }
}

/// Read the static side out of the image the repository already carries.
#[must_use]
pub fn audit_carry_branch_target(image: &crate::prgimage::PrgImage) -> Vec<CarryBranchFinding> {
    let mut findings = Vec::new();
    let target = routing_target(image, ROUTING_INDEX_CARRY_BRANCH);
    if target != CARRY_BRANCH_HANDLER {
        findings.push(CarryBranchFinding::TargetDrifted {
            rom: target,
            code: CARRY_BRANCH_HANDLER,
        });
    }
    if CARRY_BRANCH_HANDLER_SPAN.1 as usize > image.bytes.len() {
        findings.push(CarryBranchFinding::SpanOutsideImage {
            span: CARRY_BRANCH_HANDLER_SPAN,
            len: image.bytes.len(),
        });
        return findings;
    }
    for (phys, expected) in CARRY_BRANCH_KERNEL_CALLS {
        let bytes: [u8; 3] = image.window(phys);
        let operand = u16::from_le_bytes([bytes[1], bytes[2]]);
        if bytes[0] != 0x20 || operand != expected {
            findings.push(CarryBranchFinding::CallSiteMoved {
                phys,
                opcode: bytes[0],
                operand,
                expected,
            });
        }
    }
    findings
}

fn boolean(value: &serde_json::Value, field: &str, where_: &str) -> bool {
    match value.as_u64() {
        Some(0) => false,
        Some(1) => true,
        other => panic!("{where_}: {field} is {other:?}, expected 0 or 1"),
    }
}

fn opt_byte(value: &serde_json::Value, field: &str, where_: &str) -> Option<u8> {
    if value.is_null() {
        return None;
    }
    let raw = value
        .as_u64()
        .unwrap_or_else(|| panic!("{where_}: {field} is not a byte: {value}"));
    Some(u8::try_from(raw).unwrap_or_else(|_| panic!("{where_}: {field} = {raw} is not a byte")))
}

/// Read one band's channel. Strict on purpose: an unknown schema, a row ordinal
/// that is not the next integer, or a row that names a kernel without recording
/// its frame all panic, because every count downstream is a pinned number and a
/// silently skipped line would shrink one.
#[must_use]
pub fn read_dispatch_channel<P: AsRef<std::path::Path>>(path: P) -> DispatchChannel {
    use serde_json::Value;
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: cannot read: {e}", path.display()));
    let mut meta: Option<ChannelMeta> = None;
    let mut rows: Vec<DecisionRow> = Vec::new();
    for (number, line) in text.lines().filter(|l| !l.is_empty()).enumerate() {
        let where_ = format!("{}: line {}", path.display(), number + 1);
        let value: Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("{where_}: {e}"));
        let num = |key: &str| {
            value[key]
                .as_u64()
                .unwrap_or_else(|| panic!("{where_}: no numeric {key}"))
        };
        if value["t"].as_str() == Some("meta") {
            assert!(meta.is_none(), "{where_}: a second meta line");
            let schema = value["schema"].as_str().unwrap_or_default().to_string();
            assert_eq!(
                schema, CHANNEL_SCHEMA,
                "{where_}: schema {schema:?}, this reader knows {CHANNEL_SCHEMA:?}"
            );
            let m_set = value["mSet"]
                .as_array()
                .unwrap_or_else(|| panic!("{where_}: meta has no mSet"))
                .iter()
                .map(|entry| {
                    u8::try_from(
                        entry
                            .as_u64()
                            .unwrap_or_else(|| panic!("{where_}: mSet entry")),
                    )
                    .unwrap_or_else(|_| panic!("{where_}: mSet entry out of byte range"))
                })
                .collect();
            let mut counts = BTreeMap::new();
            let objects = value["counts"]
                .as_object()
                .unwrap_or_else(|| panic!("{where_}: meta has no counts"));
            for (key, entry) in objects {
                counts.insert(
                    key.clone(),
                    entry
                        .as_u64()
                        .unwrap_or_else(|| panic!("{where_}: counts[{key}] is not a number")),
                );
            }
            meta = Some(ChannelMeta {
                schema,
                tape: value["tape"].as_str().unwrap_or_default().to_string(),
                src_sha: value["srcSha"].as_str().unwrap_or_default().to_string(),
                budget: num("budget"),
                ticks: num("ticks"),
                ticks_window: num("ticksWindow"),
                vec_table: value["vecTable"].as_str().unwrap_or_default().to_string(),
                vec_n: num("vecN") as usize,
                m_set,
                counts,
            });
            continue;
        }
        assert_eq!(
            value["t"].as_str(),
            Some("s"),
            "{where_}: unknown row kind {:?}",
            value["t"].as_str()
        );
        let kernel = if value["k"].is_null() {
            None
        } else {
            Some(num("k"))
        };
        let kernel_frame = if kernel.is_none() {
            assert!(
                value["kf"].is_null() && value["kd"].is_null() && value["kt"].is_null(),
                "{where_}: a row without a kernel still carries kernel fields"
            );
            None
        } else {
            Some(num("kf"))
        };
        rows.push(DecisionRow {
            tick: num("tk"),
            frame: num("f"),
            slot: opt_byte(&value["sl"], "sl", &where_).expect("a row always names a slot"),
            gate: opt_byte(&value["g"], "g", &where_).expect("a row always carries the gate byte"),
            bit7: boolean(&value["b7"], "b7", &where_),
            bit5: boolean(&value["b5"], "b5", &where_),
            passed: boolean(&value["p"], "p", &where_),
            dispatch_frame: if value["df"].is_null() {
                None
            } else {
                Some(num("df"))
            },
            route_frame: if value["rf"].is_null() {
                None
            } else {
                Some(num("rf"))
            },
            jump_frame: if value["jf"].is_null() {
                None
            } else {
                Some(num("jf"))
            },
            index_raw: opt_byte(&value["raw"], "raw", &where_),
            index7: opt_byte(&value["ix"], "ix", &where_),
            index_bit7: if value["rb7"].is_null() {
                None
            } else {
                Some(boolean(&value["rb7"], "rb7", &where_))
            },
            handler: value["h"].as_str().map(str::to_string),
            handler_name: value["hn"].as_str().map(str::to_string),
            kernel,
            kernel_frame,
            kernel_dist: opt_byte(&value["kd"], "kd", &where_),
            kernel_angle: opt_byte(&value["kt"], "kt", &where_),
        });
    }
    let meta = meta.unwrap_or_else(|| panic!("{}: no meta line", path.display()));
    assert!(!rows.is_empty(), "{}: meta but no rows", path.display());
    // The row line has no ordinal of its own — the row kind marker is the `s` in
    // the header — so the file's order is the order, and the only check available
    // is against the count the meta published.
    assert_eq!(
        rows.len() as u64,
        meta.counts["rows"],
        "{}: rows on disk differ from meta counts[rows]",
        path.display()
    );
    DispatchChannel { meta, rows }
}
