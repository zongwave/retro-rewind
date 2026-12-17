//! P5c62 — a station count is only as good as the place the probe sat.
//!
//! The forensic line's P5b122 measured a bypass inside the machine this crate's
//! evidence is produced by: the idiom layer installs a *shell* at every routine's
//! entry cell, and that shell's own loop calls the **original** compiled function
//! when control comes back to the entry cell —
//!
//! ```text
//! if(ph===entry){ if(gen===null) gen=genGetter(); gen(c); continue; }
//! ```
//!
//! so a probe wrapped around `cpu.compiled[entry]` sees an entry from outside but
//! is walked past on a re-entry from inside. Nothing is reported when the probe is
//! skipped: a bypassed probe and a never-executed instruction print the same zero,
//! and — unlike the block-entry trap in P5c61 — the probe here *is* installed and
//! does fire, just less often than the station ran.
//!
//! What this module decides, from landed bytes only: for the station addresses
//! whose counts this crate quotes, **is that cell an idiom entry cell** (the
//! bypass-prone shape) or not — and which layer the count was taken at, because
//! the hole is in the dispatch layer: a count of the same cell taken on the bus
//! (the way the `p104`/`p107` streams document producing themselves) still sees
//! every execution, since the bypass only chooses *which function object* runs the
//! entry instruction, never whether the instruction runs. The entry set is read from the idiom modules that
//! declare it; the bypass itself is re-read from the engine's own text each run, so
//! deleting the guard re-pins these files loudly instead of quietly invalidating a
//! count.
//!
//! It also decides where the goldens this crate diffs against were tapped: the
//! hook sites of `workshop/tools/domain_trace.js` — the instrument that wrote the
//! `mev`/`rd` keys of `trace_play1*.jsonl` — are re-read from that tool's bytes and
//! each cell is asked the same question. The answer for nine of its ten cells is
//! "a shell sits here", which is why [`CITED_STATIONS`] exists: the K/T/rd counts
//! in those goldens are counts of *externally dispatched* arrivals.
//!
//! What it does not decide: whether a given routine *does* re-enter its entry. That
//! is a control-flow question about the ROM, and a static span scan is not enough
//! here — P5b122 reports 205 of 633 passages of `script_state_switch_8318` coming
//! back to the entry cell while no branch or jump to that entry appears inside its
//! declared span. So entry-cell stations stay labelled **prone**, not "wrong by N":
//! a prone station's count may be cited as a lower bound on executions until a
//! producer supplies a non-hook witness for it.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

/// Repository root, then the idiom layer that declares the entry cells.
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(5)
        .expect("crate sits five levels under the repository root")
        .to_path_buf()
}

/// The idiom modules that declare routine entry cells. `index.js` is a registry of
/// these and `shell.js` holds the shell factory, so neither declares entries.
pub const IDIOM_MODULES: &[&str] = &[
    "attract.js",
    "attrstream.js",
    "banking.js",
    "camera.js",
    "cmdstream.js",
    "conditions.js",
    "entities.js",
    "hudstream.js",
    "input.js",
    "interrupts.js",
    "math.js",
    "ppu.js",
    "recordbuf.js",
    "scenemode.js",
    "scriptcmd.js",
    "sprites.js",
    "statesvc.js",
    "tables.js",
    "timing.js",
];

/// Override knob for the directory holding the modules (used by the battery).
pub const IDIOM_DIR_ENV: &str = "DD2_IDIOM_DIR";
/// Override knob for the shell factory text.
pub const IDIOM_SHELL_ENV: &str = "DD2_IDIOM_SHELL";
/// Override knob for the machine that installs the shells.
pub const IDIOM_MACHINE_ENV: &str = "DD2_IDIOM_MACHINE";

fn overridden(env: &str, path: PathBuf) -> PathBuf {
    match std::env::var(env) {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => path,
    }
}

/// Path of one idiom module. Kept private and wrapped by one zero-argument
/// helper per file, because the channel census accepts a reader only if the
/// inventory can name a helper that actually exists in the sources.
fn module_path(name: &str) -> PathBuf {
    let dir = overridden(
        IDIOM_DIR_ENV,
        repo_root().join("implementations/js/games/doubledragon_js/idiom"),
    );
    dir.join(name)
}

/// Path of `attract.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn attract_path() -> PathBuf {
    module_path("attract.js")
}
/// Path of `attrstream.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn attrstream_path() -> PathBuf {
    module_path("attrstream.js")
}
/// Path of `banking.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn banking_path() -> PathBuf {
    module_path("banking.js")
}
/// Path of `camera.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn camera_path() -> PathBuf {
    module_path("camera.js")
}
/// Path of `cmdstream.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn cmdstream_path() -> PathBuf {
    module_path("cmdstream.js")
}
/// Path of `conditions.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn conditions_path() -> PathBuf {
    module_path("conditions.js")
}
/// Path of `entities.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn entities_path() -> PathBuf {
    module_path("entities.js")
}
/// Path of `hudstream.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn hudstream_path() -> PathBuf {
    module_path("hudstream.js")
}
/// Path of `input.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn input_path() -> PathBuf {
    module_path("input.js")
}
/// Path of `interrupts.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn interrupts_path() -> PathBuf {
    module_path("interrupts.js")
}
/// Path of `math.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn math_path() -> PathBuf {
    module_path("math.js")
}
/// Path of `ppu.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn ppu_path() -> PathBuf {
    module_path("ppu.js")
}
/// Path of `recordbuf.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn recordbuf_path() -> PathBuf {
    module_path("recordbuf.js")
}
/// Path of `scenemode.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn scenemode_path() -> PathBuf {
    module_path("scenemode.js")
}
/// Path of `scriptcmd.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn scriptcmd_path() -> PathBuf {
    module_path("scriptcmd.js")
}
/// Path of `sprites.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn sprites_path() -> PathBuf {
    module_path("sprites.js")
}
/// Path of `statesvc.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn statesvc_path() -> PathBuf {
    module_path("statesvc.js")
}
/// Path of `tables.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn tables_path() -> PathBuf {
    module_path("tables.js")
}
/// Path of `timing.js`, one of the modules whose `entryPhys:` declarations make the roster.
#[must_use]
pub fn timing_path() -> PathBuf {
    module_path("timing.js")
}
/// The shell factory whose loop contains the bypass.
pub fn default_shell_path() -> PathBuf {
    overridden(
        IDIOM_SHELL_ENV,
        repo_root().join("implementations/js/games/doubledragon_js/idiom/shell.js"),
    )
}

/// The machine that installs a shell at each declared entry cell.
pub fn default_machine_path() -> PathBuf {
    overridden(
        IDIOM_MACHINE_ENV,
        repo_root().join("implementations/js/games/doubledragon_js/workshop/boards/dd2/machine.js"),
    )
}

/// The bypass itself, verbatim, as it appears in both shell shapes (single-span
/// and multi-span) — one occurrence each.
pub const SHELL_BYPASS: &str =
    "if(ph===entry){ if(gen===null) gen=genGetter(); gen(c); continue; }";
/// How many times the bypass text must appear in the shell factory.
pub const SHELL_BYPASS_EXPECT: usize = 2;
/// Marks a function as a shell, so a re-install can recover the real original.
pub const SHELL_MARK: &str = "__idioShell";
/// The install site: the shell replaces `cpu.compiled[entryPhys]`.
pub const MACHINE_INSTALL: &str = "M[rt.entryPhys]=fn;";
/// The original is kept under the mark rather than overwritten blindly.
pub const MACHINE_ORIG: &str = "const orig=(cur&&cur.__idioShell)?cur.__idioOrig:cur;";

/// Reading the entry set failed, which is a finding rather than a shorter set: a
/// silently smaller set would turn "this station is bypass-prone" into "clean".
#[derive(Debug, PartialEq, Eq)]
pub enum ReadErr {
    /// A registered module is not there.
    Missing(PathBuf),
    /// A module declares no entry at all: the registry and the file disagree.
    NoEntries(String),
    /// An `entryPhys:` occurrence is not a `0x…` literal, so the set cannot be
    /// trusted to be complete.
    BadLiteral {
        /// Module the occurrence was in.
        file: String,
        /// First characters after the key, for the error message only.
        rest: String,
    },
}

impl fmt::Display for ReadErr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadErr::Missing(p) => write!(f, "idiom module not readable: {}", p.display()),
            ReadErr::NoEntries(m) => write!(f, "idiom module {m} declares no entryPhys"),
            ReadErr::BadLiteral { file, rest } => {
                write!(f, "unparsable entryPhys literal in {file}: `{rest}`")
            }
        }
    }
}

impl std::error::Error for ReadErr {}

/// The declared entry cells, counted from the modules rather than quoted.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Entries {
    /// Total declarations (a cell declared twice counts twice here).
    pub decls: usize,
    /// Distinct physical cells.
    pub distinct: BTreeSet<u32>,
    /// Declarations per module file.
    pub by_module: BTreeMap<String, usize>,
    /// Cells declared by more than one module, with the modules that share them.
    pub shared: BTreeMap<u32, Vec<String>>,
    /// Cells each module declares, keyed by module file: the per-file view of
    /// [`Entries::decls`], kept because the install comparison is per file.
    pub declared: BTreeMap<String, BTreeSet<u32>>,
    /// Cells each module actually *installs* a shell on: the `0x…: makeShell(…)`
    /// keys of the object it hands to `makeDomain`. Kept apart from
    /// [`Entries::declared`] because they are two separate texts, and the claim
    /// "a re-boot re-assigns this cell" is about the install line, not the
    /// declaration — [`audit`] refuses a module whose two sets differ.
    pub installs: BTreeMap<String, BTreeSet<u32>>,
}

impl Entries {
    /// Is this physical cell an idiom entry cell, i.e. does a shell sit on it?
    pub fn is_entry(&self, ph: u32) -> bool {
        self.distinct.contains(&ph)
    }
}

/// Parse one module's declared entry cells. Public because a test has to prove
/// that a malformed declaration is refused rather than quietly shrinking the set.
///
/// # Errors
///
/// [`ReadErr::BadLiteral`] when an `entryPhys:` occurrence is not a `0x…` literal
/// of at most six digits, [`ReadErr::NoEntries`] when the file declares none.
pub fn parse_entries(name: &str, text: &str) -> Result<BTreeSet<u32>, ReadErr> {
    const KEY: &str = "entryPhys:";
    let mut here = BTreeSet::new();
    let mut from = 0usize;
    while let Some(k) = text[from..].find(KEY) {
        let start = from + k + KEY.len();
        let rest = text[start..].trim_start();
        let bad = |rest: &str| ReadErr::BadLiteral {
            file: name.to_string(),
            rest: rest.chars().take(24).collect(),
        };
        let Some(hex) = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X")) else {
            return Err(bad(rest));
        };
        let digits: String = hex.chars().take_while(char::is_ascii_hexdigit).collect();
        if digits.is_empty() || digits.len() > 6 {
            return Err(bad(rest));
        }
        let ph = u32::from_str_radix(&digits, 16).map_err(|_| bad(rest))?;
        here.insert(ph);
        from = start + KEY.len();
    }
    if here.is_empty() {
        return Err(ReadErr::NoEntries(name.to_string()));
    }
    Ok(here)
}

