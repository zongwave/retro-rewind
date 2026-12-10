//! Machine-level distance gate: `obj_state_gate_b210` at `$B210` (span
//! `$B210..=$B35A`), the gate P5b34 read as "three segments of two signed
//! 16-bit comparisons each".
//!
//! **This module deliberately carries no `R-*` name.** What is proven here is a
//! *filter*, not a game rule: the boolean function the machine computes over a
//! handful of zero-page cells. Which writer owns those cells is settled by a
//! different channel, not by this one: P5b36 shows that at comparison time the
//! last writer of every operand cell is `record8`, with the A-side row loaded
//! inside the current inner-loop iteration (`[$1B] == $1A`) and the B-side row
//! loaded 1-5 iterations earlier (`[$1B] == $19`). That licenses one name and
//! one only — "the record of the row slot `$1A` lives in, versus the record of
//! the row slot `$19` lives in" — and *not* "player versus some enemy": which
//! entity each row is remains unproven (P5b38), and *when* `$B210` runs is
//! outside this channel as well. See §8.1 of
//! `workshop/evidence/p5c4_gate_grid.md`, which records exactly this erratum.
//! Per the P5b34 ruling ("准不准比" is machine-level filter semantics), none of
//! it may be rewritten as a gameplay rule, and nothing here reaches
//! `Game::tick()`.
//!
//! The shape, read byte by byte from the program image
//! (`workshop/tools/disph.js 0b210 0b35a`):
//!
//! ```text
//! $B210 LDA #$00 / STA $05          ; the verdict bitmap starts empty
//!         … three segments in a straight line …
//!         ; $04 bit0/bit1/bit2 enable segment 0/1/2; each segment holds TWO legs
//!         ; and needs BOTH to pass before it sets its bit in $05, and the legs
//!         ; short-circuit: the first leg to fail jumps to the next segment.
//!   leg   SEC/SBC family  → $29:$2A = A16 − B16
//!         BPL skip; negative → JSR $B344 (two's complement) and load the
//!                              *negative* threshold into $1B
//!         LDA $2A / BNE fail       ; magnitude high byte ≠ 0 → "too far"
//!                                    (this station never reads a threshold)
//!         LDA $29 / CMP threshold / BCS fail
//!                                    ; magnitude low byte ≥ threshold → "too far"
//! $B341 CLC / RTS   ; $05&7 ≠ 0 → at least one segment passed → ALLOW
//! $B343 SEC / RTS   ; $05&7 == 0 → every enabled segment failed  → BLOCK
//! ```
//!
//! So each leg's verdict depends on exactly two numbers: `δ = (A16 − B16) mod
//! 2^16` and the single threshold that δ's *sign* selects:
//!
//! ```text
//! mag    = if δ negative { (−δ) mod 2^16 } else { δ }
//! verdict = high(mag) != 0 → TooFarHigh
//!           low(mag) >= thr → TooFarThreshold
//!           otherwise        → inside
//! ```
//!
//! Two口径 facts worth pinning, both carried by the golden's header:
//!
//! * **Segment 0's first leg has one threshold cell for both signs.** `$B21C`
//!   and `$B232` both store into `$1C` (from `$0A` and `$10`), and that leg
//!   compares against `$1C` directly rather than through `$1B` — so those two
//!   stores are dead writes *inside this leg*. P5b34 found this statically;
//!   P5c4 proved it over the whole swept domain (gate G4 sweeps `$0A` and `$10`
//!   through all 256 values each and the verdict never moves).
//! * **Threshold independence has an observable reason.** The high-byte station
//!   fails without reading any threshold, which is why the far band (mag ≥ 256)
//!   is threshold-independent on the machine and not merely assumed to be.
use Code::*;

/// Where control left a leg. Mirrors the four station classes the producer
/// marks in the machine (and the golden's code alphabet).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Code {
    /// Both comparisons passed; the leg reached its first post-comparison
    /// instruction.
    Hit,
    /// Failed at the magnitude-high-byte station, which reads no threshold.
    TooFarHigh,
    /// Failed at the threshold comparison station.
    TooFarThreshold,
    /// The leg's station class was never visited — the earlier leg of the same
    /// segment short-circuited past it.
    NotExecuted,
}

impl Code {
    /// Decode the golden's alphabet (`head.codes` lists the names in this
    /// order, so the numeric codes are golden data, not a local convention).
    pub const fn from_code(c: u8) -> Option<Code> {
        match c {
            0 => Some(Hit),
            1 => Some(TooFarHigh),
            2 => Some(TooFarThreshold),
            3 => Some(NotExecuted),
            _ => None,
        }
    }
}

/// The four comparison stations one leg is built from, as recorded by the
/// producer's disassembly (program addresses, used only to cross-check the
/// golden's `legs` table against this crate's constants).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stations {
    /// `BPL` on the sign of δ.
    pub sign: u16,
    /// `BNE` on the magnitude high byte.
    pub high: u16,
    /// `BCS` against the threshold.
    pub threshold: u16,
    /// First instruction after both comparisons passed.
    pub pass: u16,
    /// Where the segment sets its `$05` bit (shared by the segment's two legs).
    pub bit: u16,
}

