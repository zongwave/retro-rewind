//! Machine-level numeric law: the 16-bit ring distance used by the object-pair
//! filter at `$B35A` (JS idiom name `abs_delta_vs_four`).
//!
//! **This module deliberately carries no `R-*` name.** It is a *machine* law,
//! not a domain rule: it states what the original program computes, and the
//! "4" in it is machine-level filtering semantics, which the P5b37 ruling says
//! must not be rewritten as a game rule ("纵深阈 4 是机器级筛选语义不得改写成游戏
//! 规则"). Landing it here buys a second, total evidence channel for a routine
//! the object-pair enumeration walks; it does *not* license any statement about
//! hit ranges, entity identity, or when the filter runs.
//!
//! What the routine does (read byte by byte from the program image via
//! `workshop/tools/disph.js 0b35a 0b394`, matching the JS idiom header):
//!
//! ```text
//! $B35A LDY $19 / LDX $1A                    ; two slot indices
//! $B35E A = $0092,Y ; SEC ; SBC $0092,X ; STA $29   ; low  byte of the difference
//! $B367 A = $009B,Y ; SBC $009B,X ; STA $2A         ; high byte (this one sets N)
//! $B36F BPL $B386                                    ; non-negative → keep
//! $B371  …   $2A:$29 ← (EOR #$FFFF) + 1               ; two's complement, carry $29→$2A
//! $B386 LDA $2A ; BNE $B392                          ; high byte non-zero → C=1
//! $B38A LDA $29 ; CMP #$04 ; BCS $B392               ; else look at the low byte
//! $B390 CLC / $B391 RTS        $B392 SEC / $B393 RTS
//! ```
//!
//! So the routine has exactly two exits and writes exactly two zero-page bytes,
//! and its result depends on the operands only through `δ = (Y − X) mod 2^16` —
//! a *ring* distance: the bytes are subtracted modulo 2^16 and only the sign bit
//! of the high byte decides whether the value is negated, so `$FFFF` and
//! `$0008` are nine apart. The domain collapse is not an assumption about the
//! arithmetic here; the golden's producer proves it on the machine itself
//! (same δ with different operands, slot swap, slot renumbering — see
//! [`crate::predicate_grid`]).
//!
//! The operands deserve care, because the names mislead: `$0092`/`$009B` are the
//! **upper** two bytes of a slot's 24-bit Y coordinate (`Y = $9B:$92:$89`),
//! while the trace field `y16` is the **lower** pair `$92:$89`. In trace field
//! names this routine reads `(yhi, y3)`, i.e. [`Coord24::to_high16`], and
//! reading `to_low16` instead is the byte-order trap that P5c1 recorded for the
//! Y accumulator (its `to_x16 == pos.y` projection identity holds under *both*
//! assemblies, which is exactly why a single projection tests nothing).
use crate::motion::Coord24;

/// The literal at `$B38D` (`CMP #$04`). The golden's reader derives the same
/// boundary from the machine's own write-backs, so this constant is cross-checked.
pub const THRESHOLD: u8 = 4;

/// Raw difference of two 16-bit operands: the machine's two `SBC`s are modulo
/// `2^16`, so the result is a ring element, not a signed number.
pub const fn ring_delta16(y16: u16, x16: u16) -> u16 {
    y16.wrapping_sub(x16)
}

/// The negation the machine performs: `BPL` skips the `$B371` block, so only a
/// set bit 15 (the `N` written by the high-byte `SBC`) flips the value.
const fn magnitude(delta: u16) -> u16 {
    if delta & 0x8000 != 0 {
        delta.wrapping_neg()
    } else {
        delta
    }
}

/// What `$2A:$29` holds when the routine returns: the ring difference, negated
/// when bit 15 (`N`, set by the high-byte `SBC` at `$B367`) was set.
pub const fn abs_ring_delta16(y16: u16, x16: u16) -> u16 {
    magnitude(ring_delta16(y16, x16))
}

/// The carry the routine leaves behind: set unless the high byte of `$2A:$29` is
/// zero *and* its low byte is below [`THRESHOLD`]. `false` is the `$B391`/`CLC`
/// exit, `true` is the `$B393`/`SEC` exit.
pub const fn beyond_threshold(abs16: u16) -> bool {
    (abs16 >> 8) as u8 != 0 || (abs16 as u8) >= THRESHOLD
}

/// The routine's complete observable result for one pair of operands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RingPredicate {
    /// What the machine wrote to `$2A:$29`.
    pub abs: u16,
    /// Carry out of the routine, i.e. which `RTS` was reached.
    pub beyond: bool,
}

impl RingPredicate {
    /// Evaluate the law for two 16-bit operands.
    pub const fn evaluate(y16: u16, x16: u16) -> RingPredicate {
        let abs = abs_ring_delta16(y16, x16);
        RingPredicate {
            abs,
            beyond: beyond_threshold(abs),
        }
    }

    /// Evaluate from an already-known ring difference `δ = (Y − X) mod 2^16`.
    pub const fn from_ring_delta(delta: u16) -> RingPredicate {
        let abs = magnitude(delta);
        RingPredicate {
            abs,
            beyond: beyond_threshold(abs),
        }
    }

    /// Evaluate for the two byte pairs (`$92` low, `$9B` high) the routine reads.
    pub const fn from_operand_bytes(y: [u8; 2], x: [u8; 2]) -> RingPredicate {
        Self::evaluate(u16_from_le(y), u16_from_le(x))
    }
}

/// `[$92, $9B]` → the 16-bit operand the routine forms (little-endian pair).
pub const fn u16_from_le(bytes: [u8; 2]) -> u16 {
    (bytes[0] as u16) | ((bytes[1] as u16) << 8)
}

/// The operand pair this routine reads from a slot's Y coordinate.
pub const fn operand_of(y: Coord24) -> u16 {
    y.to_high16()
}
