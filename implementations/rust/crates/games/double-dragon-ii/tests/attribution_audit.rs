//! P5c28 — attribution audit: what a write may be credited to, which dispatch
//! station a channel actually covers, and which instruction-level claims in this
//! crate were re-derived from the ROM rather than copied from a document.
//!
//! Three questions, three layers, none standing in for another:
//!
//! 1. **the window census** ([`WINDOW_FAMILIES`]) — the same write events,
//!    attributed twice: by the machine-level bracket the write falls inside, and
//!    by the old ambient rule ("the handler this slot was dispatched to most
//!    recently"). The gap is a measurement per address family, and this file
//!    re-derives the quoted rates from the census's own components rather than
//!    trusting either number.
//! 2. **the dispatch scope** ([`DISPATCH_CHAINS`]) — `rd` hooks one physical
//!    station, on page 6. Its event count is compared with that chain's bracket
//!    count on two cuts, and page 12's bridge — which no channel here sees —
//!    stays a *quantified* blind spot.
//! 3. **the kernel pairing** ([`kernel_dispatch_pairing`]) — measured here, not
//!    quoted: pairing each kernel call with the nearest earlier same-slot
//!    dispatch read on the shared `@n` line, so the pairing question is decided
//!    by execution-flow order and the frame bucket is only reported. A bucket-only
//!    pairing is computed alongside and its 22 apparent misses are the point of
//!    the comparison.
//!
//! Two registers turn prose into red tests: [`WRITE_CLAIMS`] declares every
//! attribution claim this crate makes and refuses the two it has no bracket for;
//! [`ROM_CLAIMS`] declares every instruction-level citation and refuses the ones
//! that were copied, page-less, or have drifted out of the sources.
//!
//! What nothing here proves:
//!
//! * that the golden is a faithful recording, and that the census is right about
//!   any tape other than the four the forensic line measured — only band 0 has a
//!   golden this crate can open, so bands 1..3 of the census are cited, not
//!   re-measured;
//! * that the unhooked dispatcher never reaches the motion kernel. `rd` matching
//!   page 6's bracket count proves the channel's population; a kernel call
//!   caused by page 12 would sit in the same bucket as a page-6 read and be
//!   indistinguishable from it here;
//! * that any handler caused anything: the bracket says a write happened inside
//!   an execution interval, which is a location, not a reason;
//! * that the ROM ledger's rows are correct disassembly. It records which tool
//!   and range each claim came from, and for rows whose only citation is the
//!   ledger's own text the citation legs are self-referential — that exemption is
//!   counted and pinned below, not hidden;
//! * no `R-*` rule, no dispatch timing, and nothing that belongs in
//!   `Game::tick()`.

use double_dragon_ii::golden_audit::UnexplainedKernel;
use double_dragon_ii::golden_audit::{
    bit7_gate_findings, dispatch_scope_findings, index_channel_measures, kernel_dispatch_pairing,
    ledger_self_hosted_rows, rate_tenths, rom_citation_tokens, rom_claim_findings,
    unexplained_kernels, window_attribution_findings, write_claim_findings, Bit7Gate,
    ChainCriterion, ClaimBasis, ClaimFinding, DispatchChain, IndexMeasures, PairingMeasure,
    RomClaim, RomFinding, RomVerdict, ScopeFinding, SourceFile, WindowFamily, WindowFinding,
    WriteClaim, BLIND_SPOT_RATE_TENTHS, DISPATCH_CHAINS, ROM_CLAIMS, ROM_SCAN_ALLOWLIST,
    WINDOW_BANDS, WINDOW_FAMILIES, WINDOW_MISMATCH_RATES, WRITE_CLAIMS,
};
use double_dragon_ii::trace::{
    default_trace_v6_path, read_flow_trace, read_index_channel, DispatchRead, FlowKernel, IndexRow,
};
use std::sync::OnceLock;

/// Band 0's published window start, the cut every band-0 reading in this crate
/// uses.
const BAND_FROM: u64 = 3227;

/// Kernel calls on the whole tape, and inside band 0's window.
const KERNELS: usize = 1_623;
const KERNELS_BAND0: usize = 1_620;

/// Pairings: same bucket, and one bucket back because a vblank cut the chain.
const PAIRED_SAME: usize = 1_601;
const PAIRED_PREVIOUS: usize = 22;

/// Kernels a bucket-only pairing would report as having no dispatch at all.
const BUCKET_ONLY_MISSES: usize = 22;

/// `rd` events on the whole tape and inside the window: page 6's bracket count,
/// measured independently by P5b69 (`meta.windows.c6` / `winC6`).
const RD_ALL: usize = 2_479;
const RD_WINDOW: usize = 2_361;

/// The `rd` view of the v6 golden, plus the kernel events of the same file.
struct Tape {
    rows: Vec<IndexRow>,
    kernels: Vec<FlowKernel>,
}

fn tape() -> &'static Tape {
    static TAPE: OnceLock<Tape> = OnceLock::new();
    TAPE.get_or_init(|| {
        let path = default_trace_v6_path();
        let channel = read_index_channel(path.clone());
        let flow = read_flow_trace(path);
        Tape {
            rows: channel.rows,
            kernels: flow.kernels,
        }
    })
}

/// The same tape cut at band 0's published window start.
fn band0() -> &'static Tape {
    static BAND: OnceLock<Tape> = OnceLock::new();
    BAND.get_or_init(|| Tape {
        rows: tape()
            .rows
            .iter()
            .filter(|row| row.frame >= BAND_FROM)
            .cloned()
            .collect(),
        kernels: tape()
            .kernels
            .iter()
            .filter(|kernel| kernel.frame >= BAND_FROM)
            .cloned()
            .collect(),
    })
}

/// `rd` events over a set of buckets.
fn rd_count(rows: &[IndexRow]) -> usize {
    rows.iter().map(|row| row.reads.len()).sum()
}

/// Kernels whose own bucket holds no earlier same-slot read: the bucket-only
/// reading of the same question [`kernel_dispatch_pairing`] answers on ordinals.
fn bucket_only_misses(kernels: &[FlowKernel], rows: &[IndexRow]) -> usize {
    kernels
        .iter()
        .filter(|kernel| {
            !rows.iter().any(|row| {
                row.frame == kernel.frame
                    && row
                        .reads
                        .iter()
                        .any(|read| read.slot == kernel.slot && read.ordinal < kernel.ordinal)
            })
        })
        .count()
}