/// One comparison leg: two 16-bit zero-page operands, the two threshold cells,
/// and the stations the disassembly says it is made of.
#[derive(Clone, Copy, Debug)]
pub struct Leg {
    /// Producer's mnemonic id (`s0l0` = segment 0, leg 0).
    pub id: &'static str,
    /// Segment index, 0..3; `$04` bit `seg` enables it.
    pub seg: usize,
    /// Zero-page cell holding the low byte of operand A (high byte at `a + 1`).
    pub a: u8,
    /// Zero-page cell holding the low byte of operand B (high byte at `b + 1`).
    pub b: u8,
    /// Threshold cell used when δ is not negative.
    pub thr_pos: u8,
    /// Threshold cell used when δ is negative.
    pub thr_neg: u8,
    /// Cells the routine writes inside this leg that cannot affect its verdict
    /// (the two dead `$1B` stores of segment 0's first leg; empty elsewhere).
    pub dead: &'static [u8],
    /// The leg's stations.
    pub stations: Stations,
}

/// The six legs, in the machine's execution order: the two legs of segment 0,
/// then segment 1, then segment 2.
pub const LEGS: [Leg; 6] = [
    Leg {
        id: "s0l0",
        seg: 0,
        a: 0x0e,
        b: 0x08,
        thr_pos: 0x1c,
        thr_neg: 0x1c,
        dead: &[0x0a, 0x10],
        stations: Stations {
            sign: 0xb22b,
            high: 0xb236,
            threshold: 0xb23c,
            pass: 0xb23e,
            bit: 0xb266,
        },
    },
    Leg {
        id: "s0l1",
        seg: 0,
        a: 0x11,
        b: 0x0b,
        thr_pos: 0x0d,
        thr_neg: 0x13,
        dead: &[],
        stations: Stations {
            sign: 0xb24f,
            high: 0xb25a,
            threshold: 0xb260,
            pass: 0xb262,
            bit: 0xb266,
        },
    },
    Leg {
        id: "s1l0",
        seg: 1,
        a: 0x0e,
        b: 0x1d,
        thr_pos: 0x1f,
        thr_neg: 0x10,
        dead: &[],
        stations: Stations {
            sign: 0xb28d,
            high: 0xb298,
            threshold: 0xb29e,
            pass: 0xb2a0,
            bit: 0xb2c8,
        },
    },
    Leg {
        id: "s1l1",
        seg: 1,
        a: 0x11,
        b: 0x20,
        thr_pos: 0x22,
        thr_neg: 0x13,
        dead: &[],
        stations: Stations {
            sign: 0xb2b1,
            high: 0xb2bc,
            threshold: 0xb2c2,
            pass: 0xb2c4,
            bit: 0xb2c8,
        },
    },
    Leg {
        id: "s2l0",
        seg: 2,
        a: 0x23,
        b: 0x08,
        thr_pos: 0x0a,
        thr_neg: 0x25,
        dead: &[],
        stations: Stations {
            sign: 0xb2ef,
            high: 0xb2fa,
            threshold: 0xb300,
            pass: 0xb302,
            bit: 0xb32a,
        },
    },
    Leg {
        id: "s2l1",
        seg: 2,
        a: 0x26,
        b: 0x0b,
        thr_pos: 0x0d,
        thr_neg: 0x28,
        dead: &[],
        stations: Stations {
            sign: 0xb313,
            high: 0xb31e,
            threshold: 0xb324,
            pass: 0xb326,
            bit: 0xb32a,
        },
    },
];

/// The `$05` bit each segment sets when both of its legs pass.
pub const SEG_BITS: [u8; 3] = [1, 2, 4];

/// The routine's entry address, and the two exits.
pub const ENTRY: u16 = 0xb210;
/// `$B341 CLC/RTS` — at least one enabled segment passed.
pub const EXIT_ALLOW: u16 = 0xb341;
/// `$B343 SEC/RTS` — every enabled segment failed.
pub const EXIT_BLOCK: u16 = 0xb343;
/// `$B344` — the two's-complement subroutine the negative path calls.
pub const NEGATE_SUB: u16 = 0xb344;

/// Zero-page cells the routine reads, all below this bound — which is why a
/// 48-byte window is a complete input record (the golden records exactly that).
pub const INPUT_BYTES: usize = 0x30;

/// `δ = (A16 − B16) mod 2^16` for one leg, read from a zero-page record.
pub fn leg_delta(zp: &[u8], leg: &Leg) -> u16 {
    let (a, b) = (u16_at(zp, leg.a), u16_at(zp, leg.b));
    a.wrapping_sub(b)
}

