//! Reader for `dd2-trace/v1` golden files (JSON Lines, see specs/gamediff).

use crate::domain::{EntityTable, SceneMode, Slot, SlotState, WorldPos};
use std::path::Path;

/// v2-only sampled fields (dd2-trace/v2): pad registers + this frame's
/// tape bits. Motion triplet fields stay on disk until a rule needs them.
#[derive(Clone, Copy, Debug)]
pub struct PadRow {
    /// $E0 1P current/edge byte (hardware bit order).
    pub e0: u8,
    /// $E2 1P history byte (hardware bit order).
    pub e2: u8,
    /// Tape bits fed this frame (A=bit0 .. Right=bit7).
    pub inp: u8,
}

/// v3-only motion-kernel fields (dd2-trace/v3): the kernel's own inputs plus
/// the third byte of each 24-bit coordinate (`X = $80:$77:$A4`, `Y = $9B:$92:$89`).
///
/// The whole byte triple of each coordinate is kept here (not just the third
/// byte) so a consumer can assemble [`crate::Coord24`] from one place instead
/// of re-deriving bytes from [`WorldPos`]; `TraceRow` still carries the traced
/// integer projection.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MotionRow {
    /// θ = `$030F,x` per slot (polar angle fed to the motion kernel).
    pub ang: [u8; crate::EntityTable::COUNT],
    /// d = `$0316,x` per slot (polar distance; 0 makes the kernel return early).
    pub dist: [u8; crate::EntityTable::COUNT],
    /// The third byte each axis adds to its traced integer pair — and the two
    /// axes add it at *opposite* ends: `$A4,x` is X's sub-pixel LSB (below the
    /// traced `x16 = $80:$77`), `$9B,x` is Y's carry extension (above the
    /// traced `y16 = $92:$89`). Write-back chains `$9F30`/`$9F4A` byte-for-byte.
    /// Assemble the full value with [`MotionTrace::coord_x`] / [`MotionTrace::coord_y`].
    pub xfrac: [u8; crate::EntityTable::COUNT],
    pub y3: [u8; crate::EntityTable::COUNT],
    /// The two traced bytes, kept so the 24-bit assembly is explicit
    /// (`xlo`/`xhi` = `$77,x`/`$80,x`; `ylo`/`yhi` = `$89,x`/`$92,x`).
    pub xlo: [u8; crate::EntityTable::COUNT],
    pub xhi: [u8; crate::EntityTable::COUNT],
    pub ylo: [u8; crate::EntityTable::COUNT],
    pub yhi: [u8; crate::EntityTable::COUNT],
}

/// Axis a coordinate-transform event wrote.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Axis {
    X,
    Y,
}

/// One kernel-level event from the v3 `mev` stream. These are *observations*
/// of the original program, sampled at call granularity: `Kernel` at the
/// kernel entry, `Transform` carrying the 24-bit delta measured between a
/// coordinate transform's entry and its return.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MotionEvent {
    Kernel {
        slot: u8,
        theta: u8,
        dist: u8,
    },
    Transform {
        slot: u8,
        axis: Axis,
        /// Arm sign recorded by the trace (`+`/`-`), independent of the model.
        sign: i8,
        theta: u8,
        dist: u8,
        /// Observed 24-bit delta of the written axis.
        delta: i32,
    },
}

