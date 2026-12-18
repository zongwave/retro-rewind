//! The player's own reading of a frame boundary, and the aiming laws built on it.
//!
//! P161a. Before this module the "player" of a domain ride existed only inside
//! `sabotage-semantic`'s test harness: the helpers that turn a boundary into a gun angle
//! were plain `fn`s in `domain_paddle_band_tests.rs`, so a front end that wanted to *play*
//! the domain had nothing to call. What moves here is the **law** — what a hand is allowed
//! to read ([`BoundarySight`]), how a reading becomes a crosshair ([`crosshair_led_for`]),
//! and the three aiming laws that have actually been ridden against the machine.
//!
//! What this module deliberately is **not**:
//! * not the machine. The barrel's own steering, the paddle polling and the shell's
//!   integrator stay in [`crate::rules`], [`crate::input`] and [`crate::updates`]; a policy
//!   only *asks* for an angle, and the domain still decides whether the barrel gets there.
//! * not ballistics. [`LEAD_PIXELS_PER_FLIGHT_FRAME`] is the policy's own guess at how far
//!   a shell travels in a frame, calibrated against a measured 21-frame flight. The
//!   machine's integrator is [`crate::SHELL_DELTA_TABLE`], read here through
//!   [`flight_vector`], and it keeps owning the actual shell.
//! * not the trigger's **history**. 【P163a】moved the two trigger rules P150a measured here
//!   ([`TriggerSight`], [`press_while_steerable`], [`press_when_chamber_clear`]), because a
//!   front end that can aim and cannot fire cannot play. What stays out is the fire-rate
//!   ceiling itself: `$42D8`'s twelve ticks burned at up to three polls a frame belong to
//!   [`crate::rules`], so a policy that presses on every frame still only gets a shell out
//!   every four to eight frames, and the domain — not the policy — decides that.
//!
//! Every number in this file is either a playfield integer named for what it measures or a
//! lookup of a table the domain already owns, so the crate's no-bare-address ratchet (see
//! `hex_budget_tests`) reads zero sites here.

use crate::game::Game;
use crate::input::{paddle_count_for_angle, GunInput};
use crate::machine_shape::MachineShape;
use crate::score::Fixed8x8;
use crate::screen::HIRES_ROWS;
use crate::state::DomainSnapshot;
use crate::updates::{
    SHELL_DELTA_TABLE, SHELL_MUZZLE_ANGLE_TABLE, SHELL_MUZZLE_X_TABLE, SHELL_MUZZLE_Y_TABLE,
};

/// The lowest gun angle a paddle can put the barrel on. `$42EA`'s tracking writers never
/// leave `4..=52` (the contract [`crate::updates`] asserts), and below `4` the muzzle index
/// table has no usable entry — entries 0 to 2 are zero in the boot image.
pub const GUN_ANGLE_MIN: u8 = 4;

/// The highest gun angle a paddle can put the barrel on; see [`GUN_ANGLE_MIN`]. The angle
/// `explode_gun` parks the destroyed gun at is `0`, outside this range on purpose.
pub const GUN_ANGLE_MAX: u8 = 52;

/// The gun angles this policy is allowed to ask for: the sweep from [`GUN_ANGLE_MIN`] to
/// [`GUN_ANGLE_MAX`], 49 of them.
pub fn aimable_angles() -> std::ops::RangeInclusive<u8> {
    GUN_ANGLE_MIN..=GUN_ANGLE_MAX
}

/// Bytes per entry of [`SHELL_DELTA_TABLE`]: one 8.8 `dy` pair then one 8.8 `dx` pair.
const SHELL_VECTOR_BYTES: usize = 4;
/// Offences into one [`SHELL_VECTOR_BYTES`]-sized entry, in the order the table stores them
/// (`[dy_lo, dy_hi, dx_lo, dx_hi]`).
const DELTA_DY_LO: usize = 0;
const DELTA_DY_HI: usize = 1;
const DELTA_DX_LO: usize = 2;
const DELTA_DX_HI: usize = 3;

/// Pixels one playfield column owns horizontally: the divisor in
/// [`crate::x_pixel_to_column`], so column `c` owns pixels `7(c-1) ..= 7(c-1)+6`.
pub const PIXELS_PER_COLUMN: u16 = 7;

/// Where inside a column's window the policy points: the window is
/// `0..PIXELS_PER_COLUMN`, so this is its middle. A hand aiming at a falling thing can only
/// ever ask for a pixel, and the middle is the honest ask for a whole column.
pub const COLUMN_AIM_OFFSET: u16 = 3;

/// The policy's own ballistics estimate: how many pixels of muzzle-to-target distance it
/// charges to one frame of shell flight. Calibrated against the 21-frame flight P150a
/// measured, and used by nothing except a lead estimate — the machine integrates a shell
/// from [`crate::SHELL_DELTA_TABLE`] and never consults this.
pub const LEAD_PIXELS_PER_FLIGHT_FRAME: i32 = 8;

/// The most lead the policy will ask for. Past roughly one shell's own life the estimate is
/// noise, so the policy stops extrapolating rather than aiming at where a thing was four
/// screens ago.
pub const LEAD_MAX_FLIGHT_FRAMES: i32 = 40;

/// A place on the playfield, in the two integers the machine itself uses: a pixel along the
/// row and a HIRES row. [`muzzle_at`] produces one, [`column_centre_pixel`] supplies the
/// pixel for a column, and the row bound is [`HIRES_ROWS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenPoint {
    /// Pixel along the row, `0..SCREEN_X_PIXELS`.
    pub pixel: u16,
    /// HIRES row, `0..HIRES_ROWS`, growing downward.
    pub row: u16,
}

/// The muzzle a shell wakes on for a gun angle: the entry [`crate::fire_shell_step`] reads
/// out of [`SHELL_MUZZLE_ANGLE_TABLE`] into [`SHELL_MUZZLE_X_TABLE`]/[`SHELL_MUZZLE_Y_TABLE`].
/// Both table bytes are plain pixel/row integers, so the pair really is a place on the
/// playfield, which is why a policy is allowed to reason about it.
///
/// `None` outside [`aimable_angles()`]: `explode_gun` parks the angle at `0` for the 99-frame
/// destroyed-gun countdown, where there is no muzzle to aim from.
pub fn muzzle_at(angle: u8) -> Option<ScreenPoint> {
    if !aimable_angles().contains(&angle) {
        return None;
    }
    let entry = usize::from(SHELL_MUZZLE_ANGLE_TABLE[usize::from(angle)]);
    let pixel = u16::from(*SHELL_MUZZLE_X_TABLE.get(entry)?);
    let row = u16::from(*SHELL_MUZZLE_Y_TABLE.get(entry)?);
    Some(ScreenPoint { pixel, row })
}

/// One gun angle's shell velocity as the machine stores it: the 8.8 fixed-point pair
/// [`crate::fire_shell_step`] latches into a fresh shell record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlightVector {
    /// Screen-x per step; positive is rightward.
    pub dx: Fixed8x8,
    /// Height gained per step, in the table's own sense (see [`FlightVector::screen_dy`]).
    pub dy: Fixed8x8,
}

impl FlightVector {
    /// The same `dy` in **screen** coordinates (y grows downward).
    /// [`crate::update_shells`] adds `dx` and *subtracts* `dy`, so the table's `dy` is
    /// height gained: negating it is the row delta a shell actually makes.
    pub const fn screen_dy(self) -> i16 {
        self.dy.as_i16().wrapping_neg()
    }

    /// The squared length of the vector in 8.8 units, i.e. `|v|² × 256`. The fan is a circle
    /// to within a byte, which is what lets [`angle_aimed_at`] rank directions by a dot
    /// product instead of needing a trigonometry function.
    pub fn squared_length(self) -> i64 {
        let dx = i64::from(i32::from(self.dx.as_i16()));
        let dy = i64::from(i32::from(self.dy.as_i16()));
        dx * dx + dy * dy
    }
}

