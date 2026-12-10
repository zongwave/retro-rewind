//! Reader for the `dd2-gate-grid/v1` golden and its live sibling
//! `dd2-gate-live/v1`.
//!
//! Same instrument as [`crate::state_pred_grid`] (a reference 6502 machine
//! running the original routine point by point over a declared domain), applied
//! to a routine whose input domain is *wider still*: one leg reads
//! `(A16, B16, threshold⁺, threshold⁻)` = 2^32 combinations, and the routine
//! reads six legs' worth of them plus an enable byte. Nobody enumerates that, so
//! the producer proves a stack of narrower propositions instead
//! (`workshop/tools/gate_grid.js`, gates G1…G10):
//!
//! 1. **collapse onto δ** (G1a/G3a): over *all* 65,536 values of δ with the
//!    widest threshold, and again over eight operand bases, the verdict is the
//!    three-way law of [`crate::gate::verdict`];
//! 2. **sign symmetry** (G3b): the positive-band curve equals the negative-band
//!    curve with the thresholds swapped, i.e. the machine really compares the
//!    two's complement;
//! 3. **full near-band cross product** (G1b): the 511 δ values that can possibly
//!    pass, times *all* 256 threshold values, per leg — a complete crossing
//!    inside the only band where the answer varies;
//! 4. **threshold irrelevance with a reason** (G1d/G4): the far band lands on a
//!    station that never reads a threshold, and the irrelevant threshold cell
//!    (for segment 0's first leg: the two dead `$1B` stores `$0A`/`$10`) sweeps
//!    all 256 values without moving a verdict;
//! 5. **composition** (G6…G8): `$04` low three bits × 64 hit patterns × two miss
//!    kinds = 1,024 shapes for the `$05` bitmap, the carry and the exit, plus
//!    the write-back direction over all 64 `$19`/`$1A` index pairs × 3 segments;
//! 6. **live cross-check** (G10): real calls captured on the authentic layer,
//!    replayed from their entry zero-page record.
//!
//! So the claim is "total in δ × total in the relevant threshold × sampled
//! composition", never "2^32 enumerated". Everything this reader hands back is
//! machine data; [`crate::gate`] is what it gets diffed against.
//!
//! What this channel cannot prove: *when* `$B210` runs, and which *entity* the
//! two rows compared by each leg actually are. The operand writer itself is
//! closed elsewhere (P5b36: the last writer of all 24 record cells at
//! comparison time is `record8`, A side fresh in the current iteration, B side
//! stale by 1-5); this reader neither re-proves that nor leans on it. The
//! arrival condition of the `$04` enable bits is likewise closed by P5b35 and
//! is treated here as pure input. Nothing in this module may be quoted as a
//! game rule.
use crate::gate::{
    self, Code, Leg, Stations, ENTRY, EXIT_ALLOW, EXIT_BLOCK, INPUT_BYTES, LEGS, NEGATE_SUB,
    SEG_BITS,
};
use std::path::Path;

/// Header of the grid golden: identity of the routine, the alphabet, and the
/// producer's own tallies.
#[derive(Clone, Debug)]
pub struct Head {
    pub contract: String,
    pub rom_md5: String,
    pub entry: u16,
    pub span_lo: u16,
    pub span_hi: u16,
    pub negate_sub: u16,
    pub exit_allow: u16,
    pub exit_block: u16,
    /// Code alphabet, index = the numeric code packed into the tables.
    pub code_names: Vec<String>,
    /// The threshold value every certifying context was pinned to.
    pub pass_threshold: u8,
    /// `$05` bit per segment.
    pub seg_bits: Vec<u8>,
    /// Polarity as the golden states it.
    pub polarity: String,
    /// Whether the producer ran in sampling mode. A sampled golden must never
    /// be mistaken for the full one, so every test reads this flag.
    pub sampled: bool,
    pub legs: Vec<LegSpec>,
    /// The golden's own statement about segment 0's first leg.
    pub threshold_rule: String,
    pub step_classes: usize,
    pub executed: usize,
    pub gates_pass: usize,
    pub gates_fail: usize,
}

/// One leg as the golden's header describes it.
#[derive(Clone, Debug)]
pub struct LegSpec {
    pub id: String,
    pub seg: usize,
    pub a: u8,
    pub b: u8,
    pub thr_pos: u8,
    pub thr_neg: u8,
    pub dead: Vec<u8>,
    pub stations: Stations,
}

impl LegSpec {
    /// Divergences between this spec and one of the crate's [`Leg`] constants.
    fn divergences(&self, want: &Leg) -> Vec<String> {
        let mut bad = Vec::new();
        if self.id != want.id {
            bad.push(format!("leg id {} != crate {}", self.id, want.id));
        }
        if self.seg != want.seg {
            bad.push(format!(
                "{} seg {} != crate {}",
                self.id, self.seg, want.seg
            ));
        }
        for (what, got, exp) in [
            ("A", u16::from(self.a), u16::from(want.a)),
            ("B", u16::from(self.b), u16::from(want.b)),
            ("thr+", u16::from(self.thr_pos), u16::from(want.thr_pos)),
            ("thr-", u16::from(self.thr_neg), u16::from(want.thr_neg)),
        ] {
            if got != exp {
                bad.push(format!("{} {what} ${got:02x} != crate ${exp:02x}", self.id));
            }
        }
        for (what, got, exp) in [
            ("sign", self.stations.sign, want.stations.sign),
            ("high", self.stations.high, want.stations.high),
            ("thr", self.stations.threshold, want.stations.threshold),
            ("pass", self.stations.pass, want.stations.pass),
            ("bit", self.stations.bit, want.stations.bit),
        ] {
            if got != exp {
                bad.push(format!(
                    "{} station {what} ${got:04x} != crate ${exp:04x}",
                    self.id
                ));
            }
        }
        let dead: Vec<u8> = self.dead.clone();
        if dead != want.dead {
            bad.push(format!(
                "{} dead-write cells {:?} != crate {:?}",
                self.id, dead, want.dead
            ));
        }
        bad
    }
}

