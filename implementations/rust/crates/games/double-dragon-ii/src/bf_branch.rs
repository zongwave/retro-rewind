//! Strict reader for the forensic line's `$BF` write channel, `dd2-bf-chan/v1`
//! (their P5b101, remote `a4c0f3b`): every write that lands in `$00BF..$00C5` — the
//! cell `ph$08265 lda $bf,X` reads, plus its six slot siblings.
//!
//! ★ Why this crate reads it at all. Contract item `A-7` closes *"which write put
//! `d==5` in the cell"* and stops there; the note beside it said the `8` branch of
//! that station was **not sampled** in band 0. "Not sampled" is the weak half of the
//! claim — it says nothing about whether the branch *could* fire. This module turns it
//! into a **domain** claim, computed here rather than quoted: across the three bands
//! all seven cells enter the recording at the boot fill `0xFF`, and the only bytes ever
//! written into them are `0/1/2/3/30`. `0x0f` is the single value the station compares
//! against (`cmp #$0f`), and it is **not in the domain** — so within a recorded run the
//! branch input cannot hold it at any moment between two recorded writes, which is a
//! statement about values, not about counts.
//!
//! ★ What this module does **not** claim, and must not be quoted as claiming:
//! - Nothing about whether the branch is *reachable code*. It is; ROM disassembly
//!   (this crate read it in P5c44) shows `ldy #$5` / `cmp #$0f` / `bne` / `ldy #$8`.
//!   An absent value in three bands is not a proof the machine cannot produce it on a
//!   band nobody has recorded.
//! - Nothing about *who decides* the station runs at all — that is `R-MOVE-2`
//!   territory and stays unnamed here.
//! - Their own producer caliber, repeated because it bounds the result: writes are
//!   observed by `bus.write` over `$00BF..$00C5`, and **`pokes` do not pass through
//!   this channel**. So this is a statement about baseline recordings; an intervention
//!   run is outside its scope by construction.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// Schema this reader accepts, checked against `meta.schema`.
pub const BF_CHANNEL_SCHEMA: &str = "dd2-bf-chan/v1";

/// Band [`default_bf_channel_play1_path`] hands out — the only band with a golden on
/// this side.
pub const BAND_PLAY1: &str = "tape_play1";
/// Band [`default_bf_channel_advl4_path`] hands out.
pub const BAND_ADVL4: &str = "tape_advL4";
/// Band [`default_bf_channel_fuzz_long_path`] hands out.
pub const BAND_FUZZ_LONG: &str = "tape_fuzz_long";

/// The value the station compares its cell against (`cmp #$0f` at `ph$08267`). Pinned
/// as a named constant so the domain leg cannot be silently re-pointed at another byte.
pub const BRANCH_ARM_VALUE: u8 = 0x0f;

/// play1 (band 0).
#[must_use]
pub fn default_bf_channel_play1_path() -> PathBuf {
    channel_path("DD2_BF_CHANNEL_PLAY1", "p101_bf_channel_tape_play1.jsonl")
}

/// advL4 — no golden here, so no cross-band value comparison is available.
#[must_use]
pub fn default_bf_channel_advl4_path() -> PathBuf {
    channel_path("DD2_BF_CHANNEL_ADVL4", "p101_bf_channel_tape_advL4.jsonl")
}

/// fuzz_long — same limit as [`default_bf_channel_advl4_path`].
#[must_use]
pub fn default_bf_channel_fuzz_long_path() -> PathBuf {
    channel_path(
        "DD2_BF_CHANNEL_FUZZ_LONG",
        "p101_bf_channel_tape_fuzz_long.jsonl",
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
pub struct BfChannelMeta {
    /// `dd2-bf-chan/v1`.
    pub schema: String,
    /// Band name, e.g. `tape_play1`.
    pub tape: String,
    /// Schema of the stream these rows were cut from.
    pub src_schema: String,
    /// sha256 of that stream.
    pub src_sha: String,
    /// The producer's own counters (`writes` / `na` / `ipN`), verbatim — every one of
    /// them is recomputed by [`BfChannel::load`] and a mismatch is a panic, not a
    /// warning.
    pub counts: BTreeMap<String, u64>,
}

/// One write into the branch-input family.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BfWriteRow {
    /// Row ordinal, 1-based and consecutive in this channel (unlike the distance
    /// channel's sparse line), enforced at load.
    pub ordinal: u64,
    /// Frame the write happened on.
    pub frame: u64,
    /// Byte address as their label, e.g. `$00c1`.
    pub cell: String,
    /// Slot the cell belongs to (`$00BF` + slot), cross-checked against `cell`.
    pub slot: u8,
    /// Byte before the write. The **first** one seen per cell is what the cell held
    /// when the recording reached it, which is what makes the domain claim possible.
    pub pre: u8,
    /// Byte after the write.
    pub post: u8,
    /// Station that wrote it, as their physical-address label.
    pub station: String,
    /// Disassembly of that station, carried so a station can be named without a second
    /// tool. Not compared against anything here: ROM decoding is their `G` gates' job.
    pub text: String,
}

/// One band's `$BF` channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BfChannel {
    /// The `meta` line.
    pub meta: BfChannelMeta,
    /// Writes into the family, in recorded order.
    pub writes: Vec<BfWriteRow>,
}

impl BfChannel {
    /// Read and strictly validate a channel file. Every shape rule is a `panic!`:
    /// a silently skipped row would shrink a denominator under the domain leg.
    #[must_use]
    pub fn load(path: &std::path::Path) -> Self {
        let text = std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
        let mut lines = text.lines().filter(|line| !line.trim().is_empty());
        let first = lines.next().unwrap_or("no rows");
        let head: serde_json::Value = serde_json::from_str(first)
            .unwrap_or_else(|error| panic!("{}: bad meta line: {error}", path.display()));
        if head["t"] != "meta" {
            panic!("{}: first line is not meta", path.display());
        }
        let where_ = path.display().to_string();
        let meta = BfChannelMeta {
            schema: text_of(&head, "schema", &where_),
            tape: text_of(&head, "tape", &where_),
            src_schema: text_of(&head, "srcSchema", &where_),
            src_sha: text_of(&head, "srcSha", &where_),
            counts: count_map(&head, &where_),
        };
        if meta.schema != BF_CHANNEL_SCHEMA {
            panic!(
                "{where_}: schema {} is not {BF_CHANNEL_SCHEMA}",
                meta.schema
            );
        }
        let mut writes = Vec::new();
        for line in lines {
            let row: serde_json::Value = serde_json::from_str(line)
                .unwrap_or_else(|error| panic!("{where_}: bad row: {error}"));
            if row["t"] != "w" {
                panic!("{where_}: row kind {:?} is not 'w'", row["t"]);
            }
            let cell = text_of(&row, "cell", &where_);
            let slot = u8::try_from(num(&row, "slot", &where_))
                .unwrap_or_else(|_| panic!("{where_}: slot out of range"));
            // cell and slot must say the same thing: `$00BF` + slot. A channel that
            // disagrees internally cannot support a per-slot reading.
            let base = u16::from_str_radix(cell.trim_start_matches('$'), 16)
                .unwrap_or_else(|_| panic!("{where_}: cell {cell} is not a hex label"));
            if base != 0x00bf + u16::from(slot) {
                panic!("{where_}: cell {cell} does not match slot {slot}");
            }
            writes.push(BfWriteRow {
                ordinal: num(&row, "i", &where_),
                frame: num(&row, "f", &where_),
                cell,
                slot,
                pre: byte(&row, "pre", &where_),
                post: byte(&row, "post", &where_),
                station: text_of(&row, "ip", &where_),
                text: text_of(&row, "txt", &where_),
            });
        }
        for (index, row) in writes.iter().enumerate() {
            if row.ordinal != index as u64 + 1 {
                panic!(
                    "{where_}: row {} carries ordinal {}, not consecutive",
                    index + 1,
                    row.ordinal
                );
            }
        }
        let channel = Self { meta, writes };
        channel.check_counts(&where_);
        channel
    }

