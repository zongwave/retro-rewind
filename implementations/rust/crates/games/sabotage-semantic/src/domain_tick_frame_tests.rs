//! P40: the full-frame integration diff — the domain `tick` against the
//! machine's `run_frame` over the same seeded state.
//!
//! The evaluation §4 oracle principle asks for every tick's normalized state
//! to be diffed against the semantic backend, with differences explainable.
//! So far the per-subsystem fixtures diff each slice at its routine entry
//! and the snapshot mirror test covers the RAM projection, but no test runs
//! the tick against a live frame. This file closes that gap: boot the
//! compatibility machine into a real game, advance both sides one frame at
//! a time under the same fixed stimulus, and diff the full `DomainSnapshot`
//! field by field at every frame boundary.
//!
//! One `run_frame` is one full pass of the main loop (it runs until pc
//! returns to `MAIN`/`KEYLOOP`), and the tick models exactly one pass —
//! the frame head `$40B4` through the gun-timer tail `$41E8` — so the two
//! sides are frame-aligned by construction. The input bridge is the one the
//! turret-input fixture pins: released paddles leave the `$C064` busy-wait
//! at count 0 (reading `$34`), wound paddles at `$FF` (reading `$04`), and
//! the domain receives the same counts through `GunInput`.

//! The scenario is the controlled one the P40 survey called for: no fire
//! button means no shells (the `$5EAC` screen probe cannot retire one), and
//! `bomber_mode` never opens within the span, so no bomb drops (the `$81`
//! contact leg cannot fire) and with neither there is no shrapnel and no
//! out-of-domain score event. All three registered divergence sources stay
//! dark, so the tick must match the machine on every field, every frame.
//!
//! The first exploratory run of this harness earned its keep immediately:
//! the only byte that ever differed was the helicopter word — `$628A`'s
//! tail scales `$6429` by 4 (`LDA $6429; ASL; ASL; STA $6429`, the
//! rotor-sound delay the flier fixture pins as `helicopter_count * 4`) and
//! the tick wrote the raw count back. The write-back now carries the scale;
//! everything else matched from frame 0 to 599 on the first run.

use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::{tick, DomainSnapshot, GunInput};

/// Boot to the title, start a game with `Y`, and settle the input hardware
/// into the quiet stimulus: both paddles released (count 0 on both sides),
/// no buttons, no keys held.
fn boot_quiet_game(seed: u32) -> SemanticMachine {
    let mut m = SemanticMachine::new();
    assert_eq!(m.boot_to_title(Some(seed)), KEYLOOP);
    m.key_down(b'Y');
    assert_eq!(m.run_frame(400_000), MAIN);
    m.key_up();
    m.set_paddle(0, 0.0);
    m.set_paddle(1, 0.0);
    m.button_down(0, false);
    m.button_down(1, false);
    m
}

/// The quiet stimulus both sides see: no key strobe, released paddles
/// (count 0), no fire buttons.
fn quiet_input() -> GunInput {
    GunInput {
        keyboard: 0,
        paddle_count: 0,
        paddle_buttons: [false, false],
    }
}

