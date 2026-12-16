//! Hook-blindness audit for the high-slot zeros.
//!
//! # Why this exists
//!
//! [`crate::golden_audit::HIGHSLOT_PROBES`] carries three *zeros* per band: the
//! high-arm match leg was never reached, the `bit 0` station was never hit, and
//! the field never itself selected the high arm. P5b121 ③ put a specific doubt
//! over numbers of that shape: in compiled mode the CPU dispatches
//! `cpu.compiled[phys]` **only at a block entry**, so a probe placed on an
//! instruction in the middle of a block is never called and reports a silent
//! zero — their own tool found 9 of 25 such hooks dead, and a dead hook and a
//! never-executed instruction produce the identical reading. Their words: 块入口假绿.
//!
//! So before any of those zeros is quoted again, each one is asked the same two
//! questions, and both are answered by bytes that are now on disk here rather
//! than by prose in a batch report:
//!
//! 1. **Was the instrument alive where it reported nothing?** The forensic line's
//!    witness recomputes this batch's readings from its own event stream into
//!    [`default_pin_path`], which is now a reader of this crate and therefore a
//!    pinned file. Its per-bracket histograms are keyed by station, so a band
//!    that reports a zero at one station while reporting positive counts at other
//!    stations inside the same arm has shown the counter running in that arm.
//!    [`arm_witness`] computes exactly that, per band, and refuses the audit if a
//!    band has no live station.
//! 2. **Is the zero entailed by positive counts, or merely unobserved?** Two of
//!    the three zeros are: every forced passage has a measured exit
//!    ([`ZeroFinding::ExitAccountingGone`] closes that sum), the `bit 0` station
//!    sits in the shadow of one branch that was taken for every passage that got
//!    that far ([`ZeroFinding::Bit0NotEntailed`]), and on the bands that claim it
//!    the arm's first gate took every single passage ([`ZeroFinding::MatchLegNotEntailed`]).
//!
//! A third check is stated as prose because no byte of it can be measured here,
//! and it is worth stating anyway: the tool that produced these numbers
//! *refuses to start* if a station it counts is absent from the compiled dispatch
//! table, so "the probe could not be placed" cannot have become a silent zero on
//! its own. [`dispatch_guard_present`] re-reads that refusal from the pinned tool
//! bytes ([`default_tool_path`]) instead of inheriting the claim — a producer
//! script is code, and code moves.
//!
//! # What a pass does **not** buy
//!
//! * Not a claim about the machine. The pin file is one instrument's recording and
//!   a second implementation of its *aggregation*; the observation is still the
//!   single hook layer. Two implementations of an aggregate are not two
//!   instruments — the same erratum P5b110 registered for a shared formula.
//! * Not a claim outside the four bands, and not a claim about the baseline: the
//!   arm's passages here are manufactured by a poke, so "never reached" means
//!   "never reached in that constructed run".
//! * Not a semantics. The zeros stay negatives about a branch; this module
//!   strengthens how much they can be trusted, and adds no reading of them.
//! * The pin also carries the window-level entry counts, and this audit does not
//!   read them: they are the counting side effect of running every call through
//!   the outer branch twice, which P5b81 §8 lists among what may not be read, and
//!   [`crate::golden_audit::HIGHSLOT_BANNED_WORDS`] is the executable form of that.
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::golden_audit::HighSlotProbe;

/// The witness's reading pin for the four forced-arm bands.
pub const PIN_FILE: &str = "p81_pin_witness.json";
/// The instrument that produced it, pinned so the dispatch premise below is a
/// checked fact rather than an inherited sentence.
pub const TOOL_FILE: &str = "p81_hislot_intervene.js";

/// First instruction of the high-slot arm: the fall-through of the routine's only
/// outer dispatch, so an arm-internal station is any station at or above this.
pub const ARM_LO: u16 = 0x0b157;
/// Last instruction of the routine (`sec;rts`), the upper end of the same range.
pub const ARM_HI: u16 = 0x0b20f;
/// Lowest address a pin key may name. The arm's early legs leave through the SEC
/// stub, which sits **below** the routine entry, so the floor is the stub and not
/// the entry `$0b14b`; anything lower belongs to other code and is refused.
pub const STUB_LO: u16 = 0x0b149;