    fn check_counts(&self, where_: &str) {
        let want = |key: &str| -> u64 {
            self.meta.counts.get(key).copied().unwrap_or_else(|| {
                panic!("{where_}: meta.counts has no {key}");
            })
        };
        if want("writes") as usize != self.writes.len() {
            panic!(
                "{where_}: meta says {} writes, file carries {}",
                want("writes"),
                self.writes.len()
            );
        }
        if want("ipN") as usize != self.stations().len() {
            panic!(
                "{where_}: meta says {} stations, rows name {}",
                want("ipN"),
                self.stations().len()
            );
        }
        if want("na") != 0 {
            panic!("{where_}: {} rows carry no station; this reader's domain leg needs full attribution", want("na"));
        }
    }

    /// Distinct stations that wrote into the family, with their row counts.
    #[must_use]
    pub fn stations(&self) -> BTreeMap<String, usize> {
        let mut out = BTreeMap::new();
        for row in &self.writes {
            *out.entry(row.station.clone()).or_insert(0) += 1;
        }
        out
    }

    /// First `pre` seen for each cell: the value the cell held when the recording first
    /// reached it.
    #[must_use]
    pub fn first_pre_per_cell(&self) -> BTreeMap<String, u8> {
        let mut out = BTreeMap::new();
        for row in &self.writes {
            out.entry(row.cell.clone()).or_insert(row.pre);
        }
        out
    }

    /// ★ Every byte any cell of this family can hold during the recorded run: each
    /// cell's first observed `pre`, plus every `post` ever written. Because the writes
    /// are the only thing that changes these cells, a value outside this set is not
    /// merely unsampled — it is unreachable *between* recorded writes.
    #[must_use]
    pub fn value_domain(&self) -> BTreeSet<u8> {
        let mut out = BTreeSet::new();
        for row in &self.writes {
            out.insert(row.post);
        }
        out.extend(self.first_pre_per_cell().values().copied());
        out
    }
}

fn text_of(value: &serde_json::Value, key: &str, where_: &str) -> String {
    value[key]
        .as_str()
        .unwrap_or_else(|| panic!("{where_}: {key} is not a string"))
        .to_string()
}

fn num(value: &serde_json::Value, key: &str, where_: &str) -> u64 {
    value[key]
        .as_u64()
        .unwrap_or_else(|| panic!("{where_}: {key} is not an unsigned integer"))
}

fn byte(value: &serde_json::Value, key: &str, where_: &str) -> u8 {
    let raw = num(value, key, where_);
    u8::try_from(raw).unwrap_or_else(|_| panic!("{where_}: {key} = {raw} is not a byte"))
}

fn count_map(value: &serde_json::Value, where_: &str) -> BTreeMap<String, u64> {
    let object = value["counts"]
        .as_object()
        .unwrap_or_else(|| panic!("{where_}: meta has no counts object"));
    object
        .iter()
        .map(|(key, raw)| {
            let number = raw
                .as_u64()
                .unwrap_or_else(|| panic!("{where_}: counts.{key} is not an integer"));
            (key.clone(), number)
        })
        .collect()
}
// ---------------------------------------------------------------------------
// The other leg of the same seven cells: who **consumes** them.
//
// Reader for the forensic line's `$BF` read channel, `dd2-bfread-chan/v2` (their
// P5b104, remote `782acda`): every bus read landing in `$00BF..$00C5`, attributed
// to the instruction that issued it and classified `data` / `dummy` / `ptr`. The
// write channel above answers "which bytes can these cells ever hold"; this one
// answers what a domain claim cannot answer alone — "is a value in that domain
// ever actually consumed, and does any consumer see a value outside it".
//
// Why the two legs are read together. [`BfChannel::value_domain`] is a union over
// all seven cells, the widest honest form of the write-side claim. The roster
// shows the seven cells are **not one variable**: in all three bands `$00C0`,
// `$00C3` and `$00C4` are written but never read, and every cell that is read
// exposes a narrower value set than the union. So [`domain_containment_gaps`]
// compares **per cell**, which is strictly stronger, and that is what a
// downstream reader should quote.
//
// The tightest thing this buys is about one instruction. `ph$08265 lda $bf,X`
// sits two bytes before the `cmp #$0f` that picks `5` or `8` for the distance
// cell. Its `data` row carries the value the branch actually saw; its `dummy` row
// — the un-indexed operand read that zp,X addressing issues on real 6502 as well —
// lands on a *different* cell with a *different* value. Merging the two roles
// would report the branch input as slot 0 / value 0, which is wrong, so the two
// rows are kept apart here and the split is pinned by tests.
//
// What must not be quoted from this: `dummy` reads are not consumers; `0x0f`
// being absent from a read set is a statement about these recordings, not about
// reachability; `g6.winPokes == 0` is checked at load precisely because a poke
// would bypass both channels; and nothing here says who decides that a reader
// runs — `R-MOVE-2`/`R-MOVE-3` stay unnamed and no value reaches `Game::tick()`.
// ---------------------------------------------------------------------------

/// Read-channel schema this crate accepts.
pub const BF_READ_CHANNEL_SCHEMA: &str = "dd2-bfread-chan/v2";
/// Address the family starts at; the cells are `CELL_BASE + slot`.
pub const CELL_BASE: u16 = 0x00bf;
/// How many cells the producer was windowed on (`meta.wRange`).
pub const CELL_COUNT: usize = 7;
/// The value reached a register or the ALU: the only role that is a consumer.
pub const READ_ROLE_DATA: &str = "data";
/// Ancillary read issued by the addressing mode itself; the value is discarded.
pub const READ_ROLE_DUMMY: &str = "dummy";
/// The cell byte was consumed as a pointer byte. Zero rows in three bands — and
/// the whitelist in [`read_station_row`] is what turns that absence into a reading.
pub const READ_ROLE_PTR: &str = "ptr";
/// The three names the producer's `roleCaliber` allows, and this reader enforces.
pub const READ_ROLES: [&str; 3] = [READ_ROLE_DATA, READ_ROLE_DUMMY, READ_ROLE_PTR];
/// The instruction that reads the branch input, two bytes before `cmp #$0f`.
pub const BRANCH_ARM_READ_STATION: &str = "ph$08265";

/// play1 (band 0) read channel.
#[must_use]
pub fn default_bf_read_play1_path() -> PathBuf {
    channel_path(
        "DD2_BFREAD_CHANNEL_PLAY1",
        "p104_bf_read_channel_tape_play1.jsonl",
    )
}

/// advL4 read channel.
#[must_use]
pub fn default_bf_read_advl4_path() -> PathBuf {
    channel_path(
        "DD2_BFREAD_CHANNEL_ADVL4",
        "p104_bf_read_channel_tape_advL4.jsonl",
    )
}

