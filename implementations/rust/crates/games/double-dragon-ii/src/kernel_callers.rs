//! The forensic line's **distance-channel-with-return-site** (`dd2-dist7-channel/v2`,
//! their P5b98), published on three bands. It exists for one reason: the kernel row
//! now carries **who called it**, which is the field register row `D-9` said it
//! needed to split its own census, and which this crate's `dd2-trace` goldens never
//! had (a `K` line holds slot, angle and distance and nothing else).
//!
//! Two scopes, kept apart the same way [`crate::dispatch_channel`] keeps them apart:
//!
//! * `tape_play1` is band 0, the band this crate also holds goldens for. Its census
//!   is a **measurement** here, and its numbers line up with the published window:
//!   1620 kernel entries at `kf >= 3227`, six calling stations, `721/612/113/90/64/20`
//!   — the same six numbers the forensic line published for that window, reached from
//!   a different instrument.
//! * `tape_advL4` and `tape_fuzz_long` have **no golden on this side**. They are read
//!   for the caller set and the two write-side readings only; nothing here compares a
//!   slot, an angle or a distance across bands.
//!
//! What the return site is, in their words (their `meta.rpCaliber`): the level-zero
//! caller, `JSR address = return address − 2`, resolved from the physical page at the
//! moment the frame was made. This crate reads the resulting label and never rebuilds
//! the stack — rebuilding it would mean modelling the scanner, which is the thing
//! `D-9` refuses to do.
//!
//! What this file is **not**: not an input to any rule. No field reaches
//! `Game::tick()`; `R-MOVE-2` and `R-MOVE-3` stay unnamed; the routine names on the
//! rows are their idiom roster's labels, read and never interpreted. In particular
//! the `caller routine == routed handler routine` split in
//! [`RpChannel::caller_inside_routed_handler`] is a **counting** statement about
//! recorded rows: it says which rows the roster places inside the handler body the
//! scan landed on, not why a call happened.
//!
//! ★ Two of the readings below exist because the *definition* was the disputed part,
//! not the number: [`RpChannel::unfed_writes`] and
//! [`RpChannel::reuse_peak_per_slot`] each ship with the rival definition counted
//! next to them in `tests/kernel_caller_audit.rs`, so a future reader cannot quietly
//! swap one for the other.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// Schema this reader accepts, checked against `meta.schema`.
pub const RP_CHANNEL_SCHEMA: &str = "dd2-dist7-channel/v2";

/// Band [`default_rp_channel_play1_path`] hands out — the only band with a golden
/// on this side.
pub const BAND_PLAY1: &str = "tape_play1";
/// Band [`default_rp_channel_advl4_path`] hands out.
pub const BAND_ADVL4: &str = "tape_advL4";
/// Band [`default_rp_channel_fuzz_long_path`] hands out.
pub const BAND_FUZZ_LONG: &str = "tape_fuzz_long";

/// play1 (band 0).
#[must_use]
pub fn default_rp_channel_play1_path() -> PathBuf {
    channel_path(
        "DD2_RP_CHANNEL_PLAY1",
        "p98_dist7_rp_channel_tape_play1.jsonl",
    )
}

/// advL4 — no golden here, so no cross-band value comparison is available.
#[must_use]
pub fn default_rp_channel_advl4_path() -> PathBuf {
    channel_path(
        "DD2_RP_CHANNEL_ADVL4",
        "p98_dist7_rp_channel_tape_advL4.jsonl",
    )
}

