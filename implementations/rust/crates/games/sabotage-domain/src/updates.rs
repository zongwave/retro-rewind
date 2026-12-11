//! D4: fixed-step entity updates (in progress).
//!
//! Each function here re-expresses the per-frame entity update of one
//! compatibility routine as a pure state transition over the domain records.
//! Rendering side effects (HIRES XOR draws, the rotor-speaker loop) stay out
//! of the domain model by design; the cited routine entry lets
//! `sabotage-semantic` diff the entity-state result of the same frame.

use crate::entities::{Bomb, Flier, Para};
use crate::state::{BOMB_SLOTS, FLIER_SLOTS, PARA_SLOTS};

/// Counters `$628A` recomputes from scratch at the start of every frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlierFrame {
    /// `$6429`: active records with status `1..=5` (helicopters). Internal to
    /// the compatibility backend (rotor-sound delay); not exported.
    pub helicopter_count: u8,
    /// `$42D5`: active records with status `>= 6` (bombers). Exported as
    /// `DomainSnapshot::active_bomber_count`.
    pub bomber_count: u8,
}

/// `$628A-$6367`: advance the four flier records by one frame.
///
/// Per slot, in the original order:
/// 1. `old_status <- status`;
/// 2. recount — the routine zeroes `$6429`/`$42D5` before the loop, so the
///    counts always describe the records as they are at frame start (a record
///    retired by this frame's motion is still counted);
/// 3. mirror the pre-motion position into `old_x_pixel`, `old_y` and
///    `old_x_column` (the sprite erase needs them);
/// 4. integrate `x_pixel` with `x_velocity` through the original's single-tile
///    7-pixel wrap: a rightward move wraps when the wrapped sum is `>= 7`
///    (`x_column++`), a leftward move when the ADC result has bit 7 set
///    (`x_column--`). Velocities whose magnitude reaches 7 can leave
///    `x_pixel` outside `0..=6`; the original does not clamp, and neither
///    does this mirror;
/// 5. retire: `status` clears when the post-motion column lies in `43..=252`
///    (off the right edge, or wrapped around past the left edge); columns
///    `>= 253` survive;
/// 6. integrate `y` with `y_velocity` — also for records retired this frame.
pub fn update_fliers(fliers: &mut [Flier; FLIER_SLOTS]) -> FlierFrame {
    let mut frame = FlierFrame::default();
    for flier in fliers.iter_mut() {
        flier.old_status = flier.status;

        if flier.status != 0 {
            if flier.status >= 6 {
                frame.bomber_count = frame.bomber_count.wrapping_add(1);
            } else {
                frame.helicopter_count = frame.helicopter_count.wrapping_add(1);
            }
        }

        flier.old_x_pixel = flier.x_pixel;
        flier.old_y = flier.y;
        flier.old_x_column = flier.x_column;

        let sum = flier.x_pixel.wrapping_add(flier.x_velocity);
        let (x_pixel, x_column) = if flier.x_velocity & 0x80 != 0 {
            if sum & 0x80 != 0 {
                (sum.wrapping_add(7), flier.x_column.wrapping_sub(1))
            } else {
                (sum, flier.x_column)
            }
        } else if sum >= 7 {
            (sum.wrapping_sub(7), flier.x_column.wrapping_add(1))
        } else {
            (sum, flier.x_column)
        };
        flier.x_pixel = x_pixel;
        flier.x_column = x_column;

        if (43..=252).contains(&x_column) {
            flier.status = 0;
        }

        flier.y = flier.y.wrapping_add(flier.y_velocity);
    }
    frame
}

/// Number of entries in the machine-adjudicated bomb velocity tables.
///
/// `sabotage_js/docs/DISASSEMBLY.md` lists `bomb_dx` (`$6B5B`) and `bomb_dy`
/// (`$6B91`) as two back-to-back 54-byte blocks ending exactly at `$6B90` and
/// `$6BC6` (just before `bomb_offsets` at `$6BC7`); the sparse post-boot RAM
/// image in `sabotage-semantic`'s `data.rs` carries the same bytes. The older
/// "16 bytes" note in `LAYOUT.md` was stale and has been corrected.
pub const BOMB_VELOCITY_STEPS: usize = 54;

