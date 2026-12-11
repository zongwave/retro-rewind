//! D4: the fixed-step frame clock (in progress).
//!
//! One [`tick`] call advances the domain model by exactly one game frame —
//! the unit of time the compatibility backend uses at its `$40B4` main-loop
//! boundary — without CPU cycles, bus accesses or soft switches.
//!
//! Migration is per subsystem, and each migrated subsystem is diffed against
//! its compatibility routine in `sabotage-semantic` before the tick adopts
//! it. Migrated so far:
//!
//! - `$628A` flier update: motion, retirement, bomber/helicopter counting.
//! - `$69D6` bomb update: motion slice (the detonation tail is pending).
//! - `$4ABE` paratrooper update: motion + landing (SafeLanding / collateral,
//!   with `explode_para` → `add_shrapnel` `$510E` for the shrapnel bursts).
//!
//! Not yet migrated (each will land as its own diffed slice): `$58F8`
//! saboteur walk, `$52EE` shrapnel update, the `$69D6` detonation tail, the
//! `$441C`/`$6928`/`$619A` drop and create gates as frame events, turret
//! rotation with its input port, and the score/wave counters.
//!
//! `$5EAC` shell update joined the tick as a motion-only slice: the screen
//! probe that retires shells on para/bomb/flier hits reads HIRES and stays
//! out of the domain model (the collision rules live in `rules.rs`).

use crate::state::DomainSnapshot;
use crate::updates::{update_bombs, update_fliers, update_paras, update_shells, ParaWorld};