/// fuzz_long — same limit as [`default_rp_channel_advl4_path`].
#[must_use]
pub fn default_rp_channel_fuzz_long_path() -> PathBuf {
    channel_path(
        "DD2_RP_CHANNEL_FUZZ_LONG",
        "p98_dist7_rp_channel_tape_fuzz_long.jsonl",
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
pub struct RpChannelMeta {
    /// `dd2-dist7-channel/v2`.
    pub schema: String,
    /// Band name, e.g. `tape_play1`.
    pub tape: String,
    /// Frame budget the recording ran under.
    pub budget: u64,
    /// Schema of the stream the rows were cut from.
    pub src_schema: String,
    /// sha256 of that stream.
    pub src_sha: String,
    /// The producer's own counters, verbatim — including `unfedWrites`, which
    /// [`RpChannel::unfed_writes`] recomputes independently.
    pub counts: BTreeMap<String, u64>,
}

/// One write to a distance cell of the seven-slot family.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteRow {
    /// Ordinal on the merged event line these rows were cut out of, sparse by
    /// design; [`RpChannel::pairing_findings`] uses it only to order a source before
    /// the read it fed.
    pub ordinal: u64,
    /// Frame the write happened on.
    pub frame: u64,
    /// Slot the cell belongs to (0..=6).
    pub slot: u8,
    /// Byte before the write. Carried, **not judged here**: which value a station
    /// turns into which value is their decay ledger (P5b88's four `cls` classes), and
    /// this crate has no instrument for it.
    pub pre: u8,
    /// Byte after the write.
    pub post: u8,
    /// Station that wrote it, as their physical-address label.
    pub station: String,
    /// Routine the roster places that station in, if it places it anywhere.
    pub routine: Option<String>,
    /// Level-zero caller label, as recorded.
    pub return_site: String,
}

/// One motion-kernel entry, with the write its distance came from and the call
/// that got it there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KernelRow {
    /// Ordinal on the channel's single sequence line.
    pub ordinal: u64,
    /// Kernel sequence number: 1-based over kernel rows, in row order.
    pub kernel_seq: u64,
    /// Frame the entry was recorded on.
    pub frame: u64,
    /// ★ The frame two channels may compare kernel events by.
    pub kernel_frame: u64,
    /// Slot the kernel read.
    pub slot: u8,
    /// Angle the kernel read. Carried, **not judged here**: angle writes and their
    /// table law are the θ channel's subject (`tests/theta_load.rs`, their P5b86/P5b87),
    /// and re-checking θ out of a distance channel would only duplicate a pin.
    pub angle: u8,
    /// Distance the kernel read. Counted, and checked against the `post` of the write
    /// the row names ([`RpChannel::pairing_findings`]); no rule of this crate consumes
    /// it as a value.
    pub dist: u8,
    /// Ordinal of the write the pairing leg pointed at.
    pub source_write: u64,
    /// Station behind that write.
    pub source_station: String,
    /// ★ Level-zero calling station label (`ret$…`), the field `D-9` was missing.
    pub return_site: String,
    /// The `JSR` that made the frame, as a physical-address label.
    pub jsr_site: String,
    /// Routine the roster places that `JSR` in.
    pub caller_routine: String,
    /// Routine of the handler the scan routed to, when a route was recorded.
    pub routed_routine: Option<String>,
}

/// One band's channel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RpChannel {
    /// The `meta` line.
    pub meta: RpChannelMeta,
    /// Distance-cell writes, in recorded order.
    pub writes: Vec<WriteRow>,
    /// Kernel entries, in recorded order.
    pub kernels: Vec<KernelRow>,
}

impl RpChannel {
    /// Kernel entries per calling station, keyed by the `ret$…` label. Summing the
    /// values always gives [`RpChannel::kernels`] length: every row carries one
    /// label and only one, which is what makes this a census and not a sample.
    #[must_use]
    pub fn caller_census(&self) -> BTreeMap<String, usize> {
        let mut out = BTreeMap::new();
        for row in &self.kernels {
            *out.entry(row.return_site.clone()).or_insert(0) += 1;
        }
        out
    }

    /// Calling stations over **all** bands of this channel family, as a set of
    /// labels: a band-local station list is a reading, and the union is what shows
    /// no single band saw all of them.
    #[must_use]
    pub fn caller_stations(&self) -> BTreeSet<String> {
        self.kernels
            .iter()
            .map(|row| row.return_site.clone())
            .collect()
    }

    /// Writes that **no** kernel row names as its source, i.e. a value that was put
    /// into a distance cell and never read by a kernel entry in the recorded range.
    /// The rival definition — "a write whose value never reached a *non-zero*
    /// distance read" — is not this one and is counted in the test.
    #[must_use]
    pub fn unfed_writes(&self) -> usize {
        let used: BTreeSet<u64> = self.kernels.iter().map(|row| row.source_write).collect();
        self.writes
            .iter()
            .filter(|row| !used.contains(&row.ordinal))
            .count()
    }

