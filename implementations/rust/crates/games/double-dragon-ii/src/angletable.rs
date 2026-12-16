//! Rule **R-LOAD-1** — the polar angle a slot loads is a *table*, reached in two
//! steps through a second state byte, and it carries the reason for its own
//! zeros.
//!
//! The machine reads a direction nibble, looks the slot's **script index** up,
//! stores that byte into `$042C,x`, and looks the **polar angle** up from it:
//!
//! ```text
//!   direction nibble  ->  $8705 ->  script index  ->  $81EC ->  polar angle
//! ```
//!
//! Three things are asserted here and nothing else:
//!
//!   1. the angle is a **table lookup, not an arithmetic form the bands could
//!      confirm**. `angle == index << 5` is contradicted by 3,763 of the 4,419
//!      recorded loads — it agrees only where the index is zero, and there the
//!      machine never consults the table. One arithmetic form survives all band
//!      data: `angle == (index - 1) << 5` matches every load with a non-zero
//!      index, and against the ROM it fails on index 0 (the 656 loads the machine
//!      never looks up) and on indices 10, 12, 13 and 14, none of which any band
//!      reaches. Register row `N-5` says
//!      what that costs: the bands prove the table's *values*, not its
//!      non-arithmetic, and only the ROM image pins the upper half. Index 1,
//!      whose entry is zero, is on the tapes 286 times;
//!   2. the lookup is **one-way**. `$81EC` is not injective (`$40 <- {3, 11, 12,
//!      13}`, `$C0 <- {7, 15}`), so "which script index produced this angle" has
//!      no answer at ROM level and this module offers no inverse — a witness
//!      test in `tests/theta_load.rs` plus a structural one in
//!      [`crate::golden_audit::load_law_findings`] keep it that way;
//!   3. a zero angle has **two distinct origins** that must stay distinguishable:
//!      the slot's script index *is* zero ([`LoadOrigin::NoIndex`], 656 of
//!      the 2p band's 1030 loads) versus an index that exists whose table entry
//!      is zero ([`LoadOrigin::EntryZero`], 205 / 81 loads on advL4 / play_l12
//!      and **0** on 2p). Any "is the angle valid" test has to say which one it
//!      means; collapsing them is a leg in its own right.
//!
//! The intermediate is not an implementation detail: the script index is itself
//! a byte the machine stores (`$042C,x`), which is why the law is exposed as two
//! functions instead of one composition, and why [`LoadedAngle`] carries an
//! `origin` rather than the angle alone.
//!
//! **Scope, and it is narrow.** In-band the load station was only ever seen to
//! run for slot 0 (bands advL4 / play_l12) and slots 0 and 1 (band 2p), from one
//! physical entry window; the angles that slots 2..6 hold come from other
//! writers. The forensic line's own note that the station's *gates* only cover
//! two of its three call sites (P5b84) is the reason no gate appears here: this
//! rule states what a load computes, never when or for whom one happens.
//!
//! What this rule is **not**:
//!   * not a schedule. Nothing here decides that a load happens, which slot it
//!     is for, or on which frame; no phase in [`crate::Game::tick`] calls it and
//!     the crate still holds no theta cell; register row `N-3` of
//!     [`crate::golden_audit::ANGLE_LAW_ROWS`] records why that stays a gap;
//!   * not the nibble's provenance. The input is a 4-bit code; where it came
//!     from, and the fact that the byte it is masked out of is refreshed on only
//!     some frames, is `R-PAD-1`'s and the forensic line's P5b85 business;
//!   * not a meaning. No angle is "facing right", no index is a "script"; the
//!     words `script` and `angle` are the forensic line's station names for two
//!     ROM tables, nothing more;
//!   * not the angle's carrier: the kernel-side identity "the angle a kernel call
//!     reads is the last byte written to that cell" is recomputed here as
//!     evidence ([`value_leg_report`]) and deliberately **not** promoted to a
//!     rule this batch (P5c37 ① says why).

// ---------------------------------------------------------------------------
// The law itself: two tables, one masked input, no inverse, no clock
// ---------------------------------------------------------------------------

/// Both tables are 16 entries and both are indexed by a nibble, so one bound
/// covers the two of them.
pub const TABLE_LEN: usize = 16;

/// Bits kept when a direction nibble is taken out of the byte that holds it.
pub const NIBBLE_MASK: u8 = 0x0f;

/// Physical PRG offset of the angle table (the machine reaches it as `$81EC`).
pub const ANGLE_TABLE_PHYS: u32 = 0x181ec;

/// Physical PRG offset of the script-index table (the machine reaches it as
/// `$8705`).
pub const SCRIPT_INDEX_TABLE_PHYS: u32 = 0x18705;

/// The pinned expectation for the angle table, index -> angle.
///
/// Kept next to the code that uses it so the shape is visible, and *proved*
/// twice over: entries 0..=8 by 4,419 loads on the three bands
/// ([`load_law_report`]), entries 9..=15 only by the ROM bytes
/// ([`tables_from_rom`]) — no load in any band used an index above 8, so the
/// upper half is ROM-witnessed and band-unwitnessed. That asymmetry is the
/// rule's range, not a detail: see `tests/theta_load.rs`
/// `the_arithmetic_reading_that_survives_the_bands_stops_where_the_bands_do`.
pub const ANGLE_TABLE: [u8; TABLE_LEN] = [
    0, 0, 32, 64, 96, 128, 160, 192, 224, 0, 0, 64, 64, 64, 0, 192,
];