/// The fan entry [`crate::fire_shell_step`] latches for a gun angle, or `None` for an angle
/// outside [`aimable_angles()`].
pub fn flight_vector(angle: u8) -> Option<FlightVector> {
    if !aimable_angles().contains(&angle) {
        return None;
    }
    let entry = usize::from(angle) * SHELL_VECTOR_BYTES;
    let pair = |lo: usize, hi: usize| -> Option<Fixed8x8> {
        Some(Fixed8x8::new(
            *SHELL_DELTA_TABLE.get(hi)?,
            *SHELL_DELTA_TABLE.get(lo)?,
        ))
    };
    Some(FlightVector {
        dx: pair(entry + DELTA_DX_LO, entry + DELTA_DX_HI)?,
        dy: pair(entry + DELTA_DY_LO, entry + DELTA_DY_HI)?,
    })
}

/// The pixel a shot at something standing in `column` should pass through:
/// [`crate::x_pixel_to_column`] is `pixel / 7 + 1`, so the column's window is
/// `PIXELS_PER_COLUMN` wide and [`COLUMN_AIM_OFFSET`] is its middle.
pub fn column_centre_pixel(column: u8) -> u16 {
    u16::from(column.saturating_sub(1)) * PIXELS_PER_COLUMN + COLUMN_AIM_OFFSET
}

/// The angle whose fan vector points most directly at `at`, seen from `from`.
///
/// No trigonometry and no magic numbers: [`SHELL_DELTA_TABLE`] is a near-circular fan
/// ([`FlightVector::squared_length`] is 256² to within a byte over the whole sweep), so
/// maximising the dot product *is* maximising the cosine. The answer is a **direction test**,
/// not a range test: an angle is a candidate only while its dot product is positive, so a
/// target straight below the muzzle is never reachable (every fan vector points upward) while
/// a target far off to the side can still be reachable even from a little below the muzzle
/// line. `None` means "nothing in any direction the gun can fire".
pub fn angle_aimed_at(from: ScreenPoint, at: ScreenPoint) -> Option<u8> {
    let dx = i64::from(at.pixel) - i64::from(from.pixel);
    let dy = i64::from(at.row) - i64::from(from.row);
    let mut best: Option<(i64, u8)> = None;
    for angle in aimable_angles() {
        let Some(vector) = flight_vector(angle) else {
            continue;
        };
        let dot = i64::from(vector.dx.as_i16()) * dx + i64::from(vector.screen_dy()) * dy;
        if dot > 0 && best.is_none_or(|(ahead, _)| dot > ahead) {
            best = Some((dot, angle));
        }
    }
    best.map(|(_, angle)| angle)
}

/// One falling thing as the policy is allowed to see it: where it is, and how its row moved
/// on the previous frame. The row change comes from the record's own previous-row mirror
/// ([`crate::Para::old_y`], [`crate::Bomb::old_y`]), so a law can extrapolate a fall without
/// ever hard-coding a fall speed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SightedObject {
    /// The record's column, in the same column space as [`crate::x_pixel_to_column`].
    pub column: u8,
    /// The row the boundary showed.
    pub row: u8,
    /// The row change the record itself made last frame; negative is upward.
    pub row_change: i8,
}

impl SightedObject {
    /// Record the three boundary readings a law needs.
    pub const fn new(column: u8, row: u8, row_change: i8) -> Self {
        Self {
            column,
            row,
            row_change,
        }
    }
}

/// Everything the policy may read at a frame boundary: where the barrel is and what is
/// falling. No CPU register, no page byte, no memory read, and deliberately **no frame
/// number** — a law that could see the frame counter could schedule a plan instead of
/// reacting, and the rides that measured these laws were built to tell those apart.
#[derive(Clone, Copy, Debug, Default)]
pub struct BoundarySight<'a> {
    /// The gun angle as the boundary left it.
    pub gun_angle: u8,
    /// Paratroopers that have actually left the aircraft (open chute or free fall); the
    /// negative countdown slots are still inside the plane and cannot be shot at.
    pub paratroopers: &'a [SightedObject],
    /// Live aircraft.
    pub aircraft: &'a [SightedObject],
    /// Live bombs.
    pub bombs: &'a [SightedObject],
}

/// The thing most likely to reach the gun: the lowest paratrooper, because P151a settled the
/// death mechanism (the gun dies when a **walking saboteur** reaches its column, and a walker
/// is what a landed paratrooper becomes). With nothing on the way down there is nothing that
/// can reach the gun yet, so the answer becomes the lowest aircraft, which is where the next
/// paratrooper comes from.
///
/// Ties go to the **later** record in the slice — the reading [`std::iter::Iterator::max_by_key`]
/// gives, kept rather than re-derived so the domain and the rides that measured this law
/// cannot drift apart on an ambiguity.
pub fn nearest_threat(sight: &BoundarySight<'_>) -> Option<SightedObject> {
    sight
        .paratroopers
        .iter()
        .max_by_key(|object| object.row)
        .or_else(|| sight.aircraft.iter().max_by_key(|object| object.row))
        .copied()
}

/// How many flight frames the policy believes it has before a shell reaches `at`: the
/// muzzle-to-target distance in [`LEAD_PIXELS_PER_FLIGHT_FRAME`] chunks, Manhattan rather
/// than Euclidean because the policy is estimating, not integrating.
///
/// The harness this came from also clamped the result at `0`; the sum of two absolute values
/// cannot be negative, so the lower bound was dead code and is not carried over.
pub fn lead_flight_frames(from: ScreenPoint, at: ScreenPoint) -> i32 {
    let travel = (i32::from(at.pixel) - i32::from(from.pixel)).abs();
    let rise = (i32::from(at.row) - i32::from(from.row)).abs();
    ((travel + rise) / LEAD_PIXELS_PER_FLIGHT_FRAME).min(LEAD_MAX_FLIGHT_FRAMES)
}

/// Where to point instead of where the object **is**: its column's centre pixel, at the row
/// it should reach after [`lead_flight_frames`] frames at its own last row change. The row
/// stays on the playfield ([`HIRES_ROWS`] minus one), which also means an object heading
/// below the ground is aimed at as if it stopped at the bottom row.
pub fn crosshair_led_for(muzzle: ScreenPoint, object: SightedObject) -> Option<ScreenPoint> {
    let pixel = column_centre_pixel(object.column);
    let frames = lead_flight_frames(
        muzzle,
        ScreenPoint {
            pixel,
            row: u16::from(object.row),
        },
    );
    let last_row = i32::try_from(HIRES_ROWS - 1).unwrap_or(i32::from(u16::MAX));
    let led = i32::from(object.row) + i32::from(object.row_change) * frames;
    Some(ScreenPoint {
        pixel,
        row: u16::try_from(led.clamp(0, last_row)).unwrap_or(0),
    })
}

/// [`crosshair_led_for`] followed by [`angle_aimed_at`]: the angle that points at where the
/// object will be. `None` when the led crosshair is in no direction the gun can fire.
pub fn angle_led_at(muzzle: ScreenPoint, object: SightedObject) -> Option<u8> {
    angle_aimed_at(muzzle, crosshair_led_for(muzzle, object)?)
}

/// The law the rides ran before lead existed: point the barrel at the target itself.
///
/// Compared with [`lead_nearest_threat`] this is one variable apart — the same target
/// chooser, a different crosshair — which is what lets a ride that changes the crosshair be
/// read as a single-difference experiment rather than as a new player model.
pub fn aim_at_nearest_threat(sight: &BoundarySight<'_>) -> Option<u8> {
    let object = nearest_threat(sight)?;
    let target = ScreenPoint {
        pixel: column_centre_pixel(object.column),
        row: u16::from(object.row),
    };
    angle_aimed_at(muzzle_at(sight.gun_angle)?, target)
}

/// The same target as [`aim_at_nearest_threat`], the crosshair of [`crosshair_led_for`]:
/// aim where the target will be when the shell gets there, not where it is.
pub fn lead_nearest_threat(sight: &BoundarySight<'_>) -> Option<u8> {
    let muzzle = muzzle_at(sight.gun_angle)?;
    angle_led_at(muzzle, nearest_threat(sight)?)
}

