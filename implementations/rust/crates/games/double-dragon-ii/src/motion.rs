//! Rule **R-MOVE-1** — the slot motion kernel: polar (θ, d) → cartesian
//! displacement, signed by quadrant.
//!
//! Scope of this rule, and only this: *given* a slot's angle θ and distance d,
//! the motion step contributes exactly [`displacement`]`(θ, d)` to that slot's
//! 24-bit world coordinate. It says nothing about *when* the step runs, who
//! loads or clears `d`, or how a slot changes state — those are R-MOVE-2
//! (parameter lifetime) and R-MOVE-3 (state transitions) and stay unlanded.
//!
//! Evidence (contract `dd2-trace/v3`, see `specs/gamediff/README.md` and
//! `workshop/evidence/p5b6_rmove1_kernel_events.md`): the original routine's
//! machine behaviour was read byte by byte (JS tooling `tools/disph.js`
//! `09e38-09f98`) and then watched live — **1822 observed 24-bit write-back
//! deltas over a 6000-frame tape, all 1822 equal to this function's output,
//! magnitude *and* sign**, with the 712 kernel entries at `d == 0` producing
//! no write-back at all. That is the acceptance test in
//! `tests/model_vs_trace.rs::model_matches_motion_kernel`.
//!
//! Division of labour between the two channels (do not conflate them): the
//! Rust test checks the **numeric law given the parameters** — θ and d are
//! taken from each observed event as already-given inputs. Which write-back
//! belongs to which kernel call (slot/parameter pairing, `K(d>0)` ⇒ exactly
//! two `T`s) is established on the **JS side** by `tools/motion_verify.js`
//! (P5b6 evidence), not by this test; a mis-pairing is caught there, not here.
//!
//! Machine reading behind the rule (no ROM at runtime; this is provenance
//! for the constants only):
//! * `$9E38` entry reads the slot index from `$19`, `d = $0316,y`, and returns
//!   immediately when `d == 0` — hence `displacement(θ, 0) == 0` and no write.
//! * `φ = θ & $3F` indexes a quarter-sine table `T = $9EEF..$9F2F` (65 bytes);
//!   the second coefficient uses index `64 − φ` (`LDA #$40 / SEC / SBC`, so 64
//!   and not 63). When `θ & $40 == 0` the two coefficients are swapped.
//! * Two parallel 8-round shift-and-add products, each finished by `LSR/ROR`
//!   ⇒ each component is `coefficient * d >> 1`.
//! * Dispatch does **5×LSR then `AND #$0E`** ⇒ table index `2*(θ>>6)`: the
//!   quadrant is simply the top two bits of θ. The vector at `$9EE7` selects
//!   which axis adds and which subtracts — (+,+) (+,−) (−,−) (−,+).
//! * The write-backs are 24-bit carry chains: `X = $80:$77:$A4`, `Y = $9B:$92:$89`
//!   (least-significant byte at `$A4` / `$89`), so a delta is expressed in
//!   those 24-bit units, not in traced integer pixels.

use std::ops::{Add, Neg};

/// Quarter-sine table `$9EEF..$9F2F` (65 bytes, straight from the program
/// image; `tools/motion_verify.js` re-reads and re-compares these bytes on
/// every acceptance run, so the two copies cannot drift silently).
pub const SINE_TABLE: [u8; 65] = [
    0x00, 0x07, 0x0d, 0x13, 0x19, 0x20, 0x25, 0x2b, 0x32, 0x38, 0x3e, 0x44, 0x4a, 0x50, 0x56, 0x5c,
    0x62, 0x67, 0x6d, 0x73, 0x79, 0x7e, 0x83, 0x89, 0x8e, 0x93, 0x98, 0x9d, 0xa1, 0xa6, 0xab, 0xb0,
    0xb5, 0xb9, 0xbd, 0xc1, 0xc6, 0xc9, 0xcd, 0xd1, 0xd4, 0xd8, 0xdb, 0xde, 0xe1, 0xe4, 0xe7, 0xea,
    0xec, 0xee, 0xf0, 0xf3, 0xf4, 0xf6, 0xf8, 0xf9, 0xfc, 0xfc, 0xfd, 0xfd, 0xfe, 0xfe, 0xfe, 0xfe,
    0xff,
];

