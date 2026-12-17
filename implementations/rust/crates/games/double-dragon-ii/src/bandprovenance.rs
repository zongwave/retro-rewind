//! Band provenance: the input tape standing under every zero this crate quotes.
//!
//! Three questions have to be answerable about a band before its zeros are quotable,
//! and until now none of them had a leg:
//!
//!   * **which bytes** — a channel file names the tape it was cut from and records a
//!     digest of it, but nothing checked that digest against the file on disk;
//!   * **what shape the band has** — how long it is, where it resets, and therefore
//!     how many boots a counter that counts from frame `0` must report;
//!   * **who wrote the value** — a recording is not only the machine: a tape may
//!     carry `pokes`, writes made *from outside* by whoever produced the recording,
//!     and a value planted that way is machine state with a different pedigree.
//!
//! The third one is why this module exists. The forensic line's P5b128 closed `$0379`
//! and `$0422` at bus level and reported that `tape_L06`'s `mode == 6` is **planted
//! by a poke at frame 2599** with no in-machine writer behind it: a band can look
//! like a natural regime and be an externally held one. Their own wording bar is
//! adopted here — zero executions means *no positive reading on this band*, never
//! *no writer exists*.
//!
//! What this crate then owes itself is the same question pointed inward: among the
//! cells this crate carries into a rule or a grid, is any of them written by a poke
//! on a band this crate quotes? The answer, computed rather than asserted, is yes —
//! `tape_advL4` and `tape_play_l12` poke zero page `$34`, which this crate carries as
//! [`crate::hitgate::ZP_MODE`] — and the leg therefore also asks whether the planted
//! value ever reaches one of this crate's own observed rows. It does not (the poked
//! value is `$01`, the live `$34` domain is `{00, 11}` and `{80}`), which is exactly
//! the kind of fact worth pinning because a re-record can break it.
//!
//! Not a rule: no phase, no state, nothing in [`crate::Game::tick`]. Evidence
//! plumbing, in the family of [`crate::prgimage`] and [`crate::golden_audit`].

use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::golden_audit::{repo_root, sha256_hex};

/// Band label → input tape, as the forensic line's own runner spells it
/// (`workshop/tools/p122_run_all.sh`). Their runs rows carry a `tape_sha` but no
/// path, so this table is the only place the two are tied together; `bossinj` is the
/// one band whose tape lives under `evidence/` rather than `tapes/`.
pub const TAPE_BY_BAND: &[(&str, &str)] = &[
    (
        "play1",
        "implementations/js/games/doubledragon_js/workshop/tapes/tape_play1.json",
    ),
    (
        "advL4",
        "implementations/js/games/doubledragon_js/workshop/tapes/tape_advL4.json",
    ),
    (
        "fuzz_long",
        "implementations/js/games/doubledragon_js/workshop/tapes/tape_fuzz_long.json",
    ),
    (
        "2p",
        "implementations/js/games/doubledragon_js/workshop/tapes/tape_2p.json",
    ),
    (
        "play_l12",
        "implementations/js/games/doubledragon_js/workshop/tapes/tape_play_l12.json",
    ),
    (
        "L06",
        "implementations/js/games/doubledragon_js/workshop/tapes/tape_L06.json",
    ),
    (
        "bossinj",
        "implementations/js/games/doubledragon_js/workshop/evidence/p5b113_tape_bossinj_s3.json",
    ),
];

/// Path of a band's input tape, with `DD2_TAPE_DIR` standing in for the directory so
/// a mutated copy can be audited. The knob replaces the `workshop/` prefix.
#[must_use]
pub fn tape_path(band: &str) -> PathBuf {
    let relative = TAPE_BY_BAND
        .iter()
        .find(|(name, _)| *name == band)
        .unwrap_or_else(|| panic!("no tape registered for band {band:?}"))
        .1;
    if let Ok(dir) = std::env::var("DD2_TAPE_DIR") {
        let file = Path::new(relative)
            .file_name()
            .unwrap_or_else(|| panic!("{relative}: no file name"));
        return Path::new(&dir).join(file);
    }
    repo_root().join(relative)
}