impl MotionEvent {
    /// Parse one `mev` token. A malformed token is a corrupt golden, so this
    /// reports it instead of silently skipping evidence.
    pub fn parse(token: &str) -> Result<MotionEvent, String> {
        let bad = || format!("unparsable mev token {token:?}");
        let mut fields = token.split(':');
        let head = fields.next().ok_or_else(bad)?;
        let slot_of =
            |head: &str| -> Result<u8, String> { head[1..].parse::<u8>().map_err(|_| bad()) };
        match head.as_bytes().first() {
            Some(b'K') => {
                let slot = slot_of(head)?;
                let theta_hex = fields.next().ok_or_else(bad)?;
                if !theta_hex.is_empty() {
                    if theta_hex.len() != 4 {
                        return Err(bad());
                    }
                    let theta = u8::from_str_radix(&theta_hex[..2], 16).map_err(|_| bad())?;
                    let dist = u8::from_str_radix(&theta_hex[2..], 16).map_err(|_| bad())?;
                    if fields.next().is_some() {
                        return Err(bad());
                    }
                    Ok(MotionEvent::Kernel { slot, theta, dist })
                } else {
                    Err(bad())
                }
            }
            Some(b'T') => {
                let slot = slot_of(head)?;
                let axis_field = fields.next().ok_or_else(bad)?;
                let mut chars = axis_field.chars();
                let axis = match chars.next() {
                    Some('X') => Axis::X,
                    Some('Y') => Axis::Y,
                    _ => return Err(bad()),
                };
                let sign = match chars.next() {
                    Some('+') => 1,
                    Some('-') => -1,
                    _ => return Err(bad()),
                };
                if chars.next().is_some() {
                    return Err(bad());
                }
                let theta_hex = fields.next().ok_or_else(bad)?;
                if theta_hex.len() != 4 {
                    return Err(bad());
                }
                let theta = u8::from_str_radix(&theta_hex[..2], 16).map_err(|_| bad())?;
                let dist = u8::from_str_radix(&theta_hex[2..], 16).map_err(|_| bad())?;
                let delta = fields
                    .next()
                    .ok_or_else(bad)?
                    .parse::<i32>()
                    .map_err(|_| bad())?;
                if fields.next().is_some() {
                    return Err(bad());
                }
                Ok(MotionEvent::Transform {
                    slot,
                    axis,
                    sign,
                    theta,
                    dist,
                    delta,
                })
            }
            _ => Err(bad()),
        }
    }
}

impl From<Axis> for crate::motion::Axis {
    /// The golden's axis field feeds the domain's motion phase; kept as an
    /// explicit conversion so a consumer has to say it means the traced axis and
    /// not some positional convention.
    fn from(axis: Axis) -> crate::motion::Axis {
        match axis {
            Axis::X => crate::motion::Axis::X,
            Axis::Y => crate::motion::Axis::Y,
        }
    }
}

/// A v3 golden: the ordinary rows plus the per-frame kernel event stream.
#[derive(Debug, Default)]
pub struct MotionTrace {
    pub rows: Vec<TraceRow>,
    /// `mev` tokens of frame `i`, parsed. Empty when a frame had no events.
    pub events: Vec<Vec<MotionEvent>>,
    /// v3 frame-end fields (kernel inputs and the third coordinate byte).
    pub motion: Vec<MotionRow>,
}

/// One sampled frame. Hex strings are little-endian byte runs.
#[derive(Clone, Copy, Debug)]
pub struct TraceRow {
    pub frame: u64,
    pub mode: SceneMode,
    pub entities: EntityTable,
    /// Present in v2 goldens, absent in v1.
    pub pad: Option<PadRow>,
}

fn hex_bytes(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("valid hex"))
        .collect()
}

pub fn read_trace<P: AsRef<Path>>(path: P) -> Vec<TraceRow> {
    let text = std::fs::read_to_string(path).expect("trace golden present");
    text.lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let v: serde_json::Value = serde_json::from_str(l).expect("valid json line");
            let occ = hex_bytes(v["occ"].as_str().unwrap());
            let xlo = hex_bytes(v["xlo"].as_str().unwrap());
            let xhi = hex_bytes(v["xhi"].as_str().unwrap());
            let ylo = hex_bytes(v["ylo"].as_str().unwrap());
            let yhi = hex_bytes(v["yhi"].as_str().unwrap());
            let st = hex_bytes(v["st"].as_str().unwrap());
            let slots = std::array::from_fn(|i| Slot {
                id: i as u8,
                occupied: occ[i] & 0x80 != 0,
                pos: WorldPos {
                    x: u16::from_le_bytes([xlo[i], xhi[i]]),
                    y: u16::from_le_bytes([ylo[i], yhi[i]]),
                },
                state: SlotState(st[i]),
            });
            let pad = v.get("inp").map(|_| PadRow {
                e0: hex_bytes(v["pad"].as_str().unwrap())[0],
                e2: hex_bytes(v["pad"].as_str().unwrap())[2],
                inp: v["inp"].as_u64().unwrap() as u8,
            });
            TraceRow {
                frame: v["f"].as_u64().unwrap(),
                mode: SceneMode(v["mode"].as_u64().unwrap() as u8),
                entities: EntityTable { slots },
                pad,
            }
        })
        .collect()
}