/// The pinned expectation for the script-index table, nibble -> index.
///
/// Nibbles 3, 7 and 11..=15 never appear on any band; their entries are
/// ROM-witnessed only.
pub const SCRIPT_INDEX_TABLE: [u8; TABLE_LEN] = [0, 3, 7, 0, 5, 4, 6, 0, 1, 2, 8, 0, 0, 0, 0, 0];

/// Why an angle is what it is. The two zero readings are kept apart because the
/// machine reaches them from different places and they are not interchangeable:
/// see [`LoadedAngle::origin`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LoadOrigin {
    /// The index is non-zero and its table entry is non-zero: an ordinary load.
    Scripted,
    /// The index itself is zero. The machine got here by storing a zero into
    /// the slot's index byte, so there is nothing to look up.
    NoIndex,
    /// The index is non-zero but its table entry happens to be zero (index 1,
    /// 9, 10 or 14): the lookup ran and answered zero.
    EntryZero,
}

/// One answer of the angle table, with the reason attached.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LoadedAngle {
    /// The angle the load would store.
    pub angle: u8,
    /// Why it is that angle — and for zero, *which* zero it is.
    pub origin: LoadOrigin,
}

/// The load's first step: the direction nibble inside the byte that carries it.
///
/// The mask is not decoration. On the three bands 226 of the 4,419 loads ran on
/// a byte whose high nibble was non-zero (42 / 48 / 6 of them with bit 7 set),
/// and the law ignores every bit above the low nibble — so a reading that used
/// the whole byte, or that treated bit 7 as part of the code, disagrees with the
/// machine on those loads.
#[must_use]
pub const fn direction_nibble(carrier: u8) -> u8 {
    carrier & NIBBLE_MASK
}

/// The load's second step: nibble -> the slot's script index.
///
/// Input is taken masked so a caller cannot pass a byte and get a modulo
/// surprise; the result is the byte the machine stores into `$042C,x`.
#[must_use]
pub fn script_index_for_nibble(nibble: u8) -> u8 {
    SCRIPT_INDEX_TABLE[usize::from(nibble & NIBBLE_MASK)]
}

/// The load's third step: script index -> polar angle, with its origin.
#[must_use]
pub fn angle_for_script_index(index: u8) -> LoadedAngle {
    let index = index & NIBBLE_MASK;
    let angle = ANGLE_TABLE[usize::from(index)];
    let origin = if index == 0 {
        LoadOrigin::NoIndex
    } else if angle == 0 {
        LoadOrigin::EntryZero
    } else {
        LoadOrigin::Scripted
    };
    LoadedAngle { angle, origin }
}

/// The composition the load performs end to end.
///
/// Provided because the differential receives the nibble and the resulting
/// angle, not the intermediate. Code that models the index byte itself should
/// use [`script_index_for_nibble`] and [`angle_for_script_index`] separately —
/// the intermediate is a stored byte, and folding it away is how a model ends up
/// claiming the angle came straight out of the nibble.
#[must_use]
pub fn angle_for_direction_code(code: u8) -> LoadedAngle {
    angle_for_script_index(script_index_for_nibble(direction_nibble(code)))
}

// ---------------------------------------------------------------------------
// The ROM leg: recompute both tables from the physical PRG image
// ---------------------------------------------------------------------------

/// Both tables as the ROM bytes have them, read from the physical PRG image.
///
/// This is the leg that makes the constants above *checkable* rather than
/// restated: it reads 32 bytes out of the 256 KiB image the repository carries
/// ([`crate::prgimage`]) at [`ANGLE_TABLE_PHYS`] / [`SCRIPT_INDEX_TABLE_PHYS`].
/// The forensic line's own tools do the same thing at their end, and the three
/// bands' channel files echo both tables in their `meta` line, so the constants,
/// the image and the recording are three separate places a table can disagree.
#[must_use]
pub fn tables_from_rom(image: &crate::prgimage::PrgImage) -> ([u8; TABLE_LEN], [u8; TABLE_LEN]) {
    (
        image.window::<TABLE_LEN>(ANGLE_TABLE_PHYS),
        image.window::<TABLE_LEN>(SCRIPT_INDEX_TABLE_PHYS),
    )
}

/// One way the law's tables and the ROM's tables can disagree.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TableFinding {
    /// A slot of the angle table holds a different byte than the code does.
    AngleEntry {
        /// Which index.
        index: usize,
        /// What the ROM says.
        rom: u8,
        /// What [`ANGLE_TABLE`] says.
        code: u8,
    },
    /// A slot of the script-index table holds a different byte.
    IndexEntry {
        /// Which nibble.
        nibble: usize,
        /// What the ROM says.
        rom: u8,
        /// What [`SCRIPT_INDEX_TABLE`] says.
        code: u8,
    },
}