/// The seven bands' zero-argument helpers below exist for one reason: the golden
/// inventory ([`crate::golden_audit::CHANNELS`]) registers readers by helper name, so a
/// tape this crate opens is only auditable if a helper of that shape names it. The
/// digests these resolve to are pinned in `golden-manifest.sha256.txt` for the same
/// reason the channel files are: every zero this crate quotes about `$23`, about `M`,
/// about slot coverage, is a zero **on these bytes**, and a re-record moves it.
fn tape_helper(band: &str) -> PathBuf {
    tape_path(band)
}

/// `tape_play1.json` — the band behind this crate's play1 dispatch/gate/trace reads.
#[must_use]
pub fn default_tape_play1_path() -> PathBuf {
    tape_helper("play1")
}

/// `tape_advL4.json` — the band behind the advL4 dispatch and advtail reads.
#[must_use]
pub fn default_tape_advl4_path() -> PathBuf {
    tape_helper("advL4")
}

/// `tape_fuzz_long.json` — the fuzz band, the only one carrying no pokes and no resets.
#[must_use]
pub fn default_tape_fuzz_long_path() -> PathBuf {
    tape_helper("fuzz_long")
}

/// `tape_2p.json` — the two-player band, the source of the slot-1 theta readings.
#[must_use]
pub fn default_tape_2p_path() -> PathBuf {
    tape_helper("2p")
}

/// `tape_play_l12.json` — the 100k-frame band whose two resets fix the boot count.
#[must_use]
pub fn default_tape_play_l12_path() -> PathBuf {
    tape_helper("play_l12")
}

/// `tape_L06.json` — the band whose `mode == 6` regime is held by a poke at frame 2599.
#[must_use]
pub fn default_tape_l06_path() -> PathBuf {
    tape_helper("L06")
}

/// The boss-injection band. Its tape lives under `workshop/evidence/`, not `tapes/`.
#[must_use]
pub fn default_tape_bossinj_path() -> PathBuf {
    tape_helper("bossinj")
}

/// The producer's own reproduce recipe for the hit-gate live fixture, whose rows carry
/// a band label this crate reads (the `tape` field of a `hitgate_grid` live row).
pub const HITGATE_RECIPE_FILE: &str = "p5c9_hitgate_grid.md";
/// Override knob for that recipe, so a mutated copy can be audited.
pub const DD2_HITGATE_RECIPE_ENV: &str = "DD2_HITGATE_RECIPE";

/// Path of `evidence/p5c9_hitgate_grid.md`.
#[must_use]
pub fn default_hitgate_recipe_path() -> PathBuf {
    if let Ok(p) = std::env::var(DD2_HITGATE_RECIPE_ENV) {
        return PathBuf::from(p);
    }
    repo_root()
        .join("implementations/js/games/doubledragon_js/workshop/evidence")
        .join(HITGATE_RECIPE_FILE)
}

/// One line of that recipe: which tape a live-fixture band label came from, and how
/// many frames were replayed to produce it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecipeBinding {
    /// The label the fixture rows carry (`p12`). Derived, never typed: it is the
    /// collector's own rule — the `--json` basename with `hg_` and `.jsonl` removed.
    pub label: String,
    /// The tape that line replays, as this crate names bands (`play_l12`).
    pub band: String,
    /// `--frames`: how far into that tape the rows were cut from.
    pub frames: u64,
}