/// One cell key per installed shell, spelled the same way in all 19 modules
/// (`0x…: makeShell(()=>D.gen[0x…], 0x…, <routine>.spans, "__idio_…")`).
pub const SHELL_INSTALL_INFIX: &str = ": makeShell(";

/// Parse one module's shell-install table: the cells it assigns a shell to.
///
/// This is the *install* text; [`parse_entries`] parses the *declaration* text. A
/// cell is only "rebuilt by every boot" if a line assigns a shell to it, so a
/// caller holding both compares them rather than trusting one.
///
/// # Errors
///
/// [`ReadErr::BadLiteral`] when a `makeShell(` occurrence is not in the
/// `0x…: makeShell(` shape: a set that quietly lost a cell would turn "a re-boot
/// discards my wrapper here" into "nothing rebuilds this cell", which is the
/// wrong direction to be wrong in. [`ReadErr::NoEntries`] when the module
/// installs no shell at all.
pub fn parse_installs(name: &str, text: &str) -> Result<BTreeSet<u32>, ReadErr> {
    const CALL: &str = "makeShell(";
    let mut here = BTreeSet::new();
    let mut from = 0usize;
    while let Some(k) = text[from..].find(CALL) {
        let call = from + k;
        let before = &text[..call];
        let tail = before[before.len().saturating_sub(24)..].to_string();
        let bad = || ReadErr::BadLiteral {
            file: name.to_string(),
            rest: tail.clone(),
        };
        // Nothing but whitespace may sit between the cell key's `:` and the call.
        let Some(colon) = before.rfind(':') else {
            return Err(bad());
        };
        if !before[colon + 1..].chars().all(char::is_whitespace) {
            return Err(bad());
        }
        // The key is a `0x…` literal sitting at the end of the text before `:`,
        // and nothing hex-like may be glued in front of it.
        let key = before[..colon].trim_end();
        let digits: String = key
            .chars()
            .rev()
            .take_while(char::is_ascii_hexdigit)
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        let Some(head) = key.strip_suffix(digits.as_str()) else {
            return Err(bad());
        };
        let Some(head) = head.strip_suffix('x').or_else(|| head.strip_suffix('X')) else {
            return Err(bad());
        };
        let Some(head) = head.strip_suffix('0') else {
            return Err(bad());
        };
        if digits.is_empty()
            || digits.len() > 6
            || head
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_hexdigit() || c == '_' || c == '$')
        {
            return Err(bad());
        }
        let ph = u32::from_str_radix(&digits, 16).map_err(|_| bad())?;
        here.insert(ph);
        from = call + CALL.len();
    }
    if here.is_empty() {
        return Err(ReadErr::NoEntries(name.to_string()));
    }
    Ok(here)
}

/// Read the whole entry set from the registered modules.
pub fn read_entries() -> Result<Entries, ReadErr> {
    let mut out = Entries::default();
    for name in IDIOM_MODULES {
        let path = module_path(name);
        let text = std::fs::read_to_string(&path).map_err(|_| ReadErr::Missing(path.clone()))?;
        let here = parse_entries(name, &text)?;
        let installed = parse_installs(name, &text)?;
        // `decls` counts every textual declaration, `distinct` every cell: the two
        // differ exactly when a module declares one cell twice.
        out.decls += text.matches("entryPhys:").count();
        out.by_module.insert((*name).to_string(), here.len());
        out.declared.insert((*name).to_string(), here.clone());
        out.installs.insert((*name).to_string(), installed);
        for ph in &here {
            if !out.distinct.insert(*ph) {
                out.shared.entry(*ph).or_default().push((*name).to_string());
            }
        }
    }
    Ok(out)
}

/// Decode a channel station label (`ph$0b1ab`, sometimes `0x0b1ab`) into a
/// physical cell. Returns `None` for anything that is not that shape, which the
/// callers turn into a finding rather than a silently skipped row.
#[must_use]
pub fn station_addr(label: &str) -> Option<u32> {
    let hex = label
        .strip_prefix("ph$")
        .or_else(|| label.strip_prefix("0x"))?;
    if hex.is_empty() || hex.len() > 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(hex, 16).ok()
}

/// Which stations of one roster are entry cells, counted from the roster itself.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct StationFlags {
    /// Rows (or stations, whichever the caller iterated) considered.
    pub rows: usize,
    /// Rows whose station is an entry cell.
    pub flagged_rows: usize,
    /// Entry cells seen, with how many rows each covered.
    pub flagged: BTreeMap<u32, usize>,
    /// Labels that did not decode, kept so a format change is loud.
    pub undecoded: Vec<String>,
}

impl StationFlags {
    /// Distinct entry-cell stations.
    #[must_use]
    pub fn distinct(&self) -> usize {
        self.flagged.len()
    }
}

/// Flag an iterator of station labels against the entry set. Used for the two
/// per-station channels this crate reads, so "how much of this roster sits on a
/// shell" is recomputed every run instead of being remembered from a batch report.
#[must_use]
pub fn flag_stations<'a>(entries: &Entries, names: impl Iterator<Item = &'a str>) -> StationFlags {
    let mut out = StationFlags::default();
    for name in names {
        out.rows += 1;
        match station_addr(name) {
            Some(ph) if entries.is_entry(ph) => {
                *out.flagged.entry(ph).or_insert(0) += 1;
                out.flagged_rows += 1;
            }
            Some(_) => {}
            None => out.undecoded.push(name.to_string()),
        }
    }
    out
}

/// One station whose per-station count this crate quotes somewhere, with the
/// claim that count is being used for. `entry_cell` is the claim under audit:
/// [`audit`] recomputes it from the roster and reports a mismatch, so the flag
/// cannot rot into a lie when a module gains or loses a routine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CitedStation {
    /// Physical cell.
    pub ph: u32,
    /// Where the count this crate quotes comes from.
    pub source: &'static str,
    /// What the count is used to claim.
    pub counts: &'static str,
    /// Claimed: does an idiom shell sit on this cell? Recomputed, never trusted.
    pub entry_cell: bool,
    /// Which layer the count was counted at. The bypass lives in the dispatch
    /// layer, so this is what decides whether [`CitedStation::entry_cell`] can
    /// bite a given number at all.
    pub layer: Layer,
}

impl CitedStation {
    /// Whether this row's count may have missed arrivals that came back to the
    /// entry from inside the routine: only a dispatch-layer count on a shell cell
    /// can, and only if the shell is still where the roster says it is.
    #[must_use]
    pub fn is_lower_bound(&self, entries: &Entries) -> bool {
        entries.is_entry(self.ph) && self.layer == Layer::CompiledHook
    }

    /// A shell cell whose counting layer this crate has not established.
    #[must_use]
    pub fn is_unresolved(&self, entries: &Entries) -> bool {
        entries.is_entry(self.ph) && self.layer == Layer::Unverified
    }
}

/// Which layer a quoted count was produced at, i.e. whether the dispatch-layer
/// bypass can reach it at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    /// Counted by wrapping `cpu.compiled[ph]`, the way `tools/domain_trace.js` and
    /// the p81 witness do. A shell cell counted here counts externally
    /// dispatched arrivals only.
    CompiledHook,
    /// Counted on the bus (`bus.read`/`bus.write`), the way the p104/p107 streams
    /// document themselves. The bypass chooses which function object runs the
    /// entry instruction, never whether the instruction runs, so a bus-level count
    /// of a shell cell is untouched by it.
    Bus,
    /// This crate has not established the layer, so the cell is neither cleared nor
    /// demoted; naming it is the point.
    Unverified,
}