/// fuzz_long read channel.
#[must_use]
pub fn default_bf_read_fuzz_long_path() -> PathBuf {
    channel_path(
        "DD2_BFREAD_CHANNEL_FUZZ_LONG",
        "p104_bf_read_channel_tape_fuzz_long.jsonl",
    )
}

/// What a read channel's `meta` line recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BfReadMeta {
    /// `dd2-bfread-chan/v2`.
    pub schema: String,
    /// Band name, e.g. `tape_play1`.
    pub tape: String,
    /// Schema of the stream these rows were cut from.
    pub src_schema: String,
    /// sha256 of that **read** stream. Not the write stream: the two legs are
    /// separate recordings of the same run, joined through
    /// [`BfReadSummary::write_channel_src_sha`].
    pub src_sha: String,
    /// The window the producer was pointed at, verbatim. Checked to be exactly
    /// `$00bf`..`$00c5`, because "seven cells" is a property of the window.
    pub window: (String, String),
}

/// One `(station, role)` row of the roster.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BfReadStationRow {
    /// Instruction start that issued the reads, physical-address label.
    pub station: String,
    /// `data` / `dummy` / `ptr`.
    pub role: String,
    /// Mnemonic, e.g. `lda`.
    pub mnemonic: String,
    /// Addressing-mode letter as their tool spells it, e.g. `X`.
    pub mode: String,
    /// Disassembly text, carried so a row can be named without a second tool.
    /// Never decoded against ROM here — that is their G3/G4 gates' job.
    pub text: String,
    /// Routine the station belongs to. A `null` here panics at load: an
    /// unattributed station could hide in the roster.
    pub routine: String,
    /// Reads attributed to this station in this role.
    pub reads: u64,
    /// First frame this station read the family on.
    pub frame_min: u64,
    /// Last frame this station read the family on.
    pub frame_max: u64,
    /// Which cells it touched, as `slot` -> count.
    pub cells: BTreeMap<u8, u64>,
    /// Which values it saw, as value -> count. Not cross-tabulated with `cells`;
    /// the cross-tabulation lives in [`BfReadSummary::cell_values`].
    pub values: BTreeMap<u8, u64>,
}

/// The channel's single `sum` row, recomputed against the roster at load.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BfReadSummary {
    /// All attributed window reads, every role.
    pub window_reads: u64,
    /// Window reads with no station. Must be 0.
    pub na: u64,
    /// Reads per role.
    pub role_reads: BTreeMap<String, u64>,
    /// Per cell (index = slot) the **data-role** value histogram: the only place
    /// where cell and value are cross-tabulated.
    pub cell_values: Vec<BTreeMap<u8, u64>>,
    /// Station rows in the file, and the same count split by role.
    pub station_rows: usize,
    /// See [`BfReadSummary::station_rows`].
    pub role_station_rows: BTreeMap<String, u64>,
    /// Reads per cell, every role.
    pub per_cell_reads: Vec<u64>,
    /// Reads per cell per role. `cell_values` must sum to the `data` entry here.
    pub per_cell_role_reads: Vec<BTreeMap<String, u64>>,
    /// What each cell held at the end of the recording.
    pub final_cells: Vec<u8>,
    /// Their gate G6b: how many data reads were checked against the write
    /// channel's value line, and how many missed. A non-zero miss panics at load,
    /// because a containment claim here would inherit a broken join.
    pub value_line_checks: u64,
    /// See [`BfReadSummary::value_line_checks`].
    pub value_line_miss: u64,
    /// Writes that bypassed the bus inside the window. Must be 0: pokes are
    /// outside both channels, so a non-zero value voids the reading by construction.
    pub window_pokes: u64,
    /// Frames their gate walked.
    pub frames_checked: u64,
    /// Row count the producer saw in the p101 write channel of the same band.
    pub write_channel_rows: u64,
    /// `srcSha` of that write channel's stream — the join key for [`join_gaps`].
    pub write_channel_src_sha: String,
}

/// One band's `$BF` read channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BfReadChannel {
    /// The `meta` line.
    pub meta: BfReadMeta,
    /// `(station, role)` roster rows, in file order.
    pub rows: Vec<BfReadStationRow>,
    /// The `sum` row.
    pub summary: BfReadSummary,
}