/// Parse the collection lines out of the producer's reproduce section.
///
/// Why this file rather than the producer's word: the live fixture's `tape` field is
/// **not** a tape name. `hitgate_grid.js` derives it from the input file's basename
/// (`tape: name` where `name` is the `--json` stem with `hg_`/`.jsonl` stripped), so
/// `p12` is whatever tape happened to be dumped into `hg_p12.jsonl`. The forensic line
/// answered "which one" in prose — `p12` = `play_l12` — but the answer its letter gave
/// (`play1` carries no pokes, `play_l12` carries eleven) does not discriminate: a band
/// with no plants is not the source of a label, it is merely consistent with it. The
/// recipe line is the authority, and it is landed bytes:
///
/// ```text
/// node tools/hitgate.js --tape tape_play_l12 --frames 13200 --win 0-13200 --json /tmp/p5c9/hg_p12.jsonl
/// ```
///
/// Re-parsing it at test time, instead of copying the answer into a constant, is what
/// makes the label a live claim: if a re-cut points `hg_p12.jsonl` at another tape, the
/// containment leg below follows the tape rather than silently quoting the old one.
#[must_use]
pub fn recipe_label_bindings<P: AsRef<Path>>(path: P) -> Vec<RecipeBinding> {
    let shown = path.as_ref().display().to_string();
    let text = std::fs::read_to_string(path.as_ref())
        .unwrap_or_else(|e| panic!("cannot read the hitgate recipe {shown}: {e}"));
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if !line.contains("tools/hitgate.js") || !line.contains("--tape") {
            continue;
        }
        let args: Vec<&str> = line.split_whitespace().collect();
        let want = |flag: &str| -> String {
            args.iter()
                .position(|a| *a == flag)
                .and_then(|i| args.get(i + 1))
                .copied()
                .unwrap_or_else(|| panic!("{shown}: a hitgate.js line lacks {flag}: {line}"))
                .to_string()
        };
        let tape = want("--tape");
        let frames: u64 = want("--frames")
            .parse()
            .unwrap_or_else(|e| panic!("{shown}: --frames is not a number in {line}: {e}"));
        let json = want("--json");
        let stem = json
            .rsplit('/')
            .next()
            .and_then(|b| b.strip_suffix(".jsonl"))
            .and_then(|b| b.strip_prefix("hg_"))
            .unwrap_or_else(|| {
                panic!("{shown}: --json {json} is not of the form .../hg_<label>.jsonl")
            });
        out.push(RecipeBinding {
            label: stem.to_string(),
            band: tape.strip_prefix("tape_").unwrap_or(&tape).to_string(),
            frames,
        });
    }
    assert!(
        !out.is_empty(),
        "{shown}: no `tools/hitgate.js --tape` collection line found — the reproduce          section moved, so this parser is reading a document that no longer states how          the live fixture was cut"
    );
    out
}

/// One external write from a tape's `pokes` array.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Poke {
    /// Frame the write was applied at, as the tape records it.
    pub frame: u64,
    /// `(address, value)` pairs of that frame's write.
    pub writes: Vec<(u16, u8)>,
}

/// An input tape: the button frames plus the two things a band's zeros depend on and
/// a `frames.length` does not show — external writes and resets.
#[derive(Clone, Debug)]
pub struct InputTape {
    /// sha256 of the whole file, computed here rather than quoted.
    pub digest: String,
    /// `frames.len()` — button frames recorded.
    pub frame_count: usize,
    /// `pokes`, in file order.
    pub pokes: Vec<Poke>,
    /// `resets`, in file order. A reset at frame `f` means the machine was booted
    /// again before frame `f` was replayed.
    pub resets: Vec<u64>,
    /// `softlockAt`, kept as data: its meaning is the producer's.
    pub softlock_at: Option<u64>,
}