/// The `col255` table: every δ, widest threshold, one leg at a time.
#[derive(Clone, Debug)]
pub struct Col255 {
    pub leg: String,
    pub points: usize,
    /// One 2-bit code per δ, indexed by δ itself.
    pub codes: Vec<u8>,
}

/// The `far` re-runs: a threshold column re-executed over the far band.
#[derive(Clone, Debug)]
pub struct FarColumn {
    pub threshold: u8,
    pub diff: usize,
}

/// An irrelevant-cell independence sweep recorded inside a `near` record.
#[derive(Clone, Debug)]
pub struct IndSweep {
    pub role: String,
    pub cell: u8,
    pub diff: usize,
    pub points: usize,
}

/// A δ-collapse re-run (one operand base).
#[derive(Clone, Debug)]
pub struct CollSweep {
    pub base: u16,
    pub diff: usize,
    pub points: usize,
}

/// The `near` table: the 511 passable δ values × all 256 thresholds, per leg.
#[derive(Clone, Debug)]
pub struct Near {
    pub leg: String,
    /// Rows, i.e. δ values.
    pub rows: usize,
    /// Hex characters per row of the packed code run (contract cross-check).
    pub row_hex: usize,
    pub d: Vec<u16>,
    pub mag: Vec<u16>,
    pub neg: Vec<bool>,
    /// `rows × 256` codes, row-major, threshold ascending inside a row.
    pub codes: Vec<u8>,
    pub far: Vec<FarColumn>,
    pub ind: Vec<IndSweep>,
    pub coll: Vec<CollSweep>,
}

/// One synthesized composition shape (G6/G7).
#[derive(Clone, Debug)]
pub struct CompCase {
    pub gate: u8,
    pub pattern: u8,
    pub kind: String,
    /// Which legs were injected as passing, in machine order.
    pub hit: [bool; 6],
    /// `$05` as the machine left it.
    pub bits: u8,
    /// Return carry as the machine left it (`1` = blocked).
    pub carry: u8,
    /// The producer's compositional prediction for `$05`.
    pub want: u8,
    /// Which `RTS` the machine left through.
    pub exit: String,
    pub write_violations: usize,
    pub steps: u32,
    /// The zero-page record the call was made on.
    pub zp: Vec<u8>,
}

/// One write-back direction/index case (G8).
#[derive(Clone, Debug)]
pub struct WbdCase {
    pub seg: usize,
    pub s19: u8,
    pub s1a: u8,
    /// `[$03EE + x]` as the machine left it (the copied value).
    pub ee: u8,
    /// `[$03E0 + x]` as the machine left it (the index byte).
    pub e0: u8,
    pub reversed: bool,
    pub bits: u8,
    pub carry: u8,
    pub zp: Vec<u8>,
    /// The `$03C1..$03C8` window the value is copied from.
    pub window: [u8; 8],
}

/// A live record as summarized inside the *grid* golden (counts, plus the
/// producer's conflict tally, but no zero-page record).
#[derive(Clone, Debug)]
pub struct LiveSummaryRecord {
    pub key: String,
    pub bits: u8,
    pub carry: u8,
    pub js_bits: u8,
    pub js_carry: u8,
    pub negate_events: usize,
    pub calls: usize,
    pub conflict: usize,
}

/// Per-tape tallies from the live pass.
#[derive(Clone, Debug)]
pub struct TapeCount {
    pub name: String,
    pub calls: usize,
    pub mismatch: usize,
    pub mismatch_int: usize,
    pub ab_mismatch: usize,
    pub ab_mismatch_int: usize,
    pub int_window: usize,
    pub ab_events: usize,
    pub segment_hits: [usize; 3],
}

/// The live summary embedded in the grid golden.
#[derive(Clone, Debug, Default)]
pub struct LiveSummary {
    pub records: Vec<LiveSummaryRecord>,
    pub tapes: Vec<TapeCount>,
}

/// The grid golden.
#[derive(Clone, Debug)]
pub struct GateGrid {
    pub head: Head,
    pub col255: Vec<Col255>,
    pub near: Vec<Near>,
    pub comp: Vec<CompCase>,
    pub wbd: Vec<WbdCase>,
    pub live: LiveSummary,
}

/// The δ value the `col255` tables were produced with the widest threshold.
pub const WIDEST_THRESHOLD: u8 = 0xff;

impl GateGrid {
    /// Leg specs vs the crate's constants, in both directions: same count, same
    /// order, same cells, same stations.
    pub fn leg_table_divergences(&self) -> Vec<String> {
        let mut bad = Vec::new();
        if self.head.legs.len() != LEGS.len() {
            bad.push(format!(
                "golden lists {} legs, crate lists {}",
                self.head.legs.len(),
                LEGS.len()
            ));
            return bad;
        }
        for (spec, want) in self.head.legs.iter().zip(LEGS.iter()) {
            bad.extend(spec.divergences(want));
        }
        for (what, got, exp) in [
            ("entry", self.head.entry, ENTRY),
            ("negate subroutine", self.head.negate_sub, NEGATE_SUB),
            ("allow exit", self.head.exit_allow, EXIT_ALLOW),
            ("block exit", self.head.exit_block, EXIT_BLOCK),
        ] {
            if got != exp {
                bad.push(format!("golden {what} ${got:04x} != crate ${exp:04x}"));
            }
        }
        if self.head.seg_bits != SEG_BITS {
            bad.push("golden segment bit map differs from the crate's".to_owned());
        }
        if self.head.span_lo > ENTRY || self.head.span_hi < EXIT_BLOCK {
            bad.push("the recorded span does not cover the routine".to_owned());
        }
        bad
    }