/// The stations whose numbers this crate has repeated.
///
/// The split is the whole point: a `false` row is a station where the block-entry
/// trap of P5c61 and the shell bypass of P5b122 both cannot bite, because no shell
/// owns the cell — those are the numbers that may be quoted as they stand. A `true`
/// row is a station where a hook wrapped over `cpu.compiled[ph]` counts an arrival
/// from outside the routine but is walked past on an arrival from inside it, so its
/// count may only be quoted as **at least N** until a producer supplies a bypass
/// count of zero for that cell.
pub const CITED_STATIONS: &[CitedStation] = &[
    // Arm-internal stations of `hit_target_gate_b14b`, the register behind
    // `golden_audit::HIGHSLOT_PROBES`. None of them owns a shell, so the three
    // zeros of P5c61 are not a bypass artefact.
    CitedStation {
        ph: 0x0b149,
        source: "hookzero::EARLY_EXIT",
        counts: "the arm's shared SEC exit; its bracket count closes the exit sum",
        entry_cell: false,
        layer: Layer::CompiledHook,
    },
    CitedStation {
        ph: 0x0b14b,
        source: "hookzero arm host",
        counts: "entry of hit_target_gate_b14b, whose pin histogram keys sit inside it",
        entry_cell: true,
        layer: Layer::Unverified,
    },
    CitedStation {
        ph: 0x0b157,
        source: "hookzero::ARM_LO",
        counts: "lower bound of the arm range, so of the in-arm liveness witness",
        entry_cell: false,
        layer: Layer::CompiledHook,
    },
    CitedStation {
        ph: 0x0b16c,
        source: "hookzero::FIRST_GATE",
        counts: "taken-every-passage count that entails the match-leg zero on two bands",
        entry_cell: false,
        layer: Layer::CompiledHook,
    },
    CitedStation {
        ph: 0x0b19d,
        source: "hookzero::MATCH_LEG_STATION",
        counts: "the high-arm match leg zero itself",
        entry_cell: false,
        layer: Layer::CompiledHook,
    },
    CitedStation {
        ph: 0x0b1a5,
        source: "hookzero::JUMPS_OVER_BIT0",
        counts: "the branch whose taken-count entails the bit-0 zero",
        entry_cell: false,
        layer: Layer::CompiledHook,
    },
    CitedStation {
        ph: 0x0b1ab,
        source: "hookzero::BIT0_STATION",
        counts: "the bit-0 station zero itself",
        entry_cell: false,
        layer: Layer::CompiledHook,
    },
    CitedStation {
        ph: 0x0b1b9,
        source: "hookzero::BIT1_STATION",
        counts: "the one positive in-arm count (band 2), which proves the counter ran",
        entry_cell: false,
        layer: Layer::CompiledHook,
    },
    CitedStation {
        ph: 0x0b20f,
        source: "hookzero::ARM_HI",
        counts: "upper bound of the arm range",
        entry_cell: false,
        layer: Layer::CompiledHook,
    },
    // The kernel and the four coordinate write-back arms: `tools/domain_trace.js`
    // wraps each of these to emit the `mev` K/T events that
    // `tests/model_vs_trace.rs` drives the R-MOVE-1 differential from.
    CitedStation {
        ph: 0x080ad,
        source: "kernel_callers / nest grids",
        counts: "the `jsr $80ad` opening half of the bracket-accounting row",
        entry_cell: true,
        layer: Layer::Unverified,
    },
    CitedStation {
        ph: 0x080c7,
        source: "domain_trace hook4(0x080c7)",
        counts: "`rd`: the dispatch-instant $43,x reading behind A-5/A-6",
        entry_cell: false,
        layer: Layer::CompiledHook,
    },
    CitedStation {
        ph: 0x09e38,
        source: "domain_trace wrap(0x09e38)",
        counts: "`mev` K events, and the kernel row of the grid registers",
        entry_cell: true,
        layer: Layer::CompiledHook,
    },
    CitedStation {
        ph: 0x09f30,
        source: "domain_trace arm X+",
        counts: "`mev` T events on the X+ axis (entry snapshot side)",
        entry_cell: true,
        layer: Layer::CompiledHook,
    },
    CitedStation {
        ph: 0x09f4a,
        source: "domain_trace arm Y+",
        counts: "`mev` T events on the Y+ axis (entry snapshot side)",
        entry_cell: true,
        layer: Layer::CompiledHook,
    },
    CitedStation {
        ph: 0x09f64,
        source: "domain_trace arm X-",
        counts: "`mev` T events on the X- axis (entry snapshot side)",
        entry_cell: true,
        layer: Layer::CompiledHook,
    },
    CitedStation {
        ph: 0x09f7e,
        source: "domain_trace arm Y-",
        counts: "`mev` T events on the Y- axis (entry snapshot side)",
        entry_cell: true,
        layer: Layer::CompiledHook,
    },
    CitedStation {
        ph: 0x09f49,
        source: "domain_trace rts X+",
        counts: "`mev` T events on X+ (the delta is measured at this RTS)",
        entry_cell: true,
        layer: Layer::CompiledHook,
    },
    CitedStation {
        ph: 0x09f63,
        source: "domain_trace rts Y+",
        counts: "`mev` T events on Y+ (the delta is measured at this RTS)",
        entry_cell: true,
        layer: Layer::CompiledHook,
    },
    CitedStation {
        ph: 0x09f7d,
        source: "domain_trace rts X-",
        counts: "`mev` T events on X- (the delta is measured at this RTS)",
        entry_cell: true,
        layer: Layer::CompiledHook,
    },
    CitedStation {
        ph: 0x09f97,
        source: "domain_trace rts Y-",
        counts: "`mev` T events on Y- (the delta is measured at this RTS)",
        entry_cell: true,
        layer: Layer::CompiledHook,
    },
    CitedStation {
        ph: 0x181bd,
        source: "angletable / load-channel rows",
        counts: "the theta load station behind R-LOAD-1's load-side count",
        entry_cell: false,
        layer: Layer::Unverified,
    },
    // The eight stations that both per-station channels this crate reads
    // (`p104` read roster, `p107` compare-branch roster) put on a shell cell.
    // Their read/compare counts are the ones bf_branch quotes per station.
    CitedStation {
        ph: 0x1292f,
        source: "p104 / p107 rosters",
        counts: "gate11_ladder_dispatch_a92f read and compare counts",
        entry_cell: true,
        layer: Layer::Bus,
    },
    CitedStation {
        ph: 0x13126,
        source: "p104 roster",
        counts: "behav_typestream_load_b126 read count (p107 does not list it)",
        entry_cell: true,
        layer: Layer::Bus,
    },
    CitedStation {
        ph: 0x13653,
        source: "p104 / p107 rosters",
        counts: "class_adjust_sub_b653 read and compare counts",
        entry_cell: true,
        layer: Layer::Bus,
    },
    CitedStation {
        ph: 0x1383c,
        source: "p104 / p107 rosters",
        counts: "timer_pair_gate_b83c read and compare counts",
        entry_cell: true,
        layer: Layer::Bus,
    },
    CitedStation {
        ph: 0x1860a,
        source: "p104 roster",
        counts: "record_type_mask_860a read count (p107 does not list it)",
        entry_cell: true,
        layer: Layer::Bus,
    },
    CitedStation {
        ph: 0x18fcc,
        source: "p104 / p107 rosters",
        counts: "cmd_flag_reset_8fcc read and compare counts",
        entry_cell: true,
        layer: Layer::Bus,
    },
    CitedStation {
        ph: 0x18fdf,
        source: "p104 / p107 rosters",
        counts: "cmd_input_wait_8fdf read and compare counts",
        entry_cell: true,
        layer: Layer::Bus,
    },
    CitedStation {
        ph: 0x1abb0,
        source: "p104 / p107 rosters",
        counts: "pace_gate_abb0 read and compare counts",
        entry_cell: true,
        layer: Layer::Bus,
    },
];

/// The instrument that produced the `trace_play1*.jsonl` goldens, pinned because
/// the load-bearing claim about it — *where its hooks sat* — is a property of its
/// bytes, not of any data file.
pub const TRACE_TOOL_FILE: &str = "domain_trace.js";
/// Override knob for that instrument.
pub const DD2_TRACE_TOOL_ENV: &str = "DD2_DOMAIN_TRACE";

/// Path of `tools/domain_trace.js`.
pub fn default_trace_tool_path() -> PathBuf {
    overridden(
        DD2_TRACE_TOOL_ENV,
        repo_root()
            .join("implementations/js/games/doubledragon_js/workshop/tools")
            .join(TRACE_TOOL_FILE),
    )
}

/// One hook site of that instrument: the source spelling that places it, the cell
/// it covers, and the event key it feeds into the goldens this crate diffs against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraceHook {
    /// Physical cell the wrapper replaces in `cpu.compiled`.
    pub cell: u32,
    /// Text that must still appear in the pinned tool, so a moved hook is a
    /// finding instead of a register describing a hook that no longer exists.
    pub lit: &'static str,
    /// Event key it feeds.
    pub event: &'static str,
}

/// Every hook `tools/domain_trace.js` places (the four arms are placed in a loop
/// over a literal table, hence the pair spellings).
pub const TRACE_HOOKS: &[TraceHook] = &[
    TraceHook {
        cell: 0x09e38,
        lit: "wrap(0x09e38",
        event: "K (kernel entry)",
    },
    TraceHook {
        cell: 0x080c7,
        lit: "hook4(0x080c7",
        event: "rd (dispatch instant)",
    },
    TraceHook {
        cell: 0x09f30,
        lit: "[0x09f30,0x09f49,",
        event: "T on X+",
    },
    TraceHook {
        cell: 0x09f49,
        lit: "[0x09f30,0x09f49,",
        event: "T on X+ (rts)",
    },
    TraceHook {
        cell: 0x09f4a,
        lit: "[0x09f4a,0x09f63,",
        event: "T on Y+",
    },
    TraceHook {
        cell: 0x09f63,
        lit: "[0x09f4a,0x09f63,",
        event: "T on Y+ (rts)",
    },
    TraceHook {
        cell: 0x09f64,
        lit: "[0x09f64,0x09f7d,",
        event: "T on X-",
    },
    TraceHook {
        cell: 0x09f7d,
        lit: "[0x09f64,0x09f7d,",
        event: "T on X- (rts)",
    },
    TraceHook {
        cell: 0x09f7e,
        lit: "[0x09f7e,0x09f97,",
        event: "T on Y-",
    },
    TraceHook {
        cell: 0x09f97,
        lit: "[0x09f7e,0x09f97,",
        event: "T on Y- (rts)",
    },
];