/// Per-quadrant sign of the X component, indexed by `θ >> 6` (vector `$9EE7`).
pub const QUADRANT_X_SIGN: [i8; 4] = [1, 1, -1, -1];
/// Per-quadrant sign of the Y component, indexed by `θ >> 6` (vector `$9EE7`).
/// Note this is *not* `quadrant & 1`: the four arms are (+,+) (+,−) (−,−) (−,+).
pub const QUADRANT_Y_SIGN: [i8; 4] = [1, -1, -1, 1];

/// A motion step expressed in the traced 24-bit coordinate units.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct MotionDelta {
    pub x: i32,
    pub y: i32,
}

impl Add for MotionDelta {
    type Output = MotionDelta;
    fn add(self, rhs: MotionDelta) -> MotionDelta {
        MotionDelta {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Neg for MotionDelta {
    type Output = MotionDelta;
    fn neg(self) -> MotionDelta {
        MotionDelta {
            x: -self.x,
            y: -self.y,
        }
    }
}

/// A machine coordinate: the 24-bit accumulator the kernel's write-backs act
/// on. Three bytes per slot, machine order (least significant byte first, the
/// order the write-back chains `$9F30`/`$9F64` (X) and `$9F4A`/`$9F7E` (Y)
/// receive product-low, product-high, carry):
///
/// * `X` = `$80:$77:$A4` — bytes `$A4` (LSB), `$77`, `$80` (MSB)
/// * `Y` = `$9B:$92:$89` — bytes `$89` (LSB), `$92`, `$9B` (MSB)
///
/// **The two axes' traced integer pairs are not the same pair of bytes.** The
/// golden samples `x16 = u16LE($77,x / $80,x)` — the *high* two bytes, so
/// [`Coord24::to_x16`] reproduces it — and `y16 = u16LE($89,x / $92,x)` — the
/// *low* two bytes, so [`Coord24::to_low16`] reproduces it. In other words the
/// third traced byte sits *below* X's integer (a sub-pixel remainder that keeps
/// accumulating while the integer holds: 54 such frames in the played tape) and
/// *above* Y's (an extension byte that only ever receives the carry out of the
/// position). This is not an inference: the write-back chains name the order
/// byte by byte, and the `dd2-kernel-grid/v1` accumulation law holds over all
/// 65,536 input pairs only under this order (see `tests/machine_grid.rs`).
/// Keeping both the accumulator and its projection in the model is what lets a
/// rule say "the position has not moved yet" without lying about the rest.
///
/// Arithmetic here is the machine's three-byte ADC/SBC carry chain, i.e.
/// mod 2^24 with carry/borrow out of the top byte dropped. That is not an
/// assumption: the whole (θ,d) domain, including start values chosen so that
/// the chain wraps, is machine-executed in `dd2-kernel-grid/v1` and diffed in
/// `tests/machine_grid.rs` (P5c1).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Coord24(pub u32);

impl Coord24 {
    /// Assemble from three bytes, least significant first. For X that is
    /// (`xfrac`, `xlo`, `xhi`) = (`$A4`, `$77`, `$80`); for Y it is
    /// (`ylo`, `yhi`, `y3`) = (`$89`, `$92`, `$9B`) — note the trace field order
    /// differs per axis, see the type-level note above.
    pub const fn from_trace_bytes(lo: u8, mid: u8, hi: u8) -> Coord24 {
        Coord24(((hi as u32) << 16) | ((mid as u32) << 8) | lo as u32)
    }

    /// The three bytes, least significant first (the machine's own order; the
    /// trace stores X that way but lists Y as `$89`,`$92`,`$9B` under the field
    /// names `ylo`,`yhi`,`y3`).
    pub const fn to_bytes(self) -> [u8; 3] {
        [
            self.0 as u8,
            ((self.0 >> 8) & 0xff) as u8,
            ((self.0 >> 16) & 0xff) as u8,
        ]
    }

    /// The traced X integer: the high two bytes (`$80:$77`), i.e. what
    /// [`crate::WorldPos::x`] holds for a slot.
    pub const fn to_x16(self) -> u16 {
        ((self.0 >> 8) & 0xffff) as u16
    }

    /// The traced Y integer: the low two bytes (`$92:$89`), i.e. what
    /// [`crate::WorldPos::y`] holds for a slot. Y is projected at the *other*
    /// end of the accumulator from X — see the type-level note.
    pub const fn to_low16(self) -> u16 {
        (self.0 & 0xffff) as u16
    }

    /// The *upper* pair of the accumulator (`$9B:$92` for Y, `$80:$77` for X),
    /// numerically the same shift as [`Coord24::to_x16`] but named for the other
    /// axis convention: `$B35A` subtracts exactly this pair of the Y coordinate,
    /// whereas the trace's `y16` field is [`Coord24::to_low16`]. Both projections
    /// exist so a caller has to say which one it means — P5c1 found a Y assembly
    /// that was wrong at `$9B` while every test stayed green, because only one
    /// projection was ever checked, and that identity holds either way.
    pub const fn to_high16(self) -> u16 {
        ((self.0 >> 8) & 0xffff) as u16
    }

    /// Apply one motion step: the carry chain, mod 2^24.
    pub const fn plus(self, delta: i32) -> Coord24 {
        Coord24(self.0.wrapping_add(delta as u32) & 0x00ff_ffff)
    }

    /// Signed distance `self - other`, reading the 24-bit result as a
    /// two's-complement quantity (the convention the machine's own distance
    /// comparison uses is *not* this one — see the P5b36 ring-distance
    /// evidence; this helper only serves "what did one write-back move".)
    pub const fn delta_from(self, other: Coord24) -> i32 {
        let raw = (self.0.wrapping_sub(other.0) & 0x00ff_ffff) << 8;
        (raw as i32) >> 8
    }
}

/// Which quarter of the turn θ points in (`θ >> 6`, the two top bits).
pub const fn quadrant(theta: u8) -> usize {
    (theta >> 6) as usize
}

/// The two table coefficients after the folding rule at `$9E5F`, in the
/// machine's own order: `($1A, $1B)`. `$1A` is what feeds the Y-channel
/// product (`$2B:$2C`), `$1B` the X-channel one (`$2F:$30`, read by the
/// write-back at `$9F30`), so reading the pair as `(y_coef, x_coef)` is the
/// machine's arrangement, not a convention of this module.
///
/// Exposed because the *pair* is the folded quantity; the products are derived.
/// It is machine-witnessed, but only at one point in the routine: the multiply
/// loop shifts `$1A`/`$1B` themselves down to zero, so the producer samples
/// them at `$9E67` (fold/swap done, multiply not yet started) — see
/// `dd2-kernel-grid/v1` and [`crate::kernel_grid::KernelGrid::coefficient_divergences`].
pub const fn coefficients(theta: u8) -> (u8, u8) {
    let phi = (theta & 0x3f) as usize;
    let t_phi = SINE_TABLE[phi]; // $9E48 → $1A on entry
    let t_comp = SINE_TABLE[0x40 - phi]; // $9E53 → $1B on entry
    if theta & 0x40 == 0 {
        (t_comp, t_phi) // $9E5F swap block runs
    } else {
        (t_phi, t_comp) // $9E5D BNE skips it
    }
}

/// R-MOVE-1: the displacement one motion step contributes for angle `theta`
/// and distance `dist`. `dist == 0` means the kernel returns before touching
/// any coordinate, which the model expresses as a zero delta.
pub const fn displacement(theta: u8, dist: u8) -> MotionDelta {
    if dist == 0 {
        return MotionDelta { x: 0, y: 0 };
    }
    let (y_coef, x_coef) = coefficients(theta);
    let q = quadrant(theta);
    MotionDelta {
        x: QUADRANT_X_SIGN[q] as i32 * ((x_coef as i32 * dist as i32) >> 1),
        y: QUADRANT_Y_SIGN[q] as i32 * ((y_coef as i32 * dist as i32) >> 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coord24_projection_drops_only_the_fraction() {
        // x16 is the high two bytes: the fractional byte never reaches it.
        assert_eq!(Coord24::from_trace_bytes(0xff, 0x23, 0x01).to_x16(), 0x0123);
        assert_eq!(
            Coord24::from_trace_bytes(0xff, 0x23, 0x01).to_bytes(),
            [0xff, 0x23, 0x01]
        );
    }

    #[test]
    fn coord24_arithmetic_wraps_at_24_bits() {
        // Borrow out of the top byte is dropped, exactly like the ADC/SBC chain.
        let low = Coord24(0x00_0010);
        assert_eq!(low.plus(-0x20), Coord24(0xff_fff0));
        let high = Coord24(0xff_fff0);
        assert_eq!(high.plus(0x20), Coord24(0x00_0010));
        // …and the wrap is visible in the integer projection too.
        assert_eq!(low.plus(-0x20).to_x16(), 0xffff);
        assert_eq!(Coord24(0x00_0010).delta_from(Coord24(0xff_fff0)), 0x20);
        assert_eq!(Coord24(0xff_fff0).delta_from(Coord24(0x00_0010)), -0x20);
    }

    #[test]
    fn table_shape_is_the_machine_table() {
        assert_eq!(SINE_TABLE.len(), 65);
        assert_eq!(SINE_TABLE[0], 0x00);
        assert_eq!(SINE_TABLE[64], 0xff);
        assert!(
            SINE_TABLE.windows(2).all(|w| w[1] >= w[0]),
            "quarter-sine table must be monotonic"
        );
    }

    #[test]
    fn zero_distance_moves_nothing() {
        for theta in 0..=0xffu8 {
            assert_eq!(displacement(theta, 0), MotionDelta::default());
        }
    }

    #[test]
    fn quadrant_signs_are_the_four_arms() {
        // Mid-quadrant angles (φ = 32, so both coefficients are the non-zero
        // T[32]) — signs must follow the four arms (+,+) (+,−) (−,−) (−,+).
        for q in 0..4u8 {
            let d = displacement((q << 6) | 0x20, 4);
            assert_ne!((d.x, d.y), (0, 0), "q{q} collapsed");
            assert_eq!(d.x.signum(), QUADRANT_X_SIGN[q as usize] as i32, "q{q} x");
            assert_eq!(d.y.signum(), QUADRANT_Y_SIGN[q as usize] as i32, "q{q} y");
        }
    }

    #[test]
    fn axis_convention_matches_the_trace() {
        // Convention witness from the v3 golden, so the axis assignment cannot
        // silently trade places: θ=0x00 d=2 wrote X+0 / Y+255 (f3449 slot2),
        // θ=0x40 d=3 wrote X+382 / Y−0 (f4497 slot0), θ=0xb0 d=5 wrote
        // X−590 / Y−245 (f3269 slot2).
        assert_eq!(displacement(0x00, 2), MotionDelta { x: 0, y: 255 });
        assert_eq!(displacement(0x40, 3), MotionDelta { x: 382, y: 0 });
        assert_eq!(displacement(0xb0, 5), MotionDelta { x: -590, y: -245 });
    }

    #[test]
    fn coefficients_fold_on_bit6() {
        // bit6 set keeps T[φ] on the Y channel; bit6 clear swaps (the machine's
        // `AND #$40 / BNE` skips the swap block when the bit is set).
        assert_eq!(
            coefficients(0x30 | 0x40),
            (SINE_TABLE[0x30], SINE_TABLE[0x10])
        );
        assert_eq!(coefficients(0x30), (SINE_TABLE[0x10], SINE_TABLE[0x30]));
    }
}