impl BfReadChannel {
    /// Load and strictly validate. Every shape rule panics: a quietly skipped row
    /// would shrink a denominator under the containment leg, and a loosely mapped
    /// role would let an addressing-mode read pose as a consumer.
    #[must_use]
    pub fn load(path: &std::path::Path) -> Self {
        let where_ = path.display().to_string();
        let text = std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("cannot read {where_}: {error}"));
        let mut lines = text.lines().filter(|line| !line.trim().is_empty());
        let head: serde_json::Value = serde_json::from_str(lines.next().unwrap_or("no rows"))
            .unwrap_or_else(|error| panic!("{where_}: bad meta line: {error}"));
        if head["t"] != "meta" {
            panic!("{where_}: first line is not meta");
        }
        let range = head["wRange"]
            .as_array()
            .unwrap_or_else(|| panic!("{where_}: meta has no wRange array"));
        if range.len() != 2 {
            panic!("{where_}: wRange is not a low/high pair");
        }
        let meta = BfReadMeta {
            schema: text_of(&head, "schema", &where_),
            tape: text_of(&head, "tape", &where_),
            src_schema: text_of(&head, "srcSchema", &where_),
            src_sha: text_of(&head, "srcSha", &where_),
            window: (
                text_at(range[0].as_str(), "wRange[0]", &where_),
                text_at(range[1].as_str(), "wRange[1]", &where_),
            ),
        };
        if meta.schema != BF_READ_CHANNEL_SCHEMA {
            panic!(
                "{where_}: schema {} is not {BF_READ_CHANNEL_SCHEMA}",
                meta.schema
            );
        }
        let low = hex_label(&meta.window.0, &where_);
        let high = hex_label(&meta.window.1, &where_);
        if low != CELL_BASE || usize::from(high - low) + 1 != CELL_COUNT {
            panic!(
                "{where_}: window {}..{} is not the {CELL_COUNT}-cell family at {CELL_BASE:#06x}",
                meta.window.0, meta.window.1
            );
        }
        let mut rows: Vec<BfReadStationRow> = Vec::new();
        let mut summary: Option<serde_json::Value> = None;
        for line in lines {
            let row: serde_json::Value = serde_json::from_str(line)
                .unwrap_or_else(|error| panic!("{where_}: bad row: {error}"));
            match row["t"].as_str() {
                Some("sum") if summary.is_none() => summary = Some(row),
                Some("sum") => panic!("{where_}: more than one sum row"),
                Some("st") if summary.is_none() => rows.push(read_station_row(&row, &where_)),
                Some("st") => panic!("{where_}: a st row follows the sum row"),
                other => panic!("{where_}: row kind {other:?} is neither 'st' nor 'sum'"),
            }
        }
        let summary = summary.unwrap_or_else(|| panic!("{where_}: no sum row"));
        let channel = Self {
            meta,
            rows,
            summary: read_summary(&summary, &where_),
        };
        channel.check(&where_);
        channel
    }

    /// Values a consumer actually saw at one cell in this band.
    #[must_use]
    pub fn data_values_at(&self, slot: u8) -> BTreeSet<u8> {
        self.summary.cell_values[usize::from(slot)]
            .keys()
            .copied()
            .collect()
    }

    /// Cells that were written but never read in this band.
    #[must_use]
    pub fn never_read_slots(&self) -> Vec<u8> {
        (0..CELL_COUNT)
            .filter(|slot| self.summary.per_cell_reads[*slot] == 0)
            .map(|slot| u8::try_from(slot).unwrap_or(u8::MAX))
            .collect()
    }

    /// One station's row in one role. Deliberately role-qualified: the same
    /// instruction has a `data` row and a `dummy` row that disagree about both
    /// the cell and the value, and no caller should be able to merge them.
    #[must_use]
    pub fn station(&self, station: &str, role: &str) -> Option<&BfReadStationRow> {
        self.rows
            .iter()
            .find(|row| row.station == station && row.role == role)
    }

    fn check(&self, where_: &str) {
        let stated_reads = |role: &str| -> u64 {
            self.summary
                .role_reads
                .get(role)
                .copied()
                .unwrap_or_else(|| {
                    panic!("{where_}: summary has no read count for role {role}");
                })
        };
        let stated_stations = |role: &str| -> u64 {
            self.summary
                .role_station_rows
                .get(role)
                .copied()
                .unwrap_or_else(|| {
                    panic!("{where_}: summary has no station count for role {role}");
                })
        };
        for role in READ_ROLES {
            let counted_reads: u64 = self
                .rows
                .iter()
                .filter(|row| row.role == role)
                .map(|row| row.reads)
                .sum();
            if stated_reads(role) != counted_reads {
                panic!(
                    "{where_}: summary counts {} {role} reads, rows carry {counted_reads}",
                    stated_reads(role)
                );
            }
            let counted_stations = self.rows.iter().filter(|row| row.role == role).count() as u64;
            if stated_stations(role) != counted_stations {
                panic!(
                    "{where_}: summary names {} {role} stations, rows name {counted_stations}",
                    stated_stations(role)
                );
            }
        }
        let total_reads: u64 = self.rows.iter().map(|row| row.reads).sum();
        if total_reads != self.summary.window_reads {
            panic!(
                "{where_}: rows sum to {total_reads} reads, summary says {}",
                self.summary.window_reads
            );
        }
        if self.summary.station_rows != self.rows.len() {
            panic!(
                "{where_}: summary claims {} station rows, file carries {}",
                self.summary.station_rows,
                self.rows.len()
            );
        }
        for slot in 0..CELL_COUNT {
            let histogram_reads: u64 = self.summary.cell_values[slot].values().sum();
            let stated_data = self.summary.per_cell_role_reads[slot]
                .get(READ_ROLE_DATA)
                .copied()
                .unwrap_or(0);
            if histogram_reads != stated_data {
                panic!("{where_}: cell {slot} value histogram sums to {histogram_reads} data reads, byRoleCell says {stated_data}");
            }
            let split_reads: u64 = self.summary.per_cell_role_reads[slot].values().sum();
            if split_reads != self.summary.per_cell_reads[slot] {
                panic!(
                    "{where_}: cell {slot} role split sums to {split_reads}, byCell says {}",
                    self.summary.per_cell_reads[slot]
                );
            }
        }
        if self.summary.na != 0 {
            panic!(
                "{where_}: {} window reads carry no station; the containment leg needs full attribution",
                self.summary.na
            );
        }
        if self.summary.value_line_miss != 0 {
            panic!(
                "{where_}: {} data reads missed the write channel's value line; a containment claim over these rows would inherit a broken join",
                self.summary.value_line_miss
            );
        }
        if self.summary.window_pokes != 0 {
            panic!(
                "{where_}: {} writes bypassed the bus inside the window; both channels describe baseline recordings only",
                self.summary.window_pokes
            );
        }
    }
}

/// Values each cell can hold during the recording, **per cell**: that cell's first
/// observed `pre` plus every `post` written into it. Narrower than
/// [`BfChannel::value_domain`], which unions all seven cells.
#[must_use]
pub fn value_domain_per_cell(write: &BfChannel) -> Vec<BTreeSet<u8>> {
    let mut out = vec![BTreeSet::new(); CELL_COUNT];
    for (cell, pre) in write.first_pre_per_cell() {
        if let Some(slot) = cell_slot(&cell) {
            out[usize::from(slot)].insert(pre);
        }
    }
    for row in &write.writes {
        out[usize::from(row.slot)].insert(row.post);
    }
    out
}

/// ★ Per-cell containment: every value a consumer saw at a cell is a value that
/// cell could hold on the write side. Returns the escaping `(slot, value)` pairs,
/// which is empty on all three bands. Per cell on purpose — unioned across cells
/// it would still "hold" while quietly comparing `$00C1`'s reads against
/// `$00C0`'s domain.
#[must_use]
pub fn domain_containment_gaps(write: &BfChannel, read: &BfReadChannel) -> Vec<(u8, u8)> {
    let domain = value_domain_per_cell(write);
    let mut gaps = Vec::new();
    for slot in 0..CELL_COUNT {
        let slot = u8::try_from(slot).unwrap_or(u8::MAX);
        for value in read.data_values_at(slot) {
            if !domain[usize::from(slot)].contains(&value) {
                gaps.push((slot, value));
            }
        }
    }
    gaps
}

/// The two channels are two views of one recording. This lists every way in which
/// they say they are not: the read channel names the write channel's stream sha
/// and row count, and both must be what the pinned write file carries.
#[must_use]
pub fn join_gaps(write: &BfChannel, read: &BfReadChannel) -> Vec<String> {
    let mut gaps = Vec::new();
    if read.summary.write_channel_src_sha != write.meta.src_sha {
        gaps.push(format!(
            "read channel {} names write stream {}, the pinned write channel is on {}",
            read.meta.tape, read.summary.write_channel_src_sha, write.meta.src_sha
        ));
    }
    if read.summary.write_channel_rows != write.writes.len() as u64 {
        gaps.push(format!(
            "read channel saw {} write rows, the pinned write channel carries {}",
            read.summary.write_channel_rows,
            write.writes.len()
        ));
    }
    gaps
}

fn cell_slot(cell: &str) -> Option<u8> {
    let raw = u16::from_str_radix(cell.trim_start_matches('$'), 16).ok()?;
    u8::try_from(raw.checked_sub(CELL_BASE)?).ok()
}

fn read_station_row(row: &serde_json::Value, where_: &str) -> BfReadStationRow {
    let role = text_of(row, "role", where_);
    if !READ_ROLES.contains(&role.as_str()) {
        panic!("{where_}: role {role} is outside the producer's three-name caliber");
    }
    if row["rout"].is_null() {
        panic!("{where_}: a station row carries no routine; an unattributed reader would hide in the roster");
    }
    let frame_min = num(row, "fmin", where_);
    let frame_max = num(row, "fmax", where_);
    if frame_min > frame_max {
        panic!("{where_}: frame span {frame_min}..{frame_max} runs backwards");
    }
    BfReadStationRow {
        station: text_of(row, "ip", where_),
        role,
        mnemonic: text_of(row, "mn", where_),
        mode: text_of(row, "md", where_),
        text: text_of(row, "txt", where_),
        routine: text_of(row, "rout", where_),
        reads: num(row, "n", where_),
        frame_min,
        frame_max,
        cells: pair_map(&row["slots"], "slots", where_, |key, where_| {
            let slot = u8::try_from(key)
                .unwrap_or_else(|_| panic!("{where_}: slot {key} is not a small index"));
            if usize::from(slot) >= CELL_COUNT {
                panic!("{where_}: slot {slot} is outside the {CELL_COUNT}-cell window");
            }
            slot
        }),
        values: pair_map(&row["vals"], "vals", where_, |key, where_| {
            u8::try_from(key).unwrap_or_else(|_| panic!("{where_}: value {key} is not a byte"))
        }),
    }
}