    /// The alphabet: names in numeric order, so a code read from a table means
    /// the same thing here as on the producer side.
    pub fn alphabet_ok(&self) -> bool {
        self.head.code_names
            == vec![
                "hit".to_owned(),
                "missHi".to_owned(),
                "missThr".to_owned(),
                "none".to_owned(),
            ]
    }

    /// Re-run [`gate::verdict`] over every recorded δ at the widest threshold.
    pub fn col255_divergences(&self) -> Vec<String> {
        let mut bad = Vec::new();
        for (i, t) in self.col255.iter().enumerate() {
            if t.leg != LEGS[i].id {
                bad.push(format!(
                    "col255 #{i} is leg {}, expected {}",
                    t.leg, LEGS[i].id
                ));
            }
            if t.points != t.codes.len() || t.points != 1 << 16 {
                bad.push(format!(
                    "col255 {} covers {} points, expected {}",
                    t.leg,
                    t.points,
                    1 << 16
                ));
            }
            for (d, &raw) in t.codes.iter().enumerate() {
                let want = gate::verdict(d as u16, WIDEST_THRESHOLD);
                match Code::from_code(raw) {
                    None => bad.push(format!("{} d={d:04x} unknown code {raw}", t.leg)),
                    Some(got) => {
                        if got != want {
                            bad.push(format!(
                                "{} d={d:04x} machine {got:?} model {want:?}",
                                t.leg
                            ));
                        }
                        if got == Code::NotExecuted {
                            bad.push(format!("{} d={d:04x} leg never executed", t.leg));
                        }
                    }
                }
            }
        }
        bad
    }

    /// Code census over the whole `col255` domain (six legs × 65,536 δ).
    pub fn col255_census(&self) -> [usize; 4] {
        let mut c = [0usize; 4];
        for t in &self.col255 {
            for &raw in &t.codes {
                c[usize::from(raw) % 4] += 1;
            }
        }
        c
    }

    /// The full near-band cross product, plus the two cross-table agreements
    /// that catch a mis-indexed reader: the near row's mag/sign fields against
    /// the recorded δ, and its `$ff` column against the `col255` table.
    pub fn near_divergences(&self) -> Vec<String> {
        let mut bad = Vec::new();
        for (i, n) in self.near.iter().enumerate() {
            if n.leg != LEGS[i].id {
                bad.push(format!(
                    "near #{i} is leg {}, expected {}",
                    n.leg, LEGS[i].id
                ));
            }
            if n.rows != n.d.len() || n.rows != n.mag.len() || n.rows != n.neg.len() {
                bad.push(format!("near {} row metadata is ragged", n.leg));
                continue;
            }
            if n.codes.len() != n.rows * 256 {
                bad.push(format!(
                    "near {} holds {} codes, expected {}",
                    n.leg,
                    n.codes.len(),
                    n.rows * 256
                ));
                continue;
            }
            if n.row_hex != 128 {
                bad.push(format!("near {} row width {}", n.leg, n.row_hex));
            }
            for (row, &d) in n.d.iter().enumerate() {
                if gate::magnitude(d) != n.mag[row] {
                    bad.push(format!(
                        "{} d={d:04x} recorded mag {} != magnitude() {}",
                        n.leg,
                        n.mag[row],
                        gate::magnitude(d)
                    ));
                }
                if (d & 0x8000 != 0) != n.neg[row] {
                    bad.push(format!("{} d={d:04x} sign band disagrees", n.leg));
                }
                if gate::magnitude(d) > 255 {
                    bad.push(format!("{} d={d:04x} is not a near-band δ", n.leg));
                }
                for t in 0..256usize {
                    let raw = n.codes[row * 256 + t];
                    let want = gate::verdict(d, t as u8);
                    match Code::from_code(raw) {
                        None => bad.push(format!("{} d={d:04x} thr={t} unknown code", n.leg)),
                        Some(got) => {
                            if got != want {
                                bad.push(format!(
                                    "{} d={d:04x} thr={t} machine {got:?} model {want:?}",
                                    n.leg
                                ));
                            }
                            if got == Code::NotExecuted {
                                bad.push(format!("{} d={d:04x} thr={t} leg never executed", n.leg));
                            }
                        }
                    }
                }
                let widest = self.col255[i].codes[usize::from(d)];
                if Code::from_code(widest) != Code::from_code(n.codes[row * 256 + 255]) {
                    bad.push(format!(
                        "{} d={d:04x} col255 and the near row's $ff column disagree",
                        n.leg
                    ));
                }
            }
        }
        bad
    }

    /// Points of the near-band cross product, and how many of them passed.
    pub fn near_counts(&self) -> (usize, usize) {
        let mut n = 0;
        let mut hits = 0;
        for t in &self.near {
            for &raw in &t.codes {
                n += 1;
                if raw == 0 {
                    hits += 1;
                }
            }
        }
        (n, hits)
    }

