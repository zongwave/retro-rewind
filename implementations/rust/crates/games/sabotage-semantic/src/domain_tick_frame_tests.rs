//! P40/P41: the full-frame integration diff — the domain `tick` against the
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

//! Two scenarios live here. The P40 quiet scenario (no fire, no bombs)
//! keeps all three registered divergence sources dark and demands exact
//! equality on every field for 600 frames — the first exploratory run earned
//! its keep by exposing the `$6429` rotor-word ×4 write-back (`$628A`'s tail
//! scales the count by 4). The P41 eventful scenario fires with the keyboard
//! aim and steers shells into the para/flier band: the registered divergence
//! families light up, and every diverging field must carry a same-frame
//! causal witness or the test goes red. The exploratory run of that scenario
//! exposed the `$42E9` old-angle latch (the `$4159` redraw_gun write-back
//! and the `$6C0B` explode-edge latch — both now in the tick) and the
//! post-explode zero-angle window (`update_shells`' contract relaxed to
//! `0..=52`; table entry 0 freezes a steered shell mid-flight).
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::{
    tick, DomainSnapshot, GunInput, BOMB_SLOTS, FLIER_SLOTS, PARA_SLOTS, SHELL_SLOTS,
    SHRAPNEL_SLOTS,
};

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

/// P41: one frame's registered-event evidence, gathered between the
/// pre-tick snapshot and the post-tick machine snapshot. Every witness is a
/// same-frame causal fact — the event that licenses a diverging field.
#[derive(Debug)]
struct ProbeEvidence {
    /// Slots the machine retired while the shell was in flight on both
    /// sides before the tick — the `$5EAC` screen-probe family.
    shell_retired: Vec<usize>,
    /// Slots whose para record the machine retired (status to zero) while
    /// the domain record stayed active — the probe-hit target family.
    para_retired: Vec<usize>,
    /// The same for flier records.
    flier_retired: Vec<usize>,
    /// The same for bomb records — the `$81` contact family. The `$81`
    /// flag itself is a rendering-owned byte and never enters the snapshot,
    /// so the witness is the weak one: the bomb was active before the tick
    /// and the machine dropped it this frame. The family stays registered
    /// but unlit in the scenario below (no bomb ever drops in the span).
    bomb_retired: Vec<usize>,
    /// Shrapnel slots the machine activated this frame — the burst family.
    burst_slots: Vec<usize>,
    /// The machine's score moved up this frame.
    score_up: bool,
    /// The machine's helicopter word moved down this frame.
    heli_down: bool,
    /// The machine's RNG word moved.
    rng_moved: bool,
    /// The machine's shrapnel cursor moved.
    cursor_moved: bool,
}

fn collect_evidence(
    prev_shells_active: &[bool],
    prev_bombs_active: &[bool],
    domain: &DomainSnapshot,
    machine: &DomainSnapshot,
) -> ProbeEvidence {
    let shell_retired = (0..SHELL_SLOTS)
        .filter(|&i| {
            prev_shells_active[i] && domain.shells[i].is_active() && !machine.shells[i].is_active()
        })
        .collect();
    let para_retired = (0..PARA_SLOTS)
        .filter(|&i| domain.paras[i].is_active() && !machine.paras[i].is_active())
        .collect();
    let flier_retired = (0..FLIER_SLOTS)
        .filter(|&i| domain.fliers[i].is_active() && !machine.fliers[i].is_active())
        .collect();
    let bomb_retired = (0..BOMB_SLOTS)
        .filter(|&i| {
            prev_bombs_active[i] && domain.bombs[i].is_active() && !machine.bombs[i].is_active()
        })
        .collect();
    // The burst family's footprint: a slot the cascade touched — either
    // side holding an active fragment, or the old-status mirror of one.
    // The same-frame spawn can retire before the boundary (the fizzle
    // leaves the spawn's status in `old_status`), and the spawn's RNG draw
    // shifts the fizzle decisions of every later slot the frame's walk
    // reaches — so the touch test, not the final status, is the witness.
    let burst_slots = (0..SHRAPNEL_SLOTS)
        .filter(|&i| {
            (machine.shrapnel[i].is_active() || machine.shrapnel[i].old_status != 0)
                || (domain.shrapnel[i].is_active() || domain.shrapnel[i].old_status != 0)
        })
        .collect();
    ProbeEvidence {
        shell_retired,
        para_retired,
        flier_retired,
        bomb_retired,
        burst_slots,
        score_up: (machine.score.hi, machine.score.lo) > (domain.score.hi, domain.score.lo),
        heli_down: machine.helicopter_count < domain.helicopter_count,
        rng_moved: machine.rng_state != domain.rng_state,
        cursor_moved: machine.shrapnel_cursor != domain.shrapnel_cursor,
    }
}