/// Compare the two pinned tables against the ROM image. An empty list is the
/// only acceptable answer; the entries nothing in band exercised are part of the
/// comparison, because the ROM is their only witness.
#[must_use]
pub fn table_findings(image: &crate::prgimage::PrgImage) -> Vec<TableFinding> {
    let (rom_angle, rom_index) = tables_from_rom(image);
    let mut findings = Vec::new();
    for i in 0..TABLE_LEN {
        if rom_angle[i] != ANGLE_TABLE[i] {
            findings.push(TableFinding::AngleEntry {
                index: i,
                rom: rom_angle[i],
                code: ANGLE_TABLE[i],
            });
        }
        if rom_index[i] != SCRIPT_INDEX_TABLE[i] {
            findings.push(TableFinding::IndexEntry {
                nibble: i,
                rom: rom_index[i],
                code: SCRIPT_INDEX_TABLE[i],
            });
        }
    }
    findings
}

// ---------------------------------------------------------------------------
// The evidence channel: `dd2-theta-bind/v1`
// ---------------------------------------------------------------------------
//
// One file per band, written by the forensic line's P5b89 (`tools/
// p89_theta_bind.js`), one JSON object per line on **one ordinal line**: `s`
// counts 0..n-1 across all four event kinds, so ordering between a write, a
// load, a kernel call and a transform is a recorded fact and not something a
// reader has to reconstruct from frame numbers (frames straddle VBlank, which is
// exactly the trap P5b55 registered). The file lives under `workshop/evidence/`,
// not `workshop/tapes/`, so it is audited through
// [`crate::golden_audit::EXTRA_AUDITED_FILES`] — which registers what that costs.

/// Schema this reader accepts, checked against `meta.schema`.
pub const BIND_SCHEMA: &str = "dd2-theta-bind/v1";

/// The band whose channel is read by [`default_theta_bind_advl4_path`].
pub const BAND_ADVL4: &str = "tape_advL4";
/// The band whose channel is read by [`default_theta_bind_play_l12_path`].
pub const BAND_PLAY_L12: &str = "tape_play_l12";
/// The band whose channel is read by [`default_theta_bind_2p_path`].
pub const BAND_2P: &str = "tape_2p";

/// advL4 band of the theta binding channel.
pub fn default_theta_bind_advl4_path() -> std::path::PathBuf {
    bind_path("DD2_THETA_BIND_ADVL4", "p89_theta_bind_tape_advL4.jsonl")
}

/// play_l12 band of the theta binding channel.
pub fn default_theta_bind_play_l12_path() -> std::path::PathBuf {
    bind_path(
        "DD2_THETA_BIND_PLAY_L12",
        "p89_theta_bind_tape_play_l12.jsonl",
    )
}

/// 2p band of the theta binding channel.
pub fn default_theta_bind_2p_path() -> std::path::PathBuf {
    bind_path("DD2_THETA_BIND_2P", "p89_theta_bind_tape_2p.jsonl")
}

/// The three files are one contract with three instances, so they share one
/// directory and one override shape. The directory is the forensic line's
/// `evidence/`, deliberately not restated as a string here: it is taken from
/// the auditor, which takes it from the manifest's own layout.
fn bind_path(var: &str, file: &str) -> std::path::PathBuf {
    if let Ok(p) = std::env::var(var) {
        return p.into();
    }
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../../../js/games/doubledragon_js/workshop/evidence/{file}"
    ))
}

/// What the channel's `meta` line recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindMeta {
    /// `dd2-theta-bind/v1`.
    pub schema: String,
    /// Band name, e.g. `tape_advL4`.
    pub tape: String,
    /// sha256 of the `.json` tape the events were recorded from.
    pub tape_sha256: String,
    /// Frames covered.
    pub frames: u32,
    /// The station the channel calls the angle load (a name, not a rule input).
    pub load_ip: String,
    /// The station the channel calls the motion kernel entry.
    pub kernel_ip: String,
    /// Angle table as the recording echoed it.
    pub rom_tbl_81ec: [u8; TABLE_LEN],
    /// Script-index table as the recording echoed it.
    pub rom_tbl_8705: [u8; TABLE_LEN],
    /// Slot count the recorder scanned.
    pub nslot: usize,
}

/// A bus write that landed inside the angle window `$030F..$0315`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteRow {
    /// Position on the channel's ordinal line.
    pub s: u64,
    /// Frame, as the recorder attributed it.
    pub frame: u32,
    /// **Byte address** written, not a slot: three families share these seven
    /// bytes, and the forensic line's own note forbids reading `cell - $030F`
    /// as a slot number.
    pub cell: u16,
    /// Instruction start address of the writer.
    pub ip: String,
    /// The disassembly the recorder booked at [`WriteRow::ip`] — the mnemonic is
    /// what [`write_form`] classifies. Kept verbatim: the classification is a
    /// reading of this field, never of an assumption about the station.
    pub txt: String,
    /// Byte before.
    pub pre: u8,
    /// Byte after: what any later read of that address sees.
    pub post: u8,
}

