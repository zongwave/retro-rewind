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
//! A fourth assumption sits under the single-boot half of this module and was implicit
//! until P5c74: a declared frame count is read as a **prefix** from frame `0`. The
//! forensic line's own tool family keeps tripping over the other shape — their P5b127
//! reported that `--from` moved only the observation window while the hooks kept
//! counting from frame `0` (`tools/p126_head_side_attrib.js:145`, their wording: that
//! column is a prefix band `[0, from+frames)`, not this stretch only), and their P5b133
//! now separates files whose window is knowable from 59 whose window is not. Read the
//! other way — a real `[start, start+n)` window — the same reset can sit inside the
//! rows that were replayed and outside the prefix handed to the leg, which is the one
//! mistake that would make a straddling count look single-boot. So a channel that
//! declares where its rows start, or whose first row is not frame `0`, is refused.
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

// ---------------------------------------------------------------------------
// The boot axis: no count this crate quotes may straddle a re-boot
// ---------------------------------------------------------------------------

/// Two distortions the forensic line's P5b131 reported live in the *instrument*
/// rather than in the machine, and both are keyed on how many times one process booted
/// the same CPU:
///
///   * a wrapper left on `cpu.compiled[ph]` for a cell no idiom shell owns is not
///     rebuilt by the next boot, so a process that boots `k` times counts each arrival
///     `k` times — their own fingerprint is `+14243` on `L06`, `+115` on `bossinj`,
///     `+26556` on `play_l12` and `+0` on the bands that never reset;
///   * a wrapper on a cell an idiom shell *does* own is thrown away when the next boot
///     installs its fresh shell, so the same window silently loses counts at each
///     reset instead.
///
/// [`crate::idiomshell::Skew`] names both directions. Neither needs a leg of its own,
/// because both are unreachable for a window that never crosses a reset — and a reset
/// is written down in the tape, not in the instrument. So the leg below asks one
/// question of every channel this crate quotes counts from: **is there a reset inside
/// the frames it covered?** The window is read from the channel's own bytes and the
/// reset list from the tape's, so keeping the answer green cannot be done by editing a
/// number in this file.
///
/// The two sweep files (`p5b122_runs.json`, `p5b126_runs.json`) are deliberately *not*
/// in [`CITED_CHANNELS`]: their multi-boot rows are the evidence the skew table is made
/// of, so they are audited the other way round — [`audit_row`] pins their reported boot
/// count to the tape's reset list instead of forcing them into one boot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Window {
    /// A key of the file's `meta` line holding how many frames from frame `0` were
    /// replayed. The producers spell this differently by generation (`frames`,
    /// `budget`, `framesRun`, `srcFrames`) and the loop is always a prefix
    /// (`for (; frame < budget; frame++)` in `p96_dispatch_stream.js:157`), so the key
    /// name is registered per file rather than guessed at.
    Meta(&'static str),
    /// One row per frame: the window is the last row's `f` plus one, read from the file.
    FrameRows,
    /// The file declares no window because it is not a per-frame stream at all (a
    /// station roster). Admissible only while the band's tape records no reset
    /// anywhere: with none to straddle, the window does not have to be known.
    NotNeeded,
}

/// One channel file whose counts this crate quotes, and the band whose tape it was cut
/// from. Both fields are cross-checked against the file: the band against its own
/// `tape` field, so a registry row cannot quietly outlive the bytes it describes.
#[derive(Clone, Copy, Debug)]
pub struct CitedChannel {
    /// File name.
    pub file: &'static str,
    /// Band label, indexing [`TAPE_BY_BAND`].
    pub band: &'static str,
    /// How the file declares the frames it covered.
    pub window: Window,
    /// `true` when the file lives under `workshop/tapes/` instead of `evidence/`.
    pub under_tapes: bool,
}