fn pair_map(
    raw: &serde_json::Value,
    key: &str,
    where_: &str,
    index: impl Fn(u64, &str) -> u8,
) -> BTreeMap<u8, u64> {
    let pairs = raw
        .as_array()
        .unwrap_or_else(|| panic!("{where_}: {key} is not an array of pairs"));
    let mut out = BTreeMap::new();
    for pair in pairs {
        let array = pair
            .as_array()
            .unwrap_or_else(|| panic!("{where_}: {key} entry is not a [key, count] pair"));
        if array.len() != 2 {
            panic!("{where_}: {key} entry is not a [key, count] pair");
        }
        let left = array[0]
            .as_u64()
            .unwrap_or_else(|| panic!("{where_}: {key} key is not an integer"));
        let right = array[1]
            .as_u64()
            .unwrap_or_else(|| panic!("{where_}: {key} count is not an integer"));
        if out.insert(index(left, where_), right).is_some() {
            panic!("{where_}: {key} repeats an entry");
        }
    }
    out
}

fn string_counts(raw: &serde_json::Value, key: &str, where_: &str) -> BTreeMap<String, u64> {
    raw.as_object()
        .unwrap_or_else(|| panic!("{where_}: summary has no {key} object"))
        .iter()
        .map(|(name, value)| {
            (
                name.clone(),
                value
                    .as_u64()
                    .unwrap_or_else(|| panic!("{where_}: {key}.{name} is not an integer")),
            )
        })
        .collect()
}

fn value_histograms(raw: &serde_json::Value, key: &str, where_: &str) -> Vec<BTreeMap<u8, u64>> {
    let cells = raw
        .as_array()
        .unwrap_or_else(|| panic!("{where_}: summary has no {key} array"));
    if cells.len() != CELL_COUNT {
        panic!(
            "{where_}: {key} covers {} cells, the window is {CELL_COUNT}",
            cells.len()
        );
    }
    cells
        .iter()
        .map(|cell| {
            cell.as_array()
                .unwrap_or_else(|| panic!("{where_}: {key} entry is not a histogram"))
                .iter()
                .map(|pair| {
                    let array = pair.as_array().unwrap_or_else(|| {
                        panic!("{where_}: {key} entry is not a [value, count] pair")
                    });
                    if array.len() != 2 {
                        panic!("{where_}: {key} entry is not a [value, count] pair");
                    }
                    let value = u8::try_from(
                        array[0]
                            .as_u64()
                            .unwrap_or_else(|| panic!("{where_}: {key} value is not an integer")),
                    )
                    .unwrap_or_else(|_| panic!("{where_}: {key} value is not a byte"));
                    let count = array[1]
                        .as_u64()
                        .unwrap_or_else(|| panic!("{where_}: {key} count is not an integer"));
                    (value, count)
                })
                .collect()
        })
        .collect()
}

fn byte_vector(raw: &serde_json::Value, key: &str, where_: &str) -> Vec<u8> {
    raw.as_array()
        .unwrap_or_else(|| panic!("{where_}: summary has no {key} array"))
        .iter()
        .map(|value| {
            u8::try_from(
                value
                    .as_u64()
                    .unwrap_or_else(|| panic!("{where_}: {key} entry is not an integer")),
            )
            .unwrap_or_else(|_| panic!("{where_}: {key} entry is not a byte"))
        })
        .collect()
}

fn number_vector(raw: &serde_json::Value, key: &str, where_: &str) -> Vec<u64> {
    raw.as_array()
        .unwrap_or_else(|| panic!("{where_}: summary has no {key} array"))
        .iter()
        .map(|value| {
            value
                .as_u64()
                .unwrap_or_else(|| panic!("{where_}: {key} entry is not an integer"))
        })
        .collect()
}

fn read_summary(row: &serde_json::Value, where_: &str) -> BfReadSummary {
    let per_cell_role_reads = {
        let cells = row["byRoleCell"]
            .as_array()
            .unwrap_or_else(|| panic!("{where_}: summary has no byRoleCell array"));
        if cells.len() != CELL_COUNT {
            panic!(
                "{where_}: byRoleCell covers {} cells, the window is {CELL_COUNT}",
                cells.len()
            );
        }
        cells
            .iter()
            .map(|cell| string_counts(cell, "byRoleCell", where_))
            .collect::<Vec<_>>()
    };
    let per_cell_reads = number_vector(&row["byCell"], "byCell", where_);
    if per_cell_reads.len() != CELL_COUNT {
        panic!(
            "{where_}: byCell covers {} cells, the window is {CELL_COUNT}",
            per_cell_reads.len()
        );
    }
    let g6 = &row["g6"];
    BfReadSummary {
        window_reads: num(row, "rReads", where_),
        na: num(row, "rNa", where_),
        role_reads: string_counts(&row["nRole"], "nRole", where_),
        cell_values: value_histograms(&row["cellVals"], "cellVals", where_),
        station_rows: usize::try_from(num(row, "stations", where_))
            .unwrap_or_else(|_| panic!("{where_}: station count out of range")),
        role_station_rows: [
            (READ_ROLE_DATA.to_string(), num(row, "nData", where_)),
            (READ_ROLE_DUMMY.to_string(), num(row, "nDummy", where_)),
            (READ_ROLE_PTR.to_string(), num(row, "nPtr", where_)),
        ]
        .into_iter()
        .collect(),
        per_cell_reads,
        per_cell_role_reads,
        final_cells: byte_vector(&row["finalCells"], "finalCells", where_),
        value_line_checks: num(g6, "tlChecks", where_),
        value_line_miss: num(g6, "tlMiss", where_),
        window_pokes: num(g6, "winPokes", where_),
        frames_checked: num(g6, "framesChecked", where_),
        write_channel_rows: num(g6, "wWrites", where_),
        write_channel_src_sha: text_of(g6, "p101SrcSha", where_),
    }
}

fn text_at(value: Option<&str>, key: &str, where_: &str) -> String {
    value
        .unwrap_or_else(|| panic!("{where_}: {key} is not a string"))
        .to_string()
}

fn hex_label(label: &str, where_: &str) -> u16 {
    u16::from_str_radix(label.trim_start_matches('$'), 16)
        .unwrap_or_else(|_| panic!("{where_}: window bound {label} is not a hex label"))
}