/// The `bit 0` station whose in-band count is zero on every band.
pub const BIT0_STATION: u16 = 0x0b1ab;
/// The high-arm match leg, never reached on any band.
pub const MATCH_LEG_STATION: u16 = 0x0b19d;
/// The branch that jumps over [`BIT0_STATION`]: taken means the station is skipped.
pub const JUMPS_OVER_BIT0: u16 = 0x0b1a5;
/// The arm's first gate: taken means the passage leaves through the SEC exit.
pub const FIRST_GATE: u16 = 0x0b16c;
/// The `bit 1` station, the one station in the arm with a positive count (band 2).
pub const BIT1_STATION: u16 = 0x0b1b9;
/// The shared SEC exit the arm's early legs all leave through (== [`STUB_LO`], and
/// one address below the arm, so it is never accepted as in-arm evidence).
pub const EARLY_EXIT: u16 = 0x0b149;

/// Where the witness pin sits, overridable for a re-run directory.
pub fn default_pin_path() -> PathBuf {
    if let Ok(p) = std::env::var("DD2_PIN_WITNESS") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/evidence")
        .join(PIN_FILE)
}

/// Where the instrument sits. Its bytes are pinned because the audit's dispatch
/// premise is a property of this script, not of the data.
pub fn default_tool_path() -> PathBuf {
    if let Ok(p) = std::env::var("DD2_P81_TOOL") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tools")
        .join(TOOL_FILE)
}

/// The two statements that make a mis-placed probe a startup failure rather than
/// a zero. Both must be present, or the refusal below no longer holds.
pub const GUARD_REFUSES_UNCOMPILABLE_STATION: &str = "if(!cur0){ missing.push(H5(ph)); return; }";
/// ... and this is the refusal itself.
pub const GUARD_THROWS_AT_STARTUP: &str = "if(missing.length) throw new Error(";

/// Whether the pinned instrument still refuses to run with an unhookable station.
#[must_use]
pub fn dispatch_guard_present(tool: &str) -> bool {
    tool.contains(GUARD_REFUSES_UNCOMPILABLE_STATION) && tool.contains(GUARD_THROWS_AT_STARTUP)
}

/// One band of the witness pin, kept in the shape the pin publishes: histograms
/// decoded down to station addresses, so the audit compares addresses and not
/// spellings.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PinBand {
    /// Band number as the forensic line numbers it.
    pub band: usize,
    /// Forced passages (`bracketsIv`).
    pub forced: u64,
    /// Set-station events at [`BIT0_STATION`] (`bit0`).
    pub bit0: u64,
    /// Brackets whose obs stream contains the match leg taken (`matchLeg`).
    pub match_leg: u64,
    /// Brackets whose obs stream contains the match leg at all (`sawLeg`).
    pub saw_leg: u64,
    /// Baseline brackets that already carried a high field (`naturalHi`).
    pub natural_hi: u64,
    /// Branch stations: address -> (taken, not taken).
    pub legs: BTreeMap<u16, (u64, u64)>,
    /// `$0004` set stations: address -> events.
    pub sets: BTreeMap<u16, u64>,
    /// Exit hooks: (address, carry) -> brackets.
    pub exits: BTreeMap<(u16, u64), u64>,
    /// The dispatch field's values: value -> brackets.
    pub field: BTreeMap<u8, u64>,
}

/// Decode a station id the way the instrument spells it: a one-letter role tag
/// followed by the address minus `$0b000` (`B1A5` = `$0b1a5`). A key that does not
/// decode into this routine and its exit stub is an error, never a skipped entry:
/// a renamed key would otherwise drop a station's count without dropping the
/// total, leaving every sum it feeds looking right.
fn station_of(id: &str) -> Result<u16, String> {
    let bytes = id.as_bytes();
    if bytes.len() != 4 || !matches!(bytes[0], b'B' | b'C' | b'E') {
        return Err(format!(
            "station id {id:?}: expected a role letter plus 3 hex digits"
        ));
    }
    let low = u16::from_str_radix(&id[1..], 16).map_err(|e| format!("station id {id:?}: {e}"))?;
    let addr = 0x0b000 + low;
    if !(STUB_LO..=ARM_HI).contains(&addr) {
        return Err(format!(
            "station id {id:?} decoded to $0{addr:04x}, outside this routine"
        ));
    }
    Ok(addr)
}