/// Every pinned channel whose numbers appear in this crate's claims. Written as a
/// registry so the leg extends by registration: a new channel quoted without a row
/// here is not covered, and a row whose file no longer says what it says goes red.
pub const CITED_CHANNELS: &[CitedChannel] = &[
    // Theta-binding streams: K/T rows with the load station in front of them.
    CitedChannel {
        file: "p89_theta_bind_tape_advL4.jsonl",
        band: "advL4",
        window: Window::Meta("frames"),
        under_tapes: false,
    },
    CitedChannel {
        file: "p89_theta_bind_tape_play_l12.jsonl",
        band: "play_l12",
        window: Window::Meta("frames"),
        under_tapes: false,
    },
    CitedChannel {
        file: "p89_theta_bind_tape_2p.jsonl",
        band: "2p",
        window: Window::Meta("frames"),
        under_tapes: false,
    },
    // The dispatch-decision channel and the distance-write channel it joins to.
    CitedChannel {
        file: "p96_dispatch_channel_tape_advL4.jsonl",
        band: "advL4",
        window: Window::Meta("budget"),
        under_tapes: false,
    },
    CitedChannel {
        file: "p96_dispatch_channel_tape_fuzz_long.jsonl",
        band: "fuzz_long",
        window: Window::Meta("budget"),
        under_tapes: false,
    },
    CitedChannel {
        file: "p96_dispatch_channel_tape_play1.jsonl",
        band: "play1",
        window: Window::Meta("budget"),
        under_tapes: false,
    },
    CitedChannel {
        file: "p98_dist7_rp_channel_tape_advL4.jsonl",
        band: "advL4",
        window: Window::Meta("budget"),
        under_tapes: false,
    },
    CitedChannel {
        file: "p98_dist7_rp_channel_tape_fuzz_long.jsonl",
        band: "fuzz_long",
        window: Window::Meta("budget"),
        under_tapes: false,
    },
    CitedChannel {
        file: "p98_dist7_rp_channel_tape_play1.jsonl",
        band: "play1",
        window: Window::Meta("budget"),
        under_tapes: false,
    },
    // Zero-page write/read channels and the two identity rosters cut from them.
    CitedChannel {
        file: "p101_bf_channel_tape_advL4.jsonl",
        band: "advL4",
        window: Window::Meta("framesRun"),
        under_tapes: false,
    },
    CitedChannel {
        file: "p101_bf_channel_tape_fuzz_long.jsonl",
        band: "fuzz_long",
        window: Window::Meta("framesRun"),
        under_tapes: false,
    },
    CitedChannel {
        file: "p101_bf_channel_tape_play1.jsonl",
        band: "play1",
        window: Window::Meta("framesRun"),
        under_tapes: false,
    },
    CitedChannel {
        file: "p104_bf_read_channel_tape_advL4.jsonl",
        band: "advL4",
        window: Window::Meta("srcFrames"),
        under_tapes: false,
    },
    CitedChannel {
        file: "p104_bf_read_channel_tape_fuzz_long.jsonl",
        band: "fuzz_long",
        window: Window::Meta("srcFrames"),
        under_tapes: false,
    },
    CitedChannel {
        file: "p104_bf_read_channel_tape_play1.jsonl",
        band: "play1",
        window: Window::Meta("srcFrames"),
        under_tapes: false,
    },
    CitedChannel {
        file: "p106_c1_identity_tape_advL4.jsonl",
        band: "advL4",
        window: Window::Meta("srcFrames"),
        under_tapes: false,
    },
    CitedChannel {
        file: "p106_c1_identity_tape_fuzz_long.jsonl",
        band: "fuzz_long",
        window: Window::Meta("srcFrames"),
        under_tapes: false,
    },
    CitedChannel {
        file: "p106_c1_identity_tape_play1.jsonl",
        band: "play1",
        window: Window::Meta("srcFrames"),
        under_tapes: false,
    },
    // Station rosters: no per-frame rows, admitted on the strength of their tapes
    // carrying no reset at all.
    CitedChannel {
        file: "p107_cmpbr_channel_tape_advL4.jsonl",
        band: "advL4",
        window: Window::NotNeeded,
        under_tapes: false,
    },
    CitedChannel {
        file: "p107_cmpbr_channel_tape_fuzz_long.jsonl",
        band: "fuzz_long",
        window: Window::NotNeeded,
        under_tapes: false,
    },
    CitedChannel {
        file: "p107_cmpbr_channel_tape_play1.jsonl",
        band: "play1",
        window: Window::NotNeeded,
        under_tapes: false,
    },
    // The $E0 pad channel and the six frame-row trace goldens.
    CitedChannel {
        file: "p111_e0_channel_tape_advL4.jsonl",
        band: "advL4",
        window: Window::Meta("frames"),
        under_tapes: false,
    },
    CitedChannel {
        file: "p111_e0_channel_tape_fuzz_long.jsonl",
        band: "fuzz_long",
        window: Window::Meta("frames"),
        under_tapes: false,
    },
    CitedChannel {
        file: "p111_e0_channel_tape_play1.jsonl",
        band: "play1",
        window: Window::Meta("frames"),
        under_tapes: false,
    },
    CitedChannel {
        file: "trace_play1.jsonl",
        band: "play1",
        window: Window::FrameRows,
        under_tapes: true,
    },
    CitedChannel {
        file: "trace_play1_v2.jsonl",
        band: "play1",
        window: Window::FrameRows,
        under_tapes: true,
    },
    CitedChannel {
        file: "trace_play1_v3.jsonl",
        band: "play1",
        window: Window::FrameRows,
        under_tapes: true,
    },
    CitedChannel {
        file: "trace_play1_v4.jsonl",
        band: "play1",
        window: Window::FrameRows,
        under_tapes: true,
    },
    CitedChannel {
        file: "trace_play1_v5.jsonl",
        band: "play1",
        window: Window::FrameRows,
        under_tapes: true,
    },
    CitedChannel {
        file: "trace_play1_v6.jsonl",
        band: "play1",
        window: Window::FrameRows,
        under_tapes: true,
    },
];

