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

/// Read the whole entry set from the registered modules.
pub fn read_entries() -> Result<Entries, ReadErr> {
    let mut out = Entries::default();
    for name in IDIOM_MODULES {
        let path = module_path(name);
        let text = std::fs::read_to_string(&path).map_err(|_| ReadErr::Missing(path.clone()))?;
        let here = parse_entries(name, &text)?;
        // `decls` counts every textual declaration, `distinct` every cell: the two
        // differ exactly when a module declares one cell twice.
        out.decls += text.matches("entryPhys:").count();
        out.by_module.insert((*name).to_string(), here.len());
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
    /// The install site is gone: nothing puts a shell on an entry cell any more,
    /// and every "bypass-prone" label in this module needs re-arguing.
    InstallPremiseGone,
    /// The recovery of the original is gone, which is the half that decides
    /// *which* function a re-entry runs.
    OrigPremiseGone,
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
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Finding::BypassPremise { found } => write!(
                f,
                "shell bypass literal found {found}x, expected {SHELL_BYPASS_EXPECT}"
            ),
            Finding::ShellMarkGone => write!(f, "shell marker {SHELL_MARK} absent from shell.js"),
            Finding::InstallPremiseGone => {
                write!(f, "install site `{MACHINE_INSTALL}` absent from machine.js")
            }
            Finding::OrigPremiseGone => {
                write!(f, "original recovery `{MACHINE_ORIG}` absent from machine.js")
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

/// Re-read every premise this module rests on, and re-derive every flag it
/// states. An empty vector is the only acceptable answer from a test.
#[must_use]
pub fn audit(
    entries: &Entries,
    registry: &str,
    shell: &str,
    machine: &str,
    trace_tool: &str,
) -> Vec<Finding> {
    let mut out = Vec::new();
    let found = shell_bypass_count(shell);
    if found != SHELL_BYPASS_EXPECT {
        out.push(Finding::BypassPremise { found });
    }
    if !shell.contains(SHELL_MARK) {
        out.push(Finding::ShellMarkGone);
    }
    if !machine.contains(MACHINE_INSTALL) {
        out.push(Finding::InstallPremiseGone);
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
    for hook in TRACE_HOOKS {
        if !trace_tool.contains(hook.lit) {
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
    out
}