fn kept<T: std::fmt::Debug>(findings: &[T], pick: fn(&T) -> bool) -> Vec<String> {
    findings
        .iter()
        .filter(|f| pick(f))
        .map(|f| format!("{f:?}"))
        .collect()
}

fn is_not_exhaustive(f: &WindowFinding) -> bool {
    matches!(
        f,
        WindowFinding::SplitNotExhaustive { .. } | WindowFinding::BandWithoutPopulation { .. }
    )
}

fn is_rate_leg(f: &WindowFinding) -> bool {
    matches!(
        f,
        WindowFinding::QuotedRateDisagrees { .. }
            | WindowFinding::FamilyWithoutQuotedRate { .. }
            | WindowFinding::RateForUnknownFamily { .. }
    )
}

fn is_population_leg(f: &ScopeFinding) -> bool {
    matches!(f, ScopeFinding::ChannelPopulationDiffers { .. })
}

fn is_blind_spot_leg(f: &ScopeFinding) -> bool {
    matches!(f, ScopeFinding::BlindSpotRateDisagrees { .. })
}

fn is_page_leg(f: &ScopeFinding) -> bool {
    matches!(
        f,
        ScopeFinding::StationSharedByTwoChains { .. } | ScopeFinding::ChainWithoutPage { .. }
    )
}

fn is_ambient_rule_leg(f: &ClaimFinding) -> bool {
    matches!(f, ClaimFinding::RuleOnAmbientOnly { .. })
}

fn is_angle_rule_leg(f: &ClaimFinding) -> bool {
    matches!(f, ClaimFinding::RuleOnAngleFamily { .. })
}

fn is_exit_leg(f: &ClaimFinding) -> bool {
    matches!(f, ClaimFinding::AmbientWithoutExit { .. })
}

fn is_row_leg(f: &RomFinding) -> bool {
    matches!(
        f,
        RomFinding::RowWithoutCitation { .. } | RomFinding::RowNamesUnknownModule { .. }
    )
}

fn is_scan_leg(f: &RomFinding) -> bool {
    matches!(f, RomFinding::CitationWithoutRow { .. })
}

fn is_document_leg(f: &RomFinding) -> bool {
    matches!(
        f,
        RomFinding::CitationFromDocument { .. } | RomFinding::RecomputationUnspecified { .. }
    )
}

fn family(key: &str) -> &'static WindowFamily {
    WINDOW_FAMILIES
        .iter()
        .find(|f| f.key == key)
        .unwrap_or_else(|| panic!("the census has no {key} family"))
}

fn chain(key: &str) -> &'static DispatchChain {
    DISPATCH_CHAINS
        .iter()
        .find(|c| c.key == key)
        .unwrap_or_else(|| panic!("the chain register has no {key} row"))
}

/// The whole-tape cut of the routing-index channel: the cut the bit-7 register is
/// cited on. Taking the window cut instead is itself a mistake worth a test, so it
/// is one below.
fn rd_band() -> &'static IndexMeasures {
    static M: OnceLock<IndexMeasures> = OnceLock::new();
    M.get_or_init(|| index_channel_measures(&tape().rows, 0))
}

fn mutate_bit7(key: &str, gate: Bit7Gate) -> Vec<DispatchChain> {
    DISPATCH_CHAINS
        .iter()
        .map(|c| {
            if c.key == key {
                DispatchChain {
                    bit7_gate: gate,
                    ..*c
                }
            } else {
                *c
            }
        })
        .collect()
}

fn not_gating() -> Bit7Gate {
    Bit7Gate::DoesNotGate {
        band_clear_reads: [237, 480, 1_352, 1_277],
    }
}

fn gating() -> Bit7Gate {
    Bit7Gate::Gates {
        mechanism: "lda $43,X then bpl past the table lookup",
        samples: 9_289,
        violations: 0,
        // A fixture label, deliberately not a grade: the register row owns the
        // level string and carries its reach with it. A fixture that recites a
        // grade is a second copy of a claim that can go stale on its own (P5c31).
        level: "fixture: no grade claimed here",
    }
}

// ---------------------------------------------------------------------------
// 1. the census: agree + mismatch must be the whole population
// ---------------------------------------------------------------------------

/// The census accounts for every write it counted, on every family and band, and
/// the population is nowhere near empty: this is a reading, not a degenerate table.
#[test]
fn the_window_census_accounts_for_every_write() {
    let findings = window_attribution_findings(WINDOW_FAMILIES);
    assert_eq!(
        kept(&findings, is_not_exhaustive),
        Vec::<String>::new(),
        "the three mismatch classes no longer add up with the agreeing half"
    );
    assert_eq!(WINDOW_FAMILIES.len(), 3, "dist / i43 / ang");
    for family in WINDOW_FAMILIES {
        for band in 0..WINDOW_BANDS {
            assert!(
                family.window_writes[band] >= 400,
                "{} band {band} holds only {} writes: the census is not being read",
                family.key,
                family.window_writes[band]
            );
        }
    }
    // The two claims this crate actually relies on being separate facts.
    assert_eq!(
        family("dist").mismatch(0),
        0,
        "band 0's distance writes were all inside the bracket their ambient answer named"
    );
    let ang_band3 = family("ang");
    assert!(
        ang_band3.mismatch(3) * 10 > ang_band3.window_writes[3] * 9,
        "angle writes outside their ambient handler fell under 90%: {}",
        ang_band3.mismatch(3)
    );
}

/// The rates quoted in prose follow from the census's own components, and the
/// quote table and the census cover each other in both directions.
#[test]
fn the_quoted_rates_follow_from_the_census() {
    let findings = window_attribution_findings(WINDOW_FAMILIES);
    assert_eq!(
        kept(&findings, is_rate_leg),
        Vec::<String>::new(),
        "a quoted rate and the components behind it disagree"
    );
    assert_eq!(WINDOW_MISMATCH_RATES.len(), WINDOW_FAMILIES.len());
    // Recomputed the long way for the two numbers the contract document quotes.
    assert_eq!(rate_tenths(629, 675), Some(932), "ang band 0: 93.2%");
    assert_eq!(rate_tenths(0, 869), Some(0), "dist band 0: 0.0%");
    assert_eq!(rate_tenths(1_008, 2_606), Some(387), "i43 band 3: 38.7%");
    assert_eq!(rate_tenths(1, 0), None, "a rate over nothing is not 0%");
}