/// Something this module was asked to take on trust and can no longer verify.
#[derive(Debug, PartialEq, Eq)]
pub enum Finding {
    /// The bypass is not in the shell factory the number of times it should be,
    /// so the premise behind the whole register moved.
    BypassPremise {
        /// Occurrences actually found.
        found: usize,
    },
    /// The shell marker is gone, so `M[entry]` no longer distinguishes a shell
    /// from a real implementation and the re-install story below is fiction.
    ShellMarkGone,
    /// The install site is no longer one line that assigns unconditionally: either
    /// nothing puts a shell on an entry cell any more, or the assignment became
    /// conditional (`if(!M[entry]) M[entry]=fn;` keeps a previous boot's wrapper,
    /// which is exactly the shape that turns "rebuilt, so immune" into "stacked").
    /// Every "bypass-prone" and every "discarded at re-boot" label in this module
    /// needs re-arguing.
    InstallPremiseGone {
        /// Lines standing alone as the install statement (1 is the premise).
        found: usize,
    },
    /// The recovery of the original is gone, which is the half that decides
    /// *which* function a re-entry runs.
    OrigPremiseGone,
    /// `enableCompiled` no longer pulls the compiled table through `require`, so
    /// the premise of the second distortion below (one table shared by every
    /// Machine in a process) has to be re-argued from the engine's bytes.
    SharePremiseGone,
    /// The engine's own note about that shared table, which sits at the idiom
    /// install site and records what `M[entry]` looks like on a second boot.
    ShareNoteGone,
    /// An instrument's bytes boot a different number of times than its register
    /// row states. A second boot in the same process is what turns one arrival
    /// into `k` counts on a cell that no re-boot rebuilds.
    BootSitesDrift {
        /// Instrument file in question.
        file: &'static str,
        /// `new Machine(` sites actually found.
        found: usize,
        /// Sites the register states.
        expected: usize,
    },
    /// An instrument's bytes gained (or lost) a mid-run re-boot: a tape reset that
    /// re-enters `boot()` re-installs hooks over the wrappers the previous boot left
    /// on the shared compiled table, and from that frame on every arrival at a cell
    /// nothing rebuilds counts twice. Pinned at zero because no count this crate
    /// quotes may depend on a window that crosses a boot.
    ResetFeedDrift {
        /// Instrument file in question.
        file: &'static str,
        /// `RESETS.has(` sites actually found.
        found: usize,
        /// Sites the register states.
        expected: usize,
    },
    /// An instrument's bytes feed their tape's external writes in a shape other than
    /// the one the register states. `Dropped` is the loaded one: reading the
    /// `[[addr,value],…]` pairs as `w.addr`/`w.value` yields `undefined`, so the poke
    /// never reaches the machine and the run that produced this instrument's channel
    /// is not the band this crate cites. A finding here invalidates *every* number in
    /// that channel for a poked band, not just one count.
    PokeFeedShape {
        /// Instrument file in question.
        file: &'static str,
        /// Shape of each feed site actually found, in file order.
        found: Vec<PokeShape>,
        /// Shapes the register states, in the same order.
        expected: Vec<PokeShape>,
    },
    /// A pinned p122 row put a passage count into a column that has been empty in
    /// every band measured so far. That is the shell bypass being *seen*, which
    /// turns "externally dispatched, magnitude unknown" into a number.
    BypassRead {
        /// Row tag (`n_play1`, `w_play_l12`, ...).
        tag: String,
        /// Column that is not zero.
        column: &'static str,
        /// Reading found.
        found: usize,
    },
    /// The stacking law (`fine_dispatch` for boot `k` = `k` x that boot's retire
    /// count) no longer holds in the pinned probe, so the over-count direction is
    /// no longer the predictable `k`-fold the register describes.
    StackingLaw {
        /// Boot ordinal whose numbers disagree.
        boot: u64,
        /// `fine_dispatch` actually found for that boot.
        dispatch: u64,
        /// `head_retire x boot` expected.
        expected: u64,
    },
    /// The stale-wrapper cell's retire-side count stopped equalling the rebuilt
    /// cell's, so the multiply is no longer confined to the dispatch side - and
    /// "install the hook once per process" stops being the cure.
    RetireSplit {
        /// Boot ordinal whose numbers disagree.
        boot: u64,
        /// `fine_retire` actually found.
        found: u64,
        /// `head_retire` expected.
        expected: u64,
    },
    /// The pinned p122 sweep has a different number of rows than the twelve this
    /// module read, so a band disappeared from the measurement being quoted.
    PassageRows {
        /// Rows actually found.
        found: usize,
        /// Rows the register read.
        expected: usize,
    },
    /// No row of the pinned sweep booted more than once, so the bypass zero is no
    /// longer a reading taken on a multi-reset band.
    NoMultiBootBand {
        /// Largest `boots` value found across the rows.
        max: u64,
    },
    /// A pinned artifact this module reads cannot be parsed, which is a finding
    /// rather than an empty row set.
    ArtifactUnreadable {
        /// File in question.
        file: &'static str,
        /// Why it could not be read.
        why: String,
    },
    /// A module the registry requires is not in [`IDIOM_MODULES`], so the entry
    /// set this module computed is smaller than the set of shells actually built.
    RegistryMissing {
        /// Module the registry names.
        module: String,
    },
    /// A module this module reads is not in the registry, so no shell is built
    /// from it and its `entryPhys` declarations should not be in the set.
    RegistryExtra {
        /// Module only this module names.
        module: String,
    },
    /// The register's `entry_cell` flag for a station disagrees with the roster.
    StationFlagDrift {
        /// Station in question.
        ph: u32,
        /// What the register claims.
        claimed: bool,
        /// What the roster says.
        actual: bool,
    },
    /// A hook this module describes is no longer written that way in the tool.
    TraceHookLiteralGone {
        /// Cell the hook was described at.
        cell: u32,
        /// Text that disappeared.
        lit: &'static str,
    },
    /// A cell the tool hooks is not in [`CITED_STATIONS`], so its count is being
    /// quoted from a golden without a recorded bypass status.
    TraceHookUncited {
        /// Cell with no register row.
        cell: u32,
    },
    /// A cell this module says was counted at the bus is one of the hook cells of
    /// `tools/domain_trace.js`, which wraps `cpu.compiled` — i.e. the register
    /// claims a counting layer the instrument does not use.
    HookLayerMislabelled {
        /// Cell whose layer claim is wrong.
        cell: u32,
    },
    /// A module declares an entry cell it never installs a shell on, or installs a
    /// shell on a cell it never declares. The declaration is only a name; the
    /// install line is what makes `applyIdioms` re-assign that cell at every boot,
    /// which is the whole reason a hook there is discarded rather than left
    /// underneath the next boot's wrapper. A drift flips the exposure class of
    /// every cell in the difference.
    InstallSetDrift {
        /// Module whose declaration set and install set differ.
        module: String,
        /// Declared but never installed.
        declared_only: Vec<u32>,
        /// Installed but never declared.
        installed_only: Vec<u32>,
    },
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Finding::BypassPremise { found } => write!(
                f,
                "shell bypass literal found {found}x, expected {SHELL_BYPASS_EXPECT}"
            ),
            Finding::ShellMarkGone => write!(f, "shell marker {SHELL_MARK} absent from shell.js"),
            Finding::InstallPremiseGone { found } => write!(
                f,
                "machine.js has {found} line(s) standing alone as `{MACHINE_INSTALL}` (expected 1): the install must be unconditional, because a guarded assign leaves an earlier boot's wrapper in place"
            ),
            Finding::OrigPremiseGone => {
                write!(f, "original recovery `{MACHINE_ORIG}` absent from machine.js")
            }
            Finding::SharePremiseGone => write!(
                f,
                "compiled table is no longer taken through require (`{COMPILED_TABLE_SHARE}`                  absent from machine.js): the shared-table premise behind stack over-counting                  moved"
            ),
            Finding::ShareNoteGone => write!(
                f,
                "machine.js lost its own note about the shared table (`{COMPILED_TABLE_SHARE_NOTE}`)"
            ),
            Finding::BootSitesDrift {
                file,
                found,
                expected,
            } => write!(
                f,
                "{file} boots {found} time(s), register states {expected}: a second boot in one                  process counts every stale-wrapper cell k times"
            ),
            Finding::ResetFeedDrift {
                file,
                found,
                expected,
            } => write!(
                f,
                "{file} re-enters boot() at {found} reset feed site(s), register states {expected}:                  a window that crosses a re-boot stacks the instrument's own wrappers"
            ),
            Finding::PokeFeedShape {
                file,
                found,
                expected,
            } => {
                let shown = |v: &Vec<PokeShape>| {
                    v.iter()
                        .map(|s| s.to_string())
                        .collect::<Vec<_>>()
                        .join("+")
                };
                write!(
                    f,
                    "{file} feeds its tape's pokes as [{}], register states [{}]: a `dropped` site                      leaves the machine with none of the band's external writes, so that run is a                  different trajectory than the band cited",
                    shown(found),
                    shown(expected)
                )
            }
            Finding::BypassRead {
                tag,
                column,
                found,
            } => write!(
                f,
                "p122 row {tag} reads {found} in `{column}`: the shell bypass now has a positive                  reading, so a compiled-hook count on that cell is short by that amount"
            ),
            Finding::StackingLaw {
                boot,
                dispatch,
                expected,
            } => write!(
                f,
                "p122 probe boot {boot}: fine_dispatch {dispatch} != head_retire x boot                  ({expected}): the over-count is no longer the k-fold the register describes"
            ),
            Finding::RetireSplit {
                boot,
                found,
                expected,
            } => write!(
                f,
                "p122 probe boot {boot}: fine_retire {found} != head_retire {expected}: the                  multiply is no longer confined to the dispatch side"
            ),
            Finding::PassageRows { found, expected } => write!(
                f,
                "p122 sweep has {found} rows, this module read the measurement of {expected}"
            ),
            Finding::NoMultiBootBand { max } => write!(
                f,
                "every p122 row boots at most {max} time(s): the bypass zero is no longer a                  multi-reset-band reading"
            ),
            Finding::ArtifactUnreadable { file, why } => {
                write!(f, "cannot read pinned {file}: {why}")
            }
            Finding::RegistryMissing { module } => {
                write!(f, "registry requires {module}, IDIOM_MODULES does not read it")
            }
            Finding::RegistryExtra { module } => {
                write!(f, "IDIOM_MODULES reads {module}, the registry does not require it")
            }
            Finding::StationFlagDrift {
                ph,
                claimed,
                actual,
            } => write!(
                f,
                "station ph${ph:05x}: register claims entry_cell={claimed}, roster says {actual}"
            ),
            Finding::TraceHookLiteralGone { cell, lit } => write!(
                f,
                "hook at ph${cell:05x} is no longer spelled `{lit}` in {TRACE_TOOL_FILE}"
            ),
            Finding::TraceHookUncited { cell } => {
                write!(f, "hooked cell ph${cell:05x} has no CITED_STATIONS row")
            }
            Finding::HookLayerMislabelled { cell } => write!(
                f,
                "ph${cell:05x} is hooked through cpu.compiled by {TRACE_TOOL_FILE} but is not registered as Layer::CompiledHook"
            ),
            Finding::InstallSetDrift {
                module,
                declared_only,
                installed_only,
            } => {
                let cells = |v: &Vec<u32>| {
                    v.iter()
                        .map(|c| format!("ph${c:05x}"))
                        .collect::<Vec<_>>()
                        .join(" ")
                };
                write!(
                    f,
                    "{module}: declared-but-not-installed [{}] vs installed-but-not-declared [{}]: an entry cell is only re-assigned at boot if a `{SHELL_INSTALL_INFIX}` line names it, so these cells change exposure class",
                    cells(declared_only),
                    cells(installed_only)
                )
            }
        }
    }
}

/// The registry file that decides which modules are loaded, and therefore which
/// declared entry cells actually get a shell.
pub fn default_index_path() -> PathBuf {
    module_path("index.js")
}

/// How many times the bypass text appears in a shell factory.
#[must_use]
pub fn shell_bypass_count(text: &str) -> usize {
    text.matches(SHELL_BYPASS).count()
}

/// Read a registered text file, mapping any failure to [`ReadErr::Missing`] so a
/// permission problem cannot be mistaken for an empty file.
pub fn read_text(path: &Path) -> Result<String, ReadErr> {
    std::fs::read_to_string(path).map_err(|_| ReadErr::Missing(path.to_path_buf()))
}

/// Module names the idiom registry requires (`require("./x.js")` lines).
#[must_use]
pub fn registry_modules(index: &str) -> Vec<String> {
    const OPEN: &str = "require(\"./";
    let mut out = Vec::new();
    let mut from = 0usize;
    while let Some(k) = index[from..].find(OPEN) {
        let start = from + k + OPEN.len();
        let Some(e) = index[start..].find("\")") else {
            break;
        };
        out.push(index[start..start + e].to_string());
        from = start + e;
    }
    out
}

/// How many lines of `machine.js` are exactly the install statement, standing
/// alone on their own line. One is the premise: a guarded assign (`if(!M[entry])
/// M[entry]=fn;`) still *contains* the statement as a substring, so a substring
/// search would call a guarded install unconditional — the one mutation that
/// flips every exposure class in this module.
#[must_use]
pub fn install_site_lines(text: &str) -> usize {
    text.lines()
        .filter(|line| line.trim() == MACHINE_INSTALL)
        .count()
}