// ---------------------------------------------------------------------------
// The wide window: what the seven-cell window cuts off.
//
// Reader for the forensic line's `$C1` identity file, `dd2-c1identity/v1` (their
// P5b106, remote `285c648`): the same two streams re-cut over `$00BF..$00CF`
// instead of `$00BF..$00C5`. This crate only reads the part that is *outside* the
// window it already pins — the ten `ext` rows for `$00C6..$00CF` — plus the sum
// row's `g4` block, which restates the narrow-window numbers so the two files can
// be reconciled against each other.
//
// Why it exists. Every claim in [`BfChannel`] and [`BfReadChannel`] is keyed on
// seven cells, and `meta.wRange` is checked rather than assumed. That is only
// honest if "seven" is understood as **where the producer pointed the window**,
// not as where the family ends. Their wide cut says the read side reaches `$00C6`
// (one station indexes `$00bf,Y` with `Y==7`) and the clear ring writes across all
// seventeen cells, so:
// - "written but never read" in [`BfReadSummary`] is a **within-window** reading,
//   and the cells it names stay unread when the window widens (they are inside the
//   wide window's own counts);
// - the union of seven cell domains must never be quoted as "the values the index
//   region holds".
//
// What must not be quoted from this: nothing about what `$00C7..` *means* — their
// own ruling is storage identity plus two indexing views, and an index view is not
// a domain. `$00C6`'s read count being zero on one band is an observation over
// three recordings. And `pokes` bypass all of these channels, so a non-zero
// `winPokes` stops the reader here exactly as it does in [`BfReadChannel::load`].
// ---------------------------------------------------------------------------

/// Wide-window schema this crate accepts, checked against `meta.schema`.
pub const C1_IDENTITY_SCHEMA: &str = "dd2-c1identity/v1";
/// Cells the wide window covers (`meta.wRange` = `$00bf`..`$00cf`).
pub const WIDE_CELL_COUNT: usize = 17;
/// Slot of `$00C6`: the first cell that only the wide window sees, i.e. one past
/// [`CELL_COUNT`]. Pinned so "the window stops one cell short of the read side"
/// stays a checked statement rather than prose.
pub const FIRST_WIDE_ONLY_SLOT: u8 = 7;

/// play1 (band 0) wide-window file.
#[must_use]
pub fn default_c1_identity_play1_path() -> PathBuf {
    channel_path("DD2_C1IDENTITY_PLAY1", "p106_c1_identity_tape_play1.jsonl")
}

/// advL4 wide-window file.
#[must_use]
pub fn default_c1_identity_advl4_path() -> PathBuf {
    channel_path("DD2_C1IDENTITY_ADVL4", "p106_c1_identity_tape_advL4.jsonl")
}

/// fuzz_long wide-window file.
#[must_use]
pub fn default_c1_identity_fuzz_long_path() -> PathBuf {
    channel_path(
        "DD2_C1IDENTITY_FUZZ_LONG",
        "p106_c1_identity_tape_fuzz_long.jsonl",
    )
}

/// One cell **outside** the seven-cell window, as the wide cut counted it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct C1ExtCell {
    /// `cell - CELL_BASE`, so the same slot numbering as the narrow channels.
    pub slot: u8,
    /// Byte address, recomputed from the label and required to match `slot`.
    pub cell: u16,
    /// Reads landing on this cell, every role.
    pub reads: u64,
    /// Writes landing on this cell.
    pub writes: u64,
    /// Reads split by the producer's three role names.
    pub role_reads: BTreeMap<String, u64>,
}

impl C1ExtCell {
    /// Reads whose value reached a register or the ALU — the only role that is a
    /// consumer, same caliber as [`READ_ROLE_DATA`] in the narrow channel.
    #[must_use]
    pub fn data_reads(&self) -> u64 {
        self.role_reads.get(READ_ROLE_DATA).copied().unwrap_or(0)
    }
}

/// One `$bf`-indexed station that reads **past** the seven-cell window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct C1BeyondStation {
    /// Instruction start, physical-address label.
    pub station: String,
    /// Disassembly text, so the leg never has to decode anything.
    pub text: String,
    /// Which cell outside the window it read.
    pub slot: u8,
    /// Reads of that cell from that station.
    pub reads: u64,
}

/// The two operand-base labels their producer uses for the `$BF` index region.
/// Whitelisted, because "the index region reads as far as `$00C6`" is a claim about
/// *that* family — a third label would be a new family, not extra coverage.
pub const C1_INDEX_FAMILIES: [&str; 2] = ["zp:$bf", "abs:$00bf"];

/// The widest single write row seen in the wide window: the station, its text and
/// how many distinct cells it touched. This is what bounds any "these seven cells
/// are laid out as a block" phrasing — the row that clears them clears seventeen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct C1WidestWrite {
    /// Instruction start of the row.
    pub station: String,
    /// Disassembly text.
    pub text: String,
    /// Distinct cells that one execution row of this station covered.
    pub cells: usize,
}

/// One band's wide-window file: the extension cells plus the counters that tie it
/// back to the narrow channels this crate already pins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct C1IdentityWindow {
    /// `dd2-c1identity/v1`.
    pub schema: String,
    /// Band name, e.g. `tape_play1`.
    pub tape: String,
    /// Schema of the wide stream these rows were cut from.
    pub src_schema: String,
    /// sha256 of that wide stream. Note this is a **third** stream: neither the
    /// narrow read stream nor the narrow write stream, so nothing here joins a
    /// frame or an ordinal to either of them.
    pub src_sha: String,
    /// The window, verbatim. Checked to be exactly `$00bf`..`$00cf`.
    pub window: (String, String),
    /// The `ext` rows, in file order: slots [`FIRST_WIDE_ONLY_SLOT`]..16.
    pub ext: Vec<C1ExtCell>,
    /// `sum.rReads`: reads over the whole wide window.
    pub wide_reads: u64,
    /// `sum.wWrites`: writes over the whole wide window.
    pub wide_writes: u64,
    /// `sum.extR`: reads on the extension cells alone.
    pub ext_reads: u64,
    /// `sum.extW`: writes on the extension cells alone.
    pub ext_writes: u64,
    /// `sum.g4.rOld`: reads inside the seven-cell window, as the wide cut counted
    /// them — the reconciliation key for [`narrow_window_gaps`].
    pub narrow_reads: u64,
    /// `sum.g4.p104Stations`: roster rows the wide cut saw in the narrow read file.
    pub narrow_station_rows: u64,
    /// `sum.g4.p101Writes`: write rows the wide cut saw in the narrow write file.
    pub narrow_write_rows: u64,
    /// `c1xs`: the `$c1,X` / `$c2,X` stations' X register histogram. The whole
    /// point of their batch is that it only ever holds `0`/`1`; a key of `2` here
    /// stops the reader, because that is the reading breaking.
    pub family_index_reg: BTreeMap<u8, u64>,
    /// `g5.miss`: wide-window reads that missed the wide write value line. Must be 0.
    pub value_line_miss: u64,
    /// `g5.winPokes`: writes that bypassed the bus inside the wide window. Must be 0.
    pub window_pokes: u64,
    /// What all seventeen cells held when the recording ended.
    pub final_cells: Vec<u8>,
    /// `fam` rows in the file, checked against `sum.famSites`.
    pub family_rows: usize,
    /// `wit` rows in the file, checked against `sum.witPairs`.
    pub witness_rows: usize,
    /// Reads per cell over the whole wide window, aggregated from the `fam` rows
    /// (index = slot). The first [`CELL_COUNT`] entries are the ones
    /// [`narrow_window_gaps`] reconciles against the read channel cell by cell.
    pub reads_per_cell: Vec<u64>,
    /// `$bf`-indexed stations that read a cell outside the seven-cell window. One
    /// station in two of the three bands, nothing in the third.
    pub index_family_beyond: Vec<C1BeyondStation>,
    /// The single write row that spans the most cells.
    pub widest_write: C1WidestWrite,
}