fn hist(map: &Value) -> Result<BTreeMap<String, u64>, String> {
    let object = map
        .as_object()
        .ok_or_else(|| "a histogram in the pin is not an object".to_string())?;
    let mut out = BTreeMap::new();
    for (key, value) in object {
        let count = value
            .as_u64()
            .ok_or_else(|| format!("pin key {key:?} does not hold an integer count"))?;
        out.insert(key.clone(), count);
    }
    Ok(out)
}

/// Read the witness pin. Every key is decoded, so a key the reader does not
/// understand stops the audit instead of being left out of a total.
pub fn read_pin<P: AsRef<Path>>(path: P) -> Result<BTreeMap<usize, PinBand>, String> {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot read {path:?}: {e}"))?;
    let root: Value = serde_json::from_str(&text).map_err(|e| format!("{path:?}: {e}"))?;
    let bands = root
        .get("bands")
        .and_then(Value::as_object)
        .ok_or_else(|| format!("{path:?}: no object at `bands`"))?;
    let mut out: BTreeMap<usize, PinBand> = BTreeMap::new();
    for (key, body) in bands {
        let band: usize = key
            .parse()
            .map_err(|e| format!("{path:?}: band key {key:?} is not a number: {e}"))?;
        let number = |name: &str| -> Result<u64, String> {
            body.get(name)
                .and_then(Value::as_u64)
                .ok_or_else(|| format!("{path:?}: band {band} has no integer `{name}`"))
        };
        let histogram = |name: &str| -> Result<BTreeMap<String, u64>, String> {
            match body.get(name) {
                None => Err(format!("{path:?}: band {band} has no `{name}` histogram")),
                Some(value) => hist(value),
            }
        };
        let mut legs: BTreeMap<u16, (u64, u64)> = BTreeMap::new();
        for (raw, count) in histogram("legHist")? {
            let rest = raw
                .strip_prefix('k')
                .ok_or_else(|| format!("{path:?}: leg key {raw:?} lacks the `k` prefix"))?;
            if rest.len() != 5 || !rest.ends_with('0') && !rest.ends_with('1') {
                return Err(format!(
                    "{path:?}: leg key {raw:?}: expected `k` plus a station id plus 0/1"
                ));
            }
            let addr = station_of(&rest[..4]).map_err(|e| format!("{path:?}: {e}"))?;
            let slot = legs.entry(addr).or_insert((0, 0));
            if rest.ends_with('1') {
                slot.0 += count;
            } else {
                slot.1 += count;
            }
        }
        let mut exits: BTreeMap<(u16, u64), u64> = BTreeMap::new();
        for (raw, count) in histogram("exitHist")? {
            let rest = raw
                .strip_prefix('k')
                .ok_or_else(|| format!("{path:?}: exit key {raw:?} lacks the `k` prefix"))?;
            let (id, carry) = rest
                .split_once('/')
                .ok_or_else(|| format!("{path:?}: exit key {raw:?} lacks `/carry`"))?;
            let addr = station_of(id).map_err(|e| format!("{path:?}: {e}"))?;
            let carry: u64 = carry
                .parse()
                .map_err(|e| format!("{path:?}: exit key {raw:?} carry: {e}"))?;
            *exits.entry((addr, carry)).or_insert(0) += count;
        }
        let mut sets: BTreeMap<u16, u64> = BTreeMap::new();
        for (raw, count) in histogram("setHist")? {
            let hex = raw
                .strip_prefix("sph$")
                .ok_or_else(|| format!("{path:?}: set key {raw:?} is not `sph$..`"))?;
            let addr = u16::from_str_radix(hex, 16)
                .map_err(|e| format!("{path:?}: set key {raw:?}: {e}"))?;
            if !(STUB_LO..=ARM_HI).contains(&addr) {
                return Err(format!("{path:?}: set key {raw:?} is outside this routine"));
            }
            *sets.entry(addr).or_insert(0) += count;
        }
        let mut field: BTreeMap<u8, u64> = BTreeMap::new();
        for (raw, count) in histogram("aHist")? {
            let hex = raw
                .strip_prefix('a')
                .ok_or_else(|| format!("{path:?}: field key {raw:?} is not `a<hex>`"))?;
            let value = u8::from_str_radix(hex, 16)
                .map_err(|e| format!("{path:?}: field key {raw:?}: {e}"))?;
            *field.entry(value).or_insert(0) += count;
        }
        out.insert(
            band,
            PinBand {
                band,
                forced: number("bracketsIv")?,
                bit0: number("bit0")?,
                match_leg: number("matchLeg")?,
                saw_leg: number("sawLeg")?,
                natural_hi: number("naturalHi")?,
                legs,
                sets,
                exits,
                field,
            },
        );
    }
    if out.is_empty() {
        return Err(format!("{path:?}: the pin carries no bands"));
    }
    Ok(out)
}