/// Re-read every premise this module rests on, and re-derive every flag it
/// states. An empty vector is the only acceptable answer from a test.
#[must_use]
pub fn audit(
    entries: &Entries,
    registry: &str,
    shell: &str,
    machine: &str,
    handed: &[Handed<'_>],
) -> Vec<Finding> {
    let mut out = Vec::new();
    let found = shell_bypass_count(shell);
    if found != SHELL_BYPASS_EXPECT {
        out.push(Finding::BypassPremise { found });
    }
    if !shell.contains(SHELL_MARK) {
        out.push(Finding::ShellMarkGone);
    }
    let installs = install_site_lines(machine);
    if installs != 1 {
        out.push(Finding::InstallPremiseGone { found: installs });
    }
    if !machine.contains(MACHINE_ORIG) {
        out.push(Finding::OrigPremiseGone);
    }
    let registry: BTreeSet<String> = registry_modules(registry).into_iter().collect();
    let mine: BTreeSet<String> = IDIOM_MODULES.iter().map(|s| (*s).to_string()).collect();
    for module in registry.difference(&mine).cloned() {
        out.push(Finding::RegistryMissing { module });
    }
    for module in mine.difference(&registry).cloned() {
        out.push(Finding::RegistryExtra { module });
    }
    for row in CITED_STATIONS {
        let actual = entries.is_entry(row.ph);
        if actual != row.entry_cell {
            out.push(Finding::StationFlagDrift {
                ph: row.ph,
                claimed: row.entry_cell,
                actual,
            });
        }
    }
    // The hook literals are strings inside one instrument's bytes, so that instrument
    // is looked up by name rather than taken by position: three tools of the same
    // language, no compiler to catch a swapped argument.
    match handed.iter().find(|h| h.file == TRACE_TOOL_FILE) {
        None => out.push(Finding::ArtifactUnreadable {
            file: TRACE_TOOL_FILE,
            why: "the trace hook literals are strings in this instrument's bytes".to_string(),
        }),
        Some(h) => {
            for hook in TRACE_HOOKS {
                if !h.text.contains(hook.lit) {
                    out.push(Finding::TraceHookLiteralGone {
                        cell: hook.cell,
                        lit: hook.lit,
                    });
                }
                if let Some(row) = CITED_STATIONS.iter().find(|r| r.ph == hook.cell) {
                    if row.layer != Layer::CompiledHook {
                        out.push(Finding::HookLayerMislabelled { cell: hook.cell });
                    }
                } else {
                    out.push(Finding::TraceHookUncited { cell: hook.cell });
                }
            }
        }
    }
    for module in IDIOM_MODULES {
        let name = (*module).to_string();
        let declared = entries.declared.get(&name).cloned().unwrap_or_default();
        let installed = entries.installs.get(&name).cloned().unwrap_or_default();
        let declared_only: Vec<u32> = declared.difference(&installed).copied().collect();
        let installed_only: Vec<u32> = installed.difference(&declared).copied().collect();
        if !declared_only.is_empty() || !installed_only.is_empty() {
            out.push(Finding::InstallSetDrift {
                module: name,
                declared_only,
                installed_only,
            });
        }
    }
    if !machine.contains(COMPILED_TABLE_SHARE) {
        out.push(Finding::SharePremiseGone);
    }
    if !machine.contains(COMPILED_TABLE_SHARE_NOTE) {
        out.push(Finding::ShareNoteGone);
    }
    for instrument in INSTRUMENTS {
        match handed.iter().find(|h| h.file == instrument.file) {
            Some(h) => out.extend(audit_instrument(instrument, h.text)),
            None => out.push(Finding::ArtifactUnreadable {
                file: instrument.file,
                why: "the audit was not handed this instrument's bytes".to_string(),
            }),
        }
    }
    out
}

/// An instrument's bytes, handed to [`audit`] by file name. Named rather than
/// positional on purpose: the register has three rows now and grows one more each
/// time this crate starts quoting a new instrument, and a positional argument list
/// lets a test pass the wrong tool into the right slot — which reads as a clean
/// board, not as a mistake.
#[derive(Debug, Clone, Copy)]
pub struct Handed<'a> {
    /// Must equal an [`Instrument::file`] for the row to be checked at all.
    pub file: &'static str,
    /// The instrument's bytes.
    pub text: &'a str,
}

/// One instrument row against the bytes it names. Split out of [`audit`] so a battery
/// cell can point a single row at a single mutated file without rebuilding the whole
/// premise board.
#[must_use]
pub fn audit_instrument(instrument: &Instrument, text: &str) -> Vec<Finding> {
    let mut out = Vec::new();
    let found = boot_sites(text);
    if found != instrument.boots {
        out.push(Finding::BootSitesDrift {
            file: instrument.file,
            found,
            expected: instrument.boots,
        });
    }
    let feeds = reset_feed_sites(text);
    if feeds != instrument.reset_feeds {
        out.push(Finding::ResetFeedDrift {
            file: instrument.file,
            found: feeds,
            expected: instrument.reset_feeds,
        });
    }
    let shapes = poke_feed_shapes(text);
    if shapes != instrument.poke_feeds {
        out.push(Finding::PokeFeedShape {
            file: instrument.file,
            found: shapes.clone(),
            expected: instrument.poke_feeds.to_vec(),
        });
    }
    out
}

// ---------------------------------------------------------------------------
// The second distortion: a wrapper that outlives the boot that installed it
// ---------------------------------------------------------------------------

/// `enableCompiled` pulls the compiled-function table through `require`, so the
/// table is Node's module cache: two Machines built in one process share it, and a
/// wrapper installed during the first boot is still there for the second. This is
/// the premise of the *over*-counting direction below, exactly as
/// [`SHELL_BYPASS`] is the premise of the under-counting one.
pub const COMPILED_TABLE_SHARE: &str =
    "const M=typeof genPath===\"string\"?require(genPath):genPath;";
/// The engine records the same fact in its own comment at the idiom install site,
/// where it also says what `M[entry]` looks like on a second boot.
pub const COMPILED_TABLE_SHARE_NOTE: &str = "M 是 module-cache 共享表";

/// How many times a tool's bytes start a machine. One means "this process boots
/// once", which is what keeps every count it takes on a non-entry cell single.
#[must_use]
pub fn boot_sites(text: &str) -> usize {
    text.matches("new Machine(").count()
}

/// How many times a tool re-enters its own `boot()` inside the frame loop: the feed
/// test `RESETS.has(` is where a tape's reset frame becomes a second boot
/// (`p122_eq5_window.js:315` builds the set from `doc.resets`,
/// `p125_zp19_writes.js:223` tests it per frame and calls `boot()` again). A
/// `new Machine(` count of one does **not** say this — the multi-boot tools construct
/// one Machine and then re-enter `boot()`, which is exactly how the forensic line's
/// P5b131 fingerprint (`+14243` on `L06`, `+115` on `bossinj`, `+26556` on `play_l12`,
/// `+0` on the bands that never reset) gets large without a second construction site.
/// Zero feed sites is the precondition [`skew`]'s over-counting arm needs to be
/// unreachable: with no re-boot there is no second wrapper to stack.
#[must_use]
pub fn reset_feed_sites(text: &str) -> usize {
    text.matches("RESETS.has(").count()
}

/// How a tool's bytes put its tape's external writes (`doc.pokes`) into the machine.
///
/// ★ The *shape* is the finding, not a style preference. A dd2 tape's poke entries are
/// `{"frame":F,"writes":[[addr,value],…]}` — each write is a **two-element array**,
/// never an `{addr,value}` object. This crate refuses any other shape at parse time
/// ([`crate::bandprovenance::read_input_tape`]), and the forensic line registers the
/// same fact in its own words (`tools/band_survey_pad2007.js:310`, which lists two of
/// its own tools as still reading the wrong shape). A feed site written
/// `w.addr`/`w.value` therefore reads `undefined` for every write: the poke is
/// silently **dropped**, and the tool's whole run is a trajectory the tape never had.
/// No error is raised anywhere, because `undefined` is a value like any other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PokeShape {
    /// Takes the pair by position (`for (const [a,v] of …)`, or indexing `kv[0]`):
    /// the write lands where the tape says.
    Positional,
    /// Takes `.addr` / `.value` off the pair: nothing lands. Worse than a no-op —
    /// with `&`-coercion (`ram[w.addr&0xffff]=w.value&0xff`) it also writes `0` into
    /// `$0000` once per poke frame, polluting a zero-page cell the tool never meant
    /// to touch.
    Dropped,
    /// A feed site this register has no shape on record for. Treated as a finding,
    /// not as a pass: the failure it would hide is a replay with no external writes,
    /// and nothing else in this crate can see that.
    Unregistered,
}

impl std::fmt::Display for PokeShape {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            PokeShape::Positional => "positional",
            PokeShape::Dropped => "dropped",
            PokeShape::Unregistered => "unregistered",
        })
    }
}

/// Classify every poke feed site in a tool's bytes, in file order.
///
/// A feed site is any line that reads the poke table — `pokes.get(` in any case,
/// because `tools/p134_w422_reset_trace.js:49` spells the map `POKES.get(` and a
/// case-sensitive search would score that tool as having no feed at all (it has one,
/// and it is the defective one). Their house style keeps a whole feed on one line,
/// which is what makes the shape decidable from the same line as the lookup; a site
/// that spreads across lines comes back [`PokeShape::Unregistered`] rather than being
/// guessed at.
///
/// ★ Spaces are stripped before the positional test, so `for (const [a, v] of pk)`
/// scores exactly what the compact `for(const [a,v] of pk)` scores. Without that the
/// leg would score the ordinary JavaScript spelling of a *correct* feed as
/// [`PokeShape::Unregistered`] — a finding about formatting, which is not what that
/// variant means. `Unregistered` stays reserved for sites whose shape this function
/// genuinely cannot decide (a helper call, a feed spread over lines). The named-read
/// test runs first and reads the raw line, because `.addr`/`.value` cannot be spaced
/// apart: a conventionally spaced feed that still reads by name stays
/// [`PokeShape::Dropped`].
///
/// A line that only *builds* the poke table is not a feed site even when it reads
/// `.addr`: `tools/p136_paramlife_band.js:29` normalises both spellings of a write
/// (`Array.isArray(w) ? [w[0],w[1]] : [w.addr,w.value]`) on its way into the map, and
/// the feed is a separate line (`:114`, positional). Scoring the normaliser as a
/// second site would report a dropped poke where the tool has none.
///
/// The one spelling this leg will call wrong *in the loud direction*: a line that
/// looks the table up and normalises in the same statement —
/// `pokes.get(f).map(w => Array.isArray(w) ? … : [w.addr, w.value])` — scores
/// [`PokeShape::Dropped`] even though its array branch lands the writes. Deliberate.
/// `Array.isArray` present is not enough to decide (the same guard written as
/// `if (!Array.isArray(w)) ram[w.addr] = w.value;` reads the pair by name and drops
/// it), and this leg exists because a silently unfed replay looks exactly like a fed
/// one; a red that costs one look is cheaper than guessing the other way.
///
/// Zero sites is a legitimate reading with its own meaning: the tool ignores pokes.
/// That is harmless on a band carrying none (`tape_play1`, `tape_fuzz_long`) and a
/// trajectory change on one that carries them, which is why the register below states
/// the expected shape *per instrument* instead of demanding a universal answer.
#[must_use]
pub fn poke_feed_shapes(text: &str) -> Vec<PokeShape> {
    let mut out = Vec::new();
    for line in text.lines() {
        if !line.to_ascii_lowercase().contains("pokes.get(") {
            continue;
        }
        out.push(if line.contains(".addr") || line.contains(".value") {
            PokeShape::Dropped
        } else {
            let tight: String = line.chars().filter(|c| *c != ' ' && *c != '\t').collect();
            if tight.contains("[0]") || tight.contains("for(const[") {
                PokeShape::Positional
            } else {
                PokeShape::Unregistered
            }
        });
    }
    out
}