/// Where the boot leg refused a channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BootFinding {
    /// The channel file could not be opened or its first/last line is not json.
    SourceUnreadable {
        /// File name.
        file: String,
        /// What went wrong.
        reason: String,
    },
    /// The file's `meta` names a different tape than the registry's band, so the row
    /// and the bytes disagree about which band the count came from.
    TapeFieldMismatch {
        /// File name.
        file: String,
        /// Registry band.
        band: String,
        /// `tape` field inside the file.
        declared: String,
        /// Tape name the registry band resolves to.
        expected: String,
    },
    /// The band's tape does reset somewhere and the file declares no window, so the
    /// leg cannot say the count sits inside one boot.
    WindowUnknowable {
        /// File name.
        file: String,
        /// Band label.
        band: String,
        /// First reset the tape records.
        first_reset: u64,
    },
    /// The declared window runs past the end of the tape it names.
    WindowBeyondTape {
        /// File name.
        file: String,
        /// Band label.
        band: String,
        /// End frame of the declared prefix.
        prefix_end: u64,
        /// Frames the tape holds.
        frame_count: u64,
    },
    /// A reset falls inside the declared window: a compiled-table hook in that run can
    /// be stacked or discarded from that frame on, so the count is not single-boot.
    ResetInsideWindow {
        /// File name.
        file: String,
        /// Band label.
        band: String,
        /// End frame of the declared prefix.
        prefix_end: u64,
        /// The reset that fell inside.
        reset_frame: u64,
    },
    /// The registry reads a declared frame count as a prefix from frame `0`, but the file
    /// says its rows start somewhere else. A true `[start, start+n)` window moves every
    /// verdict above: a reset can sit inside the rows that were really replayed and
    /// outside the prefix this leg was handed.
    WindowNotAPrefix {
        /// File name.
        file: String,
        /// Key (or row field) that carried the start frame.
        key: &'static str,
        /// Frame the file says its rows start at.
        start: u64,
        /// Frame count declared with it, i.e. the prefix end the leg was given.
        declared: u64,
    },
}

