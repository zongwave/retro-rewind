//! Reader for `dd2-trace/v1` golden files (JSON Lines, see specs/gamediff).

use crate::domain::{EntityTable, SceneMode, Slot, SlotState, WorldPos};
use std::path::Path;

/// One sampled frame. Hex strings are little-endian byte runs.
#[derive(Clone, Copy, Debug)]
pub struct TraceRow {
    pub frame: u64,
    pub mode: SceneMode,
    pub entities: EntityTable,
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
            TraceRow {
                frame: v["f"].as_u64().unwrap(),
                mode: SceneMode(v["mode"].as_u64().unwrap() as u8),
                entities: EntityTable { slots },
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