/// [`lead_nearest_threat`] with the **target order** changed: a falling bomb comes before
/// anything falling slower.
///
/// Why a hand should care is a machine reading rather than a guess. The bomb's detonation
/// tail ([`crate::bomb_detonation_step`]) gates on the record's **row** against
/// [`crate::BOMB_CONTACT_FLOOR`]/[`crate::BOMB_GUN_FLOOR`] plus the page-contact flag — never
/// a column, never a distance from the gun — so the bomb that reaches the floor is the thing
/// that destroys the gun, and the only lever a policy has is to reach a bomb before it does.
///
/// A bomb no fan vector can point at is skipped rather than answered, and so is a second one
/// hiding behind it: the law takes the **lowest reachable** bomb, keeping the earlier record
/// among two at the same row. With no bomb in reach it is exactly [`lead_nearest_threat`].
pub fn shoot_bombs_first(sight: &BoundarySight<'_>) -> Option<u8> {
    let muzzle = muzzle_at(sight.gun_angle)?;
    let mut best: Option<(u8, u8)> = None;
    for object in sight.bombs {
        if let Some(angle) = angle_led_at(muzzle, *object) {
            if best.is_none_or(|(row, _)| object.row > row) {
                best = Some((object.row, angle));
            }
        }
    }
    best.map(|(_, angle)| angle)
        .or_else(|| lead_nearest_threat(sight))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::x_pixel_to_column;

    fn sight(gun_angle: u8) -> BoundarySight<'static> {
        BoundarySight {
            gun_angle,
            paratroopers: &[],
            aircraft: &[],
            bombs: &[],
        }
    }

    #[test]
    fn the_barrel_only_aims_inside_its_tracking_range() {
        // The destroyed gun parks the angle at 0, and the boot image's muzzle entries below
        // angle 4 are zero: both are out of reach on purpose.
        assert!(muzzle_at(0).is_none());
        assert!(muzzle_at(GUN_ANGLE_MIN - 1).is_none());
        assert!(muzzle_at(GUN_ANGLE_MAX + 1).is_none());
        let left = muzzle_at(GUN_ANGLE_MIN).expect("the leftmost aimable angle");
        let upright = muzzle_at(27).expect("the fan's upright angle");
        let right = muzzle_at(GUN_ANGLE_MAX).expect("the rightmost aimable angle");
        // Measured off the boot tables the domain already publishes: the muzzle swings from
        // the right of the playfield at angle 4 to the left at angle 52, and the tallest
        // muzzle belongs to the upright angle.
        assert_eq!((left.pixel, left.row), (139, 164));
        assert_eq!((upright.pixel, upright.row), (127, 156));
        assert_eq!((right.pixel, right.row), (112, 164));
        assert!(upright.row < left.row);
        assert!(flight_vector(0).is_none());
        assert!(flight_vector(GUN_ANGLE_MAX + 1).is_none());
    }

    #[test]
    fn the_fan_points_up_and_turns_left_across_the_sweep() {
        let mut previous_dx: Option<i16> = None;
        for angle in aimable_angles() {
            let vector = flight_vector(angle).expect("an aimable angle has a fan entry");
            let dy = vector.dy.as_i16();
            let dx = vector.dx.as_i16();
            // Every reachable entry gains height, which is what makes a target straight below
            // the muzzle unreachable in angle_aimed_at.
            assert!(dy > 0, "angle {angle} loses height: dy {dy}");
            assert!(
                vector.screen_dy() < 0,
                "angle {angle} moves down the screen: {dy}"
            );
            // The sweep turns monotonically from right to left.
            if let Some(last) = previous_dx {
                assert!(
                    dx < last,
                    "angle {angle} does not turn further left ({dx} >= {last})"
                );
            }
            previous_dx = Some(dx);
            // Near-circular to within a byte: the bounds are measured off the table, and the
            // point of pinning them is that a dot product ranks directions honestly.
            let squared = vector.squared_length();
            assert!((65_312..=65_825).contains(&squared), "angle {angle}");
        }
    }

    #[test]
    fn a_column_asks_for_its_middle_pixel() {
        for column in 1..=40 {
            let pixel = column_centre_pixel(column);
            assert_eq!(
                x_pixel_to_column(pixel),
                column,
                "column {column} aimed outside its own window"
            );
        }
        // Column 0 is not a playfield column; the policy still asks for a pixel, and the
        // saturating subtract keeps it on the page.
        assert_eq!(column_centre_pixel(0), COLUMN_AIM_OFFSET);
    }

    #[test]
    fn a_target_straight_above_asks_for_the_fans_upright() {
        // With zero sideways offset the dot product is `screen_dy * dy`, so the winner is the
        // most upward entry whichever angle the barrel is on, and the first of the ties wins.
        for angle in aimable_angles() {
            let muzzle = muzzle_at(angle).expect("an aimable angle has a muzzle");
            let above = ScreenPoint {
                pixel: muzzle.pixel,
                row: 0,
            };
            assert_eq!(
                angle_aimed_at(muzzle, above),
                Some(27),
                "from angle {angle}"
            );
        }
    }

    #[test]
    fn a_target_straight_below_the_muzzle_is_out_of_reach() {
        for angle in aimable_angles() {
            let muzzle = muzzle_at(angle).expect("an aimable angle has a muzzle");
            let below = ScreenPoint {
                pixel: muzzle.pixel,
                row: muzzle.row + 20,
            };
            assert_eq!(angle_aimed_at(muzzle, below), None, "from angle {angle}");
        }
        // But the test is a direction test, not a range test: far enough to the side, the
        // same row below the muzzle line is still a direction the gun can fire along.
        let muzzle = muzzle_at(27).expect("the fan's upright angle");
        assert!(angle_aimed_at(
            muzzle,
            ScreenPoint {
                pixel: muzzle.pixel + 100,
                row: muzzle.row + 6,
            }
        )
        .is_some());
    }

    #[test]
    fn the_lead_estimate_counts_pixels_and_stops_at_one_shell_life() {
        let muzzle = muzzle_at(28).expect("the upright angle's muzzle");
        let same = ScreenPoint {
            pixel: muzzle.pixel,
            row: muzzle.row,
        };
        assert_eq!(lead_flight_frames(muzzle, same), 0);
        let one_frame = ScreenPoint {
            pixel: muzzle.pixel + u16::try_from(LEAD_PIXELS_PER_FLIGHT_FRAME).unwrap(),
            row: muzzle.row,
        };
        assert_eq!(lead_flight_frames(muzzle, one_frame), 1);
        // Half a chunk rounds down, and the clamp keeps the estimate inside a shell's life.
        let half = ScreenPoint {
            pixel: muzzle.pixel + u16::try_from(LEAD_PIXELS_PER_FLIGHT_FRAME / 2).unwrap(),
            row: muzzle.row,
        };
        assert_eq!(lead_flight_frames(muzzle, half), 0);
        let far = ScreenPoint {
            pixel: muzzle.pixel + 1_000,
            row: muzzle.row,
        };
        assert_eq!(lead_flight_frames(muzzle, far), LEAD_MAX_FLIGHT_FRAMES);
    }

    #[test]
    fn the_crosshair_never_leaves_the_playfield() {
        let muzzle = muzzle_at(28).expect("the upright angle's muzzle");
        let last_row = u16::try_from(HIRES_ROWS - 1).expect("a playfield row");
        let falling = SightedObject::new(20, 190, 2);
        let crosshair = crosshair_led_for(muzzle, falling).expect("a sighted column has a pixel");
        assert_eq!(crosshair.pixel, column_centre_pixel(20));
        assert_eq!(
            crosshair.row, last_row,
            "an extrapolation ran off the bottom"
        );
        let climbing = SightedObject::new(20, 1, -2);
        assert_eq!(
            crosshair_led_for(muzzle, climbing)
                .expect("a sighted column has a pixel")
                .row,
            0,
            "an extrapolation ran off the top"
        );
    }

    #[test]
    fn an_empty_boundary_gives_every_law_nothing_to_do() {
        for angle in [GUN_ANGLE_MIN, 28, GUN_ANGLE_MAX] {
            assert_eq!(nearest_threat(&sight(angle)), None);
            assert_eq!(aim_at_nearest_threat(&sight(angle)), None);
            assert_eq!(lead_nearest_threat(&sight(angle)), None);
            assert_eq!(shoot_bombs_first(&sight(angle)), None);
        }
    }

    #[test]
    fn the_nearest_threat_is_the_lowest_para_and_otherwise_the_lowest_plane() {
        let paras = [SightedObject::new(10, 60, 1), SightedObject::new(30, 90, 1)];
        let planes = [SightedObject::new(12, 20, 0), SightedObject::new(28, 30, 0)];
        let with_paras = BoundarySight {
            gun_angle: 28,
            paratroopers: &paras,
            aircraft: &planes,
            bombs: &[],
        };
        assert_eq!(nearest_threat(&with_paras), Some(paras[1]));
        // The aircraft are only a fallback: while anything is on the way down they are not
        // the urgent target, even when a plane sits lower than a para.
        let mixed = BoundarySight {
            gun_angle: 28,
            paratroopers: &[SightedObject::new(10, 60, 1)],
            aircraft: &[SightedObject::new(10, 120, 0)],
            bombs: &[],
        };
        assert_eq!(
            nearest_threat(&mixed),
            Some(SightedObject::new(10, 60, 1)),
            "a plane outranked a falling para"
        );
        // Documented tie-break: the later record wins, kept from max_by_key rather than
        // re-derived.
        let tied = BoundarySight {
            gun_angle: 28,
            paratroopers: &[SightedObject::new(5, 88, 1), SightedObject::new(35, 88, 1)],
            aircraft: &[],
            bombs: &[],
        };
        assert_eq!(nearest_threat(&tied), Some(SightedObject::new(35, 88, 1)));
    }

    #[test]
    fn the_lead_law_answers_a_different_angle_from_the_plain_law() {
        let sight = BoundarySight {
            gun_angle: 28,
            paratroopers: &[SightedObject::new(20, 100, 2)],
            aircraft: &[],
            bombs: &[],
        };
        let muzzle = muzzle_at(sight.gun_angle).expect("an aimable angle has a muzzle");
        assert_eq!(
            aim_at_nearest_threat(&sight),
            angle_aimed_at(
                muzzle,
                ScreenPoint {
                    pixel: column_centre_pixel(20),
                    row: 100,
                }
            )
        );
        assert_eq!(
            lead_nearest_threat(&sight),
            angle_led_at(muzzle, SightedObject::new(20, 100, 2))
        );
        // A falling target is always below the plain crosshair, so the two laws cannot agree
        // while the target is falling and the lead is worth an angle step.
        let plain = aim_at_nearest_threat(&sight).expect("a para above the muzzle is reachable");
        let led = lead_nearest_threat(&sight).expect("the led crosshair is reachable too");
        assert!(
            led != plain,
            "the lead changed nothing: both laws asked for {plain}"
        );
    }

    #[test]
    fn the_bomb_law_takes_the_lowest_reachable_bomb() {
        let muzzle = muzzle_at(28).expect("the upright angle has a muzzle");
        // Straight below the muzzle is the one direction no fan vector can point along, so
        // this bomb is the unreachable one the law has to step over.
        let unreachable = SightedObject::new(
            x_pixel_to_column(muzzle.pixel),
            u8::try_from(muzzle.row + 20).expect("a playfield row"),
            1,
        );
        let reachable = SightedObject::new(20, 100, 2);
        let sight = BoundarySight {
            gun_angle: 28,
            paratroopers: &[],
            aircraft: &[],
            bombs: &[reachable, unreachable],
        };
        assert_eq!(angle_led_at(muzzle, unreachable), None);
        assert_eq!(
            shoot_bombs_first(&sight),
            angle_led_at(muzzle, reachable),
            "the law did not step over the unreachable bomb"
        );
        // With two reachable bombs the lower one answers, and among equal rows the earlier
        // record keeps it (the harness walked a stable descending sort; a strict `>` here is
        // the same choice).
        let higher = SightedObject::new(8, 60, 1);
        let lower = SightedObject::new(30, 120, 2);
        let both = BoundarySight {
            gun_angle: 28,
            paratroopers: &[],
            aircraft: &[],
            bombs: &[higher, lower],
        };
        assert_eq!(shoot_bombs_first(&both), angle_led_at(muzzle, lower));
        let tied = BoundarySight {
            gun_angle: 28,
            paratroopers: &[],
            aircraft: &[],
            bombs: &[
                SightedObject::new(8, 120, 2),
                SightedObject::new(30, 120, 2),
            ],
        };
        assert_eq!(
            shoot_bombs_first(&tied),
            angle_led_at(muzzle, SightedObject::new(8, 120, 2)),
            "the later of two equal rows won"
        );
    }

    #[test]
    fn the_bomb_law_is_the_lead_law_when_no_bomb_is_in_reach() {
        let unreachable = SightedObject::new(18, 185, 1);
        let sight = BoundarySight {
            gun_angle: 28,
            paratroopers: &[SightedObject::new(24, 90, 1)],
            aircraft: &[],
            bombs: &[unreachable],
        };
        let muzzle = muzzle_at(sight.gun_angle).expect("an aimable angle has a muzzle");
        assert_eq!(angle_led_at(muzzle, unreachable), None);
        assert_eq!(shoot_bombs_first(&sight), lead_nearest_threat(&sight));
        // A destroyed gun answers nothing, bombs or not.
        assert_eq!(
            shoot_bombs_first(&BoundarySight {
                gun_angle: 0,
                paratroopers: &[],
                aircraft: &[],
                bombs: &[reachable_at(20)],
            }),
            None
        );
    }

    /// Status bytes the entities' own predicates read: an open chute, a bomber, a bomb
    /// falling on the right-hand side.
    const PARA_CHUTE_STATUS: u8 = 1;
    const PARA_COUNTDOWN_STATUS: u8 = 0xfe;
    const FLIER_BOMBER_RIGHT: u8 = 6;
    const BOMB_RIGHT: u8 = 1;

    fn reachable_at(column: u8) -> SightedObject {
        SightedObject::new(column, 100, 2)
    }

    #[test]
    fn the_snapshot_reads_its_own_sight() {
        let mut snapshot = crate::state::DomainSnapshot {
            current_gun_angle: 28,
            ..crate::state::DomainSnapshot::default()
        };
        assert_eq!(
            snapshot.boundary_sighting().gun_angle(),
            snapshot.current_gun_angle,
            "the sight stopped reporting the barrel the boundary left"
        );
        assert!(snapshot.boundary_sighting().paratroopers().is_empty());
        assert!(snapshot.boundary_sighting().aircraft().is_empty());
        assert!(snapshot.boundary_sighting().bombs().is_empty());

        // A para still in the plane is not a target; one on the way down is, with its own row
        // change attached.
        let para = &mut snapshot.paras[2];
        para.status = PARA_CHUTE_STATUS;
        para.x = 20;
        para.y = 60;
        para.old_y = 59;
        let sight = snapshot.boundary_sighting();
        assert_eq!(sight.paratroopers(), &[SightedObject::new(20, 60, 1)]);

        // A bomb counts on its own column, and the aircraft keep theirs, in one column space.
        let bomb = &mut snapshot.bombs[0];
        bomb.status = BOMB_RIGHT;
        bomb.x_hi = 31;
        bomb.y = 140;
        bomb.old_y = 138;
        let flier = &mut snapshot.fliers[1];
        flier.status = FLIER_BOMBER_RIGHT;
        flier.x_column = 12;
        flier.y = 20;
        flier.old_y = 20;
        let sight = snapshot.boundary_sighting();
        assert_eq!(sight.bombs(), &[SightedObject::new(31, 140, 2)]);
        assert_eq!(sight.aircraft(), &[SightedObject::new(12, 20, 0)]);
        // The reading alone is enough to aim from, with no harness and no machine in sight, and
        // the two laws still disagree the way the rides measured: the bomb law answers the bomb
        // (column 31, row 140), the para law answers the lowest para (column 20, row 60).
        let muzzle = muzzle_at(snapshot.current_gun_angle).expect("an aimable angle has a muzzle");
        assert!(sight.aim_with(lead_nearest_threat).is_some());
        assert_eq!(
            sight.aim_with(shoot_bombs_first),
            angle_led_at(muzzle, SightedObject::new(31, 140, 2)),
            "the bomb law stopped preferring the bomb"
        );
        assert_eq!(
            sight.aim_with(lead_nearest_threat),
            angle_led_at(muzzle, SightedObject::new(20, 60, 1)),
            "the para law stopped answering the para"
        );
        assert_ne!(
            sight.aim_with(shoot_bombs_first),
            sight.aim_with(lead_nearest_threat),
            "the target order stopped mattering"
        );
    }

    #[test]
    fn a_countdown_para_is_not_a_target() {
        let mut snapshot = crate::state::DomainSnapshot {
            current_gun_angle: 28,
            ..crate::state::DomainSnapshot::default()
        };
        let para = &mut snapshot.paras[0];
        para.status = PARA_COUNTDOWN_STATUS;
        para.x = 20;
        para.y = 60;
        para.old_y = 59;
        assert!(
            snapshot.paras[0].is_countdown(),
            "the seeded record is no longer the countdown case"
        );
        let sight = snapshot.boundary_sighting();
        assert!(sight.paratroopers().is_empty());
        assert_eq!(sight.aim_with(lead_nearest_threat), None);
    }

    #[test]
    fn the_trigger_rules_ask_the_two_questions_p150a_measured() {
        // Before the `$42DF` arming neither rule presses: a shot the barrel cannot steer is not
        // a shot the hand aimed.
        let unarmed = TriggerSight {
            gun_under_paddle_control: false,
            shells_in_flight: 0,
        };
        assert!(!press_while_steerable(&unarmed));
        assert!(!press_when_chamber_clear(&unarmed));
        // Armed and empty, the two rules agree.
        let armed = TriggerSight {
            gun_under_paddle_control: true,
            shells_in_flight: 0,
        };
        assert!(press_while_steerable(&armed));
        assert!(press_when_chamber_clear(&armed));
        // With one of our own shells still in the air they part, and that is the whole
        // difference between the 1,340-frame ride and the 704-frame one.
        let busy = TriggerSight {
            gun_under_paddle_control: true,
            shells_in_flight: 1,
        };
        assert!(press_while_steerable(&busy));
        assert!(
            !press_when_chamber_clear(&busy),
            "the empty-chamber rule stopped waiting for the shell it fired"
        );
    }

    #[test]
    fn the_snapshot_reads_its_own_trigger_sight() {
        let mut snapshot = crate::state::DomainSnapshot::default();
        assert_eq!(snapshot.trigger_sight(), TriggerSight::default());
        snapshot.paddle_sel_flag = 1;
        snapshot.shells[0].active = 1;
        snapshot.shells[3].active = 1;
        let sight = snapshot.trigger_sight();
        assert!(sight.gun_under_paddle_control);
        assert_eq!(
            sight.shells_in_flight, 2,
            "the census stopped counting the shell records the machine says are live"
        );
    }

    #[test]
    fn the_wiring_lands_the_ask_on_every_other_boundary() {
        // The steering port carries the ask, and the ask survives the count: read back through
        // the machine's own normalization it is the angle the law named.
        for angle in aimable_angles() {
            let input = policy_input_for(GUN_ANGLE_MIN, STEERING_PADDLE, Some(angle), true);
            assert_eq!(crate::read_paddle_value(input.paddle_count), angle);
            assert_eq!(input.paddle_buttons, [true, true]);
            assert_eq!(
                input.keyboard, KEYBOARD_AT_REST,
                "a policy does not press keys"
            );
        }
        // Nothing to point at is not the same as no ask: the hand keeps asking for the angle it
        // is on, so a held frame reads back the barrel's own angle.
        for angle in aimable_angles() {
            let held = policy_input_for(angle, STEERING_PADDLE, None, false);
            assert_eq!(crate::read_paddle_value(held.paddle_count), angle);
            assert_eq!(held.paddle_buttons, [false, false]);
        }
        // The other half of `$42DE`'s alternation polls the port at rest, and a port at rest is
        // a hand at the **top** of the fan — `read_paddle_value(0)` is `$34`, not "hold still".
        let idle = policy_input_for(GUN_ANGLE_MIN, 0, Some(GUN_ANGLE_MIN), true);
        assert_eq!(idle.paddle_count, PADDLE_COUNT_AT_REST);
        assert_eq!(
            crate::read_paddle_value(PADDLE_COUNT_AT_REST),
            GUN_ANGLE_MAX
        );
        // An ask the fan cannot answer is not steered toward either.
        let above = policy_input_for(
            GUN_ANGLE_MIN,
            STEERING_PADDLE,
            Some(GUN_ANGLE_MAX + 1),
            false,
        );
        assert_eq!(above.paddle_count, PADDLE_COUNT_AT_REST);
    }

    #[test]
    fn a_pending_press_shares_the_policy_frame() {
        // 【P175a】The policy door and the keyboard door are the same door: a hand
        // that pressed has its strobe carried by `tick_with_policy` exactly as it is
        // carried by `Game::tick_from_hand`, and the two readings of the same
        // boundary — the session's, and the free wiring function's — differ by that
        // one field and no other.
        let mut game = crate::Game::opening_after_keyloop(
            crate::Bcd16::ZERO,
            crate::machine_shape::RestartInput {
                keyboard: 0xd9,
                paddle_counts: [0, 0],
            },
            crate::machine_shape::GunInput::default(),
        );
        assert_eq!(game.keyboard_reading(), KEYBOARD_AT_REST);

        game.press_key(0x20);
        assert_eq!(game.keyboard_reading(), 0xa0);
        let with_press = game.policy_input(Some(GUN_ANGLE_MIN), true);
        let without = policy_input_for(
            game.snapshot().current_gun_angle,
            game.snapshot().paddle_num,
            Some(GUN_ANGLE_MIN),
            true,
        );
        assert_eq!(
            with_press.keyboard, 0xa0,
            "the press rides the policy input"
        );
        assert_eq!(without.keyboard, KEYBOARD_AT_REST);
        assert_eq!(
            with_press.paddle_count, without.paddle_count,
            "the press is the only difference"
        );
        assert_eq!(with_press.paddle_buttons, without.paddle_buttons);

        // And the frame spends it: the next boundary reads the code without the
        // strobe, because `$4173` ran inside the frame that fired.
        let ran = game.tick_with_policy(aim_at_nearest_threat, press_while_steerable);
        assert_eq!(ran.keyboard, 0xa0);
        assert_eq!(game.keyboard_reading(), 0x20);
    }

    #[test]
    fn a_policy_frame_returns_the_input_it_ran_on() {
        // The seam a front end uses: nothing but the domain, one frame, and the input the frame
        // actually consumed comes back out rather than having to be re-derived.
        let mut game = crate::Game::opening_after_keyloop(
            crate::Bcd16::ZERO,
            crate::machine_shape::RestartInput {
                keyboard: 0xd9,
                paddle_counts: [0, 0],
            },
            crate::machine_shape::GunInput::default(),
        );
        let before = game.snapshot().clone();
        let expected = game.policy_input(
            before.boundary_sighting().aim_with(aim_at_nearest_threat),
            press_while_steerable(&before.trigger_sight()),
        );
        let ran = game.tick_with_policy(aim_at_nearest_threat, press_while_steerable);
        assert_eq!(
            ran, expected,
            "the frame did not run on the input it handed back"
        );
        // Which port the opening seam leaves polled decides this reading, and the seam says the
        // resting one: `$42DE` is 0 there, so the frame gets the rest count whatever the law
        // asked for — the hand's own port is polled on the *other* half of the alternation.
        assert_eq!(before.paddle_num, 0, "P136a's alternation, mid-tail");
        assert_eq!(
            crate::read_paddle_value(ran.paddle_count),
            GUN_ANGLE_MAX,
            "the resting port reads the top of the fan, not a hold"
        );
        assert_ne!(game.snapshot(), &before, "the frame did not run at all");
    }

    #[test]
    fn an_empty_reading_keeps_only_the_angle_it_was_built_with() {
        // 【P162b】The constructor a front end uses before anything has been dropped: the angle
        // survives, the three piles do not exist, and "empty" holds for the laws rather than
        // only for the accessors that print it.
        let sight = Sighting::new(GUN_ANGLE_MIN);
        assert_eq!(sight.gun_angle(), GUN_ANGLE_MIN);
        assert!(sight.paratroopers().is_empty());
        assert!(sight.aircraft().is_empty());
        assert!(sight.bombs().is_empty());
        assert_eq!(sight.aim_with(aim_at_nearest_threat), None);
        assert_eq!(sight.aim_with(lead_nearest_threat), None);
        assert_eq!(sight.aim_with(shoot_bombs_first), None);
    }
}

