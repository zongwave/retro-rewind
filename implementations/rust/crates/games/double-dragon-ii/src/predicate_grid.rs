//! Reader for the `dd2-predicate-grid/v1` golden and its live sibling
//! `dd2-predicate-live/v1`.
//!
//! Same method as [`crate::kernel_grid`], different routine: the producer
//! (`workshop/tools/predicate_grid.js`) executes `$B35A` on the plain 6502
//! interpreter — full ROM image, no compiled fast path, no idiom override — once
//! per input point, from an injected machine state, and records what the machine
//! itself wrote and which `RTS` it reached. The law behind [`crate::ring16`] is
//! therefore total over the domain rather than sampled.
//!
//! The domain is `δ = (Y − X) mod 2^16`, i.e. all 65,536 ring differences. The
//! operands themselves are 2^32 possibilities, and the golden is *not* what
//! proves that collapse: the producer proves it on the machine, in the same run,
//! with machine-vs-machine comparisons only (same δ under a different base table,
//! slot roles swapped, six different slot pairs, garbage zero page, entry flags).
//! This reader re-derives the operands from the header's base table so the model
//! can be re-diffed independently of the producer's bookkeeping.
//!
//! Trust chain: the CPU core is the one `_tests/_klaus6502.js` validates opcode by
//! opcode, and the same core produces the dd2-trace goldens. What this channel
//! can prove is the numeric law over every input pair plus the independence claims
//! above. What it cannot prove: when the routine is called, who loads `$0092`/
//! `$009B`, what "4" means in the game (P5b37: machine-level filter semantics),
//! or anything about behaviour in decimal mode (the golden declares a binary-mode
//! domain; the producer quantifies D=1 as out-of-domain instead of ignoring it).

use crate::ring16::{self, RingPredicate};
use std::path::Path;

/// Which of the routine's two return sites ran. Recorded per point by the
/// producer, so "carry out" is a *second* machine observation, independent of
/// the status bit — the reader cross-checks them without using the model.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Exit {
    /// `$B391` — `CLC` before `RTS`.
    Clc,
    /// `$B393` — `SEC` before `RTS`.
    Sec,
}

impl Exit {
    /// Exit identity as recorded in the golden (last digit of the exit address).
    const fn from_digit(c: u8) -> Option<Exit> {
        match c {
            b'1' => Some(Exit::Clc),
            b'3' => Some(Exit::Sec),
            _ => None,
        }
    }

    /// What the machine's carry says, as the model states it.
    pub const fn beyond(self) -> bool {
        match self {
            Exit::Clc => false,
            Exit::Sec => true,
        }
    }
}

/// The grid's header: how each point's two operands were chosen.
#[derive(Clone, Debug)]
pub struct Head {
    pub contract: String,
    pub routine: String,
    pub routine_name: String,
    /// The operand base per point: `X = bases[δ & 15]`, `Y = X + δ`.
    pub bases: Vec<u16>,
    pub rom_md5: String,
    /// Bytes the routine reads per slot, as the header declares them.
    pub operand_bytes: Vec<String>,
}

impl Head {
    /// `(Y operand, X operand)` the machine was entered with at `delta`.
    pub fn operands(&self, delta: u16) -> (u16, u16) {
        let base = self.bases[(delta as usize) % self.bases.len()];
        (base.wrapping_add(delta), base)
    }
}

/// The selector rule the reader implements. A golden saying something else is a
/// contract change and this reader refuses to guess.
const BASE_SEL: &str = "bases[delta&15]";

/// One row of the grid: 256 consecutive values of `δ`.
#[derive(Clone, Copy, Debug)]
pub struct GridRow {
    /// First `δ` of the row (`row_index * 256`).
    pub first_delta: u16,
    /// What the machine wrote to `$2A:$29`, per `δ`.
    pub abs: [u16; 256],
    /// Carry the machine returned with, per `δ`.
    pub beyond: [bool; 256],
    /// Which `RTS` the machine reached, per `δ`.
    pub exit: [Exit; 256],
}

/// The whole grid: header plus 256 rows × 256 points.
#[derive(Clone, Debug)]
pub struct PredicateGrid {
    pub head: Head,
    pub rows: Vec<GridRow>,
}

impl PredicateGrid {
    pub const POINTS: usize = 256 * 256;