    /// Every δ that appears in the near band, per leg.
    pub fn near_band_width(&self) -> usize {
        self.near.iter().map(|n| n.rows).min().unwrap_or(0)
    }

    /// Far-band re-runs and irrelevant-cell sweeps: the producer's own
    /// difference counters must all read zero, and segment 0's first leg must be
    /// the one whose "irrelevant" cells are the dead `$1B` stores.
    pub fn independence_divergences(&self) -> Vec<String> {
        let mut bad = Vec::new();
        for (i, n) in self.near.iter().enumerate() {
            for f in &n.far {
                if f.diff != 0 {
                    bad.push(format!("{} far thr={} diff {}", n.leg, f.threshold, f.diff));
                }
            }
            for c in &n.coll {
                if c.diff != 0 {
                    bad.push(format!("{} base ${:04x} diff {}", n.leg, c.base, c.diff));
                }
            }
            for s in &n.ind {
                if s.diff != 0 {
                    bad.push(format!("{} sweep {} diff {}", n.leg, s.role, s.diff));
                }
                let dead_leg = LEGS[i].thr_pos == LEGS[i].thr_neg;
                let reads_dead = LEGS[i].dead.contains(&s.cell);
                if dead_leg != reads_dead || dead_leg != s.role.starts_with("dead") {
                    bad.push(format!(
                        "{} sweep {} does not belong to this leg's irrelevant cells",
                        n.leg, s.role
                    ));
                }
            }
            if n.far.is_empty() || n.ind.is_empty() || n.coll.is_empty() {
                bad.push(format!(
                    "{} lacks a far/independence/collapse re-run",
                    n.leg
                ));
            }
        }
        bad
    }

    /// The composition layer: replay each recorded zero-page record through
    /// [`gate::evaluate`] and compare against the machine, against the
    /// producer's compositional prediction, and against the injected hit
    /// pattern (leg by leg).
    pub fn comp_divergences(&self) -> Vec<String> {
        let mut bad = Vec::new();
        for (i, c) in self.comp.iter().enumerate() {
            if c.zp.len() != INPUT_BYTES {
                bad.push(format!("comp #{i} record is {} bytes", c.zp.len()));
                continue;
            }
            if c.write_violations != 0 {
                bad.push(format!("comp #{i} wrote outside the allowed face"));
            }
            if usize::from(c.gate) != usize::from(c.zp[0x04]) {
                bad.push(format!(
                    "comp #{i} gate ${:02x} != record $04 ${:02x}",
                    c.gate, c.zp[0x04]
                ));
            }
            let g = gate::evaluate(&c.zp);
            if g.bits != c.bits {
                bad.push(format!(
                    "comp #{i} model $05=${:02x} machine ${:02x}",
                    g.bits, c.bits
                ));
            }
            if g.blocked != (c.carry == 1) {
                bad.push(format!(
                    "comp #{i} model blocked={} machine carry={}",
                    g.blocked, c.carry
                ));
            }
            if c.bits != c.want {
                bad.push(format!(
                    "comp #{i} machine $05=${:02x} compositional prediction ${:02x}",
                    c.bits, c.want
                ));
            }
            let want_exit = if c.bits & 7 == 0 { "sec" } else { "clc" };
            if c.exit != want_exit {
                bad.push(format!(
                    "comp #{i} exited {} with $05=${:02x}",
                    c.exit, c.bits
                ));
            }
            let verdicts = gate::leg_verdicts(&c.zp);
            let miss = match c.kind.as_str() {
                "missHi" => Code::TooFarHigh,
                "missThr" => Code::TooFarThreshold,
                other => {
                    bad.push(format!("comp #{i} unknown miss kind {other}"));
                    continue;
                }
            };
            for (l, &hit) in c.hit.iter().enumerate() {
                let want = if hit { Code::Hit } else { miss };
                if verdicts[l] != want {
                    bad.push(format!(
                        "comp #{i} leg {} injected {} but the record says {:?}",
                        LEGS[l].id,
                        if hit { "hit" } else { "miss" },
                        verdicts[l]
                    ));
                }
            }
        }
        bad
    }

    /// How many synthesized shapes there are, and how many ended blocked.
    pub fn comp_counts(&self) -> (usize, usize) {
        (
            self.comp.len(),
            self.comp.iter().filter(|c| c.carry == 1).count(),
        )
    }

    /// The write-back layer: which slot index the segment writes and in which
    /// direction, recomputed from the record and the `$03C1` source window.
    pub fn write_back_divergences(&self) -> Vec<String> {
        let mut bad = Vec::new();
        for (i, w) in self.wbd.iter().enumerate() {
            if w.zp.len() != INPUT_BYTES {
                bad.push(format!("wbd #{i} record is {} bytes", w.zp.len()));
                continue;
            }
            if w.s19 != w.zp[0x19] || w.s1a != w.zp[0x1a] {
                bad.push(format!("wbd #{i} slot indices disagree with the record"));
            }
            let g = gate::evaluate(&w.zp);
            let seg_bit = SEG_BITS[w.seg];
            if g.bits != seg_bit || w.bits != seg_bit {
                bad.push(format!(
                    "wbd #{i} segment {} should be the only bit set: model ${:02x} machine ${:02x}",
                    w.seg, g.bits, w.bits
                ));
            }
            let (x, y) = if w.reversed {
                (w.zp[0x1a], w.zp[0x19])
            } else {
                (w.zp[0x19], w.zp[0x1a])
            };
            let want_ee = w.window[usize::from(y) % 8];
            if w.e0 != y {
                bad.push(format!("wbd #{i} index byte wrote {} expected {}", w.e0, y));
            }
            if w.ee != want_ee {
                bad.push(format!(
                    "wbd #{i} value byte wrote {} expected {} (from ${:02x})",
                    w.ee, want_ee, y
                ));
            }
            if usize::from(x) >= 8 {
                bad.push(format!("wbd #{i} writes slot {x}, outside the window"));
            }
        }
        bad
    }