impl std::fmt::Display for BootFinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SourceUnreadable { file, reason } => {
                write!(f, "{file}: cannot read the window out of it: {reason}")
            }
            Self::TapeFieldMismatch {
                file,
                band,
                declared,
                expected,
            } => write!(
                f,
                "{file}: registry band {band} resolves to tape {expected}, the file's own `tape` field says {declared}"
            ),
            Self::WindowUnknowable {
                file,
                band,
                first_reset,
            } => write!(
                f,
                "{file}: band {band} resets at frame {first_reset} and the file declares no window,                  so this count cannot be called single-boot"
            ),
            Self::WindowBeyondTape {
                file,
                band,
                prefix_end,
                frame_count,
            } => write!(
                f,
                "{file}: window runs to frame {prefix_end}, tape {band} only holds {frame_count} frames"
            ),
            Self::ResetInsideWindow {
                file,
                band,
                prefix_end,
                reset_frame,
            } => write!(
                f,
                "{file}: band {band} resets at frame {reset_frame}, inside the window ending at {prefix_end}                  — every compiled-table count in that run is stacked or lost from there on"
            ),
            Self::WindowNotAPrefix {
                file,
                key,
                start,
                declared,
            } => write!(
                f,
                "{file}: rows start at frame {start} (`{key}`) beside a count of {declared}, so the covered range is [{start}, {}) and not a prefix from frame 0 — every reset verdict above would be aimed at the wrong frames",
                start + declared
            ),
        }
    }
}

/// The pure half: given what a file declares and what its tape records, does the count
/// sit inside one boot? Kept free of paths and `io` so the teeth can be aimed at each
/// condition without writing a file.
#[must_use]
pub fn audit_prefix_against_tape(
    file: &str,
    band: &str,
    prefix_end: Option<u64>,
    tape: &InputTape,
) -> Vec<BootFinding> {
    let mut out = Vec::new();
    let frame_count = u64::try_from(tape.frame_count).unwrap_or(u64::MAX);
    let first_reset = tape.resets.first().copied();
    let Some(prefix_end) = prefix_end else {
        if let Some(reset) = first_reset {
            out.push(BootFinding::WindowUnknowable {
                file: file.to_string(),
                band: band.to_string(),
                first_reset: reset,
            });
        }
        return out;
    };
    if prefix_end > frame_count {
        out.push(BootFinding::WindowBeyondTape {
            file: file.to_string(),
            band: band.to_string(),
            prefix_end,
            frame_count,
        });
    }
    if let Some(reset) = first_reset {
        if reset < prefix_end {
            out.push(BootFinding::ResetInsideWindow {
                file: file.to_string(),
                band: band.to_string(),
                prefix_end,
                reset_frame: reset,
            });
        }
    }
    out
}

/// Directory a channel file lives in. `DD2_TAPE_DIR`, the knob [`tape_path`] already
/// honours, is a **flat stand-in directory of file names**, and this follows the same
/// convention so a mutated channel and a mutated tape can be audited from one copy:
/// the pinned tree keeps the two directories apart, the stand-in need not, because no
/// channel and no tape share a name.
fn channel_dir(under_tapes: bool) -> PathBuf {
    if let Ok(dir) = std::env::var("DD2_TAPE_DIR") {
        let _ = under_tapes;
        return PathBuf::from(dir);
    }
    repo_root().join(if under_tapes {
        "implementations/js/games/doubledragon_js/workshop/tapes"
    } else {
        "implementations/js/games/doubledragon_js/workshop/evidence"
    })
}