    fn point(&self, delta: u16) -> (u16, bool, Exit) {
        let row = &self.rows[(delta >> 8) as usize];
        let k = (delta & 0xff) as usize;
        (row.abs[k], row.beyond[k], row.exit[k])
    }

    /// The machine's write-back for `δ`.
    pub fn abs(&self, delta: u16) -> u16 {
        self.point(delta).0
    }

    /// The machine's carry for `δ`.
    pub fn beyond(&self, delta: u16) -> bool {
        self.point(delta).1
    }

    /// The exit site the machine reached for `δ`.
    pub fn exit(&self, delta: u16) -> Exit {
        self.point(delta).2
    }

    /// `(Y, X)` operands the producer used for `δ`.
    pub fn operands(&self, delta: u16) -> (u16, u16) {
        self.head.operands(delta)
    }

    /// Points where [`crate::ring16`] disagrees with the machine, including the
    /// exit-site cross-check (which needs no model at all).
    pub fn model_divergences(&self) -> Vec<String> {
        let mut bad = Vec::new();
        for row in &self.rows {
            for k in 0..256 {
                let delta = row.first_delta.wrapping_add(k as u16);
                let (y, x) = self.operands(delta);
                let model = RingPredicate::evaluate(y, x);
                if model.abs != row.abs[k] {
                    bad.push(format!(
                        "δ={delta:04x} operands=({y:04x},{x:04x}) model={:04x} machine={:04x}",
                        model.abs, row.abs[k]
                    ));
                }
                if model.beyond != row.beyond[k] {
                    bad.push(format!(
                        "δ={delta:04x} model carry={} machine carry={}",
                        model.beyond, row.beyond[k]
                    ));
                }
            }
        }
        bad
    }

    /// Model-free self-consistency: the recorded exit site must agree with the
    /// recorded carry for every point. Two independent machine observations.
    pub fn exit_carry_mismatches(&self) -> usize {
        self.rows
            .iter()
            .flat_map(|row| (0..256).map(move |k| (row.beyond[k], row.exit[k])))
            .filter(|(carry, exit)| *carry != exit.beyond())
            .count()
    }

    /// Model-free symmetry of the machine data: `|δ| = |−δ|` on the ring.
    pub fn symmetry_violations(&self) -> usize {
        (0..Self::POINTS)
            .filter(|&i| {
                let d = i as u16;
                self.abs(d) != self.abs(d.wrapping_neg())
            })
            .count()
    }

    /// The `δ` values the machine answered with `CLC` (carry clear).
    pub fn within_threshold(&self) -> Vec<u16> {
        (0..Self::POINTS)
            .map(|i| i as u16)
            .filter(|&d| !self.beyond(d))
            .collect()
    }

    /// The threshold read *out of the golden*: the largest machine write-back
    /// answered `CLC` and the smallest answered `SEC`. Both must be small, and
    /// they pin the literal at `$B38D` without trusting this crate's constant.
    pub fn threshold_window(&self) -> (u16, u16) {
        let mut max_within: u16 = 0;
        let mut min_beyond: u16 = u16::MAX;
        for i in 0..Self::POINTS {
            let a = self.abs(i as u16);
            if self.beyond(i as u16) {
                min_beyond = min_beyond.min(a);
            } else {
                max_within = max_within.max(a);
            }
        }
        (max_within, min_beyond)
    }
}

/// One real call of the routine, as seen on the authentic layer
/// (`tools/pairloop.js`, compiled fast path + idiom layer, played tape).
#[derive(Clone, Copy, Debug)]
pub struct LiveRecord {
    pub frame: u64,
    /// Sweep lap the call happened in (the machine's own counter, not a frame).
    pub lap: u64,
    pub y_slot: u8,
    pub x_slot: u8,
    /// `[$0092, $009B]` read back for the `Y` slot.
    pub y: [u8; 2],
    /// Same pair for the `X` slot.
    pub x: [u8; 2],
    /// `δ` as recorded by the producer.
    pub delta: u16,
    /// `$2A:$29` as the machine left it.
    pub abs: u16,
    /// Carry at the hook point, i.e. the routine's return value.
    pub beyond: bool,
}