    /// Segments whose write-back direction is the reversed one.
    pub fn reversed_segments(&self) -> Vec<usize> {
        let mut v: Vec<usize> = self
            .wbd
            .iter()
            .filter(|w| w.reversed)
            .map(|w| w.seg)
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    }
}

/// A distinct live input, with the zero-page record behind it.
#[derive(Clone, Debug)]
pub struct LiveRecord {
    pub key: String,
    pub zp: Vec<u8>,
    pub v04: u8,
    /// `$05` the caller observed (`[GB]`, i.e. the machine's answer).
    pub bits: u8,
    /// Carry the caller observed.
    pub carry: u8,
    /// The producer's own model replay, kept so the two can be told apart.
    pub js_bits: u8,
    pub js_carry: u8,
    pub negate_events: usize,
    pub s19: u8,
    pub s1a: u8,
    pub calls: usize,
    pub tape: String,
}

/// The live golden.
#[derive(Clone, Debug)]
pub struct GateLive {
    pub contract: String,
    pub sources: Vec<String>,
    pub polarity: String,
    pub calls: usize,
    pub distinct: usize,
    pub mismatch_non_int: usize,
    pub ab_mismatch_non_int: usize,
    pub records: Vec<LiveRecord>,
    pub tapes: Vec<TapeCount>,
}

impl GateLive {
    /// Replay every distinct live input through [`gate::evaluate`] and compare
    /// with what the machine returned, with the producer's replay, and with the
    /// `[AB]` negate count; then check the census against the grid's own live
    /// summary.
    pub fn divergences(&self, grid: &GateGrid) -> Vec<String> {
        let mut bad = Vec::new();
        let mut calls = 0usize;
        for r in &self.records {
            calls += r.calls;
            if r.zp.len() != INPUT_BYTES {
                bad.push(format!("live {} record is {} bytes", r.key, r.zp.len()));
                continue;
            }
            if r.v04 != r.zp[0x04] {
                bad.push(format!("live {} $04 disagrees with the record", r.key));
            }
            if r.s19 != r.zp[0x19] || r.s1a != r.zp[0x1a] {
                bad.push(format!(
                    "live {} slot indices disagree with the record",
                    r.key
                ));
            }
            let g = gate::evaluate(&r.zp);
            if g.bits != r.bits || usize::from(g.bits) != usize::from(r.js_bits) {
                bad.push(format!(
                    "live {} model $05=${:02x} machine ${:02x} js ${:02x}",
                    r.key, g.bits, r.bits, r.js_bits
                ));
            }
            if g.blocked != (r.carry == 1)
                || usize::from(g.blocked as u8) != usize::from(r.js_carry)
            {
                bad.push(format!(
                    "live {} model blocked={} machine carry={} js carry={}",
                    r.key, g.blocked, r.carry, r.js_carry
                ));
            }
            if usize::from(g.negative) != r.negate_events {
                bad.push(format!(
                    "live {} model negate legs {} machine [AB] events {}",
                    r.key, g.negative, r.negate_events
                ));
            }
        }
        if calls != self.calls {
            bad.push(format!(
                "deduplicated census {calls} != declared call count {}",
                self.calls
            ));
        }
        if self.records.len() != self.distinct {
            bad.push(format!(
                "{} records but {} declared distinct inputs",
                self.records.len(),
                self.distinct
            ));
        }
        if self.mismatch_non_int != 0 || self.ab_mismatch_non_int != 0 {
            bad.push("the live pass recorded verdict or negate mismatches".to_owned());
        }
        // Per-tape: only the *mismatch* counters are comparable. A record's
        // `tape` field names the tape where that input was first seen, so the
        // deduplicated set cannot reproduce the per-tape split (the same input
        // recurs across tapes); only the total is recomputable, checked above.
        for t in &self.tapes {
            if t.mismatch != 0 || t.ab_mismatch != 0 {
                bad.push(format!("tape {} recorded live mismatches", t.name));
            }
        }
        // Cross-file: the grid golden summarises the same pass, without records.
        let mut conflicts = 0usize;
        let mut summary_calls = 0usize;
        for s in &grid.live.records {
            summary_calls += s.calls;
            conflicts += s.conflict;
            let found = self.records.iter().find(|r| r.key == s.key);
            match found {
                None => bad.push(format!("grid summary key {} has no live record", s.key)),
                Some(r) => {
                    if r.bits != s.bits || r.carry != s.carry || r.calls != s.calls {
                        bad.push(format!(
                            "live record {} disagrees with the grid summary",
                            s.key
                        ));
                    }
                }
            }
        }
        if conflicts != 0 {
            bad.push(format!(
                "{conflicts} live inputs mapped to two different verdicts"
            ));
        }
        if summary_calls != calls {
            bad.push(format!(
                "grid summary census {summary_calls} != live census {calls}"
            ));
        }
        bad
    }

    /// Total live calls per tape.
    pub fn calls_by_tape(&self) -> Vec<(String, usize)> {
        self.tapes
            .iter()
            .map(|t| (t.name.clone(), t.calls))
            .collect()
    }

    /// How many distinct live inputs the machine blocked.
    pub fn blocked_distinct(&self) -> usize {
        self.records.iter().filter(|r| r.carry == 1).count()
    }
}