/// Read one input tape. Strict about shape for the three fields this module reads
/// and deliberately silent about every other field a tape may carry.
#[must_use]
pub fn read_input_tape<P: AsRef<Path>>(path: P) -> InputTape {
    let path = path.as_ref();
    let shown = path.display().to_string();
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{shown}: cannot read: {e}"));
    let digest = sha256_hex(&bytes);
    let value: Value =
        serde_json::from_slice(&bytes).unwrap_or_else(|e| panic!("{shown}: bad json: {e}"));
    let frames = value["frames"]
        .as_array()
        .unwrap_or_else(|| panic!("{shown}: no frames array"));
    let mut pokes = Vec::new();
    for poke in value["pokes"]
        .as_array()
        .map(|a| a.iter())
        .unwrap_or_default()
    {
        let frame = poke["frame"]
            .as_u64()
            .unwrap_or_else(|| panic!("{shown}: poke without frame"));
        let Some(writes) = poke["writes"].as_array() else {
            panic!("{shown}: poke at frame {frame} has no writes array");
        };
        let mut pairs = Vec::new();
        for write in writes {
            let pair = write.as_array().unwrap_or_else(|| {
                panic!("{shown}: poke at frame {frame} has a write that is not [addr, value]")
            });
            assert_eq!(
                pair.len(),
                2,
                "{shown}: poke at frame {frame} has a {}-element write",
                pair.len()
            );
            let address = pair[0]
                .as_u64()
                .unwrap_or_else(|| panic!("{shown}: poke address"))
                as u32;
            assert!(
                address < 0x1_0000,
                "{shown}: poke address {address:#x} is not a 16-bit address"
            );
            let value_byte = pair[1]
                .as_u64()
                .unwrap_or_else(|| panic!("{shown}: poke value"))
                .try_into()
                .unwrap_or_else(|_| panic!("{shown}: poke value out of byte range"));
            pairs.push((address as u16, value_byte));
        }
        assert!(
            !pairs.is_empty(),
            "{shown}: poke at frame {frame} writes nothing"
        );
        pokes.push(Poke {
            frame,
            writes: pairs,
        });
    }
    let resets = value["resets"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|f| {
                    f.as_u64()
                        .unwrap_or_else(|| panic!("{shown}: bad reset frame"))
                })
                .collect()
        })
        .unwrap_or_default();
    InputTape {
        digest,
        frame_count: frames.len(),
        pokes,
        resets,
        softlock_at: value["softlockAt"].as_u64(),
    }
}

// ---------------------------------------------------------------------------
// The producer's own rows: what it counted, on which tape bytes
// ---------------------------------------------------------------------------

/// One row of a forensic sweep file (`evidence/p5b122_runs.json`,
/// `evidence/p5b126_runs.json`). Parsed rather than quoted because the three fields
/// below are the ones a boot count can be checked against, and the row's own
/// `tape_sha` is the only place the producer says which bytes it ran on.
#[derive(Clone, Debug)]
pub struct RunsRow {
    /// Row tag where the file carries one (`n_play1` / `w_play_l12`); the head-side
    /// sweep has one row per band and omits it.
    pub tag: Option<String>,
    /// Band label, indexing [`TAPE_BY_BAND`].
    pub band: String,
    /// Frame the run's *input* starts at. Not a statistical window: see the note on
    /// [`RunsRow::boots`] and P5c69.
    pub from: u64,
    /// Frames replayed after `from`.
    pub frames: u64,
    /// Boots the producer counted, as it counted them.
    pub boots: u64,
    /// `tape_sha` — the producer's digest of the tape, **truncated** and to a
    /// different length in each file (`p5b122` 16 hex, `p5b126` 8 hex).
    pub tape_sha: String,
}

/// Read the `rows` array of a sweep file.
#[must_use]
pub fn read_runs_rows<P: AsRef<Path>>(path: P) -> Vec<RunsRow> {
    let path = path.as_ref();
    let shown = path.display().to_string();
    let text =
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{shown}: cannot read: {e}"));
    let value: Value =
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{shown}: bad json: {e}"));
    let rows = value["rows"]
        .as_array()
        .unwrap_or_else(|| panic!("{shown}: no rows array"));
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let number = |key: &str| -> u64 {
            row[key]
                .as_u64()
                .unwrap_or_else(|| panic!("{shown}: row without numeric {key}"))
        };
        let tape_sha = row["tape_sha"].as_str().unwrap_or_default().to_string();
        assert!(
            tape_sha.len() >= 8 && tape_sha.len().is_multiple_of(2),
            "{shown}: tape_sha {tape_sha:?} is shorter than the 8 hex this crate will accept"
        );
        out.push(RunsRow {
            tag: row["tag"].as_str().map(str::to_string),
            band: row["band"].as_str().unwrap_or_default().to_string(),
            from: number("from"),
            frames: number("frames"),
            boots: number("boots"),
            tape_sha,
        });
    }
    assert!(!out.is_empty(), "{shown}: rows array is empty");
    out
}