/// The row one record moved since **its own** previous frame, in the sign a law reads
/// (negative is upward). Both halves come from the record itself — `y` and the `old_y` mirror —
/// so a lead estimate never has to know a fall speed, and a record that has not moved reads 0.
fn row_change(row: u8, previous_row: u8) -> i8 {
    row.wrapping_sub(previous_row).cast_signed()
}

/// A [`BoundarySight`] that owns its records.
///
/// [`DomainSnapshot::boundary_sighting`] returns one of these rather than a borrow because the
/// snapshot stores **records** and a sight is a *projection* of them: the paras that have left
/// the aircraft, the live aircraft, the live bombs, each reduced to the three integers a law
/// may use. The projection is a handful of items at most (8 + 4 + 2 slots), so it is built
/// rather than indexed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sighting {
    gun_angle: u8,
    paratroopers: Vec<SightedObject>,
    aircraft: Vec<SightedObject>,
    bombs: Vec<SightedObject>,
}

impl Sighting {
    /// 【P162b】A reading that sees nothing yet, at the angle the boundary left the barrel.
    ///
    /// A front end needs this before the first frame has run — nothing has been dropped, so the
    /// only thing the boundary can hand on is the angle — and it should be able to build one
    /// without reaching into these fields. The ride harness used to spell the same starting
    /// state out of three empty vectors and the angle literal.
    pub fn new(gun_angle: u8) -> Self {
        Self {
            gun_angle,
            ..Self::default()
        }
    }