/// The angle load station running: the nibble, the index, the angle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadRow {
    /// Position on the ordinal line.
    pub s: u64,
    /// Frame.
    pub frame: u32,
    /// Slot the load stored for.
    pub slot: usize,
    /// Angle the load put in its accumulator (the byte it is about to store).
    pub theta: u8,
    /// `$042C,x` at that instant: the script index.
    pub y: u8,
    /// `$E2,x` at that instant, whole byte.
    pub e2: u8,
    /// `$E2,x & $0F`: the direction nibble.
    pub nib: u8,
}

/// A motion kernel entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KernelRow {
    /// Position on the ordinal line.
    pub s: u64,
    /// Frame.
    pub frame: u32,
    /// Slot the kernel was entered for.
    pub slot: usize,
    /// Angle the kernel read.
    pub theta: u8,
    /// Distance the kernel read. **Only its being zero or not is a witnessed
    /// fact** (the channel's own transform-pairing gate); the number itself is
    /// read by no judgement in either line.
    pub d: u8,
}

/// One coordinate-transform arm returning, with the delta it produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransformRow {
    /// Position on the ordinal line.
    pub s: u64,
    /// Frame.
    pub frame: u32,
    /// Slot.
    pub slot: usize,
    /// Which of the four arms (`X+` / `X-` / `Y+` / `Y-`).
    pub axis: String,
    /// Angle in force.
    pub theta: u8,
    /// Distance in force.
    pub d: u8,
    /// Delta on X.
    pub dx: i32,
    /// Delta on Y.
    pub dy: i32,
}

/// One event on the channel, in recorded order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BindEvent {
    /// A bus write inside the angle window.
    Write(WriteRow),
    /// The angle load station ran.
    Load(LoadRow),
    /// A motion kernel entry.
    Kernel(KernelRow),
    /// A coordinate transform arm returned.
    Transform(TransformRow),
}

/// One band's whole channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindChannel {
    /// The `meta` line.
    pub meta: BindMeta,
    /// Every event, in ordinal order.
    pub events: Vec<BindEvent>,
}

impl BindChannel {
    /// The loads, in order.
    pub fn loads(&self) -> impl Iterator<Item = &LoadRow> {
        self.events.iter().filter_map(|e| match e {
            BindEvent::Load(r) => Some(r),
            _ => None,
        })
    }

    /// The kernel entries, in order.
    pub fn kernels(&self) -> impl Iterator<Item = &KernelRow> {
        self.events.iter().filter_map(|e| match e {
            BindEvent::Kernel(r) => Some(r),
            _ => None,
        })
    }

    /// The bus writes inside the angle window, in order. Three families share
    /// these seven bytes, so this is deliberately a stream over byte addresses
    /// and not over slots.
    pub fn writes(&self) -> impl Iterator<Item = &WriteRow> {
        self.events.iter().filter_map(|e| match e {
            BindEvent::Write(r) => Some(r),
            _ => None,
        })
    }

    /// Count of each event kind, as `(writes, loads, kernels, transforms)`.
    #[must_use]
    pub fn counts(&self) -> (u32, u32, u32, u32) {
        let mut c = [0u32; 4];
        for e in &self.events {
            c[match e {
                BindEvent::Write(_) => 0,
                BindEvent::Load(_) => 1,
                BindEvent::Kernel(_) => 2,
                BindEvent::Transform(_) => 3,
            }] += 1;
        }
        (c[0], c[1], c[2], c[3])
    }
}