impl C1IdentityWindow {
    /// Load and strictly validate. Row kinds the producer does not emit stop the
    /// reader, and so does any drift between a stated counter and the rows.
    #[must_use]
    pub fn load(path: &std::path::Path) -> Self {
        let where_ = path.display().to_string();
        let text = std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("cannot read {where_}: {error}"));
        let mut lines = text.lines().filter(|line| !line.trim().is_empty());
        let head: serde_json::Value = serde_json::from_str(lines.next().unwrap_or("no rows"))
            .unwrap_or_else(|error| panic!("{where_}: bad meta line: {error}"));
        if head["t"] != "meta" {
            panic!("{where_}: first line is not meta");
        }
        let range = head["wRange"]
            .as_array()
            .unwrap_or_else(|| panic!("{where_}: meta has no wRange array"));
        if range.len() != 2 {
            panic!("{where_}: wRange is not a low/high pair");
        }
        let window = (
            text_at(range[0].as_str(), "wRange[0]", &where_),
            text_at(range[1].as_str(), "wRange[1]", &where_),
        );
        let schema = text_of(&head, "schema", &where_);
        if schema != C1_IDENTITY_SCHEMA {
            panic!("{where_}: schema {schema} is not {C1_IDENTITY_SCHEMA}");
        }
        let low = hex_label(&window.0, &where_);
        let high = hex_label(&window.1, &where_);
        if low != CELL_BASE || usize::from(high - low) + 1 != WIDE_CELL_COUNT {
            panic!(
                "{where_}: window {}..{} is not the {WIDE_CELL_COUNT}-cell wide cut at {CELL_BASE:#06x}",
                window.0, window.1
            );
        }
        let mut ext: Vec<C1ExtCell> = Vec::new();
        let mut reads_per_cell = vec![0_u64; WIDE_CELL_COUNT];
        let mut index_family_beyond: Vec<C1BeyondStation> = Vec::new();
        let mut widest_write = C1WidestWrite {
            station: String::new(),
            text: String::new(),
            cells: 0,
        };
        let mut family_rows = 0_usize;
        let mut witness_rows = 0_usize;
        let mut summary: Option<serde_json::Value> = None;
        for line in lines {
            let row: serde_json::Value = serde_json::from_str(line)
                .unwrap_or_else(|error| panic!("{where_}: bad row: {error}"));
            match row["t"].as_str() {
                Some("sum") if summary.is_none() => summary = Some(row),
                Some("sum") => panic!("{where_}: more than one sum row"),
                Some("ext") if summary.is_none() => ext.push(ext_cell_row(&row, &where_)),
                Some("ext") => panic!("{where_}: an ext row follows the sum row"),
                Some("fam") if summary.is_none() => {
                    family_rows += 1;
                    let family = text_of(&row, "fam", &where_);
                    let direction = text_of(&row, "dir", &where_);
                    let station = text_of(&row, "ip", &where_);
                    let text = text_of(&row, "txt", &where_);
                    let cells = cell_counts(&row, "cells", &where_);
                    let stated: u64 = cells.values().sum();
                    let n = num(&row, "n", &where_);
                    if stated != n {
                        panic!(
                            "{where_}: {station} covers {stated} events across its cells, its own count says {n}"
                        );
                    }
                    if direction == "r" {
                        for (slot, reads) in &cells {
                            reads_per_cell[usize::from(*slot)] += reads;
                        }
                        if C1_INDEX_FAMILIES.contains(&family.as_str()) {
                            for (slot, reads) in &cells {
                                if *slot >= FIRST_WIDE_ONLY_SLOT {
                                    index_family_beyond.push(C1BeyondStation {
                                        station: station.clone(),
                                        text: text.clone(),
                                        slot: *slot,
                                        reads: *reads,
                                    });
                                }
                            }
                        }
                    } else if direction == "w" {
                        if cells.len() > widest_write.cells {
                            widest_write = C1WidestWrite {
                                station: station.clone(),
                                text: text.clone(),
                                cells: cells.len(),
                            };
                        }
                    } else {
                        panic!("{where_}: {station} has direction {direction}, neither r nor w");
                    }
                }
                Some("wit") if summary.is_none() => witness_rows += 1,
                Some("stat4") => {}
                _ => {
                    let kind = row["t"].as_str().unwrap_or("<missing>");
                    panic!("{where_}: row kind {kind} is not known to this reader");
                }
            }
        }
        let summary = summary.unwrap_or_else(|| panic!("{where_}: no sum row"));
        let expected_ext = WIDE_CELL_COUNT - CELL_COUNT;
        if ext.len() != expected_ext {
            panic!(
                "{where_}: {} ext rows, the complement of the {CELL_COUNT}-cell window is {expected_ext}",
                ext.len()
            );
        }
        for (step, cell) in ext.iter().enumerate() {
            let wanted = FIRST_WIDE_ONLY_SLOT + u8::try_from(step).unwrap_or(u8::MAX);
            if cell.slot != wanted {
                panic!(
                    "{where_}: ext rows are not the ascending complement of the window: slot {wanted} expected, got {}",
                    cell.slot
                );
            }
        }
        let ext_reads: u64 = ext.iter().map(|cell| cell.reads).sum();
        let ext_writes: u64 = ext.iter().map(|cell| cell.writes).sum();
        let family_index_reg = byte_counts(&summary, "c1xs", &where_);
        for slot in family_index_reg.keys() {
            if *slot > 1 {
                panic!(
                    "{where_}: a `$c1,X`/`$c2,X` station ran with X={slot}; the two-cell domain reading is stale"
                );
            }
        }
        let window_pokes = num(&summary["g5"], "winPokes", &where_);
        if window_pokes != 0 {
            panic!(
                "{where_}: {window_pokes} writes bypassed the bus inside the wide window; these channels describe baseline recordings only"
            );
        }
        let value_line_miss = num(&summary["g5"], "miss", &where_);
        if value_line_miss != 0 {
            panic!("{where_}: {value_line_miss} wide-window reads missed the write value line");
        }
        let family_sites = num(&summary, "famSites", &where_);
        if family_sites != family_rows as u64 {
            panic!(
                "{where_}: sum claims {family_sites} family sites, file carries {family_rows} fam rows"
            );
        }
        let witness_pairs = num(&summary, "witPairs", &where_);
        if witness_pairs != witness_rows as u64 {
            panic!(
                "{where_}: sum claims {witness_pairs} witness pairs, file carries {witness_rows} wit rows"
            );
        }
        let final_cells = byte_vector(&summary["finalCells"], "finalCells", &where_);
        if final_cells.len() != WIDE_CELL_COUNT {
            panic!(
                "{where_}: finalCells covers {} cells, the wide window is {WIDE_CELL_COUNT}",
                final_cells.len()
            );
        }
        let channel = Self {
            schema,
            tape: text_of(&summary, "tape", &where_),
            src_schema: text_of(&head, "srcSchema", &where_),
            src_sha: text_of(&head, "srcSha", &where_),
            window,
            ext,
            wide_reads: num(&summary, "rReads", &where_),
            wide_writes: num(&summary, "wWrites", &where_),
            ext_reads: num(&summary, "extR", &where_),
            ext_writes: num(&summary, "extW", &where_),
            narrow_reads: num(&summary["g4"], "rOld", &where_),
            narrow_station_rows: num(&summary["g4"], "p104Stations", &where_),
            narrow_write_rows: num(&summary["g4"], "p101Writes", &where_),
            family_index_reg,
            value_line_miss,
            window_pokes,
            final_cells,
            family_rows,
            witness_rows,
            reads_per_cell,
            index_family_beyond,
            widest_write,
        };
        if channel.ext_reads != ext_reads {
            panic!(
                "{where_}: sum says {} extension reads, ext rows carry {ext_reads}",
                channel.ext_reads
            );
        }
        if channel.ext_writes != ext_writes {
            panic!(
                "{where_}: sum says {} extension writes, ext rows carry {ext_writes}",
                channel.ext_writes
            );
        }
        channel
    }

    /// One extension cell by slot, `None` for a cell inside the seven-cell window.
    #[must_use]
    pub fn cell(&self, slot: u8) -> Option<&C1ExtCell> {
        self.ext.iter().find(|cell| cell.slot == slot)
    }
}