/// The registered-divergence classification: every diverging field must
/// belong to a registered family whose same-frame causal witness holds.
/// An unknown field — or a known field whose witness is missing — is red.
///
/// The causal closure: a target retirement hangs off the shell retirement
/// (the `$5EAC` probe hit is the only divergence route that retires a
/// para/flier), a burst hangs off a retirement (the explosion spawns it),
/// the score and the helicopter word hang off the retirement they price,
/// and the RNG/cursor trail hangs off the burst spawn (the draw spends it).
fn classify_frame(frame: u32, diffs: &[String], ev: &ProbeEvidence) {
    let probe_hit = !ev.shell_retired.is_empty();
    let target_retired = !ev.para_retired.is_empty() || !ev.flier_retired.is_empty();
    let bomb_retired = !ev.bomb_retired.is_empty();
    let burst = !ev.burst_slots.is_empty();

    assert!(
        !target_retired || probe_hit,
        "frame {frame}: a target retired with no shell retirement — unknown cause"
    );
    assert!(
        !burst || target_retired || bomb_retired,
        "frame {frame}: a shrapnel burst with no retirement — unknown cause"
    );
    assert!(
        !ev.score_up || target_retired || bomb_retired,
        "frame {frame}: the score moved up with no retirement — unknown cause"
    );
    assert!(
        !ev.heli_down || !ev.flier_retired.is_empty(),
        "frame {frame}: the helicopter word moved down with no flier retirement"
    );
    assert!(
        !(ev.rng_moved || ev.cursor_moved) || burst,
        "frame {frame}: the RNG or the cursor moved with no burst spawn"
    );

    for d in diffs {
        let (field, slot) = match d.split_once('[') {
            Some((base, rest)) => (
                base,
                rest.split(']').next().and_then(|s| s.parse::<usize>().ok()),
            ),
            None => (d.split(':').next().unwrap_or(d), None),
        };
        let registered = match (field, slot) {
            ("shells", Some(i)) => ev.shell_retired.contains(&i),
            ("paras", Some(i)) => ev.para_retired.contains(&i),
            ("fliers", Some(i)) => ev.flier_retired.contains(&i),
            ("bombs", Some(i)) => ev.bomb_retired.contains(&i),
            ("shrapnel", Some(i)) => ev.burst_slots.contains(&i),
            ("score", None) => ev.score_up,
            ("helicopter_count", None) => ev.heli_down,
            ("rng_state", None) => ev.rng_moved,
            ("shrapnel_cursor", None) => ev.cursor_moved,
            _ => false,
        };
        assert!(
            registered,
            "frame {frame}: divergence {d:?} is not a registered family event with its same-frame witness"
        );
    }
}

/// The eventful scenario under the registered-divergence framework. The
/// keyboard aims the gun into the up-band (four `$C4` strobes raise the
/// desired angle `$04` → `$1C`) and the fire key (`'Z' | $80` — any strobed
/// key but `$C4`/`$C6` runs the `$419E` fire_shell JSR, no `$42DF` gate)
/// strobes every 31 frames from frame 24. Two of those shells steer into a
/// flier (frames 197 and 539): the machine's `$5EAC` screen probe retires
/// the shell, the `$688A` flier check explodes the flier, the burst spawns,
/// the score and the helicopter word move, and the RNG/cursor trail follows.
///
/// Every diverging frame is classified above — a field without its
/// same-frame witness is red. Every other frame must be exactly equal (the
/// quiet frames carry the strict-equality weight the P40 scenario has). The
/// `$81` bomb family and the bomb_shot_fx score variant stay registered but
/// unlit: no bomb drops in this span.
#[test]
fn tick_matches_the_machine_under_aimed_fire_with_registered_divergences() {
    let mut m = boot_quiet_game(2);
    let mut snap = m.domain_snapshot();
    let presses = 4u32;
    let mut diverged_frames = 0u32;
    let mut shell_retirements = 0u32;
    let mut flier_retirements = 0u32;
    let mut score_events = 0u32;
    for frame in 0..900u32 {
        // Aim: one $C4 strobe every other frame until the press budget runs
        // out — the machine gets the fresh key_down before the frame, the
        // domain the same $C000 byte; the machine's KBDSTRB strobe clears
        // bit 7 afterwards, so the following frames read "no key" on both
        // sides.
        let aim_frame = frame < presses * 2 && frame % 2 == 0;
        let fire_frame = frame >= 24 && (frame - 24) % 31 == 0;
        let keyboard = if aim_frame {
            0xC4
        } else if fire_frame {
            0xDA
        } else {
            0
        };
        if keyboard != 0 {
            m.key_down(keyboard);
        }
        let prev_shells_active: Vec<bool> = snap.shells.iter().map(|s| s.is_active()).collect();
        let prev_bombs_active: Vec<bool> = snap.bombs.iter().map(|b| b.is_active()).collect();
        tick(
            &mut snap,
            GunInput {
                keyboard,
                paddle_count: 0,
                paddle_buttons: [false, false],
            },
        );
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "frame {frame}: the machine left the loop at pc=${pc:04X}"
        );
        let machine = m.domain_snapshot();
        let diffs = diff_fields(&snap, &machine);
        if !diffs.is_empty() {
            diverged_frames += 1;
            let ev = collect_evidence(&prev_shells_active, &prev_bombs_active, &snap, &machine);
            shell_retirements += ev.shell_retired.len() as u32;
            flier_retirements += ev.flier_retired.len() as u32;
            if ev.score_up {
                score_events += 1;
            }
            classify_frame(frame, &diffs, &ev);
            // Resync isolates the cascade: the next frame starts from the
            // machine's state, so one hit never chains into the next.
            snap = machine;
        }
    }
    // The scenario witnesses: the aim reached the up-band and the shells did
    // retire fliers — the test cannot pass on a scenario that fired nothing.
    // (The final score is *not* a witness: the fire key's BCD cost rides
    // every shot and clamps at zero, so the kill bonuses can be spent back
    // to zero by the later shots — the two score-up frames are the proof.)
    assert_eq!(diverged_frames, 2, "expected the two flier-hit frames");
    assert_eq!(shell_retirements, 2);
    assert_eq!(flier_retirements, 2);
    assert_eq!(score_events, 2);
    // The span ends in lockstep: after the last resync the two sides
    // evolved identically to the end.
    let final_machine = m.domain_snapshot();
    assert_eq!(snap, final_machine);
}