/// The stations of one band whose counters demonstrably ran *inside the arm*.
///
/// This is the answer to a silent zero. A probe that was never placed, a probe
/// whose address is not a block entry, and an instruction that really never ran
/// all print `0`; the only reading that separates them is a station in the same
/// region reporting a non-zero count in the same run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArmWitness {
    /// Band read.
    pub band: usize,
    /// Arm-internal stations with a positive count, ascending.
    pub live: Vec<u16>,
    /// Total arm-internal counts behind [`ArmWitness::live`].
    pub counts: u64,
}

/// Collect the live arm-internal stations of one band: branch stations, `$0004`
/// set stations and exit hooks all count, because all three are the same hook
/// mechanism installed by the same call.
#[must_use]
pub fn arm_witness(band: &PinBand) -> ArmWitness {
    let mut live: Vec<u16> = Vec::new();
    let mut counts: u64 = 0;
    let mut note = |addr: u16, count: u64| {
        if (ARM_LO..=ARM_HI).contains(&addr) && count > 0 {
            live.push(addr);
            counts += count;
        }
    };
    for (addr, (taken, not_taken)) in &band.legs {
        note(*addr, taken + not_taken);
    }
    for (addr, count) in &band.sets {
        note(*addr, *count);
    }
    for ((addr, _), count) in &band.exits {
        note(*addr, *count);
    }
    live.sort_unstable();
    ArmWitness {
        band: band.band,
        live,
        counts,
    }
}

/// One way the register and its witness can disagree, or one way a zero loses the
/// support that makes it quotable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ZeroFinding {
    /// A band in the register has no band in the pin, so its row cannot be checked.
    BandMissing {
        /// Band.
        band: usize,
    },
    /// A row's field is not what the witness recomputed from the same recording.
    PinMismatch {
        /// Band.
        band: usize,
        /// Row field, named as the row names it.
        field: &'static str,
        /// What the row carries.
        cited: u64,
        /// What the pin recomputed.
        pin: u64,
    },
    /// A band reported no positive count at any arm-internal station, so its
    /// zeros cannot be told apart from a probe that was never live.
    NoArmHookRan {
        /// Band.
        band: usize,
    },
    /// The measured exits do not add up to the forced passages: some passage has
    /// no observed end, so "every passage left early" is not established.
    ExitAccountingGone {
        /// Band.
        band: usize,
        /// Sum over the exit hooks.
        observed: u64,
        /// Forced passages.
        forced: u64,
    },
    /// The branch that jumps over [`BIT0_STATION`] did not account for every
    /// passage that reached the set-bit arm, or fell through somewhere the row
    /// reports as zero.
    Bit0NotEntailed {
        /// Band.
        band: usize,
        /// That branch taken.
        taken: u64,
        /// ... and not taken: a fall-through reaches [`BIT0_STATION`].
        not_taken: u64,
        /// Passages the row says went deeper.
        deeper: u64,
    },
    /// A row claims one gate accounted for every forced passage, and the pin's
    /// count for that gate does not say so.
    MatchLegNotEntailed {
        /// Band.
        band: usize,
        /// First gate taken.
        taken: u64,
        /// First gate not taken: each of these went deeper.
        not_taken: u64,
        /// Forced passages.
        forced: u64,
    },
    /// The witness saw the match leg at all, which contradicts a row that says it
    /// was never even reached.
    MatchLegWasSeen {
        /// Band.
        band: usize,
        /// Brackets that reached the judgment.
        saw: u64,
    },
    /// The pinned instrument no longer refuses to start with an unhookable station,
    /// so the premise that a zero is not a mis-placed probe has to be re-read.
    DispatchGuardAbsent,
}