    /// The same reading as a borrow, which is what the laws of this module take.
    pub fn sight(&self) -> BoundarySight<'_> {
        BoundarySight {
            gun_angle: self.gun_angle,
            paratroopers: &self.paratroopers,
            aircraft: &self.aircraft,
            bombs: &self.bombs,
        }
    }

    /// Run one of this module's laws over this reading — the single call a front end needs to
    /// turn the domain's own state into an ask:
    /// `snapshot.boundary_sighting().aim_with(shoot_bombs_first)`.
    pub fn aim_with(&self, law: fn(&BoundarySight<'_>) -> Option<u8>) -> Option<u8> {
        law(&self.sight())
    }

    /// The barrel's angle as the boundary left it (`$42EA`).
    pub fn gun_angle(&self) -> u8 {
        self.gun_angle
    }

    /// The paras that have left the aircraft.
    pub fn paratroopers(&self) -> &[SightedObject] {
        &self.paratroopers
    }

    /// The live aircraft.
    pub fn aircraft(&self) -> &[SightedObject] {
        &self.aircraft
    }

    /// The live bombs.
    pub fn bombs(&self) -> &[SightedObject] {
        &self.bombs
    }
}

impl DomainSnapshot {
    /// 【P162a】Everything a hand may read on this boundary, read **out of the domain's own
    /// state**. Until now the only producer of a sight was `sabotage-semantic`'s test harness,
    /// which meant the laws of this module could be *run* by test code but not by a front end
    /// that has no emulator to ask.
    ///
    /// The three filters are the ledger's readings, not conveniences:
    /// * a para counts only once it has actually left the aircraft — the negative countdown
    ///   slots are still inside the plane and cannot be shot at ([`crate::Para::is_countdown`]);
    /// * [`SightedObject::row_change`] comes from each record's own `old_y` mirror, which is
    ///   what lets [`crosshair_led_for`] extrapolate a fall without hard-coding a speed;
    /// * a bomb's column is its `x_hi`, which the drop gate fills straight from the dropping
    ///   aircraft's column, so bombs and aircraft share the one column space
    ///   [`crate::x_pixel_to_column`] defines.
    pub fn boundary_sighting(&self) -> Sighting {
        Sighting {
            gun_angle: self.current_gun_angle,
            paratroopers: self
                .paras
                .iter()
                .filter(|para| para.is_active() && (para.is_chute() || para.is_freefall()))
                .map(|para| SightedObject::new(para.x, para.y, row_change(para.y, para.old_y)))
                .collect(),
            aircraft: self
                .fliers
                .iter()
                .filter(|flier| flier.is_active())
                .map(|flier| {
                    SightedObject::new(flier.x_column, flier.y, row_change(flier.y, flier.old_y))
                })
                .collect(),
            bombs: self
                .bombs
                .iter()
                .filter(|bomb| bomb.is_active())
                .map(|bomb| SightedObject::new(bomb.x_hi, bomb.y, row_change(bomb.y, bomb.old_y)))
                .collect(),
        }
    }
}

