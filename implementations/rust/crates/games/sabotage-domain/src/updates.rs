//! D4: fixed-step entity updates (in progress).
//!
//! Each function here re-expresses the per-frame entity update of one
//! compatibility routine as a pure state transition over the domain records.
//! Rendering side effects (HIRES XOR draws, the rotor-speaker loop) stay out
//! of the domain model by design; the cited routine entry lets
//! `sabotage-semantic` diff the entity-state result of the same frame.

use crate::entities::Flier;
use crate::state::FLIER_SLOTS;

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
}