/// The order-of-magnitude gap is the finding, not a decoration: on every band the
/// angle family's mismatch share is at least a hundred times the distance
/// family's, which is why one family's ambient readings may be used and the
/// other's may not.
#[test]
fn the_gap_between_families_is_two_orders_of_magnitude() {
    let dist = family("dist");
    let ang = family("ang");
    for band in 0..WINDOW_BANDS {
        let dist_rate = dist.rate(band).unwrap_or(0);
        let ang_rate = ang.rate(band).unwrap_or(0);
        assert!(
            ang_rate >= 900,
            "ang band {band} fell below 90%: {ang_rate}"
        );
        assert!(
            dist_rate <= 5,
            "dist band {band} rose above 0.5%: {dist_rate}"
        );
        // dist at 0 would make the ratio meaningless, so compare shares directly.
        assert!(
            ang.mismatch(band) * dist.window_writes[band]
                >= dist.mismatch(band) * ang.window_writes[band] * 100
                || dist.mismatch(band) == 0,
            "ang is no longer two orders of magnitude worse than dist on band {band}"
        );
    }
}

// ---------------------------------------------------------------------------
// 2. the dispatch scope: rd is one station's population
// ---------------------------------------------------------------------------

/// `rd` counts exactly page 6's brackets on both cuts, and page 12 stays a
/// counted blind spot rather than a mood.
#[test]
fn the_dispatch_channel_is_page_sixs_population() {
    let all = rd_count(&tape().rows);
    let window = rd_count(&band0().rows);
    assert_eq!(all, RD_ALL, "rd events on the whole tape");
    assert_eq!(window, RD_WINDOW, "rd events inside the published window");
    assert!(all > 2_000, "the channel is barely recorded: {all}");

    let observed: Vec<&DispatchChain> = DISPATCH_CHAINS
        .iter()
        .filter(|c| c.observed_by.is_some())
        .collect();
    assert_eq!(
        observed.len(),
        1,
        "exactly one chain is observed by a channel"
    );
    assert_eq!(observed[0].key, "C6");
    assert_eq!(observed[0].opens, RD_ALL, "page 6 brackets, whole tape");
    assert_eq!(
        observed[0].opens_in_window, RD_WINDOW,
        "page 6 brackets, published window"
    );

    let blind = chain("C12");
    assert_eq!(blind.observed_by, None, "page 12 has no observer here");
    assert_eq!(blind.opens_in_window, 742, "the counted size of the gap");
    assert!(!blind.blind_spot.trim().is_empty());
    assert_eq!(blind.slots, 96, "the page-12 table's real bound");
    assert_eq!(chain("C6").slots, 128);

    let findings = dispatch_scope_findings(DISPATCH_CHAINS, all, window);
    assert_eq!(
        kept(&findings, |f| !is_blind_spot_leg(f)),
        Vec::<String>::new(),
        "the chain register disagrees with the channel or with itself"
    );
}

/// The blind spot's share is quoted from the rows, and the two agree.
#[test]
fn the_blind_spot_share_is_quoted_from_the_rows() {
    let observed: usize = DISPATCH_CHAINS
        .iter()
        .filter(|c| c.observed_by.is_some())
        .map(|c| c.opens_in_window)
        .sum();
    let unobserved: usize = DISPATCH_CHAINS
        .iter()
        .filter(|c| c.observed_by.is_none())
        .map(|c| c.opens_in_window)
        .sum();
    let recomputed = rate_tenths(unobserved, observed + unobserved);
    assert_eq!(recomputed, Some(BLIND_SPOT_RATE_TENTHS));
    let findings = dispatch_scope_findings(DISPATCH_CHAINS, RD_ALL, RD_WINDOW);
    assert_eq!(kept(&findings, is_blind_spot_leg), Vec::<String>::new());
    // Materiality is asserted on the recomputed share, not on the constant, so
    // the check follows the rows instead of restating them.
    assert!(
        recomputed.is_some_and(|share| share > 100),
        "a blind spot under ten per mille would not need a register: {recomputed:?}"
    );
}

// ---------------------------------------------------------------------------
// 3. the kernel pairing, measured on ordinals
// ---------------------------------------------------------------------------

/// Every kernel call on the tape has an earlier same-slot dispatch read, and the
/// only ones outside their own bucket are the 22 a vblank boundary cut.
#[test]
fn every_kernel_call_has_an_earlier_dispatch_read() {
    let measure = kernel_dispatch_pairing(&tape().kernels, &tape().rows);
    assert_eq!(
        measure,
        PairingMeasure {
            kernels: KERNELS,
            same_bucket: PAIRED_SAME,
            previous_bucket: PAIRED_PREVIOUS,
            further_bucket: 0,
            without_read: 0,
        },
        "the kernel/dispatch pairing moved"
    );
    assert!(measure.kernels > 1_000, "the pairing barely ran");
    assert_eq!(measure.unexplained(), 0);
    assert_eq!(
        unexplained_kernels(&tape().kernels, &tape().rows),
        Vec::new(),
        "these calls have no dispatch read to their name"
    );
    assert_eq!(
        measure.same_bucket
            + measure.previous_bucket
            + measure.further_bucket
            + measure.without_read,
        measure.kernels,
        "the pairing classes do not cover the calls"
    );
}