    /// A **third** reading of "unfed" — the one the forensic line *described in prose*
    /// when it answered my P5c46 report (P5b99 ①: "after this write, no kernel entry
    /// touches the same slot again"). ★ Measured, that sentence does **not** describe
    /// `meta.unfedWrites`: it is an order of magnitude smaller, because a slot keeps
    /// being entered long after any individual write to it, so almost every write has
    /// *some* later entry on its slot. Pinned as its own number precisely so the prose
    /// reading cannot be substituted for [`RpChannel::unfed_writes`] or for the
    /// producer's counter — three named readings, three separate pins, no bare numbers.
    ///
    /// `later_frame` selects the clock to compare on; the test proves the choice is
    /// not load-bearing here ([`KernelRow::frame`] and
    /// [`KernelRow::kernel_frame`](KernelRow::kernel_frame) give the same count on all
    /// three bands), so a reader may not blame a count on the frame口径.
    #[must_use]
    pub fn writes_with_no_later_kernel_call(
        &self,
        later_frame: impl Fn(&KernelRow) -> u64,
    ) -> usize {
        let mut latest: BTreeMap<u8, u64> = BTreeMap::new();
        for row in &self.kernels {
            let frame = later_frame(row);
            let seen = latest.entry(row.slot).or_insert(0);
            if frame > *seen {
                *seen = frame;
            }
        }
        self.writes
            .iter()
            .filter(|row| latest.get(&row.slot).is_none_or(|&peak| peak <= row.frame))
            .count()
    }

    /// ★ Peak reuse per slot under the **shared** definition: the largest number of
    /// kernel entries that name the *same* write as their source, bucketed by the
    /// slot those entries read. Not "the longest run of consecutive kernel rows
    /// with the same source", which gives a smaller number and is counted next to
    /// this one in the test so the two cannot be confused.
    #[must_use]
    pub fn reuse_peak_per_slot(&self) -> BTreeMap<u8, usize> {
        let mut per_write: BTreeMap<u64, usize> = BTreeMap::new();
        for row in &self.kernels {
            *per_write.entry(row.source_write).or_insert(0) += 1;
        }
        let mut out: BTreeMap<u8, usize> = BTreeMap::new();
        for row in &self.kernels {
            let peak = per_write[&row.source_write];
            let slot = out.entry(row.slot).or_insert(0);
            *slot = (*slot).max(peak);
        }
        out
    }

    /// Longest run of **consecutive** kernel rows (in row order) sharing one source
    /// write, per slot. The narrower rival of [`RpChannel::reuse_peak_per_slot`].
    #[must_use]
    pub fn reuse_run_peak_per_slot(&self) -> BTreeMap<u8, usize> {
        let mut out: BTreeMap<u8, usize> = BTreeMap::new();
        let mut previous: Option<(u8, u64)> = None;
        let mut run = 0;
        for row in &self.kernels {
            let key = (row.slot, row.source_write);
            run = if previous == Some(key) { run + 1 } else { 1 };
            previous = Some(key);
            let peak = out.entry(row.slot).or_insert(0);
            *peak = (*peak).max(run);
        }
        out
    }

    /// `(rows whose caller routine equals the routine the scan routed to, rows
    /// whose caller routine differs)` — counted over kernel rows that recorded a
    /// route. The differing half is the in-repo witness for `D-9`: a kernel entry
    /// whose call site sits outside the handler body the scan landed on.
    #[must_use]
    pub fn caller_inside_routed_handler(&self) -> (usize, usize) {
        let mut inside = 0;
        let mut outside = 0;
        for row in &self.kernels {
            if let Some(routine) = &row.routed_routine {
                if *routine == row.caller_routine {
                    inside += 1;
                } else {
                    outside += 1;
                }
            }
        }
        (inside, outside)
    }

    /// The differing half of [`RpChannel::caller_inside_routed_handler`], broken
    /// down by the `(caller routine, routed routine)` pair.
    #[must_use]
    pub fn outside_handler_pairs(&self) -> BTreeMap<(String, String), usize> {
        let mut out = BTreeMap::new();
        for row in &self.kernels {
            if let Some(routine) = &row.routed_routine {
                if *routine != row.caller_routine {
                    *out.entry((row.caller_routine.clone(), routine.clone()))
                        .or_insert(0) += 1;
                }
            }
        }
        out
    }