/// What the **trigger** half of a hand may read at a frame boundary. 【P163a】
///
/// P150a measured two rules over exactly these two readings and pinned what each buys:
/// firing only when the chamber is empty produces one shot every 21 frames — nobody's choice,
/// it is the flight time of the shell the rule waits for — and dies at frame **704**, while
/// holding the button from the arming frame presses on every remaining frame and still only
/// gets 284 shots out of the board, dying at frame **1,340** on a different scene. Both
/// numbers came from a ride in which the *rule* lived in the harness, so until now a front end
/// could aim with this module and could not fire with it.
///
/// Deliberately **no frame number**, for the same reason [`BoundarySight`] has none: P150a's
/// point was that the press comes from the model's own state, not from a counter the test
/// authors the wave with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriggerSight {
    /// `$42DF` has been written at least once, so the barrel answers to the paddle
    /// ([`DomainSnapshot::paddle_sel_flag`]). Pressing before that arming buys nothing the gun
    /// can use, which is why both rules ask this first.
    pub gun_under_paddle_control: bool,
    /// How many of the player's own shells are still in the air ([`DomainSnapshot::shells`]
    /// entries that [`crate::Shell::is_active`]). The one rule that reads it waits for zero.
    pub shells_in_flight: usize,
}

/// 【P150a】's **hold** rule: press on every frame the gun answers to the paddle. The densest
/// thing a hand can do, and still throttled by the machine to a shell every 4–8 frames.
#[must_use]
pub fn press_while_steerable(sight: &TriggerSight) -> bool {
    sight.gun_under_paddle_control
}

/// 【P150a】's **empty-chamber** rule: one shot at a time — press only when nothing of ours is
/// still in the air.
#[must_use]
pub fn press_when_chamber_clear(sight: &TriggerSight) -> bool {
    sight.gun_under_paddle_control && sight.shells_in_flight == 0
}

/// Which of the two paddle ports the hand sits on. `$42DE` (`paddle_num`) alternates inside the
/// reload tail at `$4094-$40A9` — it writes `paddle_num ← 0`, reads, writes `paddle_num ← 1`,
/// reads (P136a pins that pair for the opening) — and the game polls the paddle that byte
/// indexes, so a hand on port 1 lands its ask on **every other** boundary and the polled port
/// reads rest in between.
///
/// This is a **wiring** fact, not a rule of the game: it is how the board is plugged in, and it
/// is the one thing a front end has to state before [`Game::policy_input`] can turn an ask into
/// a [`GunInput`].
pub const STEERING_PADDLE: u8 = 1;