/// Read one band's channel. Strict: a line whose `t` is none of the five known
/// kinds, a missing field, an ordinal that is not the next integer, or a schema
/// this reader does not know all panic. A silently skipped line would shrink a
/// count, and every count in this file is a pinned number.
#[must_use]
pub fn read_bind_channel<P: AsRef<std::path::Path>>(path: P) -> BindChannel {
    use serde_json::Value;
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: cannot read: {e}", path.display()));
    let mut meta: Option<BindMeta> = None;
    let mut events: Vec<BindEvent> = Vec::new();
    let mut next_s: u64 = 0;
    for (number, line) in text.lines().filter(|l| !l.is_empty()).enumerate() {
        let where_ = format!("{}: line {}", path.display(), number + 1);
        let v: Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("{where_}: {e}"));
        let kind = v["t"].as_str().unwrap_or_else(|| panic!("{where_}: no t"));
        if kind == "meta" {
            assert!(meta.is_none(), "{where_}: a second meta line");
            let mut rom_tbl_81ec = [0u8; TABLE_LEN];
            let mut rom_tbl_8705 = [0u8; TABLE_LEN];
            for (i, slot) in v["romTbl81ec"]
                .as_array()
                .unwrap_or_else(|| panic!("{where_}: meta has no romTbl81ec"))
                .iter()
                .enumerate()
                .take(TABLE_LEN)
            {
                rom_tbl_81ec[i] = byte_of(slot, "romTbl81ec", &where_);
            }
            for (i, slot) in v["romTbl8705"]
                .as_array()
                .unwrap_or_else(|| panic!("{where_}: meta has no romTbl8705"))
                .iter()
                .enumerate()
                .take(TABLE_LEN)
            {
                rom_tbl_8705[i] = byte_of(slot, "romTbl8705", &where_);
            }
            meta = Some(BindMeta {
                schema: v["schema"].as_str().unwrap_or_default().to_string(),
                tape: v["tape"].as_str().unwrap_or_default().to_string(),
                tape_sha256: v["tapeSha256"].as_str().unwrap_or_default().to_string(),
                frames: num(&v["frames"], "frames", &where_) as u32,
                load_ip: v["loadIp"].as_str().unwrap_or_default().to_string(),
                kernel_ip: v["kernelIp"].as_str().unwrap_or_default().to_string(),
                rom_tbl_81ec,
                rom_tbl_8705,
                nslot: num(&v["nslot"], "nslot", &where_) as usize,
            });
            continue;
        }
        let s = num(&v["s"], "s", &where_);
        assert_eq!(s, next_s, "{where_}: ordinal {s} is not {next_s}");
        next_s += 1;
        let frame = num(&v["f"], "f", &where_) as u32;
        // Only three of the four kinds carry a slot: a write carries a byte
        // address instead, and reading a slot off one would be the very
        // cell-as-slot confusion this channel's own note forbids.
        let slot = || num(&v["slot"], "slot", &where_) as usize;
        events.push(match kind {
            "W" => BindEvent::Write(WriteRow {
                s,
                frame,
                cell: num(&v["cell"], "cell", &where_) as u16,
                ip: v["ip"].as_str().unwrap_or_default().to_string(),
                txt: v["txt"].as_str().unwrap_or_default().to_string(),
                pre: byte_of(&v["pre"], "pre", &where_),
                post: byte_of(&v["post"], "post", &where_),
            }),
            "L" => BindEvent::Load(LoadRow {
                s,
                frame,
                slot: slot(),
                theta: byte_of(&v["th"], "th", &where_),
                y: byte_of(&v["y"], "y", &where_),
                e2: byte_of(&v["e2"], "e2", &where_),
                nib: byte_of(&v["nib"], "nib", &where_),
            }),
            "K" => BindEvent::Kernel(KernelRow {
                s,
                frame,
                slot: slot(),
                theta: byte_of(&v["th"], "th", &where_),
                d: byte_of(&v["d"], "d", &where_),
            }),
            "T" => BindEvent::Transform(TransformRow {
                s,
                frame,
                slot: slot(),
                axis: v["axis"].as_str().unwrap_or_default().to_string(),
                theta: byte_of(&v["th"], "th", &where_),
                d: byte_of(&v["d"], "d", &where_),
                dx: signed(&v["dx"], "dx", &where_) as i32,
                dy: signed(&v["dy"], "dy", &where_) as i32,
            }),
            other => panic!("{where_}: event kind {other:?} is not one this reader knows"),
        });
    }
    let meta = meta.unwrap_or_else(|| panic!("{}: no meta line", path.display()));
    assert_eq!(
        meta.schema,
        BIND_SCHEMA,
        "{}: schema {:?}, this reader knows {BIND_SCHEMA:?}",
        path.display(),
        meta.schema
    );
    BindChannel { meta, events }
}

fn num(v: &serde_json::Value, field: &str, where_: &str) -> u64 {
    v.as_u64()
        .unwrap_or_else(|| panic!("{where_}: {field} is not a number"))
}

fn signed(v: &serde_json::Value, field: &str, where_: &str) -> i64 {
    v.as_i64()
        .unwrap_or_else(|| panic!("{where_}: {field} is not a number"))
}

fn byte_of(v: &serde_json::Value, field: &str, where_: &str) -> u8 {
    let n = num(v, field, where_);
    assert!(n < 256, "{where_}: {field} is {n}, not a byte");
    n as u8
}

// ---------------------------------------------------------------------------
// Recomputation: what the bands say about the law
// ---------------------------------------------------------------------------

/// Low byte of the window the channel records writes for (`$030F..$0315`).
pub const ANGLE_WINDOW_LO: u16 = 0x030f;

/// The cell a kernel entry for `slot` reads its angle from.
///
/// This arithmetic belongs to the **kernel**, which indexes its angle store from
/// `$030F`; it is not a general slot decoder, and it is emphatically not how to
/// read a slot out of a write row's `cell` (three families share the window with
/// different bases — the forensic line's note on this is `p87`'s 禁令 ①).
#[must_use]
pub fn kernel_angle_cell(slot: usize) -> u16 {
    ANGLE_WINDOW_LO + slot as u16
}

