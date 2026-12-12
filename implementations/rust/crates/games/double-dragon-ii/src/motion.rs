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
//! This module holds the rule twice over, on purpose:
//! * [`displacement`] is the free function — the numeric law, nothing else;
//! * [`MotionTable`] is the same rule as **state**: per-slot 24-bit position
//!   accumulators that only the model's own write-backs move, a queue of [`Move`]
//!   domain events supplied by the caller, and at most one in-flight [`Step`] per
//!   slot. That state is what `Game::tick()` runs (the motion phase) and what the
//!   golden diff in `tests/model_vs_trace.rs::model_runs_the_motion_phase`
//!   free-runs against the v3 tape.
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

/// Which axis of a slot's position a motion step writes.
///
/// The two axes are kept apart on purpose: the dispatch arms perform two
/// separate write-backs and on the played tape 138 of the 911 dispatched steps
/// have their second axis written in the *next* frame, because the runtime hands
/// the CPU back at a frame boundary between the two (`specs/gamediff` v3,
/// limitation 1; witness count pinned by
/// `tests/model_vs_trace.rs::model_runs_the_motion_phase`). Collapsing the pair
/// into "apply the step" would make the model claim a within-frame order and a
/// frame attribution the evidence does not give.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Axis {
    X,
    Y,
}

impl Axis {
    /// 0 for X, 1 for Y — the order the model tracks "already written" in.
    pub const fn index(self) -> usize {
        match self {
            Axis::X => 0,
            Axis::Y => 1,
        }
    }

    /// The component this axis takes out of a [`MotionDelta`].
    pub const fn component(self, delta: MotionDelta) -> i32 {
        match self {
            Axis::X => delta.x,
            Axis::Y => delta.y,
        }
    }
}

/// The arm the quadrant dispatch takes for one axis: `+1` is the adding
/// write-back, `-1` the subtracting one (vector `$9EE7`, i.e.
/// [`QUADRANT_X_SIGN`]/[`QUADRANT_Y_SIGN`]).
///
/// This is **not** the sign of the written value: a component is
/// `coefficient * d >> 1`, so an adding arm happily writes `0` — 841 of the 1822
/// write-backs on the played tape are zero-valued, which is why the golden
/// records the arm next to the delta and why the model exposes it separately.
pub const fn arm_sign(theta: u8, axis: Axis) -> i8 {
    let q = quadrant(theta);
    match axis {
        Axis::X => QUADRANT_X_SIGN[q],
        Axis::Y => QUADRANT_Y_SIGN[q],
    }
}

/// A slot's position in the units a motion step writes: two independent 24-bit
/// accumulators, one per axis.
///
/// This is the state R-MOVE-1 needs and nothing more: the kernel reads a
/// coordinate, adds or subtracts its two components and writes the coordinate
/// back, so "where is the slot" is exactly two carry-chain accumulators. The
/// trace's integer pair is a *projection* of them (see [`Coord24`]: X is
/// projected at the top, Y at the bottom), which is what [`Position24::traced`]
/// produces for comparison with [`crate::WorldPos`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Position24 {
    pub x: Coord24,
    pub y: Coord24,
}

impl Position24 {
    /// Project to the traced integer pair, using each axis's own end of the
    /// accumulator (`x16` = high two bytes, `y16` = low two bytes). Getting the
    /// ends mixed up is the single most expensive mistake this crate has made
    /// (P5c1), so the projection exists in exactly one place and one direction.
    pub const fn traced(self) -> crate::WorldPos {
        crate::WorldPos {
            x: self.x.to_x16(),
            y: self.y.to_low16(),
        }
    }
}

/// The domain event the motion phase consumes: *slot `slot` is ordered to move
/// by polar (`theta`, `dist`)*.
///
/// That is the whole interface between "someone decided this thing should move"
/// — scheduler, state machine, scripts, which slot, which frame, where the angle
/// and distance came from — and the landed rule that says how far it ends up.
/// The left-hand side is R-MOVE-2/R-MOVE-3 and stays unmodelled: a caller
/// **supplies** moves, the model never invents one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Move {
    pub slot: usize,
    pub theta: u8,
    pub dist: u8,
}

/// A motion step that has been opened and still owes write-backs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Step {
    pub slot: usize,
    pub theta: u8,
    pub dist: u8,
    /// The frame that opened the step (the frame counter's value at that point).
    pub opened_at: u64,
    written: [bool; 2],
}

impl Step {
    /// Whether this axis has already been handed over.
    pub const fn is_written(&self, axis: Axis) -> bool {
        self.written[axis.index()]
    }