/// `$6B5B`: horizontal speed component applied to an active bomb, indexed by
/// [`Bomb::velocity_index`]. Values stay in `0..=3`; the profile decays
/// towards zero (a drag-like ramp adjudicated from the post-boot RAM image).
pub const BOMB_DX: [u8; BOMB_VELOCITY_STEPS] = [
    0x03, 0x02, 0x03, 0x03, 0x03, 0x03, 0x02, 0x03, 0x02, 0x03, 0x02, 0x02, 0x03, 0x02, 0x02, 0x02,
    0x02, 0x02, 0x02, 0x02, 0x01, 0x02, 0x02, 0x01, 0x02, 0x01, 0x02, 0x01, 0x01, 0x01, 0x01, 0x02,
    0x01, 0x00, 0x01, 0x01, 0x01, 0x01, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

/// `$6B91`: vertical speed component applied to an active bomb, indexed by
/// [`Bomb::velocity_index`]. Values stay in `1..=5`; the profile ramps
/// upwards (a gravity-like ramp). Every entry is `>= 1`, which is what keeps
/// the [`update_bombs`] index contract reachable (see there).
pub const BOMB_DY: [u8; BOMB_VELOCITY_STEPS] = [
    0x01, 0x01, 0x01, 0x01, 0x01, 0x02, 0x01, 0x02, 0x02, 0x01, 0x02, 0x02, 0x02, 0x02, 0x03, 0x02,
    0x02, 0x03, 0x02, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x03, 0x04, 0x03, 0x04, 0x03, 0x04,
    0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x05, 0x04, 0x05, 0x05, 0x04, 0x05, 0x05, 0x05, 0x05,
    0x05, 0x05, 0x05, 0x05, 0x05, 0x05,
];

/// Counters `$69D6` recomputes from scratch at the start of every frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BombFrame {
    /// `$6CD7`: bomb records with a nonzero status at frame start (counted
    /// before the motion/detonation checks, so a bomb retiring this frame is
    /// still counted). Not exported by `DomainSnapshot`; the tick drops it.
    pub active_count: u8,
}

/// `$69D6-$6A86`: advance the two bomb records by one frame (motion slice).
///
/// Per slot, in the original order:
/// 1. `old_status <- status`;
/// 2. a record with `status == 0` stops here — unlike the flier records, an
///    inactive bomb is neither mirrored nor integrated;
/// 3. count the record (`$6CD7`);
/// 4. mirror `x_hi`, then `x_lo` (the sprite erase needs them);
/// 5. integrate `x_lo` with `BOMB_DX[velocity_index]`, direction from the
///    sign bit of `status` (`bmi`): a rightward move wraps when the sum is
///    `>= 7` (`x_hi++`), a leftward move when the subtraction borrows
///    (`x_hi--`). As with the fliers, pixels outside `0..=6` are not clamped
///    and a move larger than one tile wraps only once, exactly like the
///    original's single `sbc #$07` / `adc #$07`;
/// 6. `velocity_index += 1` (u8 wrap);
/// 7. mirror `old_y`, then integrate `y` with `BOMB_DY[velocity_index]`.
///
/// Step 7 uses the **same, pre-increment** index as step 5: the original
/// latches `vel_idx` into `Y` at `$6A19`, increments the RAM byte at `$6A51`,
/// and reads `bomb_dy,Y` at `$6A5B` without reloading `Y` — the machine
/// adjudication both the JS idiom layer and the semantic trace agree on. The
/// stored index only takes effect on the next frame.
///
/// Detonation (`y >= $9B` with a video-contact flag or `y >= $AC`, the
/// shrapnel tail and the `$42E8` gun-explosion timer) is deliberately **not**
/// part of this slice: the video-contact flag (`$81`) has no domain contract
/// yet and the shrapnel tail belongs to the shrapnel slice. Fixtures keep the
/// records below the detonation floor until that slice lands.
///
/// # Index contract
///
/// `velocity_index` must be `< BOMB_VELOCITY_STEPS`; out-of-range indices
/// panic rather than silently diverge from the machine. The state is
/// unreachable through the game's own lifecycle: every `BOMB_DY` entry is
/// `>= 1`, so `y` strictly increases while a bomb is active; from the lowest
/// drop row the accumulated ramp reaches the `$AC` (172) detonation floor no
/// later than the 54th active frame, and a detonation clears `status` before
/// the next frame can integrate again. Every lookup therefore uses an index
/// of at most 53 — entry 53 itself is only ever read on the detonation frame,
/// which the motion slice does not model.
pub fn update_bombs(bombs: &mut [Bomb; BOMB_SLOTS]) -> BombFrame {
    let mut frame = BombFrame::default();
    for bomb in bombs.iter_mut() {
        bomb.old_status = bomb.status;
        if bomb.status == 0 {
            continue;
        }
        frame.active_count = frame.active_count.wrapping_add(1);

        bomb.old_x_hi = bomb.x_hi;
        bomb.old_x_lo = bomb.x_lo;

        let index = bomb.velocity_index as usize;
        debug_assert!(index < BOMB_VELOCITY_STEPS, "velocity_index out of table");
        let (x_lo, x_hi) = if bomb.is_left() {
            let difference = bomb.x_lo.wrapping_sub(BOMB_DX[index]);
            if difference > bomb.x_lo {
                // The SBC borrowed: wrap into the previous tile.
                (difference.wrapping_add(7), bomb.x_hi.wrapping_sub(1))
            } else {
                (difference, bomb.x_hi)
            }
        } else {
            let sum = bomb.x_lo.wrapping_add(BOMB_DX[index]);
            if sum >= 7 {
                // The CMP #$07 saw an overflow of the current tile.
                (sum.wrapping_sub(7), bomb.x_hi.wrapping_add(1))
            } else {
                (sum, bomb.x_hi)
            }
        };
        bomb.x_lo = x_lo;
        bomb.x_hi = x_hi;

        bomb.velocity_index = bomb.velocity_index.wrapping_add(1);
        bomb.old_y = bomb.y;
        bomb.y = bomb.y.wrapping_add(BOMB_DY[index]);
    }
    frame
}

