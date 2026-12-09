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
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MotionRow {
    /// θ = `$030F,x` per slot (polar angle fed to the motion kernel).
    pub ang: [u8; crate::EntityTable::COUNT],
    /// d = `$0316,x` per slot (polar distance; 0 makes the kernel return early).
    pub dist: [u8; crate::EntityTable::COUNT],
    /// Least-significant byte of each coordinate (`$A4,x` / `$9B,x`).
    pub xfrac: [u8; crate::EntityTable::COUNT],
    pub y3: [u8; crate::EntityTable::COUNT],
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