/// The magnitude the machine ends up comparing: the two's complement when δ is
/// negative, δ itself otherwise. Note `$8000` maps onto itself, and lands in
/// the far band either way.
pub const fn magnitude(delta: u16) -> u16 {
    if delta & 0x8000 != 0 {
        0u16.wrapping_sub(delta)
    } else {
        delta
    }
}

/// The threshold cell the machine reads for this δ, i.e. the one its sign
/// selects. For segment 0's first leg both signs name the same cell (`$1C`).
pub fn leg_threshold(zp: &[u8], leg: &Leg, delta: u16) -> u8 {
    zp[usize::from(if delta & 0x8000 != 0 {
        leg.thr_neg
    } else {
        leg.thr_pos
    })]
}

/// The leg-level law, stated on its two inputs alone. This is the function the
/// golden's `col255` and `near` tables are diffed against.
pub const fn verdict(delta: u16, threshold: u8) -> Code {
    let mag = magnitude(delta);
    if mag >> 8 != 0 {
        TooFarHigh
    } else if (mag as u8) >= threshold {
        TooFarThreshold
    } else {
        Hit
    }
}

/// The leg's verdict on a zero-page record: the law applied to the δ and the
/// sign-selected threshold the record implies.
pub fn leg_verdict(zp: &[u8], leg: &Leg) -> Code {
    let delta = leg_delta(zp, leg);
    verdict(delta, leg_threshold(zp, leg, delta))
}

/// What one call of the routine decides.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Gate {
    /// The `$05` bitmap the routine leaves behind. It is built from zero at
    /// `$B210`, so the incoming value of `$05` is not part of the answer.
    pub bits: u8,
    /// `true` = carry set = every enabled segment failed = the caller blocks.
    pub blocked: bool,
    /// How many legs actually executed, i.e. were not short-circuited away.
    pub executed: u8,
    /// How many of those executed legs took the two's-complement branch at
    /// `$B344`. The producer diffs this against `[AB]` events on real play.
    pub negative: u8,
}

impl Gate {
    /// Whether segment `seg`'s bit is set.
    pub const fn segment_passed(self, seg: usize) -> bool {
        self.bits & SEG_BITS[seg] != 0
    }
}

/// Run the routine's decision procedure over a zero-page record: three enabled
/// segments in order, two short-circuiting legs each, then the `CLC`/`SEC`
/// tail. Same reading order as `evalGate` in the producer, which is the shared
///口径 the JS side and this crate agree on without checking each other.
pub fn evaluate(zp: &[u8]) -> Gate {
    assert!(
        zp.len() >= INPUT_BYTES,
        "a gate record must cover $00..=${:02x}",
        INPUT_BYTES - 1
    );
    let gate = zp[0x04];
    let mut bits = 0u8;
    let mut executed = 0u8;
    let mut negative = 0u8;
    for seg in 0..3 {
        if gate & (1 << seg) == 0 {
            continue;
        }
        for k in 0..2 {
            let leg = &LEGS[2 * seg + k];
            let delta = leg_delta(zp, leg);
            executed += 1;
            let neg = delta & 0x8000 != 0;
            if neg {
                negative += 1;
            }
            let threshold = leg_threshold(zp, leg, delta);
            match verdict(delta, threshold) {
                TooFarHigh | TooFarThreshold => break,
                Hit => {
                    if k == 1 {
                        bits |= SEG_BITS[seg];
                    }
                }
                // A leg computed from a record cannot "not execute"; the arm
                // exists so the alphabet stays total.
                NotExecuted => unreachable!(),
            }
        }
    }
    Gate {
        bits,
        blocked: bits & 7 == 0,
        executed,
        negative,
    }
}

/// Per-leg verdicts for a record, in machine order. Short-circuiting is a
/// control-flow fact, so a leg whose segment never reached it still has a
/// well-defined verdict *on the record* — that is what the producer's `comp`
/// table cross-checks its injected hit pattern against.
pub fn leg_verdicts(zp: &[u8]) -> [Code; 6] {
    let mut out = [Hit; 6];
    for (i, leg) in LEGS.iter().enumerate() {
        out[i] = leg_verdict(zp, leg);
    }
    out
}

/// Read the 16-bit little-endian value at zero-page cell `addr`.
pub fn u16_at(zp: &[u8], addr: u8) -> u16 {
    let i = usize::from(addr);
    assert!(
        i + 1 < zp.len(),
        "operand ${addr:02x} falls outside the record"
    );
    u16::from(zp[i]) | (u16::from(zp[i + 1]) << 8)
}

/// Every cell this crate's leg table reads must live inside [`INPUT_BYTES`];
/// a leg table entry outside it would make the golden's 48-byte records lie.
pub fn table_fits_record() -> bool {
    let mut i = 0;
    while i < LEGS.len() {
        let l = &LEGS[i];
        if l.a as usize + 1 >= INPUT_BYTES
            || l.b as usize + 1 >= INPUT_BYTES
            || l.thr_pos as usize >= INPUT_BYTES
            || l.thr_neg as usize >= INPUT_BYTES
        {
            return false;
        }
        i += 1;
    }
    true
}