/// What one channel's own bytes claim about the frames they covered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowClaim {
    /// Frame one past the last frame covered, as the file declares it.
    pub prefix_end: u64,
    /// Frame the file says its rows *start* at, under the key that said it. `None` when
    /// the file declares no start, which is every file in the registry today.
    pub start: Option<(&'static str, u64)>,
}

/// The keys a producer uses to say "the rows start here, not at frame `0`". Registered
/// rather than guessed at, in this order, for the same reason [`Window::Meta`] registers
/// one window key per file: the producers do not agree on a spelling.
pub const WINDOW_START_KEYS: &[&str] =
    &["from", "f0", "start", "startFrame", "offset", "skipFrames"];

/// The frame a `meta` line claims its rows start at, when it claims one.
///
/// Only an integer counts as a start. `p111_e0_channel_tape_*.jsonl` carries a `from`
/// holding a *file name* (`"A.tape_play1.jsonl"` — the channel its rows were joined
/// from), which is a provenance label, not an offset; refusing it would be the leg
/// inventing a problem the bytes do not have.
#[must_use]
pub fn declared_window_start(meta: &Value) -> Option<(&'static str, u64)> {
    WINDOW_START_KEYS
        .iter()
        .find_map(|key| meta.get(*key).and_then(Value::as_u64).map(|v| (*key, v)))
}

/// Where a channel file lives, resolved through [`channel_dir`] and its stand-in knob.
#[must_use]
pub fn cited_channel_path(cited: &CitedChannel) -> PathBuf {
    channel_dir(cited.under_tapes).join(cited.file)
}

/// The window one channel declares, read out of the file itself: the frame count for a
/// `meta`-counted channel, the row span for a frame-row stream, and nothing at all for a
/// roster. The start half of the claim is the part P5c74 added: a count is only a prefix
/// if the file does not say where its rows begin, and a row stream is only a prefix if
/// its first row is frame `0`.
pub fn cited_window(cited: &CitedChannel) -> Result<Option<WindowClaim>, String> {
    let path = cited_channel_path(cited);
    let text =
        std::fs::read_to_string(&path).map_err(|e| format!("{}: cannot read: {e}", cited.file))?;
    let of = |reason: &str| format!("{}: {reason}", cited.file);
    match cited.window {
        Window::NotNeeded => Ok(None),
        Window::Meta(key) => {
            let line = text.lines().next().ok_or_else(|| of("empty file"))?;
            let meta: Value = serde_json::from_str(line)
                .map_err(|e| of(&format!("first line is not json: {e}")))?;
            let prefix_end = meta
                .get(key)
                .and_then(Value::as_u64)
                .ok_or_else(|| of(&format!("meta has no integer `{key}`")))?;
            Ok(Some(WindowClaim {
                prefix_end,
                start: declared_window_start(&meta),
            }))
        }
        Window::FrameRows => {
            let head_line = text
                .lines()
                .find(|l| !l.trim().is_empty())
                .ok_or_else(|| of("no rows"))?;
            let tail_line = text
                .lines()
                .rev()
                .find(|l| !l.trim().is_empty())
                .ok_or_else(|| of("no rows"))?;
            let head: Value = serde_json::from_str(head_line)
                .map_err(|e| of(&format!("first line is not json: {e}")))?;
            let tail: Value = serde_json::from_str(tail_line)
                .map_err(|e| of(&format!("last line is not json: {e}")))?;
            let first_f = head
                .get("f")
                .and_then(Value::as_u64)
                .ok_or_else(|| of("first row has no `f`"))?;
            let last_f = tail
                .get("f")
                .and_then(Value::as_u64)
                .ok_or_else(|| of("last row has no `f`"))?;
            Ok(Some(WindowClaim {
                prefix_end: last_f + 1,
                start: Some(("f", first_f)),
            }))
        }
    }
}