/// What one band says about the load law. Every field is a count of *band*
/// events, computed here rather than quoted; `tests/theta_load.rs` pins each one
/// and the mutation battery has these numbers as targets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoadLawReport {
    /// Loads on the channel.
    pub loads: u32,
    /// Loads where `direction_nibble(e2) != nib`: the mask as the law states it
    /// is not the mask the machine used.
    pub nibble_leg_mismatch: u32,
    /// Loads where `script_index_for_nibble(nib) != y`.
    pub index_leg_mismatch: u32,
    /// Loads where `angle_for_script_index(y).angle != theta`.
    pub angle_leg_mismatch: u32,
    /// Loads whose very next channel event is not a write to the angle cell of
    /// the same slot: the store the load is supposed to perform did not follow.
    pub store_not_immediate: u32,
    /// Those stores that came from a different station than `meta.loadIp`.
    pub store_station_mismatch: u32,
    /// Those stores whose `post` is not the angle the law predicts.
    pub store_value_mismatch: u32,
    /// Bus writes recorded at the load station's own address (`meta.load_ip`).
    ///
    /// This is the *bus* leg of the same station the load rows come from, and
    /// `tests/theta_load.rs` pins it equal to [`LoadLawReport::loads`]. The
    /// forensic line's own note on the band map (P5b90 §9/§12) is that this
    /// equality is **not** general: 14 of their 82 roster stations are also idiom
    /// routine entries, and on such a station the station hook counts routine
    /// *entries* while the body leaves one bus access per inner iteration
    /// (`ph$1d0b7`: 2,944 entries against 41,216 bus reads). On these three bands
    /// the load station is not such a station, and this field is how that claim
    /// stays checked instead of assumed.
    pub writes_at_load_station: u32,
    /// Bus writes at the load station that no load row accounts for: the bus saw
    /// the station run, the station leg has nothing to show for it. The
    /// contrapositive direction of [`LoadLawReport::store_not_immediate`].
    pub stores_without_load: u32,
    /// Loads whose angle is zero because the index is zero.
    pub theta_zero_no_index: u32,
    /// Loads whose angle is zero because the table entry is zero.
    pub theta_zero_entry_zero: u32,
    /// Loads on a byte whose high nibble was non-zero: proof the mask drops
    /// something on these bands.
    pub masked_bits_set: u32,
    /// The subset of those whose bit 7 was set.
    pub masked_bit7_set: u32,
    /// Loads where `theta != (y << 5) & 0xFF`: how much band evidence the naive
    /// arithmetic reading of the table contradicts. It agrees only on the loads
    /// whose index is zero, where no lookup runs at all.
    pub naive_shift_contradicted: u32,
    /// Distinct script indices the bands exercised.
    pub indices_exercised: u32,
    /// Distinct direction nibbles the bands exercised.
    pub nibbles_exercised: u32,
}

/// Recompute [`LoadLawReport`] over one band.
#[must_use]
pub fn load_law_report(channel: &BindChannel) -> LoadLawReport {
    let mut report = LoadLawReport::default();
    let mut seen_index = [false; TABLE_LEN];
    let mut seen_nibble = [false; TABLE_LEN];
    for (position, event) in channel.events.iter().enumerate() {
        // The write leg first, so a station run with no load row is counted
        // rather than skipped by the `Load` filter below.
        if let BindEvent::Write(write) = event {
            if write.ip == channel.meta.load_ip {
                report.writes_at_load_station += 1;
                let preceded_by_load = matches!(
                    position.checked_sub(1).and_then(|p| channel.events.get(p)),
                    Some(BindEvent::Load(_))
                );
                if !preceded_by_load {
                    report.stores_without_load += 1;
                }
            }
        }
        let BindEvent::Load(load) = event else {
            continue;
        };
        report.loads += 1;
        if direction_nibble(load.e2) != load.nib {
            report.nibble_leg_mismatch += 1;
        }
        if script_index_for_nibble(load.nib) != load.y {
            report.index_leg_mismatch += 1;
        }
        let predicted = angle_for_script_index(load.y);
        if predicted.angle != load.theta {
            report.angle_leg_mismatch += 1;
        }
        match predicted.origin {
            LoadOrigin::Scripted => {}
            LoadOrigin::NoIndex => report.theta_zero_no_index += 1,
            LoadOrigin::EntryZero => report.theta_zero_entry_zero += 1,
        }
        if load.e2 & !NIBBLE_MASK != 0 {
            report.masked_bits_set += 1;
            if load.e2 & 0x80 != 0 {
                report.masked_bit7_set += 1;
            }
        }
        if load.theta != load.y.wrapping_shl(5) {
            report.naive_shift_contradicted += 1;
        }
        seen_index[usize::from(load.y & NIBBLE_MASK)] = true;
        seen_nibble[usize::from(load.nib)] = true;
        // The store that follows. On all three bands it is the very next event,
        // so "next event" is the pairing and anything else is a finding, not a
        // fallback to search for.
        match channel.events.get(position + 1) {
            Some(BindEvent::Write(store)) if store.cell == kernel_angle_cell(load.slot) => {
                if store.ip != channel.meta.load_ip {
                    report.store_station_mismatch += 1;
                }
                if store.post != load.theta {
                    report.store_value_mismatch += 1;
                }
            }
            _ => report.store_not_immediate += 1,
        }
    }
    report.indices_exercised = u32::try_from(seen_index.iter().filter(|s| **s).count()).unwrap();
    report.nibbles_exercised = u32::try_from(seen_nibble.iter().filter(|s| **s).count()).unwrap();
    report
}