/// The unexplained-witness is allowed to be empty on this tape, so it needs a
/// fixture where it is not: a kernel with no earlier same-slot read, and a kernel
/// whose nearest earlier read is two buckets back, must both be reported. Without
/// this leg `unexplained_kernels` could return `Vec::new()` unconditionally and
/// every assertion above would still pass (P5c28 battery M12).
#[test]
fn the_unexplained_witness_can_fire() {
    let rows = vec![
        IndexRow {
            frame: 5,
            frame_end: [0; double_dragon_ii::EntityTable::COUNT],
            reads: vec![
                DispatchRead {
                    slot: 0,
                    byte: 0x82,
                    ordinal: 10,
                },
                DispatchRead {
                    slot: 2,
                    byte: 0x81,
                    ordinal: 1,
                },
            ],
            writes: vec![],
        },
        IndexRow {
            frame: 9,
            frame_end: [0; double_dragon_ii::EntityTable::COUNT],
            reads: vec![],
            writes: vec![],
        },
    ];
    let kernels = vec![
        // Explained: ordinal 12 > 10, same bucket as the slot-0 read.
        FlowKernel {
            frame: 5,
            ordinal: 12,
            slot: 0,
            theta: 0,
            dist: 1,
        },
        // Unexplained: slot 1 has no read at all before ordinal 20.
        FlowKernel {
            frame: 9,
            ordinal: 20,
            slot: 1,
            theta: 0,
            dist: 1,
        },
        // Unexplained: the only earlier slot-2 read is nine buckets back.
        FlowKernel {
            frame: 10,
            ordinal: 30,
            slot: 2,
            theta: 0,
            dist: 1,
        },
    ];
    assert_eq!(
        unexplained_kernels(&kernels, &rows),
        vec![
            UnexplainedKernel {
                ordinal: 20,
                frame: 9,
                slot: 1,
            },
            UnexplainedKernel {
                ordinal: 30,
                frame: 10,
                slot: 2,
            },
        ],
        "the witness stayed silent on a tape it should have flagged"
    );
    // And the same fixture pairs cleanly for the one explained call.
    let measure = kernel_dispatch_pairing(&kernels[..1], &rows);
    assert_eq!(
        measure,
        PairingMeasure {
            kernels: 1,
            same_bucket: 1,
            previous_bucket: 0,
            further_bucket: 0,
            without_read: 0,
        },
        "the fixture's explained call stopped pairing"
    );
}

/// The same reading inside the published window: three kernel calls below the
/// window, otherwise the same shape.
#[test]
fn the_band_zero_cut_keeps_the_pairing_shape() {
    let measure = kernel_dispatch_pairing(&band0().kernels, &band0().rows);
    assert_eq!(measure.kernels, KERNELS_BAND0);
    assert_eq!(measure.same_bucket, 1_598);
    assert_eq!(measure.previous_bucket, PAIRED_PREVIOUS);
    assert_eq!(measure.unexplained(), 0);
    assert_eq!(
        KERNELS - KERNELS_BAND0,
        3,
        "the kernels below the window are no longer the three known ones"
    );
}

/// The calibre matters: paired by frame bucket alone, 22 of these calls look like
/// kernel calls with no dispatch. Paired by execution order, none do. This is the
/// leg that keeps the zero above from being an accident of bucketing.
#[test]
fn a_bucket_only_pairing_would_invent_missing_dispatches() {
    let naive = bucket_only_misses(&tape().kernels, &tape().rows);
    let measure = kernel_dispatch_pairing(&tape().kernels, &tape().rows);
    assert_eq!(
        naive, BUCKET_ONLY_MISSES,
        "the bucket-only reading's misses"
    );
    assert_eq!(measure.unexplained(), 0);
    assert_eq!(
        naive, measure.previous_bucket,
        "the misses are exactly the one-bucket-back pairings, or the cut moved"
    );
    assert!(
        naive > 0,
        "the bucket-only leg went vacuous: no chain is ever cut by a bucket boundary"
    );
}

// ---------------------------------------------------------------------------
// 4. the claim register
// ---------------------------------------------------------------------------

/// Every attribution claim declares its basis and its citation; the two ambient
/// rows are present, refused, and carry their restatement exit.
#[test]
fn the_claim_register_refuses_ambient_rules() {
    let findings = write_claim_findings(WRITE_CLAIMS, WINDOW_FAMILIES);
    assert!(
        findings.is_empty(),
        "the claim register is inconsistent with the census: {findings:?}"
    );
    let ambient: Vec<&WriteClaim> = WRITE_CLAIMS
        .iter()
        .filter(|c| c.basis == ClaimBasis::AmbientOnly)
        .collect();
    assert_eq!(ambient.len(), 2, "the two refused claims, i43 and ang");
    for claim in &ambient {
        assert!(!claim.carries_rule, "{} carries a rule", claim.id);
        assert!(
            claim.restatement_exit.trim().len() > 20,
            "{} has a refusal but no exit",
            claim.id
        );
    }
    let ruled: Vec<&WriteClaim> = WRITE_CLAIMS.iter().filter(|c| c.carries_rule).collect();
    assert_eq!(
        ruled.len(),
        2,
        "W-1 and W-2, and nothing else rests on a rule"
    );
    for claim in &ruled {
        assert_ne!(claim.basis, ClaimBasis::AmbientOnly);
        assert_ne!(
            claim.family,
            Some("ang"),
            "{} rests on the angle family",
            claim.id
        );
    }
    assert!(
        WRITE_CLAIMS.len() >= 10,
        "the register shrank to {0} rows",
        WRITE_CLAIMS.len()
    );
}

/// A rule resting on the ambient reading, on the angle family, or on an ambient
/// claim with no exit each reddens; the ambient-rule edit also drags the exit
/// leg with it for the stated reason, and the W-9 edit shows the exit leg fires
/// alone as well.
#[test]
fn each_claim_leg_fires_on_its_own_edit() {
    let clean = write_claim_findings(WRITE_CLAIMS, WINDOW_FAMILIES);
    assert!(clean.is_empty(), "baseline: {clean:?}");

    let ambient_rule: Vec<WriteClaim> = WRITE_CLAIMS
        .iter()
        .map(|c| {
            if c.id == "W-1" {
                WriteClaim {
                    basis: ClaimBasis::AmbientOnly,
                    ..*c
                }
            } else {
                *c
            }
        })
        .collect();
    let findings = write_claim_findings(&ambient_rule, WINDOW_FAMILIES);
    assert_eq!(kept(&findings, is_ambient_rule_leg).len(), 1);
    assert_eq!(
        kept(&findings, is_exit_leg).len(),
        1,
        "documented coupling: a row promoted to ambient-only inherits an empty          restatement exit (rule rows carry none), so restating a landed rule as          an ambient claim rightly reddens the ambient leg *and* the exit leg;          the exit leg's own single-leg proof is the W-9 edit below"
    );
    assert_eq!(kept(&findings, is_angle_rule_leg), Vec::<String>::new());

    let angle_rule: Vec<WriteClaim> = WRITE_CLAIMS
        .iter()
        .map(|c| {
            if c.id == "W-4" {
                WriteClaim {
                    carries_rule: true,
                    ..*c
                }
            } else {
                *c
            }
        })
        .collect();
    let findings = write_claim_findings(&angle_rule, WINDOW_FAMILIES);
    assert_eq!(kept(&findings, is_angle_rule_leg).len(), 1);
    assert_eq!(kept(&findings, is_ambient_rule_leg), Vec::<String>::new());

    let no_exit: Vec<WriteClaim> = WRITE_CLAIMS
        .iter()
        .map(|c| {
            if c.id == "W-9" {
                WriteClaim {
                    restatement_exit: "",
                    ..*c
                }
            } else {
                *c
            }
        })
        .collect();
    let findings = write_claim_findings(&no_exit, WINDOW_FAMILIES);
    assert_eq!(kept(&findings, is_exit_leg).len(), 1);
    assert_eq!(kept(&findings, is_angle_rule_leg), Vec::<String>::new());
}