    /// Kernel entries whose `kf` is at or after `first_frame` — the published
    /// window's own bound, so the window census can be recomputed from the channel
    /// instead of cited.
    #[must_use]
    pub fn window_census(&self, first_frame: u64) -> BTreeMap<String, usize> {
        let mut out = BTreeMap::new();
        for row in &self.kernels {
            if row.kernel_frame >= first_frame {
                *out.entry(row.return_site.clone()).or_insert(0) += 1;
            }
        }
        out
    }

    /// ★ Re-check the producer's pairing from **both ends** of the same file and return
    /// one `(kernel sequence, class)` entry per violation. Empty means clean. The
    /// classes are deliberately mechanical — none of them says *why* a row exists
    /// (see the file header):
    ///
    /// * `missing source` — no write row carries the ordinal the kernel names. The
    ///   channel would be cut inconsistently, and every census downstream would lose
    ///   a denominator without noticing;
    /// * `source after read` — the named write sits at or after the kernel's own
    ///   ordinal, i.e. the value was read before it was written;
    /// * `distance` — the kernel's `d` is not the `post` of that write, so the
    ///   pairing would be a label rather than a value chain;
    /// * `slot` — the paired write touched a different slot than the kernel ran for;
    /// * `station` — the kernel's source station names a different instruction than
    ///   the write row's own station;
    /// * `label offset` — the row's return label is not two bytes past its `JSR`
    ///   page offset (see `label_follows_jsr`).
    ///
    /// Ordinals come from the merged event line these rows were cut out of, so they
    /// are **sparse by design** (band 0 holds 879 write rows whose ordinals reach
    /// 18,989) and nothing here may assume they are consecutive — only that a source
    /// precedes the read it fed.
    #[must_use]
    pub fn pairing_findings(&self) -> Vec<(u64, &'static str)> {
        let by_ordinal: BTreeMap<u64, &WriteRow> =
            self.writes.iter().map(|row| (row.ordinal, row)).collect();
        let mut out = Vec::new();
        for row in &self.kernels {
            let Some(source) = by_ordinal.get(&row.source_write) else {
                out.push((row.kernel_seq, "missing source"));
                continue;
            };
            if source.ordinal >= row.ordinal {
                out.push((row.kernel_seq, "source after read"));
            }
            if source.post != row.dist {
                out.push((row.kernel_seq, "distance"));
            }
            if source.slot != row.slot {
                out.push((row.kernel_seq, "slot"));
            }
            if source.station != row.source_station {
                out.push((row.kernel_seq, "station"));
            }
            if !label_follows_jsr(&row.return_site, &row.jsr_site) {
                out.push((row.kernel_seq, "label offset"));
            }
        }
        out
    }
}

/// One 8K page's worth of address bits. Which MMC3 slot a label falls in is **not**
/// readable from a physical address by the `b & 1 ? $A000 : $8000` shortcut (their
/// P5b68 §2b: four slots, and most top-level code sits in the fixed upper two), but
/// "the offset inside the page is digit-for-digit the same" holds for all four.
const PAGE_OFFSET_MASK: u64 = 0x3fff;

/// Does `ret$…` sit two bytes after the `JSR` whose frame it is (`ph$…`)? Compared as
/// page offsets only, the form their §2b calibre allows. An unparseable label counts
/// as a mismatch rather than a skip.
///
/// Caveat, because this is a statement about bytes: a `JSR` whose last operand byte
/// is the last byte of an 8K page would legitimately trip it, since the return
/// address crosses into the next page while the recorded frame does not. Nothing in
/// the three pinned bands does (zero findings over 3,799 kernel rows), so the leg is
/// a consistency check on this data, not a law about `JSR` placement.
#[must_use]
fn label_follows_jsr(return_site: &str, jsr_site: &str) -> bool {
    let offset =
        |text: &str, marker: &str| u64::from_str_radix(text.strip_prefix(marker)?, 16).ok();
    let (Some(jsr), Some(returned)) = (offset(jsr_site, "ph$"), offset(return_site, "ret$")) else {
        return false;
    };
    (returned.wrapping_sub(2) & PAGE_OFFSET_MASK) == (jsr & PAGE_OFFSET_MASK)
}

fn byte(value: &serde_json::Value, field: &str, where_: &str) -> u8 {
    let raw = value
        .as_u64()
        .unwrap_or_else(|| panic!("{where_}: {field} is not a byte: {value}"));
    u8::try_from(raw).unwrap_or_else(|_| panic!("{where_}: {field} = {raw} is not a byte"))
}

