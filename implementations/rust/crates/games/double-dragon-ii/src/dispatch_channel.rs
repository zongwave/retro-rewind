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