// ---------------------------------------------------------------------------
// 5. fixtures for the census and the scope register
// ---------------------------------------------------------------------------

/// Two edits that both break the split, told apart on purpose.
///
/// (a) Moving one write into the agreeing class - population and mismatch
/// unchanged - reddens the census leg alone: the quoted rates cannot see it.
/// (b) Deleting a whole class reddens the census leg *and* the rate leg. That
/// is not a missing criterion: the quoted rate is derived from the same split
/// (`mismatch / window_writes`), so any edit that changes a class changes the
/// rate too. The legs are separable only under a mismatch-preserving edit,
/// which is what (a) does and what this test states out loud instead of
/// pretending the second red is a leak.
#[test]
fn a_dropped_class_reds_the_census_leg_and_says_what_else_follows() {
    let clean = window_attribution_findings(WINDOW_FAMILIES);
    assert!(clean.is_empty(), "baseline: {clean:?}");

    // (a) census leg alone: one extra agreeing write on band 0 of `dist`.
    let moved: Vec<WindowFamily> = WINDOW_FAMILIES
        .iter()
        .map(|f| {
            if f.key == "dist" {
                let mut agrees = f.ambient_agrees;
                agrees[0] += 1;
                WindowFamily {
                    ambient_agrees: agrees,
                    ..*f
                }
            } else {
                *f
            }
        })
        .collect();
    let findings = window_attribution_findings(&moved);
    assert_eq!(
        kept(&findings, is_not_exhaustive).len(),
        1,
        "band 0 of dist stopped adding up"
    );
    assert_eq!(
        kept(&findings, is_rate_leg),
        Vec::<String>::new(),
        "the mismatch total did not move, so no quoted rate may disagree"
    );

    // (b) documented coupling: dropping a class moves the rate as well.
    let dropped: Vec<WindowFamily> = WINDOW_FAMILIES
        .iter()
        .map(|f| {
            if f.key == "dist" {
                WindowFamily {
                    no_window_at_all: [0, 0, 0, 0],
                    ..*f
                }
            } else {
                *f
            }
        })
        .collect();
    let findings = window_attribution_findings(&dropped);
    assert_eq!(
        kept(&findings, is_not_exhaustive).len(),
        3,
        "bands 1, 2 and 3"
    );
    assert_eq!(
        kept(&findings, is_rate_leg).len(),
        3,
        "documented coupling: the rate is computed from the classes, so          deleting one reddens both legs; see (a) for the separable edit"
    );
}

/// Editing a quoted rate — and only the quote — reddens the rate leg.
#[test]
fn a_quoted_rate_edit_reds_the_rate_leg_alone() {
    assert_eq!(
        kept(&window_attribution_findings(WINDOW_FAMILIES), is_rate_leg),
        Vec::<String>::new()
    );
    // The quote table is a constant, so the mutation is made by holding the
    // census to a population the quote cannot describe: divide the angle
    // population by two and only the quoted rates disagree.
    // The quote table is a constant, so the mutation goes in the census: move one
    // write from "no bracket in force" into the agreeing class. The split stays
    // exhaustive, so only the rate can disagree.
    let ang = family("ang");
    let mut no_window = ang.no_window_at_all;
    let mut agrees = ang.ambient_agrees;
    no_window[0] -= 1;
    agrees[0] += 1;
    let rows: Vec<WindowFamily> = WINDOW_FAMILIES
        .iter()
        .map(|f| {
            if f.key == "ang" {
                WindowFamily {
                    ambient_agrees: agrees,
                    no_window_at_all: no_window,
                    ..*f
                }
            } else {
                *f
            }
        })
        .collect();
    let findings = window_attribution_findings(&rows);
    assert_eq!(
        kept(&findings, is_rate_leg).len(),
        1,
        "band 0's quoted 93.2% stopped following"
    );
    assert_eq!(kept(&findings, is_not_exhaustive), Vec::<String>::new());
}

/// A channel count that no longer matches its chain reddens the population leg
/// and leaves the page legs alone.
#[test]
fn a_channel_count_move_reds_the_population_leg_alone() {
    let clean = dispatch_scope_findings(DISPATCH_CHAINS, RD_ALL, RD_WINDOW);
    assert!(clean.is_empty(), "baseline: {clean:?}");
    let findings = dispatch_scope_findings(DISPATCH_CHAINS, RD_ALL - 1, RD_WINDOW);
    assert_eq!(
        kept(&findings, is_population_leg).len(),
        1,
        "whole tape cut only"
    );
    assert_eq!(kept(&findings, is_page_leg), Vec::<String>::new());
    assert_eq!(kept(&findings, is_blind_spot_leg), Vec::<String>::new());

    let findings = dispatch_scope_findings(DISPATCH_CHAINS, RD_ALL, RD_WINDOW - 1);
    assert_eq!(
        kept(&findings, is_population_leg).len(),
        1,
        "window cut only"
    );
}