/// The pure half of the prefix assumption: does this claim actually describe a run that
/// began at frame `0`? A declared start of exactly `0` says so out loud and is admitted.
#[must_use]
pub fn prefix_claim_finding(cited: &CitedChannel, claim: &WindowClaim) -> Option<BootFinding> {
    let (key, start) = claim.start?;
    (start != 0).then(|| BootFinding::WindowNotAPrefix {
        file: cited.file.to_string(),
        key,
        start,
        declared: claim.prefix_end,
    })
}

/// The tape name a channel's own `meta` declares, when it declares one.
fn channel_declared_tape(cited: &CitedChannel) -> Result<Option<String>, String> {
    if cited.under_tapes {
        // The trace goldens have no meta line: their band is the registry's word.
        return Ok(None);
    }
    let path = channel_dir(false).join(cited.file);
    let text =
        std::fs::read_to_string(&path).map_err(|e| format!("{}: cannot read: {e}", cited.file))?;
    let line = text
        .lines()
        .next()
        .ok_or_else(|| format!("{}: empty file", cited.file))?;
    let meta: Value = serde_json::from_str(line)
        .map_err(|e| format!("{}: first line is not json: {e}", cited.file))?;
    Ok(meta
        .get("tape")
        .and_then(Value::as_str)
        .map(std::string::ToString::to_string))
}

/// Tape name a band resolves to, as the channel files spell it (`tape_play1`).
fn tape_name(band: &str) -> String {
    let relative = TAPE_BY_BAND
        .iter()
        .find(|(name, _)| *name == band)
        .unwrap_or_else(|| panic!("no tape registered for band {band:?}"))
        .1;
    Path::new(relative)
        .file_stem()
        .unwrap_or_else(|| panic!("{relative}: no stem"))
        .to_string_lossy()
        .into_owned()
}

/// Walk [`CITED_CHANNELS`]: one tape read per band, one finding per refusal. An empty
/// vector is the statement that every count this crate quotes from a channel was taken
/// inside a single boot, which is what keeps [`crate::idiomshell::Skew::StackOvercount`]
/// and the shell-rebuild half of [`crate::idiomshell::Skew::ShellUndercount`] out of
/// reach of this crate's numbers.
#[must_use]
pub fn audit_cited_channels() -> Vec<BootFinding> {
    let mut out = Vec::new();
    let mut tapes: BTreeMap<&'static str, InputTape> = BTreeMap::new();
    for cited in CITED_CHANNELS {
        if !TAPE_BY_BAND.iter().any(|(name, _)| *name == cited.band) {
            panic!(
                "{}: band {:?} is not registered in TAPE_BY_BAND",
                cited.file, cited.band
            );
        }
        let tape = tapes
            .entry(cited.band)
            .or_insert_with(|| read_input_tape(tape_path(cited.band)));
        if let Ok(Some(declared)) = channel_declared_tape(cited) {
            let expected = tape_name(cited.band);
            if declared != expected {
                out.push(BootFinding::TapeFieldMismatch {
                    file: cited.file.to_string(),
                    band: cited.band.to_string(),
                    declared,
                    expected,
                });
                continue;
            }
        }
        match cited_window(cited) {
            Ok(claim) => {
                if let Some(claim) = claim {
                    if let Some(finding) = prefix_claim_finding(cited, &claim) {
                        // A window that is not a prefix makes the reset verdicts below
                        // meaningless, so the walk reports that and stops for this file.
                        out.push(finding);
                        continue;
                    }
                    out.extend(audit_prefix_against_tape(
                        cited.file,
                        cited.band,
                        Some(claim.prefix_end),
                        tape,
                    ));
                } else {
                    out.extend(audit_prefix_against_tape(
                        cited.file, cited.band, None, tape,
                    ));
                }
            }
            Err(reason) => out.push(BootFinding::SourceUnreadable {
                file: cited.file.to_string(),
                reason,
            }),
        }
    }
    out
}