fn hex_n(s: &str, digits: usize, what: &str) -> u16 {
    assert_eq!(
        s.len(),
        digits,
        "{what} must be {digits} hex digits, got {s:?}"
    );
    u16::from_str_radix(s, 16).unwrap_or_else(|e| panic!("{what}: {e}"))
}

/// Read a number out of a record, where the label **is** the lookup path:
/// `"comp.g"` reads field `g` of the record handed in. The first version of
/// this reader passed the whole record for half of the fields and read a number
/// straight off it; making the label do the walking means such a call cannot
/// return a plausible value from the wrong object — it fails on the spot.
fn as_u64(v: &serde_json::Value, what: &str) -> u64 {
    let mut cur = v;
    if let Some((_, field)) = what.split_once('.') {
        cur = &cur[field];
    }
    cur.as_u64()
        .unwrap_or_else(|| panic!("{what} must be an integer, in {v}"))
}

fn unpack2(hex: &str, expected: usize, what: &str) -> Vec<u8> {
    let bytes = hex_bytes(hex, what);
    assert_eq!(
        bytes.len(),
        expected.div_ceil(4),
        "{what} packs {expected} 2-bit codes into {} bytes",
        bytes.len()
    );
    let mut out = Vec::with_capacity(expected);
    for i in 0..expected {
        out.push((bytes[i >> 2] >> ((3 - (i & 3)) * 2)) & 3);
    }
    out
}

fn hex_bytes(hex: &str, what: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0, "{what} must hold whole bytes");
    let b = hex.as_bytes();
    (0..b.len() / 2)
        .map(|i| {
            let t = std::str::from_utf8(&b[i * 2..i * 2 + 2]).expect("ascii hex");
            u8::from_str_radix(t, 16).unwrap_or_else(|e| panic!("{what}: {e}"))
        })
        .collect()
}

fn csv_u16(s: &str, what: &str) -> Vec<u16> {
    s.split(',').map(|t| hex_n(t, 4, what)).collect()
}

fn csv_usize(s: &str, what: &str) -> Vec<usize> {
    s.split(',')
        .map(|t| {
            t.trim()
                .parse::<usize>()
                .unwrap_or_else(|_| panic!("{what}: {t}"))
        })
        .collect()
}

fn read_head(v: &serde_json::Value) -> Head {
    let legs = v["legs"]
        .as_array()
        .expect("head.legs")
        .iter()
        .map(|l| LegSpec {
            id: l["id"].as_str().expect("leg id").to_owned(),
            seg: as_u64(l, "leg.seg") as usize,
            a: hex_n(l["A"].as_str().expect("leg.A"), 4, "leg.A") as u8,
            b: hex_n(l["B"].as_str().expect("leg.B"), 4, "leg.B") as u8,
            thr_pos: hex_n(l["tp"].as_str().expect("leg.tp"), 2, "leg.tp") as u8,
            thr_neg: hex_n(l["tn"].as_str().expect("leg.tn"), 2, "leg.tn") as u8,
            dead: l["dead"]
                .as_array()
                .expect("leg.dead")
                .iter()
                .map(|d| hex_n(d.as_str().expect("dead cell"), 2, "dead cell") as u8)
                .collect(),
            stations: Stations {
                sign: hex_n(l["st"]["sign"].as_str().expect("st.sign"), 4, "st.sign"),
                high: hex_n(l["st"]["hi"].as_str().expect("st.hi"), 4, "st.hi"),
                threshold: hex_n(l["st"]["thr"].as_str().expect("st.thr"), 4, "st.thr"),
                pass: hex_n(l["st"]["pass"].as_str().expect("st.pass"), 4, "st.pass"),
                bit: hex_n(l["st"]["bit"].as_str().expect("st.bit"), 4, "st.bit"),
            },
        })
        .collect();
    Head {
        contract: v["chan"].as_str().expect("head.chan").to_owned(),
        rom_md5: v["rom"].as_str().expect("head.rom").to_owned(),
        entry: hex_n(v["entry"].as_str().expect("head.entry"), 4, "head.entry"),
        span_lo: hex_n(v["span"][0].as_str().expect("span lo"), 4, "span lo"),
        span_hi: hex_n(v["span"][1].as_str().expect("span hi"), 4, "span hi"),
        negate_sub: hex_n(v["absSub"].as_str().expect("head.absSub"), 4, "absSub"),
        exit_allow: hex_n(
            v["exits"]["pass"].as_str().expect("exit pass"),
            4,
            "exit pass",
        ),
        exit_block: hex_n(v["exits"]["rej"].as_str().expect("exit rej"), 4, "exit rej"),
        code_names: v["codes"]
            .as_array()
            .expect("head.codes")
            .iter()
            .map(|c| c.as_str().expect("code name").to_owned())
            .collect(),
        pass_threshold: as_u64(v, "head.passThr") as u8,
        seg_bits: v["segBit"]
            .as_array()
            .expect("head.segBit")
            .iter()
            .map(|b| as_u64(b, "segbit element") as u8)
            .collect(),
        polarity: v["polarity"].as_str().expect("head.polarity").to_owned(),
        sampled: v["quick"].as_bool().unwrap_or(false),
        legs,
        threshold_rule: v["thrRule"].as_str().expect("head.thrRule").to_owned(),
        step_classes: v["stepsClass"].as_array().expect("head.stepsClass").len(),
        executed: as_u64(v, "head.exec") as usize,
        gates_pass: as_u64(&v["gates"], "gates.pass") as usize,
        gates_fail: as_u64(&v["gates"], "gates.fail") as usize,
    }
}