/// Two chains at one station, or a row without a page, reddens the page leg: this
/// is P5b68 §8's rule that page-less dispatcher citations are not citations.
#[test]
fn a_station_collision_reds_the_page_leg_alone() {
    let clean = dispatch_scope_findings(DISPATCH_CHAINS, RD_ALL, RD_WINDOW);
    assert!(clean.is_empty(), "baseline: {clean:?}");
    let rows: Vec<DispatchChain> = DISPATCH_CHAINS
        .iter()
        .map(|c| {
            if c.key == "C12" {
                DispatchChain {
                    open_station: chain("C6").open_station,
                    ..*c
                }
            } else {
                *c
            }
        })
        .collect();
    let findings = dispatch_scope_findings(&rows, RD_ALL, RD_WINDOW);
    assert_eq!(kept(&findings, is_page_leg).len(), 1);
    assert_eq!(kept(&findings, is_population_leg), Vec::<String>::new());

    let rows: Vec<DispatchChain> = DISPATCH_CHAINS
        .iter()
        .map(|c| {
            if c.key == "C6" {
                DispatchChain { page: "", ..*c }
            } else {
                *c
            }
        })
        .collect();
    let findings = dispatch_scope_findings(&rows, RD_ALL, RD_WINDOW);
    assert_eq!(kept(&findings, is_page_leg).len(), 1);
}

/// A chain that claims a second independent criterion without naming it reddens
/// by itself: P5b69 §6 rule 18 is that its corroboration is a count, not a
/// second criterion, and the register may not upgrade it in prose.
#[test]
fn an_unnamed_second_criterion_reds_by_itself() {
    let clean = dispatch_scope_findings(DISPATCH_CHAINS, RD_ALL, RD_WINDOW);
    assert!(clean.is_empty(), "baseline: {clean:?}");
    for row in DISPATCH_CHAINS {
        assert!(
            matches!(row.criterion, ChainCriterion::Single { .. }),
            "{} must be registered as one criterion",
            row.key
        );
    }
    let rows: Vec<DispatchChain> = DISPATCH_CHAINS
        .iter()
        .map(|c| {
            if c.key == "C12" {
                DispatchChain {
                    criterion: ChainCriterion::CrossValidated { criteria: "" },
                    ..*c
                }
            } else {
                *c
            }
        })
        .collect();
    let findings = dispatch_scope_findings(&rows, RD_ALL, RD_WINDOW);
    assert_eq!(
        kept(&findings, |f| matches!(
            f,
            ScopeFinding::CrossValidationUnnamed { .. }
        ))
        .len(),
        1
    );
}

// ---------------------------------------------------------------------------
// 2c. bit 7 is measured per chain, not once for the byte (P5b75)
// ---------------------------------------------------------------------------

/// The register's own claim: the two chains do not share a bit-7 role, and the
/// chain this crate can read is the one that does **not** gate. Baseline quiet, and
/// the cited band-0 count of bit-7-low reads (237) is checked against what the
/// channel says, so the row cannot drift away from the golden it cites.
///
/// What this does not witness: that any of those reads routed to a handler (that is
/// P5b75's bracket reading, from a channel this crate does not have), and anything
/// about what bit 7 *means* or who writes it — both are outside the evidence.
#[test]
fn the_two_chains_carry_different_bit7_roles() {
    assert!(
        bit7_gate_findings(DISPATCH_CHAINS, rd_band()).is_empty(),
        "baseline: {:?}",
        bit7_gate_findings(DISPATCH_CHAINS, rd_band())
    );
    assert_eq!(
        chain("C6").bit7_gate.role(),
        "does not gate",
        "the page-6 chain routes reads with the bit low: P5b75 §3"
    );
    assert_eq!(
        chain("C12").bit7_gate.role(),
        "gates routing",
        "the page-12 chain reaches the table only with the bit set: P5b75 §1"
    );
    let Bit7Gate::DoesNotGate { band_clear_reads } = chain("C6").bit7_gate else {
        panic!("C6 must carry the measured population, not a placeholder");
    };
    assert_eq!(
        band_clear_reads[0],
        rd_band().reads_bit7_clear,
        "the cited band-0 count and the channel no longer agree"
    );
    assert_eq!(band_clear_reads, [237, 480, 1_352, 1_277], "P5b75 §3");
    let Bit7Gate::Gates {
        samples,
        violations,
        ..
    } = chain("C12").bit7_gate
    else {
        panic!("C12's gate reading must stay a gate reading");
    };
    assert_eq!((samples, violations), (9_289, 0), "P5b75 §1");
}

/// Unify the two roles and the role leg reddens — in both directions, with the
/// exact finding set pinned rather than "some finding fired". This is the leg that
/// makes "bit 7 is the routing bit" impossible to write down: whichever variant the
/// two rows are unified to, the role leg fires, and the only other finding it can
/// come with is the one that exists because the page-6 row now claims a gate on a
/// channel that can measure it.
#[test]
fn a_unified_bit7_role_reddens_the_role_leg() {
    let clean = bit7_gate_findings(DISPATCH_CHAINS, rd_band());
    assert!(clean.is_empty(), "baseline: {clean:?}");

    // Down to the page-6 role: C12 has no observer, so nothing else moves.
    let rows = mutate_bit7("C12", not_gating());
    assert_eq!(
        bit7_gate_findings(&rows, rd_band()),
        vec![ScopeFinding::Bit7RoleUnified {
            role: "does not gate"
        }],
        "unifying to the page-6 role must move the role leg and nothing else"
    );

    // Up to the page-12 role: the page-6 row keeps its observer, so the
    // cited-but-observable leg fires alongside it. Both, exactly, in that order.
    let rows = mutate_bit7("C6", gating());
    assert_eq!(
        bit7_gate_findings(&rows, rd_band()),
        vec![
            ScopeFinding::Bit7RoleUnified {
                role: "gates routing"
            },
            ScopeFinding::Bit7GateCitedButObservable {
                chain: "C6",
                observer: "rd"
            },
        ],
        "unifying to the page-12 role lost the role leg, or doubled something else"
    );
}