/// The live golden: header, records, and the per-tape counts the producer wrote.
#[derive(Clone, Debug)]
pub struct LiveGrid {
    pub contract: String,
    pub rom_md5: String,
    pub records: Vec<LiveRecord>,
    pub tapes: Vec<(String, usize)>,
}

impl LiveGrid {
    /// Points where the live band disagrees — with the grid, with the recorded
    /// `δ`, or with the model recomputed from the record's own operands.
    pub fn divergences(&self, grid: &PredicateGrid) -> Vec<String> {
        let mut bad = Vec::new();
        for r in &self.records {
            let y = ring16::u16_from_le(r.y);
            let x = ring16::u16_from_le(r.x);
            if ring16::ring_delta16(y, x) != r.delta {
                bad.push(format!(
                    "f{} slot({},{}) δ mismatch: operands ({y:04x},{x:04x}) recorded {:04x}",
                    r.frame, r.y_slot, r.x_slot, r.delta
                ));
            }
            if grid.abs(r.delta) != r.abs || grid.beyond(r.delta) != r.beyond {
                bad.push(format!(
                    "f{} δ={:04x} live=({:04x},{}) grid=({:04x},{})",
                    r.frame,
                    r.delta,
                    r.abs,
                    r.beyond,
                    grid.abs(r.delta),
                    grid.beyond(r.delta)
                ));
            }
            let model = RingPredicate::evaluate(y, x);
            if model.abs != r.abs || model.beyond != r.beyond {
                bad.push(format!(
                    "f{} δ={:04x} live=({:04x},{}) model=({:04x},{})",
                    r.frame, r.delta, r.abs, r.beyond, model.abs, model.beyond
                ));
            }
            if r.y_slot > 7 || r.x_slot > 7 {
                bad.push(format!("f{} slot ids out of range", r.frame));
            }
        }
        bad
    }

    /// Records per tape, as the records themselves distribute.
    pub fn count_by_tape(&self) -> usize {
        self.tapes.iter().map(|(_, n)| n).sum()
    }
}

fn hex_u32(s: &str) -> u32 {
    u32::from_str_radix(s, 16).expect("golden hex field")
}

/// Two hex digits, and only two — see the note on the same helper in
/// [`crate::kernel_grid`]: a decimal field read as hex silently changes value
/// instead of failing.
fn hex_byte(s: &str, what: &str) -> u8 {
    assert_eq!(
        s.len(),
        2,
        "{what} must be two hex digits in this golden, got {s:?}"
    );
    hex_u32(s) as u8
}

fn hex4(s: &str, what: &str) -> u16 {
    assert_eq!(
        s.len(),
        4,
        "{what} must be four hex digits in this golden, got {s:?}"
    );
    hex_u32(s) as u16
}