/// Compare the high-slot register with the witness pin, band by band, and re-check
/// the two entailments and the live-hook control. `guard` is
/// [`dispatch_guard_present`] applied to the pinned tool bytes.
#[must_use]
pub fn audit_highslot_zeros(
    rows: &[HighSlotProbe],
    pins: &BTreeMap<usize, PinBand>,
    guard: bool,
) -> Vec<ZeroFinding> {
    let mut findings = Vec::new();
    if !guard {
        findings.push(ZeroFinding::DispatchGuardAbsent);
    }
    for row in rows {
        let Some(band) = pins.get(&row.band) else {
            findings.push(ZeroFinding::BandMissing { band: row.band });
            continue;
        };
        let mut compare = |field: &'static str, cited: u64, pin: u64| {
            if cited != pin {
                findings.push(ZeroFinding::PinMismatch {
                    band: row.band,
                    field,
                    cited,
                    pin,
                });
            }
        };
        compare("forced", row.forced as u64, band.forced);
        compare("bit0_station_hits", row.bit0_station_hits as u64, band.bit0);
        compare("match_leg_hits", row.match_leg_hits as u64, band.match_leg);
        compare(
            "natural_high_brackets",
            row.natural_high_brackets as u64,
            band.natural_hi,
        );
        compare(
            "bit1_station_hits",
            row.bit1_station_hits as u64,
            band.sets.get(&BIT1_STATION).copied().unwrap_or(0),
        );
        compare(
            "exits_sec",
            row.exits_sec as u64,
            band.exits
                .get(&(EARLY_EXIT, 1))
                .copied()
                .unwrap_or_default(),
        );
        compare("goes_deeper", row.goes_deeper as u64, band.goes_deeper());
        for (value, count) in row.field_histogram {
            compare(
                "field_histogram",
                *count as u64,
                band.field.get(value).copied().unwrap_or(0),
            );
        }
        if band.field.len() != row.field_histogram.len() {
            compare(
                "field_histogram width",
                row.field_histogram.len() as u64,
                band.field.len() as u64,
            );
        }
        let witness = arm_witness(band);
        if witness.live.is_empty() {
            findings.push(ZeroFinding::NoArmHookRan { band: row.band });
        }
        let exits: u64 = band.exits.values().sum();
        if exits != band.forced {
            findings.push(ZeroFinding::ExitAccountingGone {
                band: row.band,
                observed: exits,
                forced: band.forced,
            });
        }
        let (taken, not_taken) = band.legs.get(&JUMPS_OVER_BIT0).copied().unwrap_or((0, 0));
        if not_taken != 0 || taken != band.goes_deeper() {
            findings.push(ZeroFinding::Bit0NotEntailed {
                band: row.band,
                taken,
                not_taken,
                deeper: band.goes_deeper(),
            });
        }
        if row.all_via_first_leg {
            let (gate_taken, gate_rest) = band.legs.get(&FIRST_GATE).copied().unwrap_or((0, 0));
            if gate_taken != band.forced || gate_rest != 0 {
                findings.push(ZeroFinding::MatchLegNotEntailed {
                    band: row.band,
                    taken: gate_taken,
                    not_taken: gate_rest,
                    forced: band.forced,
                });
            }
        }
        if band.saw_leg != 0 {
            findings.push(ZeroFinding::MatchLegWasSeen {
                band: row.band,
                saw: band.saw_leg,
            });
        }
    }
    findings
}

impl PinBand {
    /// Brackets that left through an exit other than the arm's early SEC exit,
    /// i.e. passages the recording shows going deeper into the arm. Computed from
    /// the exit hooks, never read back out of the row that claims it.
    #[must_use]
    pub fn goes_deeper(&self) -> u64 {
        self.exits
            .iter()
            .filter(|((addr, _), _)| *addr != EARLY_EXIT)
            .map(|(_, count)| count)
            .sum()
    }
}