/// One instrument this crate quotes counts from, and the boot budget its bytes
/// must keep. Two instruments, two opposite exposures: a hook on an entry cell
/// can miss a re-entry ([`skew`] says [`Skew::ShellUndercount`]), a hook on a cell
/// nothing rebuilds can count one arrival `k` times if the process boots `k`
/// times. Installing once per process is what keeps the second one at `k = 1`.
#[derive(Debug, Clone, Copy)]
pub struct Instrument {
    /// File name, for the finding text.
    pub file: &'static str,
    /// What this crate takes from it.
    pub feeds: &'static str,
    /// `new Machine(` sites its bytes must contain.
    pub boots: usize,
    /// `RESETS.has(` sites its bytes must contain: mid-run re-boots. See
    /// [`reset_feed_sites`] for why this is a second witness and not a restatement
    /// of [`Instrument::boots`].
    pub reset_feeds: usize,
    /// One entry per poke feed site its bytes must keep, in file order. A `Dropped`
    /// site does not merely lose a count: the replay that produced this instrument's
    /// numbers never received the tape's external writes, so *every* reading it took
    /// is about a different trajectory than the band this crate cites it for. See
    /// [`poke_feed_shapes`] for what the two shapes are made of.
    pub poke_feeds: &'static [PokeShape],
}

/// The two instruments whose counts this crate quotes, both pinned.
pub const INSTRUMENTS: &[Instrument] = &[
    Instrument {
        file: "domain_trace.js",
        feeds: "trace_play1*.jsonl: the mev K/T keys and the rd key",
        boots: 1,
        reset_feeds: 0,
        poke_feeds: &[PokeShape::Positional],
    },
    Instrument {
        file: "p81_hislot_intervene.js",
        feeds: "p81_pin_witness.json: the high-slot zeros HIGHSLOT_PROBES reads",
        boots: 1,
        reset_feeds: 0,
        poke_feeds: &[PokeShape::Positional],
    },
    // The third row is not a hook instrument at all: it is the producer of the
    // `$BF..$C5` write channel behind `A-7`'s value-domain leg
    // ([`crate::bf_branch`]). Its numbers are not arrival counts that could be
    // inflated by a re-boot; they are "the only bytes that ever entered those seven
    // cells", which is only a statement about the recorded band if the run that
    // recorded it actually applied the band's pokes — and `tape_advL4` carries twelve
    // of them, at `$34`, which is what decides whether a level advances.
    Instrument {
        file: BF_STREAM_TOOL_FILE,
        feeds: "p101_bf_channel_tape_{play1,advL4,fuzz_long}.jsonl: the write domain A-7's                 `0x0f`-is-absent leg is computed from",
        boots: 1,
        reset_feeds: 0,
        poke_feeds: &[PokeShape::Positional],
    },
];

/// The instrument behind [`crate::hookzero`]'s high-slot zeros. Pinned there for
/// its refusal to start on an uncompilable station; pinned here for its boot count.
pub const HISLOT_TOOL_FILE: &str = "p81_hislot_intervene.js";
/// Override knob, shared with [`crate::hookzero::default_tool_path`] on purpose:
/// one knob moves the witness and the audit together, never one without the other.
pub const DD2_HISLOT_TOOL_ENV: &str = "DD2_P81_TOOL";

/// Producer of the `$BF` write channel [`crate::bf_branch`] reads, and therefore the
/// tool whose poke feed decides which trajectory that domain was recorded on.
pub const BF_STREAM_TOOL_FILE: &str = "p101_bf_stream.js";
/// Override knob for that tool, following [`DD2_HISLOT_TOOL_ENV`]'s rule: one knob
/// moves the witness and its audit together.
pub const DD2_BF_TOOL_ENV: &str = "DD2_BF_TOOL";

/// Path of `tools/p101_bf_stream.js`.
#[must_use]
pub fn default_bf_stream_tool_path() -> PathBuf {
    overridden(
        DD2_BF_TOOL_ENV,
        repo_root()
            .join("implementations/js/games/doubledragon_js/workshop/tools")
            .join(BF_STREAM_TOOL_FILE),
    )
}

/// Path of `tools/p81_hislot_intervene.js`.
pub fn default_hislot_tool_path() -> PathBuf {
    overridden(
        DD2_HISLOT_TOOL_ENV,
        repo_root()
            .join("implementations/js/games/doubledragon_js/workshop/tools")
            .join(HISLOT_TOOL_FILE),
    )
}

/// Which way a station's quoted count can be wrong. The two failure directions
/// are disjoint: a cell is either rebuilt by every boot (an idiom entry cell) or
/// it is not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skew {
    /// Entry cell hooked at dispatch level: a re-entry from inside the routine's
    /// own span runs the original without passing the wrapper, so the count is a
    /// lower bound.
    ShellUndercount,
    /// Non-entry cell hooked at dispatch level: no re-boot rebuilds it, so a
    /// wrapper left on the table by an earlier boot keeps counting; a process
    /// that boots `k` times reads each arrival `k` times.
    ///
    /// Unreachable for every count this crate quotes, by two legs that together
    /// cover the instruments and the channels: [`Instrument`]'s rows pin zero
    /// `RESETS.has(` sites for the two tools this crate taps directly, and
    /// [`crate::bandprovenance::CITED_CHANNELS`] pins that no reset falls inside the
    /// frames the channel files covered — which is the same condition seen from the
    /// tape side, and the one that holds even for producers this crate never reads.
    StackOvercount,
    /// Counted on the bus (or at frame end): neither distortion reaches it.
    BusClean,
    /// This crate never established which layer the number was taken on.
    LayerUnknown,
}

/// The third axis, derived rather than declared: the register's own two axes
/// (`entry_cell` x [`Layer`]) decide which way a count can move.
#[must_use]
pub fn skew(entries: &Entries, row: &CitedStation) -> Skew {
    match row.layer {
        Layer::Bus => Skew::BusClean,
        Layer::Unverified => Skew::LayerUnknown,
        Layer::CompiledHook if entries.is_entry(row.ph) => Skew::ShellUndercount,
        Layer::CompiledHook => Skew::StackOvercount,
    }
}

// ---------------------------------------------------------------------------
// The pinned measurement of both directions (P5b122)
// ---------------------------------------------------------------------------

/// The sweep that classifies every passage of one entry cell into
/// `both / bypass / hookonly / true_orph` across six bands and two prefixes.
///
/// ★ *prefix*, not *window* - the difference is in the producer, not in the data.
/// `tools/p122_eq5_window.js:319` runs `for (let f = 0; f < F0 + N; f++)` and tests
/// `f >= F0` only in the button feed and the frame-end change leg, so a row's
/// counters - hook hits, retirements, `boots` - cover `[0, from + frames)` and the
/// second row per band is a **longer prefix of the same tape**, not a later segment
/// of it. The same loop shape is in `p122c_head_reentry.js:105`,
/// `p122d_probe.js:38`, `p122e_retire_ring.js:33`, `p123c_ninecell_bypass.js:56`
/// and `p126_head_side_attrib.js:145`; their P5b127 fixed only its own tool
/// (`p127_mode_gate_carry.js` arms `ACTIVE` at `f === from`) and published the
/// correction with `97143e8`. No number this module pins moves - the two rows per
/// band were always read as whole-prefix totals - but quoting one as a "window"
/// claims a segment that was never measured.
pub const P122_RUNS_FILE: &str = "p5b122_runs.json";
/// Override knob for that sweep.
pub const DD2_P122_RUNS_ENV: &str = "DD2_P122_RUNS";
/// Path of `evidence/p5b122_runs.json`.
pub fn default_p122_runs_path() -> PathBuf {
    overridden(
        DD2_P122_RUNS_ENV,
        repo_root()
            .join("implementations/js/games/doubledragon_js/workshop/evidence")
            .join(P122_RUNS_FILE),
    )
}

/// The probe that counts the same cell per boot, which is where the `k`-fold
/// over-count is visible.
pub const P122_PROBE_FILE: &str = "p5b122_probe_readouts.json";
/// Override knob for that probe.
pub const DD2_P122_PROBE_ENV: &str = "DD2_P122_PROBE";
/// Path of `evidence/p5b122_probe_readouts.json`.
pub fn default_p122_probe_path() -> PathBuf {
    overridden(
        DD2_P122_PROBE_ENV,
        repo_root()
            .join("implementations/js/games/doubledragon_js/workshop/evidence")
            .join(P122_PROBE_FILE),
    )
}

/// How many rows that sweep published when this module read it: six bands, two
/// prefixes each - see [`P122_RUNS_FILE`] for what makes the second one a longer
/// prefix rather than a later stretch of tape.
pub const P122_ROWS_EXPECT: usize = 12;

/// One row of the sweep: how many times the instrument's hook fired at the entry
/// cell (`head`) against how many times the edge side saw that passage retire,
/// and the four-way split of those two views.
#[derive(Debug, Clone)]
pub struct PassageRow {
    /// Row tag, e.g. `n_play1` / `w_play_l12`.
    pub tag: String,
    /// Band the row was run on.
    pub band: String,
    /// Resets inside the counted prefix `[0, from + frames)`, plus the initial boot.
    pub boots: u64,
    /// Passages the dispatch-level hook counted.
    pub head: usize,
    /// Counted by hook and seen retiring.
    pub both: usize,
    /// Retired without the hook firing. **Not** a synonym for the shell bypass:
    /// a retirement the hook missed has two known causes (re-entry inside the
    /// span, or the pc an interrupt displaced), and this column only means the
    /// first one once the producer has subtracted the second. The sweep that
    /// separates them is pinned as [`P126_RUNS_FILE`], and the equation that
    /// keeps the separation honest is in [`RETIREMENT_WITHOUT_HOOK`].
    pub bypass: usize,
    /// Hook fired with no matching retirement.
    pub hookonly: usize,
    /// Retirement with no hook and no in-band explanation.
    pub true_orph: usize,
}

fn number(body: &Value, key: &str, where_: &str) -> Result<u64, String> {
    body.get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("{where_}: no integer `{key}`"))
}