/// `$4ABE-$4BC2`: advance the eight para records by one frame (motion slice).
///
/// Per slot, in the original order:
/// 1. mirror `old_y <- y` and `old_status <- status` — both unconditionally,
///    even for inactive records (the erase draw needs them);
/// 2. a record with `status == 0` stops here (the routine jumps straight to
///    the erase/draw block, which is rendering only);
/// 3. an open chute (`status > 0`) descends one row;
/// 4. free fall or pre-chute countdown (`status < 0`) drops three rows, and
///    the countdown byte decays by one unless it is `$FF` (free fall without
///    a chute). The decay is plain u8 subtraction: a countdown of `$80`
///    decays to `$7F`, which the sign bit reads as an open chute from the
///    next frame on — the machine-adjudicated flip, reproduced here;
/// 5. store the integrated `y`.
///
/// Landing resolution (the routine compares `y` against `stop_row[ground]`
/// from `$4D4A` — 16 entries, `$B4` (180) for ground 0 decaying with ground
/// height — clamps, clears `status`/`old_status`, adjusts the ground column,
/// scores, and tails into `explode_para`) is deliberately **not** part of
/// this slice: the shrapnel spawn rule (`add_shrapnel`, `$510E`) has no
/// domain model yet. Fixtures keep every record above its stop row until
/// that lands. The para-para collision rule lives in the erase draw's
/// `check_fall_hit` probe (same column, `y` window `[y-4, y+9]`, the updating
/// record excluded, hit marks `$FF` and spawns shrapnel); it is registered
/// here as pending evidence and kept out of fixtures by distinct columns.
///
/// Note: the JS idiom comment "five para records" is stale — the loop bound
/// `$28` with stride 5 walks eight records, matching `PARA_SLOTS`.
pub fn update_paras(paras: &mut [Para; PARA_SLOTS]) {
    for para in paras.iter_mut() {
        para.old_y = para.y;
        para.old_status = para.status;
        if para.status == 0 {
            continue;
        }
        if para.is_chute() {
            para.y = para.y.wrapping_add(1);
        } else {
            if para.is_countdown() {
                para.status = para.status.wrapping_sub(1);
            }
            para.y = para.y.wrapping_add(3);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flier(
        status: u8,
        old_status: u8,
        y: u8,
        x_column: u8,
        x_pixel: u8,
        x_velocity: u8,
        y_velocity: u8,
    ) -> Flier {
        Flier {
            old_status,
            old_y: 0,
            old_x_column: 0,
            old_x_pixel: 0,
            status,
            y,
            x_column,
            x_pixel,
            x_velocity,
            y_velocity,
        }
    }

    #[test]
    fn inactive_records_are_mirrored_but_not_counted() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(0, 0, 30, 10, 3, 0, 0);
        let frame = update_fliers(&mut fliers);
        assert_eq!(frame, FlierFrame::default());
        assert_eq!(fliers[0].old_status, 0);
        assert_eq!(fliers[0].x_column, 10);
        assert_eq!(fliers[0].x_pixel, 3);
        assert_eq!(fliers[0].y, 30);
    }

    #[test]
    fn rightward_move_wraps_one_tile() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(2, 2, 30, 10, 6, 1, 0);
        let frame = update_fliers(&mut fliers);
        assert_eq!(frame.helicopter_count, 1);
        assert_eq!(fliers[0].x_column, 11);
        assert_eq!(fliers[0].x_pixel, 0);
        assert_eq!(fliers[0].old_x_column, 10);
        assert_eq!(fliers[0].old_x_pixel, 6);
        assert_eq!(fliers[0].old_status, 2);
    }

    #[test]
    fn leftward_move_wraps_one_tile() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(4, 4, 30, 10, 0, 0xff, 0);
        update_fliers(&mut fliers);
        assert_eq!(fliers[0].x_column, 9);
        assert_eq!(fliers[0].x_pixel, 6);
    }

    #[test]
    fn leftward_move_without_borrow_keeps_the_column() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(4, 4, 30, 10, 5, 0xfd, 0);
        update_fliers(&mut fliers);
        assert_eq!(fliers[0].x_column, 10);
        assert_eq!(fliers[0].x_pixel, 2);
    }

    #[test]
    fn bomber_and_helicopter_counts_are_separate() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(6, 0, 20, 5, 1, 1, 0);
        fliers[1] = flier(8, 0, 20, 5, 1, 0xff, 0);
        fliers[2] = flier(2, 0, 20, 5, 1, 1, 0);
        fliers[3] = flier(5, 0, 20, 5, 1, 1, 0);
        let frame = update_fliers(&mut fliers);
        assert_eq!(frame.bomber_count, 2);
        assert_eq!(frame.helicopter_count, 2);
    }

    #[test]
    fn retiring_records_are_still_counted() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(6, 0, 20, 42, 6, 1, 0);
        let frame = update_fliers(&mut fliers);
        assert_eq!(frame.bomber_count, 1);
        assert_eq!(fliers[0].status, 0);
        assert_eq!(fliers[0].x_column, 43);
    }

    #[test]
    fn retirement_window_is_43_to_252() {
        for (column, alive) in [
            (42u8, true),
            (43, false),
            (252, false),
            (253, true),
            (255, true),
            (0, true),
        ] {
            let mut fliers = [Flier::default(); FLIER_SLOTS];
            fliers[0] = flier(2, 0, 20, column, 0, 0, 0);
            update_fliers(&mut fliers);
            assert_eq!(
                fliers[0].status != 0,
                alive,
                "column {column} (velocity 0 cannot move it)"
            );
        }
    }

    #[test]
    fn leftward_wrap_past_column_zero_retires_after_one_lap() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(4, 0, 20, 0, 0, 0xff, 0);
        update_fliers(&mut fliers);
        assert_eq!(fliers[0].x_column, 255);
        assert_eq!(fliers[0].x_pixel, 6);
        assert_ne!(fliers[0].status, 0);
        for _ in 0..212 {
            update_fliers(&mut fliers);
        }
        assert_eq!(fliers[0].status, 0);
    }

    #[test]
    fn large_velocity_reproduces_the_unclamped_wrap() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(2, 0, 20, 10, 6, 8, 0);
        update_fliers(&mut fliers);
        assert_eq!(fliers[0].x_column, 11);
        assert_eq!(fliers[0].x_pixel, 7);

        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(4, 0, 20, 10, 0, 0x80, 0);
        update_fliers(&mut fliers);
        assert_eq!(fliers[0].x_column, 9);
        assert_eq!(fliers[0].x_pixel, 0x87);
    }

    #[test]
    fn vertical_integration_is_unconditional() {
        let mut fliers = [Flier::default(); FLIER_SLOTS];
        fliers[0] = flier(2, 0, 250, 10, 0, 0, 3);
        fliers[1] = flier(0, 0, 250, 10, 0, 0, 3);
        update_fliers(&mut fliers);
        assert_eq!(fliers[0].y, 253);
        assert_eq!(fliers[0].old_y, 250);
        assert_eq!(fliers[1].y, 253);
    }

    #[test]
    fn multi_frame_sequence_mirrors_the_old_fields() {
        let mut domain = [Flier::default(); FLIER_SLOTS];
        domain[0] = flier(2, 2, 40, 20, 5, 1, 0xff);
        // One pixel per frame: the incremental single-tile wrap must equal
        // the true position `start + n` divided into column/pixel.
        let start = 20u16 * 7 + 5;
        for step in 0..5u16 {
            update_fliers(&mut domain);
            let moved = start + step + 1;
            let f = &domain[0];
            assert_eq!(f.old_status, 2);
            assert_eq!(f.x_column, u8::try_from(moved / 7).unwrap());
            assert_eq!(f.x_pixel, u8::try_from(moved % 7).unwrap());
            assert_eq!(u16::from(f.y), 40 - step - 1);
        }
    }

    fn bomb(status: u8, y: u8, column: u8, pixel: u8, vel_idx: u8) -> Bomb {
        Bomb {
            old_status: 0,
            old_x_lo: 0,
            old_x_hi: 0,
            old_y: 0,
            status,
            x_lo: pixel,
            x_hi: column,
            y,
            velocity_index: vel_idx,
        }
    }

    #[test]
    fn inactive_bombs_are_neither_mirrored_nor_integrated() {
        // The structural difference from the fliers: a zero status stops the
        // record after the `old_status` copy.
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0] = Bomb {
            old_status: 5,
            old_x_lo: 1,
            old_x_hi: 2,
            old_y: 3,
            status: 0,
            x_lo: 4,
            x_hi: 5,
            y: 6,
            velocity_index: 7,
        };
        let frame = update_bombs(&mut bombs);
        assert_eq!(frame, BombFrame::default());
        assert_eq!(bombs[0].old_status, 0);
        assert_eq!(
            (bombs[0].old_x_lo, bombs[0].old_x_hi, bombs[0].old_y),
            (1, 2, 3)
        );
        assert_eq!(
            (
                bombs[0].x_lo,
                bombs[0].x_hi,
                bombs[0].y,
                bombs[0].velocity_index
            ),
            (4, 5, 6, 7)
        );
    }

    #[test]
    fn rightward_bomb_wraps_one_tile_and_steps_the_index() {
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0] = bomb(1, 100, 10, 6, 0);
        let frame = update_bombs(&mut bombs);
        assert_eq!(frame.active_count, 1);
        assert_eq!(bombs[0].x_lo, 2);
        assert_eq!(bombs[0].x_hi, 11);
        assert_eq!(bombs[0].velocity_index, 1);
        assert_eq!(bombs[0].y, 101);
        assert_eq!(bombs[0].old_y, 100);
        assert_eq!(bombs[0].old_status, 1);
        assert_eq!((bombs[0].old_x_lo, bombs[0].old_x_hi), (6, 10));
    }

    #[test]
    fn leftward_bomb_borrows_into_the_previous_tile() {
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0] = bomb(0xff, 100, 10, 0, 0);
        update_bombs(&mut bombs);
        assert_eq!(bombs[0].x_lo, 4);
        assert_eq!(bombs[0].x_hi, 9);
    }

    #[test]
    fn the_dy_step_uses_the_pre_increment_index() {
        // The original latches `vel_idx` into Y before the increment and reads
        // `bomb_dy,Y` without reloading it: this frame uses entry 5 (dx=3,
        // dy=2) and stores index 6.
        let mut bombs = [Bomb::default(); BOMB_SLOTS];
        bombs[0] = bomb(1, 50, 10, 0, 5);
        update_bombs(&mut bombs);
        assert_eq!(bombs[0].x_lo, 3);
        assert_eq!(bombs[0].y, 52);
        assert_eq!(bombs[0].velocity_index, 6);
    }

    #[test]
    fn both_active_bombs_are_counted() {
        let mut bombs = [bomb(1, 100, 10, 0, 0), bomb(0x80, 120, 20, 3, 2)];
        let frame = update_bombs(&mut bombs);
        assert_eq!(frame.active_count, 2);
        // Left flight, x_lo == dx: the SBC does not borrow, the column stays.
        assert_eq!(bombs[1].x_lo, 0);
        assert_eq!(bombs[1].x_hi, 20);
        assert_eq!(bombs[1].y, 121);
    }
}