/// What one band says about the angle's carrier — computed, **not** promoted.
///
/// The identity here is the angle's twin of `R-DIST-1`: every kernel entry reads
/// the byte the most recent write to its cell left behind. It is recomputed in
/// this crate because the rule that would own it is deliberately not landed
/// yet (P5c37 ①): the bands that carry an angle write channel are not the band
/// that carries the distance channel, so a theta cell landed now could never be
/// differential-compared against the distance cell on one timeline, which is the
/// only joint claim worth having. Until then this struct is evidence, and the
/// domain holds no angle byte.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ValueLegReport {
    /// Writes inside the window.
    pub writes: u32,
    /// Kernel entries.
    pub kernels: u32,
    /// Writes whose `pre` is not what the previous write to that cell left
    /// behind: the recording would be missing a write to that byte.
    pub chain_breaks: u32,
    /// Kernel entries with no prior write to their cell.
    pub kernels_without_prior_write: u32,
    /// Kernel entries whose angle is not the last write's `post`.
    pub value_mismatches: u32,
    /// Kernel entries for a slot the recorder did not scan (`slot >= nslot`).
    pub kernels_off_window: u32,
    /// Kernel entries per slot, sorted by slot.
    pub kernels_by_slot: Vec<(usize, u32)>,
    /// Kernel entries whose cell's last write came from the load station, per
    /// slot, sorted by slot. The whole point of this field is how *narrow* it
    /// is: it is not "which slot the kernel ran for".
    pub kernels_from_load_station_by_slot: Vec<(usize, u32)>,
    /// Kernel entries with `d == 0` that were followed by a transform: zero
    /// distance must produce no transform at all.
    pub zero_distance_with_transform: u32,
    /// Kernel entries with `d > 0` that were followed by something other than
    /// exactly two transforms.
    pub positive_distance_not_two_transforms: u32,
    /// Transforms with no kernel entry before them.
    pub orphan_transforms: u32,
}

/// Recompute [`ValueLegReport`] over one band.
#[must_use]
pub fn value_leg_report(channel: &BindChannel) -> ValueLegReport {
    let mut report = ValueLegReport::default();
    let mut held: std::collections::BTreeMap<u16, u8> = std::collections::BTreeMap::new();
    let mut writer: std::collections::BTreeMap<u16, String> = std::collections::BTreeMap::new();
    let mut slots: std::collections::BTreeMap<usize, u32> = std::collections::BTreeMap::new();
    let mut attributed: std::collections::BTreeMap<usize, u32> = std::collections::BTreeMap::new();
    let mut open: Option<(u8, bool)> = None;
    let mut transforms_for_open = 0u32;
    let close =
        |open: &mut Option<(u8, bool)>, transforms: &mut u32, report: &mut ValueLegReport| {
            let Some((d, in_window)) = open.take() else {
                return;
            };
            if !in_window {
                return;
            }
            if d == 0 && *transforms > 0 {
                report.zero_distance_with_transform += 1;
            }
            if d > 0 && *transforms != 2 {
                report.positive_distance_not_two_transforms += 1;
            }
            *transforms = 0;
        };
    for event in &channel.events {
        match event {
            BindEvent::Write(write) => {
                report.writes += 1;
                if let Some(previous) = held.get(&write.cell) {
                    if *previous != write.pre {
                        report.chain_breaks += 1;
                    }
                }
                held.insert(write.cell, write.post);
                writer.insert(write.cell, write.ip.clone());
            }
            BindEvent::Kernel(kernel) => {
                close(&mut open, &mut transforms_for_open, &mut report);
                report.kernels += 1;
                *slots.entry(kernel.slot).or_insert(0) += 1;
                let cell = kernel_angle_cell(kernel.slot);
                let in_window = kernel.slot < channel.meta.nslot;
                if !in_window {
                    report.kernels_off_window += 1;
                }
                match held.get(&cell) {
                    None => report.kernels_without_prior_write += 1,
                    Some(post) => {
                        if *post != kernel.theta {
                            report.value_mismatches += 1;
                        }
                        if writer.get(&cell).map(String::as_str)
                            == Some(channel.meta.load_ip.as_str())
                        {
                            *attributed.entry(kernel.slot).or_insert(0) += 1;
                        }
                    }
                }
                open = Some((kernel.d, in_window));
            }
            BindEvent::Transform(_) => {
                if open.is_none() {
                    report.orphan_transforms += 1;
                }
                transforms_for_open += 1;
            }
            BindEvent::Load(_) => {}
        }
    }
    close(&mut open, &mut transforms_for_open, &mut report);
    report.kernels_by_slot = slots.into_iter().collect();
    report.kernels_from_load_station_by_slot = attributed.into_iter().collect();
    report
}

// ---------------------------------------------------------------------------
// The *form* of a write — which is what decides what `pre == post` means
// ---------------------------------------------------------------------------