/// Parse `evidence/p5b122_runs.json`. A row missing its classification block is an
/// error, not a skipped row: a short row list would silently drop a band.
pub fn parse_passage_rows(text: &str) -> Result<Vec<PassageRow>, String> {
    let root: Value = serde_json::from_str(text).map_err(|e| format!("p122 runs: {e}"))?;
    let rows = root
        .get("rows")
        .and_then(Value::as_array)
        .ok_or_else(|| "p122 runs: no array at `rows`".to_string())?;
    let mut out = Vec::with_capacity(rows.len());
    for (i, row) in rows.iter().enumerate() {
        let at = format!("p122 runs row {i}");
        let text_of = |key: &str| -> Result<String, String> {
            row.get(key)
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| format!("{at}: no string `{key}`"))
        };
        let classify = row
            .get("classify")
            .and_then(Value::as_object)
            .ok_or_else(|| format!("{at}: no `classify` block"))?;
        let of = |key: &str| -> Result<usize, String> {
            classify
                .get(key)
                .and_then(Value::as_u64)
                .map(|v| v as usize)
                .ok_or_else(|| format!("{at}: classify has no integer `{key}`"))
        };
        out.push(PassageRow {
            tag: text_of("tag")?,
            band: text_of("band")?,
            boots: number(row, "boots", &at)?,
            head: number(row, "L5", &at)? as usize,
            both: of("both")?,
            bypass: of("bypass")?,
            hookonly: of("hookonly")?,
            true_orph: of("true_orph")?,
        });
    }
    Ok(out)
}

/// One boot's split of the same cell's counters, taken on a cell that no re-boot
/// rebuilds. `head_*` is the entry cell of a routine that *is* rebuilt (its shell
/// is re-installed, so the wrapper stays single); `fine_*` is a plain cell whose
/// wrapper from the previous boot is still on the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootSplit {
    /// Boot ordinal, 1-based.
    pub boot: u64,
    /// Retirements of the rebuilt cell in that boot.
    pub head_retire: u64,
    /// Dispatches counted on the stale-wrapper cell: expected `boot x head_retire`.
    pub fine_dispatch: u64,
    /// Retirements counted there: expected `head_retire`, i.e. the multiply only
    /// ever hits the dispatch side.
    pub fine_retire: u64,
}

/// The probe record the split is read from.
pub const P122_PROBE_RECORD: &str = "p122e_l12_full";

/// Parse the per-boot counters out of `evidence/p5b122_probe_readouts.json`.
pub fn parse_boot_split(text: &str) -> Result<Vec<BootSplit>, String> {
    let root: Value = serde_json::from_str(text).map_err(|e| format!("p122 probe: {e}"))?;
    let record = root
        .get(P122_PROBE_RECORD)
        .and_then(Value::as_object)
        .ok_or_else(|| format!("p122 probe: no object at `{P122_PROBE_RECORD}`"))?;
    let cnt = record
        .get("cnt")
        .and_then(Value::as_object)
        .ok_or_else(|| "p122 probe: record has no `cnt`".to_string())?;
    let mut seen: BTreeMap<u64, BootSplit> = BTreeMap::new();
    for (key, value) in cnt {
        let Some((raw_boot, counter)) = key.split_once('|') else {
            return Err(format!(
                "p122 probe: counter key {key:?} lacks the `boot|` prefix"
            ));
        };
        let boot: u64 = raw_boot
            .parse()
            .map_err(|_| format!("p122 probe: counter key {key:?} has a non-numeric boot"))?;
        let n = value
            .as_u64()
            .ok_or_else(|| format!("p122 probe: counter {key:?} is not an integer"))?;
        let entry = seen.entry(boot).or_insert(BootSplit {
            boot,
            head_retire: 0,
            fine_dispatch: 0,
            fine_retire: 0,
        });
        match counter {
            "head_retire" => entry.head_retire = n,
            "fine_dispatch" => entry.fine_dispatch = n,
            "fine_retire" => entry.fine_retire = n,
            _ => {}
        }
    }
    if seen.is_empty() {
        return Err(format!(
            "p122 probe: `{P122_PROBE_RECORD}` carries no `N|counter` keys"
        ));
    }
    Ok(seen.into_values().collect())
}

/// What the sweep says about the *under*-counting direction: in every band
/// measured so far nothing retired without the hook firing.
pub fn audit_passage(rows: &[PassageRow]) -> Vec<Finding> {
    let mut out = Vec::new();
    if rows.len() != P122_ROWS_EXPECT {
        out.push(Finding::PassageRows {
            found: rows.len(),
            expected: P122_ROWS_EXPECT,
        });
    }
    let mut multi = 0u64;
    for row in rows {
        for (column, found) in [
            ("bypass", row.bypass),
            ("hookonly", row.hookonly),
            ("true_orph", row.true_orph),
        ] {
            if found != 0 {
                out.push(Finding::BypassRead {
                    tag: row.tag.clone(),
                    column,
                    found,
                });
            }
        }
        if row.boots > multi {
            multi = row.boots;
        }
    }
    if multi < 2 {
        out.push(Finding::NoMultiBootBand { max: multi });
    }
    out
}

/// What the probe says about the *over*-counting direction: `k`-fold on the
/// dispatch side of a stale-wrapper cell, and never on the retire side.
pub fn audit_probe(splits: &[BootSplit]) -> Vec<Finding> {
    let mut out = Vec::new();
    for split in splits {
        let expected = split.head_retire * split.boot;
        if split.fine_dispatch != expected {
            out.push(Finding::StackingLaw {
                boot: split.boot,
                dispatch: split.fine_dispatch,
                expected,
            });
        }
        if split.fine_retire != split.head_retire {
            out.push(Finding::RetireSplit {
                boot: split.boot,
                found: split.fine_retire,
                expected: split.head_retire,
            });
        }
    }
    out
}

// ---------------------------------------------------------------------------
// The *other* cause of a retirement the hook did not see (P5b126)
// ---------------------------------------------------------------------------

/// Everything above this line treats "the edge side retired a passage the hook
/// never counted" as one mechanism: the shell walking a re-entry past the wrapper.
/// The forensic line's P5b126 landed a second mechanism, and it is not a story
/// about the shell at all — it is a story about what an interrupt step emits.
///
/// [`crate::hookzero`]'s retire ring and the p122 sweep decide "retired" from the
/// previous step's post-pc. An interrupt step pushes a return address and never
/// runs an instruction, and in the engine's own bytes it returns from `step()`
/// right after the sequence, emitting neither an edge nor an `onEnd` for that
/// step. So the pc the interrupt displaced still looks, one tick later, like a
/// retirement nobody hooked. A difference between the two views is therefore
/// **two** mechanisms summed, and only one of them is a bypass:
///
/// ```text
/// fine8 - fine_hook  ==  bypass  +  preempt
/// ```
///
/// which is exactly the equation the pinned sweep below satisfies on all six
/// bands. This is why [`PassageRow`]'s `bypass` column may not be read as
/// "retired-without-hook" as such: a sweep that does not separate the interrupt
/// term reports preemption as shell re-entry.
///
/// What stays untouched: [`Skew`] (a *hook* on an entry cell is still a lower
/// bound, a stale wrapper still multiplies), and the rule that this crate quotes
/// hook counts as externally-dispatched arrivals.
pub const RETIREMENT_WITHOUT_HOOK: &str =
    "two causes: a shell re-entry inside the span, or a displaced pc from an interrupt step";

/// The sweep that separates the two causes per band. Pinned because the claim
/// above is an equation over *its* numbers: hide `preempt` inside `bypass`, or key
/// the interrupt buckets by logical address instead of phys, and the sentence
/// this file makes about them changes meaning without changing any total.
pub const P126_RUNS_FILE: &str = "p5b126_runs.json";
/// Override knob for that sweep.
pub const DD2_P126_RUNS_ENV: &str = "DD2_P126_RUNS";
/// Path of `evidence/p5b126_runs.json`.
pub fn default_p126_runs_path() -> PathBuf {
    overridden(
        DD2_P126_RUNS_ENV,
        repo_root()
            .join("implementations/js/games/doubledragon_js/workshop/evidence")
            .join(P126_RUNS_FILE),
    )
}

/// The CPU core whose bytes decide whether the second cause exists at all.
pub const CPU_FILE: &str = "mos6502.js";
/// Override knob for that core.
pub const DD2_CPU_ENV: &str = "DD2_CPU";
/// Path of `machines/cpu/mos6502/mos6502.js`.
pub fn default_cpu_path() -> PathBuf {
    overridden(
        DD2_CPU_ENV,
        repo_root()
            .join("implementations/js/machines/cpu/mos6502")
            .join(CPU_FILE),
    )
}

/// The interrupt sequence, as written: it pushes, sets `postInterrupt`, and stops.
/// The audit looks for this marker and for the two emissions that must be absent.
pub const INTERRUPT_SEQUENCE: &str = "interruptSequence(vector,isBrk){";
/// The engine's `step()` hands control to the handler and returns without running
/// an instruction, which is what leaves the displaced pc without an edge of its own.
pub const INTERRUPT_STEP_RETURNS: &str = "this.interruptSequence(0xFFFE,false); return;";
/// What a retiring step emits. Neither may appear inside the interrupt sequence.
pub const RETIREMENT_EDGES: [&str; 2] = ["edge(", "onEnd"];

/// Rows the sweep published when this module read it: one per band.
pub const HEAD_SIDE_ROWS_EXPECT: usize = 6;
/// Interrupts whose pushed pc is the *logical* `$8332`, summed over those bands.
/// Nine, not eight: the per-band list and the phys histogram inside the same file
/// agree on nine independently of each other.
pub const INTERRUPT_TOTAL_EXPECT: u64 = 9;
/// The same nine interrupts counted by **phys** address. Two land on the entry cell
/// this crate's register calls `ph$10332`; seven are a different cell (`ph$18332`)
/// that the same logical name reaches in another bank. Quoting the logical total as
/// if it were that cell's count over-states it by seven.
pub const INTERRUPT_PHYS_SPLIT_EXPECT: [(&str, u64); 2] = [("ph$10332", 2), ("ph$18332", 7)];

/// One band of the head-side sweep: the two views of the same passages, the
/// two-cause split of their difference, and the interrupts keyed by phys.
#[derive(Debug, Clone)]
pub struct HeadSideRow {
    /// Band tag, e.g. `play1`.
    pub band: String,
    /// Resets inside the counted prefix `[0, from + frames)`, plus the initial boot.
    pub boots: u64,
    /// Passages the head-side counter saw.
    pub head8: u64,
    /// Head-side passages the hook counted.
    pub head_hook: u64,
    /// Retirements at some other phys than the head cell (a different routine
    /// sharing the logical name, counted per phys).
    pub head_other: u64,
    /// Passages the fine-side counter saw.
    pub fine8: u64,
    /// Fine-side passages the hook counted.
    pub fine_hook: u64,
    /// Retired without the hook, **after** the interrupt term is removed: the
    /// shell re-entry actually seen. Zero on every band measured so far.
    pub bypass: u64,
    /// Retirements that are only a pc an interrupt displaced.
    pub preempt: u64,
    /// Passages both views agree on.
    pub legs: u64,
    /// Interrupts whose pushed pc is logically `$8332`.
    pub int_at_fine: u64,
    /// ... of those, the ones at the entry cell's own phys.
    pub int_at_fine_entry: u64,
    /// ... of those, the ones at some other phys.
    pub int_at_fine_other: u64,
    /// The same interrupts bucketed by phys, which is the only key that may be
    /// used for routine attribution.
    pub int_at_fine_bank: BTreeMap<String, u64>,
}