/// Locate the golden without hardcoding cwd: env override, else repo-relative.
pub fn default_trace_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_TRACE") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/trace_play1.jsonl")
}

impl MotionTrace {
    /// The full 24-bit X of a slot in frame `i`: `$80:$77:$A4` with `$A4` the
    /// LSB (chain `$9F30`: `$A4 += $2F`, `$77 += $30`, `$80 += carry`).
    pub fn coord_x(&self, i: usize, slot: usize) -> crate::Coord24 {
        let m = &self.motion[i];
        crate::Coord24::from_trace_bytes(m.xfrac[slot], m.xlo[slot], m.xhi[slot])
    }

    /// The full 24-bit Y of a slot in frame `i`: `$9B:$92:$89` with `$89` the
    /// LSB (chain `$9F4A`: `$89 += $2B`, `$92 += $2C`, `$9B += carry`). Note the
    /// field order differs from [`MotionTrace::coord_x`]: here `y3` is the *top*
    /// byte, while `xfrac` is the *bottom* one.
    pub fn coord_y(&self, i: usize, slot: usize) -> crate::Coord24 {
        let m = &self.motion[i];
        crate::Coord24::from_trace_bytes(m.ylo[slot], m.yhi[slot], m.y3[slot])
    }
}

/// Read a `dd2-trace/v3` golden: v1/v2 rows plus the kernel event stream and
/// the v3-only per-slot fields. Rows without the v3 fields are rejected — the
/// event stream is the evidence the motion rule is diffed against.
pub fn read_motion_trace<P: AsRef<Path>>(path: P) -> MotionTrace {
    let text = std::fs::read_to_string(path.as_ref()).expect("v3 trace golden present");
    let rows = read_trace(&path);
    let mut events = Vec::new();
    let mut motion = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let v: serde_json::Value = serde_json::from_str(line).expect("valid json line");
        let mev = v["mev"].as_str().expect("v3 golden rows carry mev");
        let mut frame_events = Vec::new();
        if !mev.is_empty() {
            for token in mev.split(';') {
                frame_events.push(MotionEvent::parse(token).expect("well-formed mev token"));
            }
        }
        events.push(frame_events);
        let field = |name: &str| -> [u8; crate::EntityTable::COUNT] {
            let bytes = hex_bytes(v[name].as_str().expect("v3 field"));
            bytes
                .as_slice()
                .try_into()
                .unwrap_or_else(|_| panic!("v3 field {name} must be one byte per slot"))
        };
        motion.push(MotionRow {
            ang: field("ang"),
            dist: field("dist"),
            xfrac: field("xfrac"),
            y3: field("y3"),
            xlo: field("xlo"),
            xhi: field("xhi"),
            ylo: field("ylo"),
            yhi: field("yhi"),
        });
    }
    MotionTrace {
        rows,
        events,
        motion,
    }
}

/// Locate the v3 golden (env override `DD2_TRACE_V3`, else repo-relative).
pub fn default_trace_v3_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_TRACE_V3") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/trace_play1_v3.jsonl")
}

/// Locate the v2 golden (env override `DD2_TRACE_V2`, else repo-relative).
pub fn default_trace_v2_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_TRACE_V2") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/trace_play1_v2.jsonl")
}

/// Locate the v4 golden (env override `DD2_TRACE_V4`, else repo-relative).
///
/// v4 is v3's field tree plus `rt`/`rd`/`we`. Opened by
/// [`crate::trace_lineage`] for the tier-lineage witness only: the three added
/// keys are compared between tiers, never interpreted, so requirement rows A-5
/// and A-6 in [`crate::golden_audit::PARAM_REQUIREMENTS`] stay `None`.
pub fn default_trace_v4_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_TRACE_V4") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/trace_play1_v4.jsonl")
}

/// Locate the v5 golden (env override `DD2_TRACE_V5`, else repo-relative).
///
/// v5 is v4's field tree plus `rw`; it is the tier that carries the same 27 keys
/// as v6 and is therefore the file the ordinal claim is checked against.
pub fn default_trace_v5_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_TRACE_V5") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/trace_play1_v5.jsonl")
}