/// Reconcile the wide cut against the two narrow channels this crate pins, and
/// return every disagreement as a sentence (empty means they agree).
///
/// ★ This is a "both sides agree" witness, so it ships with a synthetic positive
/// control in `tests/bf_branch_audit.rs`: every pinned band agrees with its own
/// narrow channels, which means agreement alone proves nothing about this function.
/// Pairing a wide file with another band's narrow channels has to make it speak.
#[must_use]
pub fn narrow_window_gaps(
    wide: &C1IdentityWindow,
    read: &BfReadChannel,
    write: &BfChannel,
) -> Vec<String> {
    let mut gaps = Vec::new();
    if wide.tape != read.meta.tape || wide.tape != write.meta.tape {
        gaps.push(format!(
            "wide cut is {} while the narrow channels are {} / {}",
            wide.tape, read.meta.tape, write.meta.tape
        ));
    }
    if wide.narrow_reads != read.summary.window_reads {
        gaps.push(format!(
            "wide cut counts {} reads inside the window, the read channel carries {}",
            wide.narrow_reads, read.summary.window_reads
        ));
    }
    for slot in 0..CELL_COUNT {
        if wide.reads_per_cell[slot] != read.summary.per_cell_reads[slot] {
            gaps.push(format!(
                "cell slot {slot} was read {} times in the wide cut and {} times in the read channel",
                wide.reads_per_cell[slot], read.summary.per_cell_reads[slot]
            ));
        }
    }
    if wide.narrow_station_rows != read.rows.len() as u64 {
        gaps.push(format!(
            "wide cut saw {} roster rows in the read file, that file has {}",
            wide.narrow_station_rows,
            read.rows.len()
        ));
    }
    if wide.narrow_write_rows != write.writes.len() as u64 {
        gaps.push(format!(
            "wide cut saw {} write rows in the write file, that file has {}",
            wide.narrow_write_rows,
            write.writes.len()
        ));
    }
    if wide.wide_reads != wide.narrow_reads + wide.ext_reads {
        gaps.push(format!(
            "wide reads {} is not narrow {} plus extension {}",
            wide.wide_reads, wide.narrow_reads, wide.ext_reads
        ));
    }
    if wide.wide_writes != wide.narrow_write_rows + wide.ext_writes {
        gaps.push(format!(
            "wide writes {} is not narrow {} plus extension {}",
            wide.wide_writes, wide.narrow_write_rows, wide.ext_writes
        ));
    }
    for slot in 0..CELL_COUNT {
        if wide.final_cells[slot] != read.summary.final_cells[slot] {
            gaps.push(format!(
                "cell slot {slot} ends at {} in the wide cut and {} in the read channel",
                wide.final_cells[slot], read.summary.final_cells[slot]
            ));
        }
    }
    gaps
}

/// One `ext` row: a cell outside the seven-cell window.
fn ext_cell_row(row: &serde_json::Value, where_: &str) -> C1ExtCell {
    let label = text_of(row, "cell", where_);
    let cell = hex_label(&label, where_);
    let slot = byte(row, "slot", where_);
    if cell < CELL_BASE || usize::from(cell - CELL_BASE) != usize::from(slot) {
        panic!("{where_}: cell {label} does not sit at slot {slot} of {CELL_BASE:#06x}");
    }
    let mut role_reads = BTreeMap::new();
    for role in READ_ROLES {
        role_reads.insert(role.to_string(), num(row, role_key(role), where_));
    }
    let reads = num(row, "r", where_);
    let split: u64 = role_reads.values().sum();
    if split != reads {
        panic!("{where_}: cell {label} reads {reads} but its {READ_ROLES:?} split sums to {split}");
    }
    C1ExtCell {
        slot,
        cell,
        reads,
        writes: num(row, "w", where_),
        role_reads,
    }
}

/// The `ext` row's field name for a role. `data`/`dummy`/`ptr` are spelled the same
/// in both producers; the mapping exists so a rename has to pass through here.
fn role_key(role: &str) -> &'static str {
    match role {
        READ_ROLE_DATA => "data",
        READ_ROLE_DUMMY => "dummy",
        _ => "ptr",
    }
}

/// A `{ "0": 6902, "1": 7020 }` style histogram keyed on a byte.
fn byte_counts(raw: &serde_json::Value, key: &str, where_: &str) -> BTreeMap<u8, u64> {
    let table = raw
        .get(key)
        .and_then(serde_json::Value::as_object)
        .unwrap_or_else(|| panic!("{where_}: no {key} object"));
    let mut out = BTreeMap::new();
    for (label, count) in table {
        let slot: u8 = label
            .parse()
            .unwrap_or_else(|_| panic!("{where_}: {key} has a non-numeric key {label:?}"));
        let value = count
            .as_u64()
            .unwrap_or_else(|| panic!("{where_}: {key}[{label}] is not a count"));
        out.insert(slot, value);
    }
    out
}

/// One `fam` row's `cells`: `[[slot, count], ...]` pairs, slot as a byte.
fn cell_counts(raw: &serde_json::Value, key: &str, where_: &str) -> BTreeMap<u8, u64> {
    let pairs = raw
        .get(key)
        .and_then(serde_json::Value::as_array)
        .unwrap_or_else(|| panic!("{where_}: no {key} array"));
    let mut out = BTreeMap::new();
    for pair in pairs {
        let pair = pair
            .as_array()
            .unwrap_or_else(|| panic!("{where_}: {key} entry is not a [slot, count] pair"));
        if pair.len() != 2 {
            panic!("{where_}: {key} entry is not a [slot, count] pair");
        }
        let slot = u8::try_from(
            pair[0]
                .as_u64()
                .unwrap_or_else(|| panic!("{where_}: {key} slot is not an integer")),
        )
        .unwrap_or_else(|_| panic!("{where_}: {key} slot is not a byte"));
        if usize::from(slot) >= WIDE_CELL_COUNT {
            panic!("{where_}: {key} names slot {slot}, outside the {WIDE_CELL_COUNT}-cell window");
        }
        let count = pair[1]
            .as_u64()
            .unwrap_or_else(|| panic!("{where_}: {key}[{slot}] is not a count"));
        out.insert(slot, count);
    }
    out
}