/// Parse `evidence/p5b126_runs.json`. A row missing any of the four columns of the
/// equation is an error: a row that silently lacks `preempt` would read as
/// "all of this difference is shell re-entry", which is the mistake this section
/// exists to prevent.
pub fn parse_head_side_rows(text: &str) -> Result<Vec<HeadSideRow>, String> {
    let root: Value = serde_json::from_str(text).map_err(|e| format!("p126 runs: {e}"))?;
    let rows = root
        .get("rows")
        .and_then(Value::as_array)
        .ok_or_else(|| "p126 runs: no array at `rows`".to_string())?;
    let mut out = Vec::with_capacity(rows.len());
    for (i, row) in rows.iter().enumerate() {
        let at = format!("p126 runs row {i}");
        let band = row
            .get("band")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("{at}: no string `band`"))?
            .to_string();
        let bank = row
            .get("intAtFineBank")
            .and_then(Value::as_object)
            .ok_or_else(|| format!("{at}: no `intAtFineBank` block"))?;
        let mut int_at_fine_bank = BTreeMap::new();
        for (key, value) in bank {
            let n = value
                .as_u64()
                .ok_or_else(|| format!("{at}: intAtFineBank `{key}` is not an integer"))?;
            int_at_fine_bank.insert(key.clone(), n);
        }
        out.push(HeadSideRow {
            band,
            boots: number(row, "boots", &at)?,
            head8: number(row, "head8", &at)?,
            head_hook: number(row, "head_hook", &at)?,
            head_other: number(row, "head_other", &at)?,
            fine8: number(row, "fine8", &at)?,
            fine_hook: number(row, "fine_hook", &at)?,
            bypass: number(row, "bypass", &at)?,
            preempt: number(row, "preempt", &at)?,
            legs: number(row, "legs", &at)?,
            int_at_fine: number(row, "intAtFine", &at)?,
            int_at_fine_entry: number(row, "intAtFine8", &at)?,
            int_at_fine_other: number(row, "intAtFineOther", &at)?,
            int_at_fine_bank,
        });
    }
    Ok(out)
}

/// How the two-cause reading can stop being supported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeadSideFinding {
    /// The sweep stopped describing the bands this crate quotes counts from.
    HeadSideRows {
        /// Rows found.
        found: usize,
        /// Rows expected ([`HEAD_SIDE_ROWS_EXPECT`]).
        expected: usize,
    },
    /// `fine8 - fine_hook` is not `bypass + preempt` on this band: the difference
    /// has an unexplained remainder, so the two-cause sentence is not what this
    /// file measures any more.
    DifferenceNotExplained {
        /// Band the row belongs to.
        band: String,
        /// `fine8 - fine_hook`, or negative if the fine view is the smaller one.
        raw: i64,
        /// Shell re-entry claimed by the row.
        bypass: u64,
        /// Interrupt displacement claimed by the row.
        preempt: u64,
    },
    /// The interrupt term is not paired one-for-one with the interrupts that
    /// landed at the entry cell's phys, so one of the two columns is being moved.
    PreemptNotPaired {
        /// Band the row belongs to.
        band: String,
        /// Fake retirements claimed.
        preempt: u64,
        /// Interrupts at the entry cell's phys.
        at_entry: u64,
    },
    /// The logical interrupt total does not split into its own phys buckets.
    ScaleNotClosed {
        /// Band the row belongs to.
        band: String,
        /// Logical total.
        total: u64,
        /// Sum of the two named buckets.
        split: u64,
    },
    /// A phys bucket this module has no reading for: either the sweep widened its
    /// window or someone keyed the buckets by logical address.
    UnexpectedPhysBucket {
        /// Band the row belongs to.
        band: String,
        /// Bucket key found.
        key: String,
    },
    /// A shell re-entry was actually read at the fine-side cell. Not an error in
    /// the register — it is the number that turns this crate's `>=` into an
    /// equality for that one cell, so it is reported rather than swallowed.
    TrueBypassRead {
        /// Band the row belongs to.
        band: String,
        /// Passages read.
        found: u64,
    },
    /// The summed interrupt total moved off [`INTERRUPT_TOTAL_EXPECT`].
    InterruptTotalDrifted {
        /// Sum found.
        found: u64,
        /// Expected sum.
        expected: u64,
    },
    /// One phys bucket moved off [`INTERRUPT_PHYS_SPLIT_EXPECT`] — which is the
    /// leg that goes red if anyone re-merges the two cells behind the logical name.
    PhysSplitDrifted {
        /// Bucket keyed by phys.
        ph: String,
        /// Count found.
        found: u64,
        /// Count expected.
        expected: u64,
    },
    /// The engine no longer looks like the mechanism the second cause needs.
    InterruptStepRetires {
        /// Which premise went: the sequence marker, the `step()` return, or an
        /// emission that appeared inside the sequence.
        premise: &'static str,
    },
}

impl fmt::Display for HeadSideFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HeadSideFinding::HeadSideRows { found, expected } => write!(
                f,
                "p126 head-side sweep has {found} rows, expected {expected}"
            ),
            HeadSideFinding::DifferenceNotExplained {
                band,
                raw,
                bypass,
                preempt,
            } => write!(
                f,
                "`{band}`: fine8 - fine_hook = {raw} but bypass + preempt = {} \u{2014} the difference between the two views is no longer explained by the two known causes",
                bypass + preempt
            ),
            HeadSideFinding::PreemptNotPaired {
                band,
                preempt,
                at_entry,
            } => write!(
                f,
                "`{band}`: preempt {preempt} != interrupts at the entry phys {at_entry}: the interrupt term is no longer paired with the interrupts that landed there"
            ),
            HeadSideFinding::ScaleNotClosed { band, total, split } => write!(
                f,
                "`{band}`: logical interrupt total {total} does not equal its phys split {split}: the two scales are being mixed"
            ),
            HeadSideFinding::UnexpectedPhysBucket { band, key } => write!(
                f,
                "`{band}`: interrupt bucket `{key}` is neither of the two phys cells this register has a reading for (a logical key such as `$8332` is the classic way in)"
            ),
            HeadSideFinding::TrueBypassRead { band, found } => write!(
                f,
                "`{band}`: {found} true bypass passages read at the fine-side cell; this is the count that lets that cell's hook count be quoted as an equality"
            ),
            HeadSideFinding::InterruptTotalDrifted { found, expected } => write!(
                f,
                "interrupts at logical `$8332` sum to {found}, expected {expected}"
            ),
            HeadSideFinding::PhysSplitDrifted {
                ph,
                found,
                expected,
            } => write!(
                f,
                "interrupts bucketed at phys `{ph}` read {found}, expected {expected}"
            ),
            HeadSideFinding::InterruptStepRetires { premise } => write!(
                f,
                "CPU core no longer supports the second cause: {premise}"
            ),
        }
    }
}

/// Read the two-cause structure off the pinned sweep.
#[must_use]
pub fn audit_head_side(rows: &[HeadSideRow]) -> Vec<HeadSideFinding> {
    let mut out = Vec::new();
    if rows.len() != HEAD_SIDE_ROWS_EXPECT {
        out.push(HeadSideFinding::HeadSideRows {
            found: rows.len(),
            expected: HEAD_SIDE_ROWS_EXPECT,
        });
    }
    let mut total: u64 = 0;
    let mut per_phys: BTreeMap<String, u64> = BTreeMap::new();
    for row in rows {
        let raw = row.fine8 as i64 - row.fine_hook as i64;
        if raw < 0 || raw as u64 != row.bypass + row.preempt {
            out.push(HeadSideFinding::DifferenceNotExplained {
                band: row.band.clone(),
                raw,
                bypass: row.bypass,
                preempt: row.preempt,
            });
        }
        if row.preempt != row.int_at_fine_entry {
            out.push(HeadSideFinding::PreemptNotPaired {
                band: row.band.clone(),
                preempt: row.preempt,
                at_entry: row.int_at_fine_entry,
            });
        }
        let split: u64 = row.int_at_fine_bank.values().sum();
        if split != row.int_at_fine || row.int_at_fine_entry + row.int_at_fine_other != split {
            out.push(HeadSideFinding::ScaleNotClosed {
                band: row.band.clone(),
                total: row.int_at_fine,
                split,
            });
        }
        for (key, value) in &row.int_at_fine_bank {
            if !INTERRUPT_PHYS_SPLIT_EXPECT.iter().any(|(ph, _)| ph == key) {
                out.push(HeadSideFinding::UnexpectedPhysBucket {
                    band: row.band.clone(),
                    key: key.clone(),
                });
            }
            *per_phys.entry(key.clone()).or_insert(0) += value;
        }
        if row.bypass != 0 {
            out.push(HeadSideFinding::TrueBypassRead {
                band: row.band.clone(),
                found: row.bypass,
            });
        }
        total += row.int_at_fine;
    }
    if total != INTERRUPT_TOTAL_EXPECT {
        out.push(HeadSideFinding::InterruptTotalDrifted {
            found: total,
            expected: INTERRUPT_TOTAL_EXPECT,
        });
    }
    for (ph, expected) in INTERRUPT_PHYS_SPLIT_EXPECT {
        let found = per_phys.get(ph).copied().unwrap_or(0);
        if found != expected {
            out.push(HeadSideFinding::PhysSplitDrifted {
                ph: ph.to_string(),
                found,
                expected,
            });
        }
    }
    out
}

/// Read the mechanism itself off the CPU core: the interrupt sequence must not
/// emit either of the two edges a retiring step emits, and `step()` must hand off
/// and return without running an instruction.
#[must_use]
pub fn audit_interrupt_step(text: &str) -> Vec<HeadSideFinding> {
    let mut out = Vec::new();
    let Some(start) = text.find(INTERRUPT_SEQUENCE) else {
        out.push(HeadSideFinding::InterruptStepRetires {
            premise: INTERRUPT_SEQUENCE,
        });
        return out;
    };
    let body = &text[start..];
    let Some(open) = body.find('{') else {
        out.push(HeadSideFinding::InterruptStepRetires {
            premise: INTERRUPT_SEQUENCE,
        });
        return out;
    };
    let mut depth = 0usize;
    let mut end = body.len();
    for (i, ch) in body[open..].char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    end = open + i + 1;
                    break;
                }
            }
            _ => {}
        }
    }
    let body = &body[open..end];
    for edge in RETIREMENT_EDGES {
        if body.contains(edge) {
            out.push(HeadSideFinding::InterruptStepRetires { premise: edge });
        }
    }
    if !text.contains(INTERRUPT_STEP_RETURNS) {
        out.push(HeadSideFinding::InterruptStepRetires {
            premise: INTERRUPT_STEP_RETURNS,
        });
    }
    out
}