/// The count a resting paddle port answers with, which is what the other half of
/// [`STEERING_PADDLE`]'s alternation reads. Note what that count means downstream:
/// [`crate::read_paddle_value`] maps a count of zero to `$34`, the **top** of the fan, not to
/// "leave the barrel alone" — a port at rest is a hand at the stop, not an absent hand.
pub const PADDLE_COUNT_AT_REST: u8 = 0;

/// The `$C000` byte for a frame in which no key was stroked and none is held: bit 7 clear is
/// the machine's "no key" case (`BPL` at `$416F`).
const KEYBOARD_AT_REST: u8 = 0;

/// Turn a policy's two answers into the frame's [`GunInput`].
///
/// `angle_now` (`$42EA`) and `paddle_num` (`$42DE`) are the two snapshot readings the wiring
/// needs; they are arguments rather than a `&self` so a witness can ask the wiring questions
/// about a boundary a session would take a ride to reach.
///
/// * `ask` of `None` means the aiming law had nothing to point at. The hand does **not** stop
///   asking — it keeps asking for the angle it is already on, which is what
///   [`crate::updates`]' steering settles to anyway — so the ask becomes `angle_now`.
/// * an ask the fan cannot answer (nothing above [`GUN_ANGLE_MAX`] can) is not steered toward;
///   the polled port reads rest instead, which [`crate::read_paddle_value`] puts at the **top**
///   of the fan. That is the machine's reading, not a choice made here.
#[must_use]
pub fn policy_input_for(angle_now: u8, paddle_num: u8, ask: Option<u8>, pressed: bool) -> GunInput {
    let angle = ask.unwrap_or(angle_now);
    let paddle_count = if paddle_num == STEERING_PADDLE {
        paddle_count_for_angle(angle).unwrap_or(PADDLE_COUNT_AT_REST)
    } else {
        PADDLE_COUNT_AT_REST
    };
    GunInput {
        keyboard: KEYBOARD_AT_REST,
        paddle_count,
        paddle_buttons: [pressed, pressed],
    }
}

impl DomainSnapshot {
    /// 【P163a】The trigger half of the same boundary a [`BoundarySight`] is read from, so one
    /// snapshot can answer both of a policy's questions.
    #[must_use]
    pub fn trigger_sight(&self) -> TriggerSight {
        TriggerSight {
            gun_under_paddle_control: self.paddle_sel_flag != 0,
            shells_in_flight: self.shells.iter().filter(|shell| shell.is_active()).count(),
        }
    }
}

impl Game {
    /// The [`GunInput`] that carries a policy's two answers onto the next frame — see
    /// [`policy_input_for`], which does the work and takes the two snapshot readings by name so
    /// the wiring can be witnessed without a session.
    ///
    /// Built **before** the tick and returned, so a ride can log the decision it made instead
    /// of guessing it afterwards.
    ///
    /// 【P175a】the keyboard half comes from this session's own [`KeyLatch`], so a
    /// hand that pressed through [`Game::press_key`] fires through the policy path
    /// as well. [`policy_input_for`] — the free function, which is what the wiring
    /// witnesses interrogate — still answers the resting latch, and
    /// [`a_pending_press_shares_the_policy_frame`] pins that the pair differ by that
    /// one field and no other once something is pending.
    #[must_use]
    pub fn policy_input(&self, ask: Option<u8>, pressed: bool) -> GunInput {
        GunInput {
            keyboard: self.keyboard_reading(),
            ..policy_input_for(
                self.snapshot().current_gun_angle,
                self.snapshot().paddle_num,
                ask,
                pressed,
            )
        }
    }

    /// One frame with a player in the loop: read this boundary twice
    /// ([`DomainSnapshot::boundary_sighting`], [`DomainSnapshot::trigger_sight`]), let the two
    /// laws answer, and tick with what they asked for. Returns the input the frame ran on.
    ///
    /// This is the seam the ledger has asked for since P150a ("the rule lives in the harness,
    /// not in the domain — there is still no `PlayerPolicy` for a frontend to run"): from here a
    /// session needs no emulator to have a player. Which laws to run is still the caller's
    /// choice, and neither law is measured *here* — the frame counts they buy were measured on
    /// the board, in `sabotage-semantic`'s rides.
    pub fn tick_with_policy(
        &mut self,
        aim: fn(&BoundarySight<'_>) -> Option<u8>,
        trigger: fn(&TriggerSight) -> bool,
    ) -> GunInput {
        let sight = self.snapshot().trigger_sight();
        let pressed = trigger(&sight);
        let ask = self.snapshot().boundary_sighting().aim_with(aim);
        let wanted = policy_input_for(
            self.snapshot().current_gun_angle,
            self.snapshot().paddle_num,
            ask,
            pressed,
        );
        // ★【P181a】Only the paddle half is handed to the frame: `Game::tick` takes the keyboard
        // half from this session's own latch, which is what `Game::policy_input` reports too —
        // so the returned record is the one the frame ran on, field for field.
        self.tick(wanted.paddle_count, wanted.paddle_buttons)
    }
}

// ————————————————————————————————————————————————————————————————
// 【P189a】the shipped **volley** — the cadence every long ride in the ledger was measured
// with — given a home in the domain.
//
// Until now the law that actually played the game lived in `sabotage-semantic`'s harness
// (`domain_survival_bot_tests::decide`): cooldown arithmetic, the hands-off rule for the
// explode countdown, and the blind triangle sweep. That left a front end holding two aiming
// laws it could call ([`aim_at_nearest_threat`], [`lead_nearest_threat`], [`shoot_bombs_first`])
// and no shape of *play* — the one shape with a measured survival record was unreachable from
// outside the test crate. What moves here is the law and its constants; the frame counter it
// sweeps against stays with the caller, because it is the caller's clock (the latch's issued
// frames), not world state — see 【P121a】's note on why the sweep phase is bot state.
// ————————————————————————————————————————————————————————————————

/// `$4044` reads the space key (`$20`) as the trigger, and `fire_shell_step` charges one point
/// for every strobe of it — so the key is named by what it buys. The board answers a strobe
/// with [`crate::KEY_STROBE_BIT`] set; a policy names the **code** and the session's own
/// [`crate::KeyLatch`] raises the bit (【P175a】).
pub const FIRE_KEY: u8 = 0x20;
/// `0x44` ADDs to the gun angle. In the shell tables a **larger** angle shoots to the **left**
/// (angle `28` is vertical, `52` is `dx = −252`), so this key walks the muzzle leftward.
pub const ANGLE_RAISE_KEY: u8 = 0x44;
/// `0x46` SUBtracts from the gun angle — the rightward half of [`ANGLE_RAISE_KEY`]'s pair.
pub const ANGLE_LOWER_KEY: u8 = 0x46;

/// Frames between two trigger strobes, counted from the strobe. With the decrement-then-test
/// in [`next_volley_key`] this strobes **every other frame**; the variant sweep measured
/// sparser and denser rates both dying earlier (`the_policy_variant_sweep` holds the table).
pub const VOLLEY_COOLDOWN_FRAMES: u32 = 2;

/// Quarter period of the blind triangle sweep, in frames the policy has issued. The ledger
/// measured `p = 16/20/24/28/32/40` at 2,775/**5,128**/4,509/4,021/3,151/3,348 frames — every
/// one of them outlived every aiming variant and the triggerless control.
pub const SWEEP_QUARTER_FRAMES: u32 = 20;

/// What the volley laws are allowed to read at a boundary. Deliberately one bit: the shipped
/// cadence asks nothing else of the world, which is why it can play without a board.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VolleySight {
    /// `$42E8` — nonzero means the explode countdown owns this frame, and a hand that presses
    /// now spends the strobe on a gun that cannot answer.
    pub gun_owned_by_countdown: bool,
}

/// The volley's own memory between frames. Not world state: given the same memory and the same
/// [`VolleySight`] the law answers the same way, which is what lets the same law drive a
/// machine-free session and a ridden one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VolleyMemory {
    /// Frames to wait before the next strobe. [`next_volley_key`] burns one on **every** frame
    /// it is asked, including a frame the countdown owns — that order is the measured rule.
    pub frames_until_volley: u32,
}