/// Field-by-field comparison of two snapshots. Every entry names the field
/// (with the slot/column index for arrays) and carries both sides' values,
/// so a failure message is the whole diff.
fn diff_fields(domain: &DomainSnapshot, machine: &DomainSnapshot) -> Vec<String> {
    let mut diffs = Vec::new();
    macro_rules! cmp_scalar {
        ($name:ident) => {
            if domain.$name != machine.$name {
                diffs.push(format!(
                    "{}: domain={:?} machine={:?}",
                    stringify!($name),
                    domain.$name,
                    machine.$name
                ));
            }
        };
    }
    cmp_scalar!(score);
    cmp_scalar!(high_score);
    cmp_scalar!(restart_pending);
    cmp_scalar!(difficulty);
    cmp_scalar!(desired_gun_angle);
    cmp_scalar!(current_gun_angle);
    cmp_scalar!(old_gun_angle);
    cmp_scalar!(exploding_gun_counter);
    cmp_scalar!(is_steerable);
    cmp_scalar!(active_bomber_count);
    cmp_scalar!(drop_event_counter);
    cmp_scalar!(flier_create_counter);
    cmp_scalar!(button_fire_counter);
    cmp_scalar!(delay_counter);
    cmp_scalar!(bomber_mode);
    cmp_scalar!(bomb_drop_counter);
    cmp_scalar!(paddle_prev);
    cmp_scalar!(paddle_num);
    cmp_scalar!(paddle_sel_flag);
    cmp_scalar!(sabotage_side);
    cmp_scalar!(saboteur);
    cmp_scalar!(helicopter_count);
    cmp_scalar!(heli_mode_counter);
    cmp_scalar!(rng_state);
    cmp_scalar!(para_drop_threshold);
    cmp_scalar!(flier_create_threshold);
    cmp_scalar!(wave_counter);
    cmp_scalar!(shrapnel_cursor);
    for (slot, (a, b)) in domain.ground.iter().zip(machine.ground.iter()).enumerate() {
        if a != b {
            diffs.push(format!("ground[{slot}]: domain={a:#04x} machine={b:#04x}"));
        }
    }
    for (slot, (a, b)) in domain.shells.iter().zip(machine.shells.iter()).enumerate() {
        if a != b {
            diffs.push(format!("shells[{slot}]: domain={a:?} machine={b:?}"));
        }
    }
    for (slot, (a, b)) in domain.fliers.iter().zip(machine.fliers.iter()).enumerate() {
        if a != b {
            diffs.push(format!("fliers[{slot}]: domain={a:?} machine={b:?}"));
        }
    }
    for (slot, (a, b)) in domain.paras.iter().zip(machine.paras.iter()).enumerate() {
        if a != b {
            diffs.push(format!("paras[{slot}]: domain={a:?} machine={b:?}"));
        }
    }
    for (slot, (a, b)) in domain.bombs.iter().zip(machine.bombs.iter()).enumerate() {
        if a != b {
            diffs.push(format!("bombs[{slot}]: domain={a:?} machine={b:?}"));
        }
    }
    for (slot, (a, b)) in domain
        .shrapnel
        .iter()
        .zip(machine.shrapnel.iter())
        .enumerate()
    {
        if a != b {
            diffs.push(format!("shrapnel[{slot}]: domain={a:?} machine={b:?}"));
        }
    }
    diffs
}

/// The quiet scenario under lockstep: 600 frames, every field, exact
/// equality at every frame boundary. The scenario witnesses are asserted
/// alongside — the flier-create gate spawns a helicopter wave (first at
/// frame 48 of this seed), the para-drop gate releases a paratrooper
/// (frame 70), the frame head advances the heli-mode counter and the spawn
/// draws advance the RNG — so the test cannot pass on a scenario that ran
/// nothing.
#[test]
fn tick_matches_the_machine_frame_for_frame_under_the_quiet_scenario() {
    let mut m = boot_quiet_game(4321);
    let input = quiet_input();
    let start = m.domain_snapshot();
    let mut snap = start.clone();
    let mut saw_flier = false;
    let mut saw_para = false;
    for frame in 0..600u32 {
        tick(&mut snap, input);
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "frame {frame}: the machine left the loop at pc=${pc:04X}"
        );
        let machine = m.domain_snapshot();
        saw_flier |= machine.fliers.iter().any(|f| f.status != 0);
        saw_para |= machine.paras.iter().any(|p| p.status != 0);
        let diffs = diff_fields(&snap, &machine);
        assert!(
            diffs.is_empty(),
            "frame {frame}: the tick diverged from the machine: {diffs:?}"
        );
    }
    assert!(saw_flier, "the quiet scenario never spawned a flier");
    assert!(saw_para, "the quiet scenario never dropped a paratrooper");
    assert_ne!(
        snap.rng_state, start.rng_state,
        "the spawn draws never advanced the RNG"
    );
    assert_ne!(
        snap.heli_mode_counter, start.heli_mode_counter,
        "the frame head never advanced the heli-mode counter"
    );
    // The ground moved by SafeLanding alone: chute-opened paras (`$80`
    // countdown decayed to `$7F`, the machine-adjudicated flip) raise their
    // column by one with no shrapnel and no score — the score stayed zero
    // across the whole span, which is what pins the landings as SafeLandings
    // rather than the scoring free-fall branch.
    assert_ne!(
        snap.ground, start.ground,
        "no SafeLanding ever raised the ground"
    );
}