/// Advance the domain model by one fixed-step frame.
///
/// `$628A` zeroes and recounts `$42D5`/`$6429` from the flier records, so the
/// tick writes the bomber count back into the snapshot. The helicopter count
/// (`$6429`) only drives the compatibility backend's rotor sound and is not
/// part of the domain contract, so the tick drops it.
///
/// `$69D6` recomputes `$6CD7` (the active-bomb count) the same way; it is not
/// exported by `DomainSnapshot`, so the tick drops the bomb-frame event too.
///
/// The `$4ABE` landing branch writes its shared state back through
/// [`ParaWorld`]: the ground column, the shrapnel slots, the BCD score, the
/// RNG and the spawn cursor all live in the snapshot; the sound events and
/// the draw latch stay dropped like the rotor counters.
///
/// `$5EAC` advances the shells with the snapshot's `is_steerable` and
/// `current_gun_angle`; the machine's per-step screen probe (the para/bomb/
/// flier parity tests) reads HIRES and is not modelled, so domain shells
/// only retire at the `x_hi == 0` / `y_hi >= $BE` boundaries.
pub fn tick(snapshot: &mut DomainSnapshot) {
    let frame = update_fliers(&mut snapshot.fliers);
    snapshot.active_bomber_count = frame.bomber_count;
    // The `$69D6` frame event (`$6CD7`) is not exported; drop it like `$6429`.
    update_bombs(&mut snapshot.bombs);
    update_paras(
        &mut snapshot.paras,
        &mut ParaWorld {
            ground: &mut snapshot.ground,
            shrapnel: &mut snapshot.shrapnel,
            score: &mut snapshot.score,
            rng: &mut snapshot.rng_state,
            shrapnel_cursor: &mut snapshot.shrapnel_cursor,
        },
    );
    update_shells(
        &mut snapshot.shells,
        snapshot.is_steerable,
        snapshot.current_gun_angle,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{Bomb, Flier, Para, Shell};
    use crate::score::Fixed8x8;
    use crate::state::{BOMB_SLOTS, FLIER_SLOTS, PARA_SLOTS, SHELL_SLOTS};

    #[test]
    fn tick_on_an_empty_snapshot_is_a_no_op_beyond_the_counters() {
        let mut snapshot = DomainSnapshot::default();
        let before = snapshot.clone();
        tick(&mut snapshot);
        assert_eq!(snapshot, before);
        assert_eq!(snapshot.active_bomber_count, 0);
    }

    #[test]
    fn tick_advances_fliers_and_refreshes_the_bomber_count() {
        let mut snapshot = DomainSnapshot {
            // Stale on purpose: the flier recount overwrites it.
            active_bomber_count: 7,
            ..DomainSnapshot::default()
        };
        snapshot.fliers[0] = Flier {
            status: 8,
            x_column: 10,
            x_pixel: 6,
            x_velocity: 1,
            y_velocity: 2,
            ..Flier::default()
        };
        tick(&mut snapshot);
        assert_eq!(snapshot.active_bomber_count, 1);
        assert_eq!(snapshot.fliers[0].x_column, 11);
        assert_eq!(snapshot.fliers[0].x_pixel, 0);
        assert_eq!(snapshot.fliers[0].y, 2);
        assert_eq!(snapshot.fliers[FLIER_SLOTS - 1], Flier::default());
    }

    #[test]
    fn tick_advances_bombs_and_drops_the_active_count() {
        let mut snapshot = DomainSnapshot::default();
        snapshot.bombs[0] = Bomb {
            status: 1,
            x_lo: 6,
            x_hi: 10,
            y: 100,
            ..Bomb::default()
        };
        tick(&mut snapshot);
        assert_eq!(snapshot.bombs[0].x_lo, 2);
        assert_eq!(snapshot.bombs[0].x_hi, 11);
        assert_eq!(snapshot.bombs[0].velocity_index, 1);
        assert_eq!(snapshot.bombs[0].y, 101);
        assert_eq!(snapshot.bombs[BOMB_SLOTS - 1], Bomb::default());
    }

    #[test]
    fn tick_advances_paras_with_the_countdown_flip() {
        let mut snapshot = DomainSnapshot::default();
        snapshot.paras[0] = Para {
            status: 0x80,
            x: 10,
            y: 100,
            ..Para::default()
        };
        tick(&mut snapshot);
        // The `$80` countdown decays to `$7F`, an open chute from now on.
        assert_eq!(snapshot.paras[0].status, 0x7f);
        assert_eq!(snapshot.paras[0].y, 103);
        assert_eq!(snapshot.paras[0].old_y, 100);
        assert_eq!(snapshot.paras[0].old_status, 0x80);
        assert_eq!(snapshot.paras[PARA_SLOTS - 1], Para::default());
    }

    #[test]
    fn tick_advances_shells_at_the_stored_vector() {
        let mut snapshot = DomainSnapshot::default();
        snapshot.shells[0] = Shell {
            active: 1,
            x: Fixed8x8::new(0x10, 0x00),
            y: Fixed8x8::new(0x30, 0x00),
            dx: Fixed8x8::new(0x00, 0x02),
            dy: Fixed8x8::new(0x00, 0x01),
        };
        tick(&mut snapshot);
        // The stored-vector path runs the 12-step budget: +24 on x, -12 on y.
        assert_eq!(snapshot.shells[0].active, 1);
        assert_eq!(snapshot.shells[0].x, Fixed8x8::new(0x10, 0x18));
        assert_eq!(snapshot.shells[0].y, Fixed8x8::new(0x2f, 0xf4));
        assert_eq!(snapshot.shells[SHELL_SLOTS - 1], Shell::default());
    }

    #[test]
    fn tick_flies_steered_shells_at_the_gun_angle() {
        let mut snapshot = DomainSnapshot {
            is_steerable: 1,
            current_gun_angle: 28,
            ..DomainSnapshot::default()
        };
        snapshot.shells[0] = Shell {
            active: 1,
            x: Fixed8x8::new(0x10, 0x00),
            y: Fixed8x8::new(0x30, 0x00),
            // A stored rightward vector must be ignored while steerable.
            dx: Fixed8x8::new(0x01, 0x00),
            ..Shell::default()
        };
        tick(&mut snapshot);
        // Angle 28 is straight up (dy=256): the 8-step budget takes y to
        // 0x2800 and leaves x alone.
        assert_eq!(snapshot.shells[0].active, 1);
        assert_eq!(snapshot.shells[0].x, Fixed8x8::new(0x10, 0x00));
        assert_eq!(snapshot.shells[0].y, Fixed8x8::new(0x28, 0x00));
    }
}