// ---------------------------------------------------------------------------
// dd2-trace/v6: the event-ordinal line
// ---------------------------------------------------------------------------
//
// v6 carries the v5 record verbatim and appends a global monotonic ordinal
// (`@n`, one counter shared by `mev`/`rd`/`we`/`rw`) to every event token. The
// ordinal is what makes an *execution-flow* order readable out of the file: a
// frame bucket is not an execution unit (a frame boundary can sit inside one
// logical tick, so one tick's events can be split over two buckets), and pairing
// by bucket invents missing counterparts. Ordinal rules and their own witness
// belong to the forensic line
// (`workshop/evidence/p5b55_event_ordinals.md`); this reader only lifts the
// bytes into typed form.

/// One kernel event on a v6 event line: the payload the v3 `mev` stream already
/// carried, plus the ordinal that puts it on the execution-flow line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FlowKernel {
    /// Frame bucket the event was recorded in — **not** an execution instant.
    pub frame: u64,
    /// The event's `@n`: one counter shared by all four event keys.
    pub ordinal: u64,
    /// Slot the kernel ran for.
    pub slot: u8,
    /// The θ the event itself carries.
    pub theta: u8,
    /// The d the event itself carries.
    pub dist: u8,
}

/// A `dd2-trace/v6` golden: kernel events with ordinals, plus the ordinal line
/// they hang on.
#[derive(Debug)]
pub struct FlowTrace {
    /// `K` events, ascending [`FlowKernel::ordinal`].
    pub kernels: Vec<FlowKernel>,
    /// Every ordinal the file carries, from all four event keys, ascending. A
    /// duplicate or a gap here means the order a consumer relies on is not a
    /// total order over the hooked events.
    pub ordinals: Vec<u64>,
}

/// The four keys whose event tokens carry an ordinal.
const FLOW_EVENT_KEYS: [&str; 4] = ["mev", "rd", "we", "rw"];

/// Split `payload@n`. A token without the suffix is a v5 token, i.e. somebody
/// pointed a v6 reader at the wrong tier — reported, not skipped.
fn split_ordinal(token: &str) -> Result<(&str, u64), String> {
    let Some(at) = token.rfind('@') else {
        return Err(format!("v6 event token {token:?} carries no @n ordinal"));
    };
    let (payload, ordinal) = (&token[..at], &token[at + 1..]);
    if payload.is_empty() {
        return Err(format!("v6 event token {token:?} carries no payload"));
    }
    let ordinal = ordinal
        .parse::<u64>()
        .map_err(|_| format!("v6 event token {token:?} has a non-numeric ordinal"))?;
    Ok((payload, ordinal))
}

/// Read a `dd2-trace/v6` golden.
///
/// Only the `K` payloads are typed. `rd`/`we`/`rw` are read for their ordinal
/// and for nothing else: their payloads are the routing-index and load-write
/// channels that [`crate::golden_audit::PARAM_REQUIREMENTS`] still records as
/// unsatisfied *for readers in this crate*, and taking a value out of them here
/// would retire a requirement row as a side effect of reading a file.
pub fn read_flow_trace<P: AsRef<Path>>(path: P) -> FlowTrace {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path).expect("v6 flow golden present");
    let mut kernels: Vec<FlowKernel> = Vec::new();
    let mut ordinals: Vec<u64> = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let v: serde_json::Value = serde_json::from_str(line).expect("valid json line");
        let frame = v["f"].as_u64().expect("v6 row carries f");
        for key in FLOW_EVENT_KEYS {
            let stream = v
                .get(key)
                .and_then(|s| s.as_str())
                .unwrap_or_else(|| panic!("{}: v6 row carries no {key} stream", path.display()));
            for token in stream.split(';').filter(|t| !t.is_empty()) {
                let (payload, ordinal) =
                    split_ordinal(token).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                ordinals.push(ordinal);
                if key != "mev" || !payload.starts_with('K') {
                    continue;
                }
                // A `T` token shares the stream and is not a kernel call, so the
                // parse result is matched rather than assumed.
                let event = MotionEvent::parse(payload)
                    .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                let MotionEvent::Kernel { slot, theta, dist } = event else {
                    continue;
                };
                kernels.push(FlowKernel {
                    frame,
                    ordinal,
                    slot,
                    theta,
                    dist,
                });
            }
        }
    }
    kernels.sort_by_key(|k| k.ordinal);
    ordinals.sort_unstable();
    FlowTrace { kernels, ordinals }
}