// ---------------------------------------------------------------------------
// Which cells this crate carries, and therefore which pokes it has to care about
// ---------------------------------------------------------------------------

/// A cell range this crate reads, and where. Ranges, not points: every one of these
/// is indexed by slot, so a poke into any slot of the field is a poke into something
/// a rule of this crate reads.
pub const CARRYING_CELLS: &[(u16, u16, &str)] = &[
    (
        0x0034,
        0x0034,
        "hitgate::ZP_MODE (live entry-context byte 5)",
    ),
    (
        0x003C,
        0x0042,
        "golden_audit::SCAN_GATE_FIELD_BASE ($003C,x, seven slots)",
    ),
    (
        0x0043,
        0x0049,
        "mlayer::ROUTE_BASE ($43,x) / hitgate::ZP_ANIM",
    ),
    (
        0x00E0,
        0x00E1,
        "e0_channel (R-PAD-1's input bytes, named by contract)",
    ),
    (
        0x030F,
        0x0315,
        "mlayer::ANGLE_BASE ($030F,x; R-LOAD-1/R-FACE-1)",
    ),
    (
        0x0316,
        0x031C,
        "mlayer::DISTANCE_BASE ($0316,x; R-MOVE-1's d)",
    ),
];

/// What carries this address, if anything.
#[must_use]
pub fn carrying_rule(address: u16) -> Option<&'static str> {
    CARRYING_CELLS
        .iter()
        .find(|(lo, hi, _)| *lo <= address && address <= *hi)
        .map(|(_, _, what)| *what)
}

/// A tape's external writes collapsed to `(address, value) -> frames`.
#[must_use]
pub fn poke_census(tape: &InputTape) -> BTreeMap<(u16, u8), Vec<u64>> {
    let mut census: BTreeMap<(u16, u8), Vec<u64>> = BTreeMap::new();
    for poke in &tape.pokes {
        for (address, value) in &poke.writes {
            census
                .entry((*address, *value))
                .or_default()
                .push(poke.frame);
        }
    }
    census
}

// ---------------------------------------------------------------------------
// Findings
// ---------------------------------------------------------------------------

/// What provenance can go wrong for a quoted band.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProvenanceFinding {
    /// The tape on disk is not the bytes the row says it ran on.
    TapeDigestMismatch {
        /// Band label from the row.
        band: String,
        /// Digest as the producer recorded it (a prefix).
        recorded: String,
        /// Digest of the file this crate read.
        found: String,
    },
    /// The sweep replayed past the end of the tape it names.
    TapeTooShort {
        /// Band label.
        band: String,
        /// Frames the tape holds.
        frame_count: u64,
        /// `from + frames` the row claims to have replayed.
        prefix_end: u64,
    },
    /// The producer's boot count is not `1 + resets inside its own counted prefix`.
    BootsLawViolated {
        /// Band label.
        band: String,
        /// Row tag, where the file carries one.
        tag: Option<String>,
        /// `from + frames`.
        prefix_end: u64,
        /// What the row reported.
        recorded: u64,
        /// What the tape's reset list predicts.
        predicted: u64,
    },
    /// An external write landed on a cell this crate reads. This is a **label, not a
    /// contradiction**: the machine really held that value. It is reported because the
    /// provenance of the value is no longer the machine's, and a quote that says
    /// "the game reached this state" has to know.
    PokeOnCarriedCell {
        /// Band label.
        band: String,
        /// Frame the poke was applied at.
        frame: u64,
        /// Cell written.
        address: u16,
        /// Value planted.
        value: u8,
        /// What reads that cell here.
        rule: &'static str,
    },
}