fn read_tape(t: &serde_json::Value) -> TapeCount {
    TapeCount {
        name: t["name"].as_str().expect("tape name").to_owned(),
        calls: as_u64(t, "tape.calls") as usize,
        mismatch: as_u64(t, "tape.mismatch") as usize,
        mismatch_int: as_u64(t, "tape.mismatchInt") as usize,
        ab_mismatch: as_u64(t, "tape.abMismatch") as usize,
        ab_mismatch_int: as_u64(t, "tape.abMismatchInt") as usize,
        int_window: as_u64(t, "tape.intWindow") as usize,
        ab_events: as_u64(t, "tape.abEvents") as usize,
        segment_hits: [
            as_u64(&t["hits"][0], "hitcount element") as usize,
            as_u64(&t["hits"][1], "hitcount element") as usize,
            as_u64(&t["hits"][2], "hitcount element") as usize,
        ],
    }
}

fn read_tapes(v: &serde_json::Value) -> Vec<TapeCount> {
    v.as_array()
        .expect("tape list")
        .iter()
        .map(read_tape)
        .collect()
}

/// Read the grid golden. Anything malformed is a corrupt golden: panic.
pub fn read_gate_grid<P: AsRef<Path>>(path: P) -> GateGrid {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("gate grid golden {} missing: {e}", path.display()));
    let mut head: Option<Head> = None;
    let mut col255 = Vec::new();
    let mut near = Vec::new();
    let mut comp: Vec<CompCase> = Vec::new();
    let mut wbd: Vec<WbdCase> = Vec::new();
    let mut live = LiveSummary::default();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let v: serde_json::Value = serde_json::from_str(line).expect("valid json line");
        match v["t"].as_str().expect("every line carries t") {
            "head" => {
                if head.is_some() {
                    panic!("two head lines");
                }
                head = Some(read_head(&v));
            }
            "col255" => {
                let leg = v["leg"].as_str().expect("col255.leg").to_owned();
                let points = as_u64(&v, "col255.n") as usize;
                let codes = unpack2(
                    v["codes"].as_str().expect("col255.codes"),
                    points,
                    &format!("{leg} col255 codes"),
                );
                col255.push(Col255 { leg, points, codes });
            }
            "near" => {
                let leg = v["leg"].as_str().expect("near.leg").to_owned();
                let rows = as_u64(&v, "near.n") as usize;
                let d = csv_u16(v["d"].as_str().expect("near.d"), "near.d");
                let mag = csv_usize(v["mag"].as_str().expect("near.mag"), "near.mag")
                    .into_iter()
                    .map(|m| m as u16)
                    .collect();
                let band = v["band"].as_str().expect("near.band");
                assert_eq!(band.len(), rows, "{leg} band run must be one char per row");
                let neg = band.bytes().map(|c| c == b'n').collect();
                let codes = unpack2(
                    v["codes"].as_str().expect("near.codes"),
                    rows * 256,
                    &format!("{leg} near codes"),
                );
                let far = v["far"]["x"]
                    .as_array()
                    .expect("near.far.x")
                    .iter()
                    .map(|f| FarColumn {
                        threshold: as_u64(f, "far.thr") as u8,
                        diff: as_u64(f, "far.diff") as usize,
                    })
                    .collect();
                let ind = v["ind"]
                    .as_array()
                    .expect("near.ind")
                    .iter()
                    .map(|s| IndSweep {
                        role: s["role"].as_str().expect("ind role").to_owned(),
                        cell: hex_n(s["cellAddr"].as_str().expect("ind cell"), 2, "ind cell") as u8,
                        diff: as_u64(s, "ind.diff") as usize,
                        points: as_u64(s, "ind.n") as usize,
                    })
                    .collect();
                let coll = v["coll"]
                    .as_array()
                    .expect("near.coll")
                    .iter()
                    .map(|s| CollSweep {
                        base: hex_n(
                            s["base"]
                                .as_str()
                                .expect("coll base")
                                .trim_start_matches('$'),
                            4,
                            "coll base",
                        ),
                        diff: as_u64(s, "coll.diff") as usize,
                        points: as_u64(s, "coll.n") as usize,
                    })
                    .collect();
                near.push(Near {
                    leg,
                    rows,
                    row_hex: as_u64(&v, "near.rowHex") as usize,
                    d,
                    mag,
                    neg,
                    codes,
                    far,
                    ind,
                    coll,
                });
            }
            "comp" => {
                for c in v["cases"].as_array().expect("comp.cases") {
                    let hit_str = c["h"].as_str().expect("comp.h");
                    let hit_bytes = hit_str.as_bytes();
                    assert_eq!(hit_bytes.len(), 6, "comp hit pattern lists six legs");
                    let mut hit = [false; 6];
                    for (i, b) in hit_bytes.iter().enumerate() {
                        hit[i] = match b {
                            b'0' => false,
                            b'1' => true,
                            _ => panic!("comp hit pattern must be binary"),
                        };
                    }
                    comp.push(CompCase {
                        gate: as_u64(c, "comp.g") as u8,
                        pattern: as_u64(c, "comp.p") as u8,
                        kind: c["k"].as_str().expect("comp.k").to_owned(),
                        hit,
                        bits: as_u64(c, "comp.v") as u8,
                        carry: as_u64(c, "comp.c") as u8,
                        want: as_u64(c, "comp.w") as u8,
                        exit: c["x"].as_str().expect("comp.x").to_owned(),
                        write_violations: as_u64(c, "comp.wv") as usize,
                        steps: as_u64(c, "comp.s") as u32,
                        zp: hex_bytes(c["zp"].as_str().expect("comp.zp"), "comp.zp"),
                    });
                }
            }
            "wbd" => {
                for w in v["cases"].as_array().expect("wbd.cases") {
                    let win = hex_bytes(w["c3c1"].as_str().expect("wbd.c3c1"), "wbd.c3c1");
                    assert_eq!(win.len(), 8, "the write-back source window is eight bytes");
                    wbd.push(WbdCase {
                        seg: as_u64(w, "wbd.seg") as usize,
                        s19: as_u64(w, "wbd.s19") as u8,
                        s1a: as_u64(w, "wbd.s1a") as u8,
                        ee: as_u64(w, "wbd.ee") as u8,
                        e0: as_u64(w, "wbd.e0") as u8,
                        reversed: as_u64(w, "wbd.rev") != 0,
                        bits: as_u64(w, "wbd.v") as u8,
                        carry: as_u64(w, "wbd.c") as u8,
                        zp: hex_bytes(w["zp"].as_str().expect("wbd.zp"), "wbd.zp"),
                        window: [
                            win[0], win[1], win[2], win[3], win[4], win[5], win[6], win[7],
                        ],
                    });
                }
            }
            "live" => {
                live.tapes = read_tapes(v.get("tapes").unwrap_or(&serde_json::Value::Null));
                live.records = v["records"]
                    .as_array()
                    .expect("live.records")
                    .iter()
                    .map(|r| LiveSummaryRecord {
                        key: r["k"].as_str().expect("live key").to_owned(),
                        bits: as_u64(r, "live.v05") as u8,
                        carry: as_u64(r, "live.c") as u8,
                        js_bits: as_u64(r, "live.mv") as u8,
                        js_carry: as_u64(r, "live.mc") as u8,
                        negate_events: as_u64(r, "live.ab") as usize,
                        calls: as_u64(r, "live.n") as usize,
                        conflict: as_u64(r, "live.conflict") as usize,
                    })
                    .collect();
            }
            other => panic!("unknown grid record {other}"),
        }
    }
    GateGrid {
        head: head.expect("a head line"),
        col255,
        near,
        comp,
        wbd,
        live,
    }
}

