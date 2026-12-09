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

/// Locate the v2 golden (env override `DD2_TRACE_V2`, else repo-relative).
pub fn default_trace_v2_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_TRACE_V2") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/trace_play1_v2.jsonl")
}