/// The gate row is a citation with conditions attached, and each condition has a
/// leg: a mechanism-less gate, a gate with no samples behind it, a gate whose grade
/// is blank, a gate with exceptions in its own samples, and — the retirement
/// trigger — a gate on a chain this crate can see, at which point citing it is no
/// longer honest.
#[test]
fn a_gate_reading_without_its_conditions_reddens_by_itself() {
    let clean = bit7_gate_findings(DISPATCH_CHAINS, rd_band());
    assert!(clean.is_empty(), "baseline: {clean:?}");

    let rows = mutate_bit7(
        "C12",
        Bit7Gate::Gates {
            mechanism: "  ",
            samples: 9_289,
            violations: 0,
            level: "fixture: no grade claimed here",
        },
    );
    let findings = bit7_gate_findings(&rows, rd_band());
    assert_eq!(
        findings,
        vec![ScopeFinding::Bit7GateUnsourced { chain: "C12" }],
        "a gate with no mechanism is prose"
    );

    let rows = mutate_bit7(
        "C12",
        Bit7Gate::Gates {
            mechanism: "lda $43,X then bpl",
            samples: 0,
            violations: 0,
            level: "fixture: no grade claimed here",
        },
    );
    assert_eq!(
        bit7_gate_findings(&rows, rd_band()),
        vec![ScopeFinding::Bit7GateUnsourced { chain: "C12" }],
        "a gate with no events behind it is prose"
    );

    let rows = mutate_bit7(
        "C12",
        Bit7Gate::Gates {
            mechanism: "lda $43,X then bpl",
            samples: 9_289,
            violations: 3,
            level: "fixture: no grade claimed here",
        },
    );

    assert_eq!(
        bit7_gate_findings(&rows, rd_band()),
        vec![ScopeFinding::Bit7GateNotExceptionless {
            chain: "C12",
            violations: 3
        }],
        "exceptions inside the gate's own samples make it a tendency, and the row may not hide that"
    );

    // The grade leg (P5c31): a gate row whose level is blank has lost the field
    // that goes stale silently. P5b76 proved the failure mode by landing on the
    // same day as the prose it invalidated.
    let rows = mutate_bit7(
        "C12",
        Bit7Gate::Gates {
            mechanism: "lda $43,X then bpl",
            samples: 9_289,
            violations: 0,
            level: "   ",
        },
    );
    assert_eq!(
        bit7_gate_findings(&rows, rd_band()),
        vec![ScopeFinding::Bit7GateUnsourced { chain: "C12" }],
        "a gate whose level is blank is a grade nobody has to maintain"
    );

    // The retirement leg: give the gating chain an observer and the cited-only
    // registration stops being honest.
    let rows: Vec<DispatchChain> = DISPATCH_CHAINS
        .iter()
        .map(|c| {
            if c.key == "C12" {
                DispatchChain {
                    observed_by: Some("rd"),
                    opens: RD_ALL,
                    opens_in_window: RD_WINDOW,
                    ..*c
                }
            } else {
                *c
            }
        })
        .collect();
    assert_eq!(
        bit7_gate_findings(&rows, rd_band()),
        vec![ScopeFinding::Bit7GateCitedButObservable {
            chain: "C12",
            observer: "rd"
        }],
        "a gate this crate could measure must not stay cited-only"
    );
}

/// The non-gating population is checked against the **whole-tape** cut, because
/// that is the cut the cited number is on. Feed the published-window cut, whose
/// 233 differs from the cited 237, and the check fires: the register cannot quietly
/// change what its own number means.
#[test]
fn the_bit7_population_check_is_on_the_whole_tape_cut() {
    let rows = mutate_bit7(
        "C6",
        Bit7Gate::DoesNotGate {
            band_clear_reads: [233, 480, 1_352, 1_277],
        },
    );
    let findings = bit7_gate_findings(&rows, rd_band());
    assert_eq!(
        findings,
        vec![ScopeFinding::Bit7ClearCountDiffers {
            chain: "C6",
            cited: 233,
            measured: 237
        }],
        "a restated count slipped through the whole-tape check"
    );

    let window_cut = index_channel_measures(&band0().rows, BAND_FROM);
    assert_eq!(
        window_cut.reads_bit7_clear, 233,
        "the window population is a different size, which is the point of this test"
    );
    assert!(
        bit7_gate_findings(DISPATCH_CHAINS, &window_cut)
            == vec![ScopeFinding::Bit7ClearCountDiffers {
                chain: "C6",
                cited: 237,
                measured: 233
            }],
        "passing the window cut to a whole-tape check must not read as agreement"
    );
}

/// An unmeasured role is allowed only with a reason attached, so "we do not know"
/// stays a claim with a shape rather than a blank. Registering the page-6 chain as
/// unmeasured is legal (the roles still differ, so nothing else fires); registering
/// it with an empty reason is not.
#[test]
fn an_unmeasured_role_must_say_what_is_missing() {
    let rows = mutate_bit7(
        "C6",
        Bit7Gate::Unmeasured {
            why: "this crate reads the station, not the brackets",
        },
    );
    assert_eq!(
        bit7_gate_findings(&rows, rd_band()),
        Vec::<ScopeFinding>::new(),
        "a sourced 'unmeasured' on one chain is a legitimate registration"
    );
    let rows = mutate_bit7("C6", Bit7Gate::Unmeasured { why: "  " });
    let findings = bit7_gate_findings(&rows, rd_band());
    assert_eq!(
        findings,
        vec![ScopeFinding::Bit7GateUnsourced { chain: "C6" }],
        "a blank reason passed"
    );
}

// ---------------------------------------------------------------------------
// 6. the ROM citation ledger
// ---------------------------------------------------------------------------

/// The sources this ledger is checked against. A path list is exactly what P5c16
/// stopped trusting, so `tests/golden_audit.rs` keeps the module list pinned
/// against `lib.rs` for the `src/` half; the `tests/` half is listed here because
/// a citation in test prose is still a citation.
const SNAPSHOT: &[SourceFile] = &[
    ("motion", include_str!("../src/motion.rs")),
    ("kernel_grid", include_str!("../src/kernel_grid.rs")),
    ("trace", include_str!("../src/trace.rs")),
    ("golden_audit", include_str!("../src/golden_audit.rs")),
    ("angletable", include_str!("../src/angletable.rs")),
    ("tests/advtail_grid", include_str!("advtail_grid.rs")),
    ("tests/theta_load", include_str!("theta_load.rs")),
    ("tests/machine_grid", include_str!("machine_grid.rs")),
    ("tests/model_vs_trace", include_str!("model_vs_trace.rs")),
];