/// The live golden's head line, held apart until the records are in.
#[derive(Debug)]
struct LiveHead {
    contract: String,
    sources: Vec<String>,
    polarity: String,
    calls: usize,
    distinct: usize,
    mismatch: usize,
    ab_mismatch: usize,
}

/// Read the live golden. Anything malformed is a corrupt golden: panic.
pub fn read_gate_live<P: AsRef<Path>>(path: P) -> GateLive {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("gate live golden {} missing: {e}", path.display()));
    let mut head: Option<LiveHead> = None;
    let mut records = Vec::new();
    let mut tapes: Vec<TapeCount> = Vec::new();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let v: serde_json::Value = serde_json::from_str(line).expect("valid json line");
        match v["t"].as_str().expect("every line carries t") {
            "head" => {
                if head.is_some() {
                    panic!("two head lines");
                }
                head = Some(LiveHead {
                    contract: v["chan"].as_str().expect("live.chan").to_owned(),
                    sources: v["src"]
                        .as_array()
                        .expect("live.src")
                        .iter()
                        .map(|s| s.as_str().expect("source name").to_owned())
                        .collect(),
                    polarity: v["polarity"].as_str().expect("live.polarity").to_owned(),
                    calls: as_u64(&v, "live.calls") as usize,
                    distinct: as_u64(&v, "live.uniq") as usize,
                    mismatch: as_u64(&v, "live.mismatchNonInt") as usize,
                    ab_mismatch: as_u64(&v, "live.abMismatchNonInt") as usize,
                });
            }
            "u" => records.push(LiveRecord {
                key: v["k"].as_str().expect("u.k").to_owned(),
                zp: hex_bytes(v["zp"].as_str().expect("u.zp"), "u.zp"),
                v04: as_u64(&v, "u.v04") as u8,
                bits: as_u64(&v, "u.v05") as u8,
                carry: as_u64(&v, "u.c") as u8,
                js_bits: as_u64(&v, "u.mv") as u8,
                js_carry: as_u64(&v, "u.mc") as u8,
                negate_events: as_u64(&v, "u.ab") as usize,
                s19: as_u64(&v, "u.s19") as u8,
                s1a: as_u64(&v, "u.s1a") as u8,
                calls: as_u64(&v, "u.n") as usize,
                tape: v["tape"].as_str().expect("u.tape").to_owned(),
            }),
            "tape" => tapes.push(read_tape(&v)),
            other => panic!("unknown live record {other}"),
        }
    }
    let h = head.expect("a head line");
    GateLive {
        contract: h.contract,
        sources: h.sources,
        polarity: h.polarity,
        calls: h.calls,
        distinct: h.distinct,
        mismatch_non_int: h.mismatch,
        ab_mismatch_non_int: h.ab_mismatch,
        records,
        tapes,
    }
}

/// Locate the grid golden (env override `DD2_GATE_GRID`, else repo-relative).
pub fn default_gate_grid_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_GATE_GRID") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_gate_grid_v1.jsonl")
}

/// Locate the live golden (env override `DD2_GATE_LIVE`, else repo-relative).
pub fn default_gate_live_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DD2_GATE_LIVE") {
        return p.into();
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../js/games/doubledragon_js/workshop/tapes/dd2_gate_live_v1.jsonl")
}