impl std::fmt::Display for ProvenanceFinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TapeDigestMismatch {
                band,
                recorded,
                found,
            } => write!(
                f,
                "band {band}: producer recorded tape_sha {recorded}, the file on disk digests to {found}"
            ),
            Self::TapeTooShort {
                band,
                frame_count,
                prefix_end,
            } => write!(
                f,
                "band {band}: row replays to frame {prefix_end} but the tape holds {frame_count} frames"
            ),
            Self::BootsLawViolated {
                band,
                tag,
                prefix_end,
                recorded,
                predicted,
            } => write!(
                f,
                "band {band}{}: boots {recorded} but the tape's resets before frame {prefix_end} predict {predicted}",
                tag.as_ref().map(|t| format!(" row {t}")).unwrap_or_default()
            ),
            Self::PokeOnCarriedCell {
                band,
                frame,
                address,
                value,
                rule,
            } => write!(
                f,
                "band {band}: frame {frame} poke wrote ${address:04x}={value:02x}, which {rule} reads",
            ),
        }
    }
}

/// Boots a counter that starts at frame `0` must report for a run ending at
/// `prefix_end`: the boot the run itself performs, plus every reset the tape records
/// strictly before that frame.
#[must_use]
pub fn boots_predicted(tape: &InputTape, prefix_end: u64) -> u64 {
    1 + u64::try_from(tape.resets.iter().filter(|f| **f < prefix_end).count()).unwrap_or(u64::MAX)
}

/// Check one sweep row against the tape it names.
#[must_use]
pub fn audit_row(row: &RunsRow, tape: &InputTape) -> Vec<ProvenanceFinding> {
    let mut findings = Vec::new();
    if !tape.digest.starts_with(&row.tape_sha) {
        findings.push(ProvenanceFinding::TapeDigestMismatch {
            band: row.band.clone(),
            recorded: row.tape_sha.clone(),
            found: tape.digest.clone(),
        });
    }
    let prefix_end = row.from + row.frames;
    if prefix_end > u64::try_from(tape.frame_count).unwrap_or(u64::MAX) {
        findings.push(ProvenanceFinding::TapeTooShort {
            band: row.band.clone(),
            frame_count: u64::try_from(tape.frame_count).unwrap_or(u64::MAX),
            prefix_end,
        });
    }
    let predicted = boots_predicted(tape, prefix_end);
    if predicted != row.boots {
        findings.push(ProvenanceFinding::BootsLawViolated {
            band: row.band.clone(),
            tag: row.tag.clone(),
            prefix_end,
            recorded: row.boots,
            predicted,
        });
    }
    findings
}

/// Check a channel's declared `srcSha` (a full digest, unlike a sweep row's prefix)
/// against the tape file.
#[must_use]
pub fn audit_channel_source(
    band: &str,
    declared_src_sha: &str,
    tape: &InputTape,
) -> Vec<ProvenanceFinding> {
    assert!(
        declared_src_sha.len() == 64,
        "band {band}: a channel srcSha is 64 hex, this one is {}",
        declared_src_sha.len()
    );
    (declared_src_sha != tape.digest)
        .then(|| ProvenanceFinding::TapeDigestMismatch {
            band: band.to_string(),
            recorded: declared_src_sha.to_string(),
            found: tape.digest.clone(),
        })
        .into_iter()
        .collect()
}

/// Report every poke that lands on a cell this crate reads.
#[must_use]
pub fn audit_pokes(band: &str, tape: &InputTape) -> Vec<ProvenanceFinding> {
    let mut findings = Vec::new();
    for poke in &tape.pokes {
        for (address, value) in &poke.writes {
            if let Some(rule) = carrying_rule(*address) {
                findings.push(ProvenanceFinding::PokeOnCarriedCell {
                    band: band.to_string(),
                    frame: poke.frame,
                    address: *address,
                    value: *value,
                    rule,
                });
            }
        }
    }
    findings
}