/// Read the grid golden. Anything malformed is a corrupt golden: panic.
pub fn read_predicate_grid<P: AsRef<Path>>(path: P) -> PredicateGrid {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("predicate grid golden {} missing: {e}", path.display()));
    let mut head: Option<Head> = None;
    let mut rows: Vec<GridRow> = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let v: serde_json::Value = serde_json::from_str(line).expect("valid json line");
        match v["t"].as_str().expect("every line carries t") {
            "head" => {
                assert_eq!(
                    v["baseSel"].as_str().expect("head.baseSel"),
                    BASE_SEL,
                    "golden changed the operand base selection"
                );
                let bases: Vec<u16> = v["bases"]
                    .as_array()
                    .expect("head.bases")
                    .iter()
                    .map(|n| hex4(n.as_str().expect("base value"), "head.bases[]"))
                    .collect();
                assert_eq!(bases.len(), 16, "base table is 16 patterns");
                let operand_bytes: Vec<String> = v["operands"]["bytes"]
                    .as_array()
                    .expect("head.operands.bytes")
                    .iter()
                    .map(|n| n.as_str().expect("operand byte").to_owned())
                    .collect();
                head = Some(Head {
                    contract: v["contract"].as_str().expect("head.contract").to_owned(),
                    routine: v["routine"].as_str().expect("head.routine").to_owned(),
                    routine_name: v["routineName"]
                        .as_str()
                        .expect("head.routineName")
                        .to_owned(),
                    bases,
                    rom_md5: v["romMd5"].as_str().expect("head.romMd5").to_owned(),
                    operand_bytes,
                });
            }
            "row" => {
                assert!(head.is_some(), "head line must come first");
                let r = v["r"].as_u64().expect("row.r") as usize;
                assert_eq!(r, rows.len(), "rows must arrive in order without gaps");
                let o = v["o"].as_str().expect("row.o");
                let c = v["c"].as_str().expect("row.c");
                let e = v["e"].as_str().expect("row.e");
                assert_eq!(o.len(), 256 * 4, "output run is 256 × 2 bytes");
                assert_eq!(c.len(), 256, "carry run is one digit per point");
                assert_eq!(e.len(), 256, "exit run is one digit per point");
                let ob = o.as_bytes();
                rows.push(GridRow {
                    first_delta: (r * 256) as u16,
                    abs: std::array::from_fn(|k| {
                        let hi = hex_byte(
                            std::str::from_utf8(&ob[k * 4..k * 4 + 2]).unwrap(),
                            "row.o hi",
                        );
                        let lo = hex_byte(
                            std::str::from_utf8(&ob[k * 4 + 2..k * 4 + 4]).unwrap(),
                            "row.o lo",
                        );
                        ((hi as u16) << 8) | lo as u16
                    }),
                    beyond: std::array::from_fn(|k| c.as_bytes()[k] == b'1'),
                    exit: std::array::from_fn(|k| {
                        Exit::from_digit(e.as_bytes()[k]).expect("exit digit is 1 or 3")
                    }),
                });
            }
            other => panic!("unknown golden record {other:?}"),
        }
    }
    let head = head.expect("golden carries a head line");
    assert_eq!(
        head.contract, "dd2-predicate-grid/v1",
        "unexpected contract"
    );
    assert_eq!(rows.len(), 256, "golden covers every δ");
    PredicateGrid { head, rows }
}

/// Read the live golden. Same policy: malformed input panics.
pub fn read_predicate_live<P: AsRef<Path>>(path: P) -> LiveGrid {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("predicate live golden {} missing: {e}", path.display()));
    let mut contract = String::new();
    let mut rom_md5 = String::new();
    let mut records: Vec<LiveRecord> = Vec::new();
    let mut tapes: Vec<(String, usize)> = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let v: serde_json::Value = serde_json::from_str(line).expect("valid json line");
        match v["t"].as_str().expect("every line carries t") {
            "head" => {
                contract = v["contract"].as_str().expect("head.contract").to_owned();
                rom_md5 = v["romMd5"].as_str().expect("head.romMd5").to_owned();
            }
            "c" => {
                let bytes = |key: &str| -> [u8; 2] {
                    let a = v[key].as_array().expect("operand pair");
                    assert_eq!(a.len(), 2, "operand pair is two bytes");
                    [
                        a[0].as_u64().expect("operand byte") as u8,
                        a[1].as_u64().expect("operand byte") as u8,
                    ]
                };
                records.push(LiveRecord {
                    frame: v["f"].as_u64().expect("c.f"),
                    lap: v["lap"].as_u64().expect("c.lap"),
                    y_slot: v["ys"].as_u64().expect("c.ys") as u8,
                    x_slot: v["xs"].as_u64().expect("c.xs") as u8,
                    y: bytes("y"),
                    x: bytes("x"),
                    delta: hex4(v["d"].as_str().expect("c.d"), "c.d"),
                    abs: hex4(v["o"].as_str().expect("c.o"), "c.o"),
                    beyond: v["c"].as_u64().expect("c.c") == 1,
                });
            }
            "tape" => tapes.push((
                v["name"].as_str().expect("tape.name").to_owned(),
                v["records"].as_u64().expect("tape.records") as usize,
            )),
            other => panic!("unknown live record {other:?}"),
        }
    }
    assert_eq!(
        contract, "dd2-predicate-live/v1",
        "unexpected live contract {contract}"
    );
    LiveGrid {
        contract,
        rom_md5,
        records,
        tapes,
    }
}

/// Locate the grid golden (env override `DD2_PREDICATE_GRID`, else repo-relative).
pub fn default_predicate_grid_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_PREDICATE_GRID") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_predicate_grid_v1.jsonl")
}

/// Locate the live golden (env override `DD2_PREDICATE_LIVE`, else repo-relative).
pub fn default_predicate_live_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_PREDICATE_LIVE") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_predicate_live_v1.jsonl")
}
