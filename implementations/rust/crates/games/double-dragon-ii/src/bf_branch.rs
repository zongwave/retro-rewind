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