/// Locate the v6 golden (env override `DD2_TRACE_V6`, else repo-relative).
pub fn default_trace_v6_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_TRACE_V6") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/trace_play1_v6.jsonl")
}

// ---------------------------------------------------------------------------
// dd2-trace/v6, second view: the routing-index keys typed (`rt` / `rd` / `rw`)
// ---------------------------------------------------------------------------
//
// [`read_flow_trace`] deliberately lifts only the `K` payloads and the ordinals.
// This reader is the second view over the same file, opened for one purpose: to
// measure the *gap* between the three routing-index keys, which the audit layer
// needs before anybody treats one of them as a stand-in for another.
//
// The three keys answer three different questions:
//
// * `rt` — the routing-index byte per slot as the frame **ends**: a snapshot,
//   taken after the frame's writes are over;
// * `rd` — the byte as read at the dispatch site, an event on the `@n` line;
// * `rw` — a write to the index byte itself, an event carrying the value before,
//   the value after, and the site label the forensic line published.
//
// Opening these payloads retires nothing: requirements A-5/A-6 ask for a
// residency key and for load events that a rule can be diffed against, and
// copying bytes into a struct decides none of that (see
// [`crate::golden_audit::PARAM_REQUIREMENTS`], which still says `None`). What
// the gap measurement does prove is negative and useful: `rt` is not `rd`.

/// One dispatch-site read of a slot's routing index: `rd` token `R<slot>:<hex>`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DispatchRead {
    /// Slot the read belongs to (`0..COUNT`).
    pub slot: u8,
    /// The byte as the dispatch site saw it, bit 7 included.
    pub byte: u8,
    /// Position on the shared `@n` line.
    pub ordinal: u64,
}

/// One write to a slot's routing-index byte: `rw` token
/// `I<slot>:ph$<site>:<pre>><post>`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct IndexWrite {
    /// Slot whose index byte was written.
    pub slot: u8,
    /// The forensic line's site label, e.g. `ph$0a02a`. It stays a string and is
    /// never decoded here: a machine address in this crate is a citation used to
    /// key a published count, not a domain input.
    pub site: String,
    /// Byte before the write.
    pub prior: u8,
    /// Byte after the write.
    pub post: u8,
    /// Position on the shared `@n` line.
    pub ordinal: u64,
}

/// One frame bucket of the routing-index channels.
///
/// A bucket is not an execution unit (see [`FlowKernel::frame`]): a write that
/// belongs to the same logical tick can sit in the neighbouring bucket, so any
/// ordering a consumer takes from this struct is *within the bucket*, and the
/// audit layer says so wherever it relies on it.
#[derive(Clone, Debug)]
pub struct IndexRow {
    /// Frame bucket.
    pub frame: u64,
    /// `rt`: the byte per slot as the frame ended.
    pub frame_end: [u8; crate::EntityTable::COUNT],
    /// The bucket's `rd` reads, ascending by ordinal.
    pub reads: Vec<DispatchRead>,
    /// The bucket's `rw` writes, ascending by ordinal.
    pub writes: Vec<IndexWrite>,
}

/// The routing-index channels of one golden.
#[derive(Clone, Debug, Default)]
pub struct IndexChannel {
    /// Every frame bucket that carries a record, in file order.
    pub rows: Vec<IndexRow>,
}

/// Slots are named by a single decimal digit in every one of these tokens.
///
/// The bound at [`crate::EntityTable::COUNT`] is a decision, not a type
/// accident, and it is licensed per channel rather than once for the file. These
/// three tokens (`rd` / `rw` / `we`) name the seven indexed bytes of the two
/// families, and on those families the bound has a witness: P5b74 §4 measures the
/// routing-index family's writer slot domain inside `0..=6` on all four bands with
/// the family's prehistory reading zero, and P5b72 §口径 finds no same-slot writer
/// of the distance family past slot 6 either — the over-wide indices it counts are
/// *kernel-entry* indices, not writers.
///
/// The kernel channel deliberately does not use this function: `MotionEvent::parse`
/// reads its slot with a bound-free closure, because that is the one index domain
/// measured wider than the table (P5b72's slots 7/12/56, 20 of them on band 0
/// itself). So the two sides fail differently on a wider golden on purpose: an
/// over-wide kernel slot is reported ([`crate::golden_audit::KernelReadReport`]),
/// while an over-wide byte of these two families stops the reader here. Do not
/// unify them, and do not read the bound here as a claim about the kernel.
fn event_slot(head: &str, token: &str) -> Result<u8, String> {
    let slot = head[1..]
        .parse::<u8>()
        .map_err(|_| format!("event token {token:?} names no slot"))?;
    if slot >= crate::EntityTable::COUNT as u8 {
        return Err(format!("event token {token:?} names slot {slot}"));
    }
    Ok(slot)
}