/// How the instruction behind a recorded write touches the byte it writes.
///
/// The reason this is its own enum rather than a comment: a channel row whose
/// `pre == post` has **two** possible mechanisms in this machine, and they mean
/// opposite things. A [`WriteForm::Store`] that puts back the value already held
/// is an *equal rewrite* — the bus saw a write, the byte did not change, and the
/// count of stores is still the count of executions. A
/// [`WriteForm::ReadModifyWrite`] execution puts **two** bus writes on the wire
/// and the first one is the read-back of the old value, so an equal row is not a
/// rewrite at all but the mechanical shadow of a single instruction. Mixing the
/// two turns "how many times was this byte written" into an unanswerable
/// question, which is why the census below keeps them apart instead of reporting
/// one `pre == post` count.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WriteForm {
    /// A store: the byte is written as an operand, one bus write per execution.
    /// `sta`/`stx`/`sty` in any addressing mode, including the zero-page
    /// indirect form (`sta ($4),Y`) the boot-time page fill uses.
    Store,
    /// Read-modify-write: `inc`/`dec` and the four shift/rotate forms. Two bus
    /// writes per execution on this machine, the first an equal read-back —
    /// measured, not assumed: see the `$E0` rows of
    /// [`crate::golden_audit::E0_WRITE_FORM_ROWS`], whose producer books the
    /// pairing as `W - Wfinal == Wdummy == rolFinal`.
    ReadModifyWrite,
    /// No mnemonic recorded, or a mnemonic this crate does not classify. Kept as
    /// its own count so an unexpected form shows up as a number rather than
    /// being absorbed into [`WriteForm::Store`].
    Other,
}

/// Classify the instruction text the recorder booked for a write.
///
/// Reads the first whitespace-delimited token and nothing else on purpose: the
/// operand is what separates `sta $e0` from `sta ($4),Y`, and both are one bus
/// write, while `rol $e0` and `rol $81,y` are both two. A classification that
/// consulted the operand would be re-deriving the addressing mode from a string
/// the recorder already decoded, which is a second chance to be wrong.
#[must_use]
pub fn write_form(txt: &str) -> WriteForm {
    let head = txt
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    match head.as_str() {
        "sta" | "stx" | "sty" => WriteForm::Store,
        "inc" | "dec" | "asl" | "lsr" | "rol" | "ror" => WriteForm::ReadModifyWrite,
        _ => WriteForm::Other,
    }
}

/// The minimum a write stream has to carry for [`census_forms`] to read it: the
/// text the recorder booked and the two bytes either side of the write. Both
/// this channel's [`WriteRow`] and the forensic line's `$E0` flip rows implement
/// it, so one classifier serves both and a change to it cannot help one stream
/// while escaping the other.
pub trait BusWrite {
    /// Recorded instruction text.
    fn txt(&self) -> &str;
    /// Byte before the write.
    fn pre(&self) -> u8;
    /// Byte after the write.
    fn post(&self) -> u8;
}

impl BusWrite for WriteRow {
    fn txt(&self) -> &str {
        &self.txt
    }
    fn pre(&self) -> u8 {
        self.pre
    }
    fn post(&self) -> u8 {
        self.post
    }
}

/// A stream's census of write forms, with `pre == post` split by form.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FormCensus {
    /// Rows counted.
    pub rows: u64,
    /// Rows whose form is [`WriteForm::Store`].
    pub store: u64,
    /// Rows whose form is [`WriteForm::ReadModifyWrite`].
    pub read_modify_write: u64,
    /// Rows that classified as neither, so an unfamiliar mnemonic is visible as
    /// a count instead of a silent zero.
    pub other: u64,
    /// Rows where the write put back the value the byte already held.
    pub equal_value: u64,
    /// How much of [`FormCensus::equal_value`] is a read-modify-write read-back.
    /// Zero means every equal row is a genuine equal store.
    pub equal_from_read_modify_write: u64,
    /// Mnemonic histogram, sorted by count descending then by name, so two runs
    /// over the same bytes render identically.
    pub mnemonics: Vec<(String, u64)>,
}

impl FormCensus {
    /// Whether the stream holds one write form only. A census that answers
    /// `true` for a byte whose writers were never looked at is the toothless
    /// reading this whole block exists to prevent, so the tests pair this with a
    /// stream where the same classifier answers `false`.
    #[must_use]
    pub fn is_single_form(&self) -> bool {
        self.rows > 0 && self.store == self.rows
    }
}

/// Census a stream of bus-write rows.
#[must_use]
pub fn census_forms<'a, T: BusWrite + 'a>(rows: impl Iterator<Item = &'a T>) -> FormCensus {
    let mut out = FormCensus::default();
    let mut hist: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
    for row in rows {
        out.rows += 1;
        match write_form(row.txt()) {
            WriteForm::Store => out.store += 1,
            WriteForm::ReadModifyWrite => out.read_modify_write += 1,
            WriteForm::Other => out.other += 1,
        }
        let head = row
            .txt()
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        *hist.entry(head).or_insert(0) += 1;
        if row.pre() == row.post() {
            out.equal_value += 1;
            if write_form(row.txt()) == WriteForm::ReadModifyWrite {
                out.equal_from_read_modify_write += 1;
            }
        }
    }
    out.mnemonics = hist.into_iter().collect();
    out.mnemonics
        .sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    out
}