/// Every address cited in the covered sources has a ledger row, and every row is
/// still cited. The scanned vocabulary is measured, not assumed.
#[test]
fn the_rom_ledger_covers_every_cited_address() {
    let findings = rom_claim_findings(ROM_CLAIMS, SNAPSHOT);
    assert_eq!(findings, Vec::<RomFinding>::new(), "the ledger drifted");
    let tokens: usize = ROM_CLAIMS.iter().map(|c| c.tokens.len()).sum();
    assert!(tokens >= 25, "the ledger covers only {tokens} tokens");
    assert!(
        ROM_CLAIMS.len() >= 12,
        "the ledger shrank to {} rows",
        ROM_CLAIMS.len()
    );
    for allowed in ROM_SCAN_ALLOWLIST {
        assert!(
            !ROM_CLAIMS
                .iter()
                .any(|c| c.tokens.iter().any(|t| t.eq_ignore_ascii_case(allowed))),
            "{allowed} is allowlisted and also registered: one of the two is wrong"
        );
    }
}

/// Nothing in the ledger was copied out of a document: each row names the tool
/// and the range it was re-derived over.
#[test]
fn no_rom_claim_is_a_document_copy() {
    for claim in ROM_CLAIMS {
        match claim.verdict {
            RomVerdict::Recomputed { tool, range } => {
                assert!(tool.contains("tools/"), "{}: {tool}", claim.station);
                assert!(range.contains("0x"), "{}: {range}", claim.station);
            }
            RomVerdict::FromEvidenceDoc { doc } => {
                panic!("{} was copied from {doc}", claim.station);
            }
        }
        assert!(!claim.page.is_empty(), "{} names no page", claim.station);
    }
    let findings = rom_claim_findings(ROM_CLAIMS, SNAPSHOT);
    assert_eq!(kept(&findings, is_document_leg), Vec::<String>::new());
}

/// The self-hosted exemption is counted: rows the ledger cites to itself are a
/// known, pinned set, not a hole in the witness.
///
/// Three, as of P5c40. The third is the scan-ring row (`$8065`), whose prose lives
/// in the bit-5 register in the same module that owns the ledger — nothing outside
/// `golden_audit` quotes the dispatch `jsr`, because no channel here is hooked at
/// the gate (`gate_read_channel_for_tape`). The row is `Recomputed`, not copied:
/// the shape was re-derived with `tools/dis_span.js 0x08048-0x08078`, which is also
/// what makes "bit 5 is a veto, bit 7 a permission" a ROM reading rather than a
/// restatement of P5b92's table. Growing this number stays a deliberate edit.
#[test]
fn the_self_hosted_exemption_is_pinned() {
    let hosted = ledger_self_hosted_rows(ROM_CLAIMS, SNAPSHOT);
    assert_eq!(
        hosted.len(),
        3,
        "self-hosted rows grew: the ledger now vouches for {hosted:?} by citing itself"
    );
}

/// A citation appearing without a row, and a row whose citation vanishing, each
/// redden the ledger alone.
#[test]
fn an_unregistered_citation_and_a_drifted_row_each_redden_the_ledger() {
    let clean = rom_claim_findings(ROM_CLAIMS, SNAPSHOT);
    assert!(clean.is_empty(), "baseline: {clean:?}");

    let mut rows: Vec<SourceFile> = SNAPSHOT.to_vec();
    rows.push((
        "scratch",
        "// cites $80d0 as if it were established\n"
            .to_string()
            .leak(),
    ));
    let findings = rom_claim_findings(ROM_CLAIMS, &rows);
    assert_eq!(kept(&findings, is_scan_leg).len(), 1, "the new citation");
    assert_eq!(kept(&findings, is_row_leg), Vec::<String>::new());

    let claims: Vec<RomClaim> = ROM_CLAIMS
        .iter()
        .map(|c| {
            if c.cited_in == "trace" {
                RomClaim {
                    cited_in: "tests/golden_audit",
                    ..*c
                }
            } else {
                *c
            }
        })
        .collect();
    let findings = rom_claim_findings(&claims, SNAPSHOT);
    assert_eq!(
        kept(&findings, is_row_leg).len(),
        2,
        "both $9F30 and $9F4A rows"
    );
    assert_eq!(kept(&findings, is_scan_leg), Vec::<String>::new());
}

/// A row established by copying a document reddens by itself, and so does one
/// whose recomputation names nothing.
#[test]
fn a_copied_disassembly_reds_the_ledger_alone() {
    let claims: Vec<RomClaim> = ROM_CLAIMS
        .iter()
        .map(|c| {
            if c.tokens.contains(&"$9F30") {
                RomClaim {
                    verdict: RomVerdict::FromEvidenceDoc { doc: "p5b6 doc" },
                    ..*c
                }
            } else if c.tokens.contains(&"$9F4A") {
                RomClaim {
                    verdict: RomVerdict::Recomputed {
                        tool: "",
                        range: "",
                    },
                    ..*c
                }
            } else {
                *c
            }
        })
        .collect();
    let findings = rom_claim_findings(&claims, SNAPSHOT);
    assert_eq!(kept(&findings, is_document_leg).len(), 2);
    assert_eq!(kept(&findings, is_scan_leg), Vec::<String>::new());
    assert_eq!(kept(&findings, is_row_leg), Vec::<String>::new());
}

/// The scan itself is not a no-op: it finds the addresses it claims to police,
/// and it ignores the `ph$…` station labels the audit registers use.
#[test]
fn the_citation_scan_finds_what_it_polices() {
    let tokens = rom_citation_tokens(
        "base $80ca and $80CA, ph$180a0, $0316, $8000, $80c7, $9e38-0x09e90, $8000abcd",
    );
    assert_eq!(
        tokens,
        vec![
            "$8000".to_string(),
            "$80c7".to_string(),
            "$80ca".to_string(),
            "$9e38".to_string(),
        ],
        "the scan missed a citation, or matched a station label / a longer hex run / a data address"
    );
}

/// The pairing measure is not self-referential: its kernel count comes from the
/// event key, and its read population from the index key, and each is checked
/// against a count taken a different way.
#[test]
fn the_pairing_inputs_are_counted_twice() {
    let measure = kernel_dispatch_pairing(&tape().kernels, &tape().rows);
    assert_eq!(measure.kernels, tape().kernels.len());
    let reads: usize = tape().rows.iter().map(|r| r.reads.len()).sum();
    assert_eq!(reads, RD_ALL);
    let paired = measure.same_bucket + measure.previous_bucket;
    assert_eq!(paired, measure.kernels);
    assert!(
        tape()
            .kernels
            .windows(2)
            .all(|pair| pair[0].ordinal < pair[1].ordinal),
        "kernel ordinals are not ascending: the pairing's partition_point is meaningless"
    );
}