/// Two hex digits into a byte.
fn hex_byte(text: &str, token: &str) -> Result<u8, String> {
    u8::from_str_radix(text, 16).map_err(|_| format!("event token {token:?} carries no hex byte"))
}

/// Parse one `rd` token after the `@n` has been split off.
fn parse_dispatch_read(payload: &str, ordinal: u64) -> Result<DispatchRead, String> {
    let bad = || format!("unparsable rd token {payload:?}");
    let mut fields = payload.split(':');
    let head = fields.next().ok_or_else(bad)?;
    if !head.starts_with('R') {
        return Err(bad());
    }
    let slot = event_slot(head, payload)?;
    let byte = hex_byte(fields.next().ok_or_else(bad)?, payload)?;
    if fields.next().is_some() {
        return Err(bad());
    }
    Ok(DispatchRead {
        slot,
        byte,
        ordinal,
    })
}

/// Parse one `rw` token after the `@n` has been split off.
fn parse_index_write(payload: &str, ordinal: u64) -> Result<IndexWrite, String> {
    let bad = || format!("unparsable rw token {payload:?}");
    let mut fields = payload.split(':');
    let head = fields.next().ok_or_else(bad)?;
    if !head.starts_with('I') {
        return Err(bad());
    }
    let slot = event_slot(head, payload)?;
    let site = fields.next().ok_or_else(bad)?;
    if !site.starts_with("ph$") {
        return Err(bad());
    }
    let edges = fields.next().ok_or_else(bad)?;
    if fields.next().is_some() {
        return Err(bad());
    }
    let (prior, post) = edges.split_once('>').ok_or_else(bad)?;
    Ok(IndexWrite {
        slot,
        site: site.to_string(),
        prior: hex_byte(prior, payload)?,
        post: hex_byte(post, payload)?,
        ordinal,
    })
}

/// Read the routing-index channels of a v6 golden.
///
/// A malformed token is a corrupt golden and panics, the same way
/// [`read_flow_trace`] treats one: skipping evidence quietly is the worse failure.
pub fn read_index_channel<P: AsRef<Path>>(path: P) -> IndexChannel {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path).expect("v6 flow golden present");
    let mut rows = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let v: serde_json::Value = serde_json::from_str(line).expect("valid json line");
        let frame = v["f"].as_u64().expect("v6 row carries f");
        let raw_rt = v
            .get("rt")
            .and_then(|s| s.as_str())
            .unwrap_or_else(|| panic!("{}: v6 row carries no rt", path.display()));
        if raw_rt.len() != crate::EntityTable::COUNT * 2 {
            panic!(
                "{}: frame {frame} rt is {} hex digits, not {}",
                path.display(),
                raw_rt.len(),
                crate::EntityTable::COUNT * 2
            );
        }
        let mut frame_end = [0u8; crate::EntityTable::COUNT];
        for (slot, byte) in frame_end.iter_mut().enumerate() {
            *byte = hex_byte(&raw_rt[slot * 2..slot * 2 + 2], raw_rt)
                .unwrap_or_else(|e| panic!("{}: frame {frame}: {e}", path.display()));
        }
        let mut reads = Vec::new();
        for token in v["rd"]
            .as_str()
            .unwrap_or_else(|| panic!("{}: v6 row carries no rd", path.display()))
            .split(';')
            .filter(|t| !t.is_empty())
        {
            let (payload, ordinal) =
                split_ordinal(token).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            reads.push(
                parse_dispatch_read(payload, ordinal)
                    .unwrap_or_else(|e| panic!("{}: frame {frame}: {e}", path.display())),
            );
        }
        let mut writes = Vec::new();
        for token in v["rw"]
            .as_str()
            .unwrap_or_else(|| panic!("{}: v6 row carries no rw", path.display()))
            .split(';')
            .filter(|t| !t.is_empty())
        {
            let (payload, ordinal) =
                split_ordinal(token).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            writes.push(
                parse_index_write(payload, ordinal)
                    .unwrap_or_else(|e| panic!("{}: frame {frame}: {e}", path.display())),
            );
        }
        reads.sort_by_key(|r| r.ordinal);
        writes.sort_by_key(|w| w.ordinal);
        rows.push(IndexRow {
            frame,
            frame_end,
            reads,
            writes,
        });
    }
    IndexChannel { rows }
}