fn text(value: &serde_json::Value, field: &str, where_: &str) -> String {
    let entry = &value[field];
    entry
        .as_str()
        .unwrap_or_else(|| panic!("{where_}: {field} is not a string: {entry}"))
        .to_string()
}

/// Read one band's channel. Strict on purpose: an unknown schema, a kernel
/// sequence number that is not the next integer, a kernel row without a return
/// site or without the write its distance was paired to all panic, because every
/// number downstream is pinned and a silently skipped line would shrink one.
#[must_use]
pub fn read_rp_channel<P: AsRef<std::path::Path>>(path: P) -> RpChannel {
    use serde_json::Value;
    let path = path.as_ref();
    let text_of = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{}: cannot read: {e}", path.display()));
    let mut meta: Option<RpChannelMeta> = None;
    let mut writes: Vec<WriteRow> = Vec::new();
    let mut kernels: Vec<KernelRow> = Vec::new();
    for (number, line) in text_of.lines().filter(|l| !l.is_empty()).enumerate() {
        let where_ = format!("{}: line {}", path.display(), number + 1);
        let value: Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("{where_}: {e}"));
        let num = |key: &str| {
            value[key]
                .as_u64()
                .unwrap_or_else(|| panic!("{where_}: no numeric {key}"))
        };
        match value["t"].as_str() {
            Some("meta") => {
                assert!(meta.is_none(), "{where_}: a second meta line");
                let schema = value["schema"].as_str().unwrap_or_default().to_string();
                assert_eq!(
                    schema, RP_CHANNEL_SCHEMA,
                    "{where_}: schema {schema:?}, this reader knows {RP_CHANNEL_SCHEMA:?}"
                );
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
                meta = Some(RpChannelMeta {
                    schema,
                    tape: value["tape"].as_str().unwrap_or_default().to_string(),
                    budget: num("budget"),
                    src_schema: value["srcSchema"].as_str().unwrap_or_default().to_string(),
                    src_sha: value["srcSha256"].as_str().unwrap_or_default().to_string(),
                    counts,
                });
            }
            Some("w") => writes.push(WriteRow {
                ordinal: num("i"),
                frame: num("f"),
                slot: byte(&value["slot"], "slot", &where_),
                pre: byte(&value["pre"], "pre", &where_),
                post: byte(&value["post"], "post", &where_),
                station: text(&value, "ip", &where_),
                routine: value["rout"].as_str().map(str::to_string),
                return_site: text(&value, "ra", &where_),
            }),
            Some("k") => {
                let seq = num("ks");
                assert_eq!(
                    seq as usize,
                    kernels.len() + 1,
                    "{where_}: kernel sequence {seq} after {} rows",
                    kernels.len()
                );
                assert_eq!(
                    value["kind"].as_str(),
                    Some("jsr"),
                    "{where_}: a kernel call recorded as {:?}",
                    value["kind"].as_str()
                );
                assert!(
                    value["verdict"].as_str() == Some("ok"),
                    "{where_}: pairing verdict {:?}",
                    value["verdict"].as_str()
                );
                kernels.push(KernelRow {
                    ordinal: num("i"),
                    kernel_seq: seq,
                    frame: num("f"),
                    kernel_frame: num("kf"),
                    slot: byte(&value["s"], "s", &where_),
                    angle: byte(&value["theta"], "theta", &where_),
                    dist: byte(&value["d"], "d", &where_),
                    source_write: num("wI"),
                    source_station: text(&value, "wIp", &where_),
                    return_site: text(&value, "ra", &where_),
                    jsr_site: text(&value, "jsrPh", &where_),
                    caller_routine: text(&value, "jsrLab", &where_),
                    routed_routine: value["hdlRout"].as_str().map(str::to_string),
                });
            }
            other => panic!("{where_}: unknown row kind {other:?}"),
        }
    }
    let meta = meta.unwrap_or_else(|| panic!("{}: no meta line", path.display()));
    assert_eq!(
        writes.len() as u64,
        meta.counts["w"],
        "{}: writes on disk differ from meta counts[w]",
        path.display()
    );
    assert_eq!(
        kernels.len() as u64,
        meta.counts["k"],
        "{}: kernels on disk differ from meta counts[k]",
        path.display()
    );
    RpChannel {
        meta,
        writes,
        kernels,
    }
}