    /// How many frames this step spans, counted inclusively: `1` when both
    /// write-backs land in the frame that opened it, `2` when a frame boundary
    /// cut it. Nothing on the played tape spans more than two.
    pub const fn spanned_frames(&self, now: u64) -> u64 {
        now.saturating_sub(self.opened_at) + 1
    }
}

/// One write-back as the model hands it over.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WriteBack {
    /// The move this write-back belongs to (its parameters are the rule's input).
    pub step: Move,
    pub axis: Axis,
    /// The modelled displacement, in 24-bit position units.
    pub delta: i32,
    /// The arm the model says was used for this axis.
    pub arm: i8,
    /// Whether this was the step's second write-back (step closed).
    pub closes_step: bool,
    /// [`Step::spanned_frames`] at the moment of closing/handing over.
    pub spanned_frames: u64,
}

/// Tally of what the motion table has done, so a differential test can pin the
/// *shape* of a run rather than only its numbers.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct MotionCounts {
    /// Moves consumed by the phase.
    pub moves: u32,
    /// Moves at `dist == 0`: consumed without opening a step and without
    /// touching a position (the kernel returns before it looks anything up).
    pub zero_distance: u32,
    /// Steps opened.
    pub steps: u32,
    /// Write-backs handed over.
    pub write_backs: u32,
    /// Steps that were still open when a new move arrived for the same slot and
    /// were closed by it (the closure rule the JS pairing uses; on the played
    /// tape this never happens, which is itself the witness).
    pub stale_steps_closed: u32,
    /// Write-back requests the model refused: no in-flight step for that slot,
    /// or that axis was already written. A golden observation the model never
    /// scheduled shows up here.
    pub refused_write_backs: u32,
}

/// The motion phase's state: one [`Position24`] per slot, the moves queued for
/// the next phase, and at most one in-flight [`Step`] per slot.
///
/// Ownership rule that makes this more than a function call: **the only thing
/// that ever moves a position is a write-back the model itself computed**. A
/// `dist == 0` move touches nothing, an observation for a slot with no in-flight
/// step is refused rather than absorbed, and a slot never owes more than one
/// write-back per axis. Those are the parts a differential test can falsify
/// beyond the arithmetic.
#[derive(Clone, Debug, Default)]
pub struct MotionTable {
    position: [Position24; crate::EntityTable::COUNT],
    open: [Option<Step>; crate::EntityTable::COUNT],
    pending: Vec<Move>,
    frame: u64,
    counts: MotionCounts,
}

impl MotionTable {
    /// Re-anchor one slot's accumulators. Diff harness only — the same
    /// discipline as [`crate::Game::adopt`]: the model may be anchored to the
    /// golden until it stands on its own, and then it free-runs.
    pub fn set_position(&mut self, slot: usize, x: Coord24, y: Coord24) {
        if let Some(cell) = self.position.get_mut(slot) {
            *cell = Position24 { x, y };
        }
    }

    /// The accumulators as the model currently holds them.
    pub fn position(&self, slot: usize) -> Position24 {
        self.position.get(slot).copied().unwrap_or_default()
    }

    /// The step currently in flight for a slot, if any.
    pub fn open_step(&self, slot: usize) -> Option<Step> {
        self.open.get(slot).copied().flatten()
    }

    /// Whether a frame boundary right now would cut a motion step for this slot.
    /// Such a frame has no comparable frame-end sample for that slot — see the
    /// v3 golden's limitation 1.
    pub fn in_flight(&self, slot: usize) -> bool {
        self.open_step(slot).is_some()
    }

    /// Tally so far.
    pub fn counts(&self) -> MotionCounts {
        self.counts
    }

    /// Queue a domain event for the next motion phase.
    pub fn queue(&mut self, m: Move) {
        self.pending.push(m);
    }

    /// The motion phase: consume every queued move, opening one step per move
    /// that has work to do. Returns how many steps were opened; the order of the
    /// queue is the model's execution order and is preserved.
    pub fn run_pending(&mut self, frame: u64) -> usize {
        self.frame = frame;
        let mut opened = 0usize;
        for m in std::mem::take(&mut self.pending) {
            self.counts.moves += 1;
            if self.open.get(m.slot).is_none() {
                continue; // a move for a slot that does not exist is not a move
            }
            if m.dist == 0 {
                self.counts.zero_distance += 1;
                continue;
            }
            if self.open[m.slot].is_some() {
                self.counts.stale_steps_closed += 1;
            }
            self.open[m.slot] = Some(Step {
                slot: m.slot,
                theta: m.theta,
                dist: m.dist,
                opened_at: frame,
                written: [false, false],
            });
            opened += 1;
            self.counts.steps += 1;
        }
        opened
    }