// ---------------------------------------------------------------------------
// dd2-trace/v6, third view: the load-write channel typed (`we`)
// ---------------------------------------------------------------------------
//
// The same file again, opened for a second measurement purpose: what value the
// motion kernel is entitled to read. The `we` key carries one bus write to the
// distance parameter per token — the writing station, the byte before, the byte
// after — so the parameter can be treated the way the machine treats it: a cell
// whose content is the last write's result. That is a *different* instrument
// from the frame-end `dist` snapshot `tests/param_identity.rs` pairs kernel
// events against, and the two must not be confused (P5b53's own caution: the
// window's 869 in-frame writes compress into 166 frame-end-visible changes).
//
// As with the index keys, opening these payloads retires nothing. Requirement
// A-6 asks for load writes as events *so that a residency rule can be diffed
// against them*; reading them into a struct decides no rule, and
// [`crate::golden_audit::PARAM_REQUIREMENTS`] still says `None` for a reason
// stated in `golden_audit`'s P5c29 block.

/// One write to a slot's distance parameter: `we` token
/// `W<slot>:ph$<site>:<pre>><post>`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct LoadWrite {
    /// Frame bucket the write was recorded in — **not** an execution instant
    /// (see [`FlowKernel::frame`]).
    pub frame: u64,
    /// Slot whose parameter byte was written (`0..COUNT`).
    pub slot: u8,
    /// The forensic line's site label, e.g. `ph$08204`. A machine address used
    /// to key a published count, never a domain input.
    pub site: String,
    /// Byte before the write.
    pub prior: u8,
    /// Byte after the write — the value the cell holds from here on.
    pub post: u8,
    /// Position on the shared `@n` line.
    pub ordinal: u64,
}

/// Parse one `we` token after the `@n` has been split off.
fn parse_load_write(payload: &str, frame: u64, ordinal: u64) -> Result<LoadWrite, String> {
    let bad = || format!("unparsable we token {payload:?}");
    let mut fields = payload.split(':');
    let head = fields.next().ok_or_else(bad)?;
    if !head.starts_with('W') {
        return Err(bad());
    }
    let slot = event_slot(head, payload)?;
    let site = fields.next().ok_or_else(bad)?;
    if !site.starts_with("ph$") {
        return Err(bad());
    }
    let edges = fields.next().ok_or_else(bad)?;
    if fields.next().is_some() {
        return Err(bad());
    }
    let (prior, post) = edges.split_once('>').ok_or_else(bad)?;
    Ok(LoadWrite {
        frame,
        slot,
        site: site.to_string(),
        prior: hex_byte(prior, payload)?,
        post: hex_byte(post, payload)?,
        ordinal,
    })
}

/// Every `we` write of a v6 golden, ascending by ordinal.
///
/// A malformed token is a corrupt golden and panics, as in the other two views.
pub fn read_load_writes<P: AsRef<Path>>(path: P) -> Vec<LoadWrite> {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path).expect("v6 flow golden present");
    let mut writes = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let v: serde_json::Value = serde_json::from_str(line).expect("valid json line");
        let frame = v["f"].as_u64().expect("v6 row carries f");
        let stream = v
            .get("we")
            .and_then(|s| s.as_str())
            .unwrap_or_else(|| panic!("{}: v6 row carries no we", path.display()));
        for token in stream.split(';').filter(|t| !t.is_empty()) {
            let (payload, ordinal) =
                split_ordinal(token).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            writes.push(
                parse_load_write(payload, frame, ordinal)
                    .unwrap_or_else(|e| panic!("{}: frame {frame}: {e}", path.display())),
            );
        }
    }
    writes.sort_by_key(|w| w.ordinal);
    writes
}