impl VolleyMemory {
    /// A memory with no volley owed: the first frame asked is a trigger frame.
    #[must_use]
    pub fn at_rest() -> Self {
        Self::default()
    }
}

impl DomainSnapshot {
    /// The volley half of the same boundary a [`TriggerSight`] is read from.
    #[must_use]
    pub fn volley_sight(&self) -> VolleySight {
        VolleySight {
            gun_owned_by_countdown: self.exploding_gun_counter != 0,
        }
    }
}

/// One frame of the **shipped cadence**: burn a cooldown tick, keep both hands off a frame the
/// explode countdown owns, otherwise pull the trigger when the cooldown is spent, and steer the
/// triangle sweep in between.
///
/// `issued` is the caller's clock — how many frames this policy has been asked for. It is a
/// parameter rather than a field so the sweep's phase stays where 【P121a】 measured it (with
/// the latch that carries it), and the law itself stays a function of (memory, sight, clock).
#[must_use]
pub fn next_volley_key(memory: &mut VolleyMemory, sight: &VolleySight, issued: u32) -> Option<u8> {
    memory.frames_until_volley = memory.frames_until_volley.saturating_sub(1);
    if sight.gun_owned_by_countdown {
        return None;
    }
    if memory.frames_until_volley == 0 {
        memory.frames_until_volley = VOLLEY_COOLDOWN_FRAMES;
        return Some(FIRE_KEY);
    }
    Some(match (issued / SWEEP_QUARTER_FRAMES) % 4 {
        0 | 1 => ANGLE_LOWER_KEY,
        _ => ANGLE_RAISE_KEY,
    })
}

/// 【P121a】's second shape (tuning-ledger row 0): the cadence **alone** — no steering, and no
/// hands-off rule for the explode countdown, so the barrel stays wherever the game left it and
/// the volley fires into one column. Note the order difference from [`next_volley_key`]: this
/// shape **tests before it decrements**, so a strobe re-arms the counter and then takes two idle
/// frames to reach zero again — a volley every **third** frame against the shipped every second.
/// Sparser fire, no fan, and no respect for the countdown: the ledger's worse player at 1,318
/// frames against the shipped 5,128.
#[must_use]
pub fn next_cadence_only_key(memory: &mut VolleyMemory) -> Option<u8> {
    if memory.frames_until_volley == 0 {
        memory.frames_until_volley = VOLLEY_COOLDOWN_FRAMES;
        return Some(FIRE_KEY);
    }
    memory.frames_until_volley = memory.frames_until_volley.saturating_sub(1);
    None
}

#[cfg(test)]
mod volley_tests {
    use super::{
        next_cadence_only_key, next_volley_key, VolleyMemory, VolleySight, ANGLE_LOWER_KEY,
        ANGLE_RAISE_KEY, FIRE_KEY, SWEEP_QUARTER_FRAMES, VOLLEY_COOLDOWN_FRAMES,
    };

    const QUIET: VolleySight = VolleySight {
        gun_owned_by_countdown: false,
    };
    const BUSY: VolleySight = VolleySight {
        gun_owned_by_countdown: true,
    };

    /// The shipped cadence alternates: a strobe, one steer frame, a strobe again. This is the
    /// shape the survival ledger measured as the survivor, stated as a law rather than as a
    /// ride's frame log.
    #[test]
    fn the_volley_alternates_with_one_steer_frame() {
        let mut memory = VolleyMemory::at_rest();
        let frames: Vec<Option<u8>> = (0..6)
            .map(|f| next_volley_key(&mut memory, &QUIET, f))
            .collect();
        assert_eq!(
            frames,
            vec![
                Some(FIRE_KEY),
                Some(ANGLE_LOWER_KEY),
                Some(FIRE_KEY),
                Some(ANGLE_LOWER_KEY),
                Some(FIRE_KEY),
                Some(ANGLE_LOWER_KEY),
            ],
            "a cadence that stopped alternating would buy a different volley rate than the one the rides measured"
        );
    }

    /// A frame the explode countdown owns gets **no key** — and the cooldown still burns, so the
    /// volley resumes on the first frame the gun can be aimed again instead of losing its place.
    #[test]
    fn a_countdown_frame_loses_the_hand_not_the_cadence() {
        let mut memory = VolleyMemory::at_rest();
        assert_eq!(next_volley_key(&mut memory, &QUIET, 0), Some(FIRE_KEY));
        assert_eq!(
            memory.frames_until_volley, VOLLEY_COOLDOWN_FRAMES,
            "the strobe re-arms the cooldown on the frame it fires"
        );
        assert_eq!(
            next_volley_key(&mut memory, &BUSY, 1),
            None,
            "a press spent on a destroyed gun buys nothing the gun can use"
        );
        assert_eq!(
            memory.frames_until_volley,
            VOLLEY_COOLDOWN_FRAMES - 1,
            "the countdown frame still burns its cooldown tick (decrement-then-test)"
        );
        assert_eq!(
            next_volley_key(&mut memory, &BUSY, 2),
            None,
            "a second countdown frame spends the last tick and still gets no key"
        );
        assert_eq!(
            next_volley_key(&mut memory, &QUIET, 3),
            Some(FIRE_KEY),
            "the volley resumes on the first frame the gun is aimable again"
        );
    }

    /// The frames the volley does not own are the blind triangle sweep: two quarters on one
    /// flank, two on the other, so a full period returns the barrel to the flank it left from.
    /// The harness witness `the_sweep_walks_a_triangle` measures the same shape on the ridden
    /// clock; this one states it as the law's own behaviour.
    #[test]
    fn the_sweep_turns_after_two_quarters_and_closes() {
        let mut memory = VolleyMemory::at_rest();
        let keys: Vec<Option<u8>> = (0..SWEEP_QUARTER_FRAMES * 8)
            .map(|frame| next_volley_key(&mut memory, &QUIET, frame))
            .collect();
        let steer: Vec<u8> = keys
            .iter()
            .copied()
            .flatten()
            .filter(|key| *key != FIRE_KEY)
            .collect();
        assert!(
            steer
                .iter()
                .all(|key| *key == ANGLE_LOWER_KEY || *key == ANGLE_RAISE_KEY),
            "a frame between volleys is spent steering, never idling"
        );
        let lowers = steer.iter().filter(|key| **key == ANGLE_LOWER_KEY).count();
        let raises = steer.iter().filter(|key| **key == ANGLE_RAISE_KEY).count();
        assert_eq!(
            lowers, raises,
            "the sweep spends equal time in each half of the fan"
        );
        let last_quarter_two = usize::try_from(SWEEP_QUARTER_FRAMES * 2 - 1).unwrap();
        let first_quarter_three = usize::try_from(SWEEP_QUARTER_FRAMES * 2 + 1).unwrap();
        assert_eq!(
            keys[last_quarter_two],
            Some(ANGLE_LOWER_KEY),
            "still on the flank it started from at the end of the second quarter"
        );
        assert_eq!(
            keys[first_quarter_three],
            Some(ANGLE_RAISE_KEY),
            "the sweep turns only after two quarters, not after one"
        );
        let one_period_later = usize::try_from(SWEEP_QUARTER_FRAMES * 4 + 1).unwrap();
        assert_eq!(
            keys[one_period_later],
            Some(ANGLE_LOWER_KEY),
            "the triangle is closed: a full period hands back the flank it left from"
        );
    }

    /// The second shape never steers — every key it issues is the trigger — and because it
    /// tests before it decrements, its volley is a frame sparser than the shipped one.
    #[test]
    fn the_cadence_only_shape_never_steers() {
        let mut memory = VolleyMemory::at_rest();
        let keys: Vec<Option<u8>> = (0..7).map(|_| next_cadence_only_key(&mut memory)).collect();
        assert_eq!(
            keys,
            vec![
                Some(FIRE_KEY),
                None,
                None,
                Some(FIRE_KEY),
                None,
                None,
                Some(FIRE_KEY),
            ],
            "no hand on the barrel, and one frame sparser than the shipped cadence"
        );
    }
}