    /// Hand over one axis of a slot's in-flight step: the model computes the
    /// component itself, applies it through its own carry chain and reports what
    /// it wrote. `None` means the model never scheduled that write-back — no
    /// step in flight for the slot, or that axis was already written.
    pub fn write_back(&mut self, slot: usize, axis: Axis) -> Option<WriteBack> {
        let frame = self.frame;
        let step = match self.open.get(slot).copied().flatten() {
            Some(step) => step,
            None => {
                self.counts.refused_write_backs += 1;
                return None;
            }
        };
        if step.is_written(axis) {
            self.counts.refused_write_backs += 1;
            return None;
        }
        let delta = axis.component(displacement(step.theta, step.dist));
        let closes = step.is_written(match axis {
            Axis::X => Axis::Y,
            Axis::Y => Axis::X,
        });
        if let Some(cell) = self.open.get_mut(slot) {
            let mut written = step.written;
            written[axis.index()] = true;
            *cell = if closes {
                None
            } else {
                Some(Step { written, ..step })
            };
        }
        if let Some(pos) = self.position.get_mut(slot) {
            match axis {
                Axis::X => pos.x = pos.x.plus(delta),
                Axis::Y => pos.y = pos.y.plus(delta),
            }
        }
        self.counts.write_backs += 1;
        Some(WriteBack {
            step: Move {
                slot,
                theta: step.theta,
                dist: step.dist,
            },
            axis,
            delta,
            arm: arm_sign(step.theta, axis),
            closes_step: closes,
            spanned_frames: step.spanned_frames(frame),
        })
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
    fn a_zero_distance_move_is_consumed_without_opening_a_step() {
        let mut m = MotionTable::default();
        m.set_position(2, Coord24(0x01_0000), Coord24(0x02_0000));
        m.queue(Move {
            slot: 2,
            theta: 0x90,
            dist: 0,
        });
        assert_eq!(m.run_pending(1), 0, "d == 0 opens no step");
        assert!(!m.in_flight(2), "and leaves nothing in flight");
        assert_eq!(m.write_back(2, Axis::X), None, "so nothing is owed");
        assert_eq!(
            m.position(2),
            Position24 {
                x: Coord24(0x01_0000),
                y: Coord24(0x02_0000)
            },
            "and the position is untouched"
        );
        let c = m.counts();
        assert_eq!(
            (c.moves, c.zero_distance, c.steps, c.write_backs),
            (1, 1, 0, 0),
            "the move is still counted as consumed"
        );
    }

    #[test]
    fn write_backs_are_owed_once_per_axis_and_move_the_accumulator() {
        let mut m = MotionTable::default();
        // theta=0xb0, d=5 => (-590, -245): the tape's f3269/slot2 witness.
        m.queue(Move {
            slot: 3,
            theta: 0xb0,
            dist: 5,
        });
        assert_eq!(m.run_pending(10), 1);
        assert!(m.in_flight(3));
        let y = m.write_back(3, Axis::Y).expect("Y is owed");
        assert_eq!(
            (y.delta, y.arm, y.closes_step, y.spanned_frames),
            (-245, -1, false, 1)
        );
        let x = m.write_back(3, Axis::X).expect("X is owed");
        assert_eq!((x.delta, x.arm, x.closes_step), (-590, -1, true));
        assert_eq!(m.write_back(3, Axis::X), None, "each axis is owed once");
        assert!(!m.in_flight(3), "and the step closes with the second one");
        // The accumulator ran through the model's own carry chain: both axes
        // wrapped below zero, and each projects at its own end.
        assert_eq!(
            m.position(3),
            Position24 {
                x: Coord24(0xff_fd_b2),
                y: Coord24(0xff_ff_0b)
            }
        );
        assert_eq!(
            m.position(3).traced(),
            crate::WorldPos {
                x: 0xfffd,
                y: 0xff0b
            }
        );
        assert_eq!(m.counts().refused_write_backs, 1);
    }

    /// The ownership rule "one in-flight step hands a given axis over at most
    /// once" needs a witness of its own, and the test above is not it: its third
    /// `write_back` call happens *after* the step closed, so it runs the "no
    /// in-flight step" branch, not `Step::is_written`. Deleting that check left
    /// the whole suite green (P5c15 review, mutation M9) — the rule existed in
    /// code with no witness at all. Here the step stays open (the other axis is
    /// still owed), so the only thing that can refuse the duplicate hand-over is
    /// the per-axis rule itself.
    #[test]
    fn a_second_hand_over_of_one_axis_is_refused_while_the_step_is_still_open() {
        for (first, second) in [(Axis::X, Axis::Y), (Axis::Y, Axis::X)] {
            let mut m = MotionTable::default();
            m.queue(Move {
                slot: 2,
                theta: 0xb0,
                dist: 5,
            });
            assert_eq!(m.run_pending(100), 1);
            let got = m.write_back(2, first).expect("the first axis is owed once");
            assert!(!got.closes_step, "the step must still be open here");
            assert!(m.in_flight(2), "and it is still in flight");
            let after_first = m.position(2);

            assert_eq!(
                m.write_back(2, first),
                None,
                "a second hand-over of {first:?} while the step is open must be refused"
            );
            let c = m.counts();
            assert_eq!(
                (c.write_backs, c.refused_write_backs),
                (1, 1),
                "the refusal is counted and nothing was handed over"
            );
            assert_eq!(m.position(2), after_first, "a refusal moves nothing");
            let open = m.open_step(2).expect("a refusal must not close the step");
            assert!(
                open.is_written(first) && !open.is_written(second),
                "the refusal is per-axis: {first:?} was written, {second:?} still owed"
            );

            // …and the other axis really is still owed, so the refusal was about
            // the axis and not about the slot having been retired.
            let rest = m
                .write_back(2, second)
                .expect("the second axis is still owed");
            assert!(rest.closes_step, "the step closes with the second axis");
            assert_eq!(m.counts().write_backs, 2, "one write-back per axis");
            assert_eq!(m.counts().refused_write_backs, 1, "one refusal, ever");
        }
    }

    #[test]
    fn a_step_cut_by_a_frame_boundary_owes_the_rest_next_frame() {
        let mut m = MotionTable::default();
        m.queue(Move {
            slot: 2,
            theta: 0xb0,
            dist: 5,
        });
        m.run_pending(3269);
        m.write_back(2, Axis::X).expect("X landed this frame");
        assert!(m.in_flight(2), "the frame boundary cuts the step");
        // The next frame's phase does not clear what is still owed.
        assert_eq!(m.run_pending(3270), 0);
        let y = m.write_back(2, Axis::Y).expect("Y is still owed");
        assert_eq!((y.delta, y.closes_step, y.spanned_frames), (-245, true, 2));
    }

    #[test]
    fn a_new_move_closes_a_stale_step_and_only_the_new_one_is_owed() {
        // Closure rule taken from the JS pairing (P5b6 §3.2): a new move for the
        // same slot closes whatever the old one still owed. The played tape never
        // exercises this, so it is pinned at unit level only.
        let mut m = MotionTable::default();
        m.queue(Move {
            slot: 1,
            theta: 0x00,
            dist: 2,
        });
        m.run_pending(1);
        m.queue(Move {
            slot: 1,
            theta: 0x40,
            dist: 3,
        });
        assert_eq!(m.run_pending(2), 1);
        assert_eq!(m.counts().stale_steps_closed, 1);
        assert_eq!(m.open_step(1).expect("new step").theta, 0x40);
        assert_eq!(m.write_back(1, Axis::X).map(|w| w.delta), Some(382));
        assert_eq!(m.write_back(1, Axis::Y).map(|w| w.delta), Some(0));
        assert_eq!(
            m.write_back(1, Axis::Y),
            None,
            "the stale step owes nothing"
        );
    }

    #[test]
    fn arms_are_predicted_even_when_the_component_is_zero() {
        // theta=0x40 (quadrant 1: X+, Y-) puts T[0x00] on the Y channel, so the
        // Y component is 0 while the arm is still "-". The tape has 841
        // zero-valued write-backs out of 1822 — the arm is separate evidence.
        assert_eq!(displacement(0x40, 4), MotionDelta { x: 510, y: 0 });
        assert_eq!(arm_sign(0x40, Axis::X), 1);
        assert_eq!(arm_sign(0x40, Axis::Y), -1);
        for theta in 0..=0xffu8 {
            for axis in [Axis::X, Axis::Y] {
                let d = displacement(theta, 1);
                let v = axis.component(d);
                // A non-zero component must carry its arm's sign.
                if v != 0 {
                    assert_eq!(
                        v.signum(),
                        arm_sign(theta, axis) as i32,
                        "{theta:02x} {axis:?}"
                    );
                }
            }
        }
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
