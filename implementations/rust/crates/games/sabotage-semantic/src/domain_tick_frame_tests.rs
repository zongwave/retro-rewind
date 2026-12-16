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
//!
//! The P42 scenario lights the third registered family — the `$81` contact
//! detonation. The natural bomber wave (the `$4113` flip) lands ~4608 frames
//! in, past the game's end (the saboteur destroys the gun around frame 900
//! in any scenario that leaves the sky quiet), so the wave is opened by
//! seed: the bomber mode, its drop budget and a leftward flier parked in the
//! `$694E` window are poked into the machine before the first tick. The bomb
//! falls onto the lit terrain block at rows 157..165 / columns 17..20, the
//! machine's `$81` flag fires inside the `$9B..$AC` band, and the detonation
//! tail retires the bomb early while the tick (no screen model) supplies
//! `false` and keeps the record falling. The diverging frame carries the
//! bomb retirement plus the whole gun-side cascade it arms — the `$42E8`
//! `$FF` edge, the latched gun angle, the shrapnel bursts and the RNG/cursor
//! trail — and every field must carry its same-frame witness.
//!
//! P77o closed that family and closed it as a **missing page**, not as a missing
//! rule: [`tick_with_screen`] over the same scenario and the same eight seeds
//! diverges on **no frame at all**, and the page the domain holds stays
//! byte-identical to `$2000-$3FFF` on every frame — see
//! [`the_bomb_contact_family_closes_when_the_page_is_in_the_frame`]. The P42/P49
//! pins below are kept as written: they pin the page-less `tick`, which remains a
//! real entry a caller can choose.
//!
//! The P43 scenario rides the P42 span across its game-over boundary: the
//! armed timer hits zero at frame 137, the machine leaves the frame for
//! warm init and parks in the key loop, and the boundary frame's single
//! divergence is the domain-only `restart_pending` flag (the tick mirrors
//! the prologue's high-score copy). The steer key then restarts through the
//! late-entry header and the frame body — the domain side replays it as
//! `restart_step` + `late_entry_step` + `update_game`, the head-vs-body
//! split being the single `heli_mode_counter` increment the two entry paths
//! differ by — and the lockstep resumes for the frames that follow.
//!
//! The P44 scenarios ride the frame head's bomber reset: the seeded wave's
//! drop budget is spent, so the head's `$40C9` reset runs — stall ← 100,
//! wave ← 0, bomber ← 0 — and the difficulty check falls through the
//! `$40DD` late-entry header (difficulty ← 1, the two thresholds ← their
//! tables, the mode counter +1): the first frame-level ride of that path.
//! The companion scenario holds difficulty at the limit, where the same
//! reset skips the late-entry header, the threshold loads and the mode
//! counter alike. Both spans stay inside the 100-frame stall — the delay
//! gate holds the mode counter frozen and both drop gates shut — so every
//! frame matches field for field.
//!
//! The P45 scenario rides the wave flip: the mode counters are seeded at
//! the block boundary (`$42E2/E3` = 0x02FF) with the wave counter one step
//! short, so the next frame's head wraps into the third sub-count, the
//! stall loads, the wave steps to 6 and the `$4113` flip re-arms the
//! bomber wave — the state a natural game reaches only at frame ~4607.
//! The flip frame is divergence-free, and the stall that follows holds
//! the armed wave shut: every gate reads the stall, no flier flies, so no
//! bomb drops and the budget stays untouched.
use crate::flier_windows::{flier_bmp_windows, flier_leg_art};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::{
    late_entry_step, restart_step, tick, tick_with_screen, update_flier_create, update_game, Bcd16,
    DomainSnapshot, Flier, GunInput, LateEntryInput, PageFrame, RestartInput, RestartOutcome,
    SaboteurWalk, Screen, BOMB_SLOTS, FLIER_SLOTS, PARA_SLOTS, SHELL_SLOTS, SHRAPNEL_RNG_STEP,
    SHRAPNEL_SLOTS,
};

/// Boot to the title, start a game with `Y`, and settle the input hardware
/// into the quiet stimulus: both paddles released (count 0 on both sides),
/// no buttons, no keys held.
pub(crate) fn boot_quiet_game(seed: u32) -> SemanticMachine {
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
pub(crate) fn quiet_input() -> GunInput {
    GunInput {
        keyboard: 0,
        paddle_count: 0,
        paddle_buttons: [false, false],
    }
}

/// 【P181a】Run one frame from a reading record a harness built by hand.
///
/// The domain's byte door is gone — [`sabotage_domain::Game::tick`] takes only the paddle half —
/// so this is where a harness's **hand-rolled model of the board's latch** meets the domain's real
/// one: a record carrying bit 7 becomes a **press** on the session's own latch, and the rest is the
/// paddle half. Records without bit 7 press nothing, because a code below the strobe is what the
/// board answers *after* spending a key, and the frame ignores it (【P180a】's
/// `the_restart_bodies_on_the_latch_not_on_the_callers_byte` is the witness that the two cases are
/// not the same stimulus).
/// What the board answers on `$C000` while the player holds a key: the code with
/// the strobe bit raised. ★【P181a】A harness that wants to say "this frame was fired"
/// says it through this name instead of writing a byte by hand — and the bit it
/// raises is what [`tick_on_record`] turns into a press on the session's latch.
pub(crate) fn board_answer(code: u8) -> u8 {
    code | sabotage_domain::KEY_STROBE_BIT
}

pub(crate) fn tick_on_record(game: &mut sabotage_domain::Game, record: GunInput) -> GunInput {
    if record.keyboard & sabotage_domain::KEY_STROBE_BIT != 0 {
        game.press_key(record.keyboard & sabotage_domain::KEY_CODE_BITS);
    }
    game.tick(record.paddle_count, record.paddle_buttons)
}

/// Field-by-field comparison of two snapshots. Every entry names the field
/// (with the slot/column index for arrays) and carries both sides' values,
/// so a failure message is the whole diff.
pub(crate) fn diff_fields(domain: &DomainSnapshot, machine: &DomainSnapshot) -> Vec<String> {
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
    // RAM `$6C5B`: the pedestal once flag. Rides the diff because the domain
    // now stores it where the machine does, so the 8-seed family checks the
    // explode edge's bookkeeping, not just the records.
    cmp_scalar!(gun_base_drawn);
    cmp_scalar!(is_steerable);
    cmp_scalar!(active_bomber_count);
    cmp_scalar!(active_bomb_count);
    // 【P112a】`$4340`: only a kill writes it, and the frame now pays kills, so
    // the byte rides the census — a stray machine write here would show up on
    // every ride instead of going unnoticed.
    cmp_scalar!(shell_window_tail);
    // 【P90a】not `cmp_scalar!`: the machine export always says `None`
    // (unobserved — it reads RAM only), and an unobserved field cannot
    // contradict anyone. `Some` on the machine side only appears when a
    // witness states the pair the board is known to show; then the domain's
    // claim must agree.
    if let Some(expected) = &machine.printout {
        if domain.printout.as_ref() != Some(expected) {
            diffs.push(format!(
                "printout: domain={:?} machine={:?}",
                domain.printout, expected
            ));
        }
    }
    // Not `cmp_scalar!`: the Debug of a `[u8; 2]` carries `[`, which the
    // classifier's `split_once('[')` would read as a slot marker.
    if domain.sound_pair != machine.sound_pair {
        diffs.push(format!(
            "sound_pair: domain={:02x}/{:02x} machine={:02x}/{:02x}",
            domain.sound_pair[0],
            domain.sound_pair[1],
            machine.sound_pair[0],
            machine.sound_pair[1]
        ));
    }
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
    /// Slots the machine moved to chute-less free-fall (`$FF`) while the
    /// domain record kept its chute — the P48 shot-leg family. The two
    /// machine routes share the signature (status ← `$FF`, the
    /// `old_status` mirror untouched, a burst spawns): `CheckFallHit`
    /// (`$4CE6`, the para-para draw-pass probe) and the `TestShrpHitPara`
    /// (`$5491`) chute leg (the screen-gated shrapnel-para test). Both are
    /// unwired — the domain has no screen and no bitmaps — and the
    /// registered witness is the same-frame burst the mark explodes.
    para_chute_marked: Vec<usize>,
    /// Slots the machine retired through a shot leg: status cleared but
    /// the `old_status` mirror kept — the `$551B`/`$609D` body-shot stores
    /// write status only, unlike the landing's double clear (`$4B16`/
    /// `$4B19`), which both sides model identically and never diverges.
    /// The shell variant rides the `$5EAC` probe (the shell retires with
    /// it); the `$5491` body leg leaves no shell footprint.
    para_body_shot: Vec<usize>,
    /// Slots the machine retired while the domain record stayed active.
    /// The machine's retirement routes: the `$6336` motion retirement
    /// (column window — modeled on both sides, never diverges), the
    /// `$688A` shell test (the shell retires with it — the `probe_hit`
    /// witness), and the `$5552` shrapnel test (screen-gated, unwired —
    /// the `shrapnel_flier_witness` family: status cleared, the
    /// `old_status` mirror kept, `increase_score(5)` and the type-2
    /// burst the same frame).
    /// The P49 spawn cascade also lands here when the fork leaves the
    /// domain's record active and the machine's empty — the machine never
    /// spawned it — and is licensed by `flier_spawn_cascade` instead of a
    /// retirement witness.
    flier_retired: Vec<usize>,
    /// The same for bomb records — the `$81` contact family. The `$81`
    /// flag itself is a rendering-owned byte and never enters the snapshot,
    /// so the witness is the weak one: the bomb was active before the tick
    /// and the machine dropped it this frame. It is one-sided on purpose
    /// (`domain` still holds it), so P77o's page-bearing ride goes dark on it by
    /// construction and counts both sides' retirements itself. The family is unlit in the
    /// P41 fire scenario (no bomb drops in that span) and lit by the P42
    /// bomb scenario below.
    bomb_retired: Vec<usize>,
    /// The flier-spawn cascade (P49): the machine's contact detonation
    /// spends the frame's RNG draw, so the machine's flier-create gate
    /// reads a post-burst word while the domain reads the pre-burst one —
    /// the spawn decision forks in either direction (the machine spawns
    /// where the domain stays empty, or the domain spawns where the
    /// machine stays empty). The spawn modeling itself is correct (P47);
    /// the fork is the bomb family's RNG tail leaking into the create
    /// gate. The witness is the same-frame bomb retirement plus the RNG
    /// move — the two facts the cascade hangs off.
    flier_spawn_cascade: bool,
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
    /// The machine's gun-destroy timer moved off zero this frame while the
    /// domain's stayed at zero — the contact detonation stores `$FF` into
    /// `$42E8` and the frame's gun-timer tail consumes the edge. The
    /// positional leg and the saboteur's breach arm both sides, so the only
    /// one-sided arming route is the contact family.
    gun_timer_armed: bool,
    /// The machine's gun angle latched to zero this frame while the
    /// domain's did not — the `$FF` edge ran `explode_gun` (`$6C06`).
    gun_exploded: bool,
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
    let para_retired: Vec<usize> = (0..PARA_SLOTS)
        .filter(|&i| domain.paras[i].is_active() && !machine.paras[i].is_active())
        .collect();
    // The P48 shot-leg families. The chute loss: the machine moved the
    // record to `$FF` while the domain kept the chute, and the mark leaves
    // the `old_status` mirror untouched — so the mirrors agree and the
    // status is the whole signature. The body-shot retirement: the machine
    // cleared the status but kept the mirror (the shot-leg stores write
    // status only — the landing's double clear never diverges).
    let para_chute_marked = (0..PARA_SLOTS)
        .filter(|&i| {
            machine.paras[i].status == 0xff
                && domain.paras[i].status != 0xff
                && machine.paras[i].old_status == domain.paras[i].old_status
        })
        .collect();
    let para_body_shot = para_retired
        .iter()
        .copied()
        .filter(|&i| machine.paras[i].old_status != 0)
        .collect();
    let flier_retired = (0..FLIER_SLOTS)
        .filter(|&i| domain.fliers[i].is_active() && !machine.fliers[i].is_active())
        .collect();
    let bomb_retired: Vec<usize> = (0..BOMB_SLOTS)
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
    // The P49 spawn cascade: the bomb family's contact detonation spends
    // the frame's RNG draw, so the flier-create gate's spawn decision
    // forks in either direction. The same-frame bomb retirement plus the
    // RNG move is the whole witness.
    let flier_spawn_cascade = !bomb_retired.is_empty() && machine.rng_state != domain.rng_state;
    ProbeEvidence {
        shell_retired,
        para_retired,
        para_chute_marked,
        para_body_shot,
        flier_retired,
        bomb_retired,
        flier_spawn_cascade,
        burst_slots,
        score_up: (machine.score.hi, machine.score.lo) > (domain.score.hi, domain.score.lo),
        heli_down: machine.helicopter_count < domain.helicopter_count,
        rng_moved: machine.rng_state != domain.rng_state,
        cursor_moved: machine.shrapnel_cursor != domain.shrapnel_cursor,
        gun_timer_armed: machine.exploding_gun_counter != 0 && domain.exploding_gun_counter == 0,
        gun_exploded: machine.current_gun_angle == 0 && domain.current_gun_angle != 0,
    }
}

/// The shrapnel-flier family's frame-level witness: a flier retirement
/// with no shell retirement rides the `$5552` screen-gated test, whose
/// hit prices the flier (`increase_score(5)`, `$562B`) and explodes it
/// (the type-2 burst, `$5628` `AddShrapnel`) the same frame. The two
/// other retirement routes cannot produce this signature: the `$6336`
/// motion retirement is modeled on both sides and never diverges, and
/// the `$688A` shell test retires the shell with its target (`probe_hit`).
/// The hit leaves the `old_status` mirror untouched (`$560F` writes the
/// status only), so the record keeps its pre-hit mirror until the next
/// frame's `$62A7` overwrite.
fn shrapnel_flier_witness(ev: &ProbeEvidence) -> bool {
    !ev.flier_retired.is_empty()
        && ev.shell_retired.is_empty()
        && !ev.burst_slots.is_empty()
        && ev.score_up
}

/// The registered-divergence classification: every diverging field must
/// belong to a registered family whose same-frame causal witness holds.
/// An unknown field — or a known field whose witness is missing — is red.
///
/// The causal closure: a target retirement hangs off the shell retirement
/// or the para shot leg — the `$5EAC` probe retires the shell and its
/// target together, while the `$551B`/`$609D` body-shot stores retire the
/// para alone and keep the `old_status` mirror (the landing's double clear
/// is modeled on both sides and never diverges); a flier retirement with
/// no shell retirement hangs off the shrapnel test (`$5552`, screen-gated
/// and unwired) — witnessed by the same-frame price and burst; a chute
/// loss (`$FF`, the mirror untouched) hangs off the burst it explodes
/// (`$4CE6` para-para or `$5491` shrapnel-para — both unwired,
/// screen/geometry-gated); a burst
/// hangs off a retirement, a bomb retirement, or a chute loss (the
/// explosion spawns it), the score and the helicopter word hang off the
/// retirement they price, the RNG/cursor trail hangs off the burst spawn
/// (the draw spends it), and the gun-side cascade hangs off the contact
/// detonation: the latched angle and the pedestal once-flag hang off the timer arming, and the arming
/// hangs off the bomb retirement (the positional leg and the saboteur's
/// breach arm both sides); the flier-spawn cascade hangs off the same
/// bomb retirement — the machine-side detonation spends the frame's RNG
/// draw, so the create gate's spawn decision forks in either direction
/// (`flier_spawn_cascade`).
fn classify_frame(frame: u32, diffs: &[String], ev: &ProbeEvidence) {
    let probe_hit = !ev.shell_retired.is_empty();
    let target_retired = !ev.para_retired.is_empty() || !ev.flier_retired.is_empty();
    let bomb_retired = !ev.bomb_retired.is_empty();
    let burst = !ev.burst_slots.is_empty();
    let para_marked = !ev.para_chute_marked.is_empty();
    let body_shot = !ev.para_body_shot.is_empty();
    let shrapnel_flier = shrapnel_flier_witness(ev);

    assert!(
        ev.flier_retired.is_empty() || probe_hit || shrapnel_flier || ev.flier_spawn_cascade,
        "frame {frame}: flier slots {:?} retired with no shell retirement, \
         no shrapnel-hit witness, and no spawn cascade — unknown cause",
        ev.flier_retired
    );
    assert!(
        ev.para_retired.is_empty() || probe_hit || body_shot,
        "frame {frame}: a para retired with no shell retirement and no shot-leg mirror — unknown cause"
    );
    assert!(
        !burst || target_retired || bomb_retired || para_marked,
        "frame {frame}: a shrapnel burst with no retirement, bomb, or chute loss — unknown cause"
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
    assert!(
        !ev.gun_exploded || ev.gun_timer_armed,
        "frame {frame}: the gun angle latched with no timer arming — unknown cause"
    );
    assert!(
        !ev.gun_timer_armed || bomb_retired,
        "frame {frame}: the gun-destroy timer was armed with no bomb detonation — unknown cause"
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
            ("paras", Some(i)) => ev.para_retired.contains(&i) || ev.para_chute_marked.contains(&i),
            ("fliers", Some(i)) => ev.flier_retired.contains(&i) || ev.flier_spawn_cascade,
            ("bombs", Some(i)) => ev.bomb_retired.contains(&i),
            ("shrapnel", Some(i)) => ev.burst_slots.contains(&i),
            ("score", None) => ev.score_up,
            ("helicopter_count", None) => ev.heli_down,
            ("rng_state", None) => ev.rng_moved,
            // The sound pair arms at the `$5EAC` hit tails (3/4/6/8) and the
            // detonation tail, all behind the `$81` screen gate the domain
            // does not model: the pair may only diverge on a frame whose
            // tail ran, i.e. one with the retirement the tail sounds. Any
            // other frame is red — a quiet frame cannot diverge here.
            ("sound_pair", None) => probe_hit || target_retired || bomb_retired,
            ("shrapnel_cursor", None) => ev.cursor_moved,
            ("exploding_gun_counter", None) => ev.gun_timer_armed,
            // The pedestal once-flag `$6C5B` rides the same cascade: the
            // machine's explode edge (`$6C0E` finds the flag clear, `$6C18`
            // stores one) ran while the domain's gun-destroy timer is still
            // behind, so the only legal frame for this divergence is one
            // where the machine holds a timer the domain does not.
            ("gun_base_drawn", None) => ev.gun_timer_armed,
            ("current_gun_angle", None) => ev.gun_exploded,
            ("old_gun_angle", None) => ev.gun_exploded,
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
///
/// 【P77o】这两帧分叉同样是**缺页面**而不是缺规则：`$5F70` 问的是页面，pageless
/// `tick` 无页可问。[`the_aimed_fire_family_closes_when_the_page_is_in_the_frame`]
/// 用同一份激励（同 seed 2、同四次 `$C4` 瞄准、同每 31 帧 `$DA` 开火）骑 900 帧，
/// **分叉帧数 0、整页每帧逐字节相同**，而两发的记分（kill 才买得到的分数上升）照旧发生。
/// 本条钉 pageless `tick`，原钉值不动。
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

/// RAM addresses the P42 bomber-wave seed (and the P44 limit leg and the
/// P45 wave-flip seed) poke — the same layout the per-routine fixture
/// files use.
const DROP_EVENT_COUNTER: u16 = 0x42d6;
const DELAY_COUNTER: u16 = 0x42d9;
const BOMBER_MODE: u16 = 0x42da;
const BOMB_DROP_COUNTER: u16 = 0x42db;
const DIFFICULTY: u16 = 0x42e0;
const HELI_MODE_LO: u16 = 0x42e2;
const HELI_MODE_HI: u16 = 0x42e3;
const WAVE_COUNTER: u16 = 0x42ef;
const FLIER_BASE: u16 = 0x4345;
const FLIER_STRIDE: u16 = 10;
const PARA_BASE: u16 = 0x436d;
const PARA_STRIDE: u16 = 5;
const GROUND_BASE: u16 = 0x43e5;

/// Opens the bomber wave by seed and parks a leftward flier in the `$694E`
/// drop window: the natural flip lands ~4608 frames in (past the game's
/// end), so the mode, its drop budget and the flier are poked before the
/// first tick and the snapshot both sides start from carries them. The
/// flier's row stays off `FLIER_ROWS[0]` so the top-row lane check does not
/// run; the bomb commits into slot 1 (the gate probes slot 1 first) and
/// falls onto the lit terrain block below.
pub(crate) fn seed_bomber_wave(m: &mut SemanticMachine) {
    m.poke(DELAY_COUNTER, 0);
    m.poke(BOMBER_MODE, 0x64);
    m.poke(BOMB_DROP_COUNTER, 4);
    m.poke(DROP_EVENT_COUNTER, 1);
    // The flier record fields in `$4345` order: old_status, old_y,
    // old_x_column, old_x_pixel, status, y, x_column, x_pixel, x_velocity,
    // y_velocity. Leftward (bit 7) at column `$1E` — the drop point is
    // `$1D`, and the bomb drifts onto the lit block at columns 17..20.
    let flier = [8u8, 0x30, 0x1e, 0x00, 8, 0x30, 0x1e, 0x00, 0xfd, 0x00];
    for (field, &value) in flier.iter().enumerate() {
        m.poke(FLIER_BASE + field as u16, value);
    }
    // Clear the other flier slots so only the seeded one is live.
    for slot in 1..8u16 {
        for field in 0..FLIER_STRIDE {
            m.poke(FLIER_BASE + slot * FLIER_STRIDE + field, 0);
        }
    }
}

/// P50: the para-wave stimulus. The `$441C` drop gate needs the sabotage
/// side, the delay counter and the bomber mode all off — the quiet boot
/// already holds `sabotage_side == 0`, so the stimulus zeroes the delay and
/// the bomber phase and arms the `$42D6` event gate (`$42D6`=1 → DEC → 0
/// next frame, reload `$15`: every 21 frames after). The parked leftward
/// flier (the `seed_bomber_wave` record) feeds the drop plan's per-flier
/// records; at wave 0 its row lands outside the lane window, so it never
/// drops — the sweep's paras come from the flier-create gate's row-0
/// spawns. The bomber mode stays 0, so the `$6928` bomb half never opens
/// and the head's reset path stays out: the scenario is para-only.
fn seed_para_wave(m: &mut SemanticMachine) {
    m.poke(DELAY_COUNTER, 0);
    m.poke(BOMBER_MODE, 0);
    m.poke(DROP_EVENT_COUNTER, 1);
    // The parked leftward flier record, in `$4345` order: old_status,
    // old_y, old_x_column, old_x_pixel, status, y, x_column, x_pixel,
    // x_velocity, y_velocity — the same record the bomb wave seeds.
    let flier = [8u8, 0x30, 0x1e, 0x00, 8, 0x30, 0x1e, 0x00, 0xfd, 0x00];
    for (field, &value) in flier.iter().enumerate() {
        m.poke(FLIER_BASE + field as u16, value);
    }
    // Clear the other flier slots so only the seeded one is live.
    for slot in 1..8u16 {
        for field in 0..FLIER_STRIDE {
            m.poke(FLIER_BASE + slot * FLIER_STRIDE + field, 0);
        }
    }
}

/// P52: the free-fall stimulus. The drop plan cannot deliver a free-fall
/// landing — the drop allocation's ground guard refuses drops onto columns
/// at height 4 or more, so a dropped para's stop row stays at `$A5` (165)
/// or lower while the longest countdown window tops out at row 102 — and
/// the reachable free-fall state is the direct poke: `$FF`, free fall
/// without a chute, the state the para-para collision marks. Three paras at
/// row 4 pin the three sub-branches: column 5 on damaged unprotected ground
/// (collateral + NoCollateral, +4, ground −1), the protected column 16 on
/// ground 2 (NoCollateral only, +2) and clean column 3 (NoCollateral only,
/// +2). The drop-event counter parks at `$FF` so the `$42D6` census never
/// runs inside the span.
fn seed_freefall_paras(m: &mut SemanticMachine) {
    m.poke(DROP_EVENT_COUNTER, 0xff);
    m.poke(GROUND_BASE + 5, 2);
    m.poke(GROUND_BASE + 16, 2);
    m.poke(GROUND_BASE + 3, 0);
    // The para record fields in `$436D` order: status, old_status, x, y,
    // old_y — free fall ($FF), row 4, columns 5 / 16 / 3.
    let paras = [
        [0xffu8, 0, 5, 4, 0],
        [0xff, 0, 16, 4, 0],
        [0xff, 0, 3, 4, 0],
    ];
    for (slot, para) in paras.iter().enumerate() {
        for (field, &value) in para.iter().enumerate() {
            m.poke(PARA_BASE + slot as u16 * PARA_STRIDE + field as u16, value);
        }
    }
    // Clear the remaining para slots so only the seeded three are live.
    for slot in 3..8u16 {
        for field in 0..PARA_STRIDE {
            m.poke(PARA_BASE + slot * PARA_STRIDE + field, 0);
        }
    }
}

/// P42: the bomb family under the registered-divergence framework. The
/// seeded bomber wave drops a bomb from the parked flier; it falls onto the
/// lit terrain block and the machine's `$81` contact flag detonates it early
/// inside the `$9B..$AC` band, while the tick keeps the record falling (no
/// screen model, `video_contact` is `false`). The single diverging frame
/// carries the bomb retirement plus the gun-side cascade it arms, and every
/// field must carry its same-frame witness. The span stops at frame 120 —
/// the armed timer counts down to the restart at frame 137, past the span.
#[test]
fn tick_matches_the_machine_under_a_bomb_contact_with_registered_divergences() {
    let mut m = boot_quiet_game(2);
    seed_bomber_wave(&mut m);
    let mut snap = m.domain_snapshot();
    let input = quiet_input();
    let mut diverged_frames = 0u32;
    let mut bomb_retirements = 0u32;
    let mut gun_explode_events = 0u32;
    for frame in 0..120u32 {
        let prev_shells_active: Vec<bool> = snap.shells.iter().map(|s| s.is_active()).collect();
        let prev_bombs_active: Vec<bool> = snap.bombs.iter().map(|b| b.is_active()).collect();
        tick(&mut snap, input);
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
            bomb_retirements += ev.bomb_retired.len() as u32;
            if ev.gun_exploded {
                gun_explode_events += 1;
            }
            classify_frame(frame, &diffs, &ev);
            // Resync isolates the cascade: the next frame starts from the
            // machine's state, so the contact hit never chains into the
            // domain's later positional detonation.
            snap = machine;
        }
    }
    // The scenario witnesses: exactly one contact detonation, and the gun
    // exploded once off it.
    assert_eq!(diverged_frames, 1, "expected the single bomb-contact frame");
    assert_eq!(bomb_retirements, 1);
    assert_eq!(gun_explode_events, 1);
    let final_machine = m.domain_snapshot();
    assert_eq!(snap, final_machine);
}

/// P43: the frame diff runs across the game-over boundary and back. The
/// P42 bomb scenario's armed timer hits zero at frame 137: the machine
/// leaves the frame for warm init and parks in the key loop, while the
/// tick mirrors the prologue's high-score copy and raises the sticky
/// `restart_pending` — the boundary frame's single divergence (the flag is
/// domain-only; the machine's export hardcodes it false). A keyless pass
/// keeps both sides waiting without a write; the steer key then restarts:
/// the machine tails from the reload tail into the late-entry header and
/// runs the frame body *without* the frame head, so the domain side
/// replays it as `restart_step` + `late_entry_step` + `update_game` — the
/// head-vs-body split is exactly the `heli_mode_counter` increment the two
/// entry paths differ by — and the lockstep resumes for the frames that
/// follow.
#[test]
fn the_frame_diff_runs_across_the_restart_boundary() {
    let mut m = boot_quiet_game(2);
    seed_bomber_wave(&mut m);
    let mut snap = m.domain_snapshot();
    let input = quiet_input();
    let mut diverged_frames = 0u32;
    let mut boundary = None;
    for frame in 0..200u32 {
        let prev_shells_active: Vec<bool> = snap.shells.iter().map(|s| s.is_active()).collect();
        let prev_bombs_active: Vec<bool> = snap.bombs.iter().map(|b| b.is_active()).collect();
        tick(&mut snap, input);
        let pc = m.run_frame(400_000);
        let machine = m.domain_snapshot();
        if pc != MAIN {
            // The boundary frame: the gun timer's DEC hit zero, the machine
            // left the frame for warm init and parks in the key loop.
            assert_eq!(pc, KEYLOOP, "frame {frame}: unexpected exit pc=${pc:04X}");
            boundary = Some(frame);
            // The single divergence: the domain-only sticky flag — the
            // prologue's high-score copy and the whole frame match on both
            // sides.
            assert_eq!(
                diff_fields(&snap, &machine),
                vec!["restart_pending: domain=true machine=false"],
                "frame {frame}: the boundary frame diverged beyond the sticky flag"
            );
            assert!(
                snap.restart_pending,
                "frame {frame}: the tick did not raise the sticky flag"
            );
            assert_eq!(
                snap.exploding_gun_counter, 0,
                "frame {frame}: the gun timer did not reach zero"
            );
            break;
        }
        let diffs = diff_fields(&snap, &machine);
        if !diffs.is_empty() {
            diverged_frames += 1;
            let ev = collect_evidence(&prev_shells_active, &prev_bombs_active, &snap, &machine);
            classify_frame(frame, &diffs, &ev);
            // Resync isolates the cascade, exactly like the P42 span.
            snap = machine;
        }
    }
    // The span reached the boundary with exactly the P42 bomb-contact
    // divergence (frame 38) and nothing else; the timer span (frame 38 +
    // 99) puts the boundary at frame 137.
    let bframe = boundary.expect("the scenario never reached the boundary");
    assert_eq!(diverged_frames, 1, "expected the single bomb-contact frame");
    assert_eq!(
        bframe, 137,
        "the timer span moved — re-check the bomb witness"
    );

    // The keyless pass: the machine spins in the key loop without writing;
    // the domain's still-wait outcome writes nothing either.
    let pc = m.run_frame(400_000);
    assert_eq!(pc, KEYLOOP, "the keyless pass left the key loop");
    let outcome = restart_step(
        &mut snap,
        RestartInput {
            keyboard: 0,
            paddle_counts: [0, 0],
        },
    );
    assert_eq!(outcome, RestartOutcome::StillWaiting);
    assert_eq!(
        diff_fields(&snap, &m.domain_snapshot()),
        vec!["restart_pending: domain=true machine=false"],
        "the keyless pass changed the board"
    );

    // The restart: the machine consumes the key, runs init_game + the
    // reload tail + the late-entry header + the frame body (no frame head)
    // and returns to MAIN; the domain replays the same three steps.
    m.key_down(b'Y');
    assert_eq!(
        m.run_frame(400_000),
        MAIN,
        "the restart did not return to MAIN"
    );
    m.key_up();
    let outcome = restart_step(
        &mut snap,
        RestartInput {
            keyboard: 0xd9,
            paddle_counts: [0, 0],
        },
    );
    assert_eq!(outcome, RestartOutcome::Restarted);
    assert!(
        !snap.restart_pending,
        "the restart did not consume the sticky flag"
    );
    // The late-entry entry registers: X=$FF (the reload tail's `LDX`),
    // A = the last paddle reading (the released paddle normalizes to
    // `$34` — the routine-level restart test pins the same reading).
    late_entry_step(&mut snap, LateEntryInput { x: 0xff, a: 0x34 });
    update_game(&mut snap, input);
    assert_eq!(
        diff_fields(&snap, &m.domain_snapshot()),
        Vec::<String>::new(),
        "the restart frame drifted from the machine"
    );

    // The lockstep resumes: every frame from here on matches field for
    // field until the span ends (the next game-over sits far past the
    // span — the saboteur needs the walk-in cycle).
    for frame in 1..=40u32 {
        tick(&mut snap, input);
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "post-restart frame {frame}: the machine left the loop at pc=${pc:04X}"
        );
        let diffs = diff_fields(&snap, &m.domain_snapshot());
        assert!(diffs.is_empty(), "post-restart frame {frame}: {diffs:?}");
    }
}

/// P44: the bomber reset and the difficulty progression at frame level.
/// The routine-level head fixture pinned the `$40C9` reset and the `$40DD`
/// fall-through head-first; this is the first test that rides the
/// fall-through through a full machine frame. The seeded wave's budget is
/// spent (`$42DB` = 0), so frame 0's head sees delay==0 ∧ bomber≠0 ∧
/// bomb_drop==0 and runs the reset — stall ← `$64`, wave ← 0, bomber ← 0 —
/// then the difficulty check (0 ≠ 5) falls through the `$40DD` late-entry
/// header: difficulty ← 1, the drop budget ← A = `$00`, both thresholds ←
/// their tables at the new difficulty, and the mode counter increments
/// (heli 1→2) before the body runs. The reset frame is divergence-free:
/// the fall-through is symmetric — the boot frame that precedes it had
/// already proven the rest of the head.
///
/// The frames that follow ride the 100-frame stall: the delay gate returns
/// before the bomber gate, so the mode counter stays frozen at 2 and both
/// drop gates stay shut — the para gate reads delay≠0, the bomb gate reads
/// bomber==0 — the `$42D6` event gate fires twice in the span (frames 0 and
/// 21) with both halves blocked, and the seeded bomber-mode flier (status
/// `$08`, counted in the `$42D5` bomber count rather than the helicopter
/// word) drifts left without a drop. Every frame matches field for field.
#[test]
fn the_frame_diff_rides_the_bomber_reset_and_the_difficulty_progression() {
    let mut m = boot_quiet_game(2);
    seed_bomber_wave(&mut m);
    // The wave's budget is spent — the state a natural wave exhaustion
    // lands in without the 4,608-frame wait. The flier stays parked for
    // the ride; the shut bomb gate never spends the budget.
    m.poke(BOMB_DROP_COUNTER, 0);
    let mut snap = m.domain_snapshot();
    let input = quiet_input();

    // Frame 0 — the reset frame.
    tick(&mut snap, input);
    let pc = m.run_frame(400_000);
    assert_eq!(pc, MAIN, "the reset frame left the loop at pc=${pc:04X}");
    let machine = m.domain_snapshot();
    assert_eq!(
        diff_fields(&snap, &machine),
        Vec::<String>::new(),
        "the reset frame diverged from the machine"
    );
    // The reset witnesses — the empty diff above carries them to the
    // domain side field for field.
    assert_eq!(
        machine.difficulty, 1,
        "the fall-through did not step the difficulty"
    );
    assert_eq!(
        machine.delay_counter, 100,
        "the reset did not load the stall"
    );
    assert_eq!(
        machine.bomber_mode, 0,
        "the reset did not close the bomber wave"
    );
    assert_eq!(
        machine.wave_counter, 0,
        "the reset did not zero the wave counter"
    );
    assert_eq!(
        machine.bomb_drop_counter, 0,
        "the fall-through did not zero the drop budget"
    );
    assert_eq!(
        machine.para_drop_threshold, 0x78,
        "the fall-through did not load the para threshold"
    );
    assert_eq!(
        machine.flier_create_threshold, 0x64,
        "the fall-through did not load the flier threshold"
    );
    assert_eq!(
        machine.heli_mode_counter, 2,
        "the fall-through did not run the mode counter"
    );
    assert_eq!(
        machine.active_bomber_count, 1,
        "the seeded flier left the bomber count"
    );

    // Frames 1..23 — the stall.
    for frame in 1..24u32 {
        tick(&mut snap, input);
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "frame {frame}: the machine left the loop at pc=${pc:04X}"
        );
        let machine = m.domain_snapshot();
        let diffs = diff_fields(&snap, &machine);
        assert!(
            diffs.is_empty(),
            "frame {frame}: the tick diverged from the machine: {diffs:?}"
        );
        assert_eq!(
            machine.delay_counter,
            (100 - frame) as u8,
            "frame {frame}: the stall did not count down"
        );
        assert_eq!(
            machine.heli_mode_counter, 2,
            "frame {frame}: the mode counter ran under the delay gate"
        );
        assert_eq!(
            machine.difficulty, 1,
            "frame {frame}: the difficulty moved again"
        );
        assert_eq!(
            machine.bomber_mode, 0,
            "frame {frame}: the bomber wave reopened"
        );
        assert_eq!(
            machine.wave_counter, 0,
            "frame {frame}: the wave counter moved"
        );
        assert_eq!(
            machine.active_bomber_count, 1,
            "frame {frame}: the seeded flier left the bomber count"
        );
        if frame == 21 {
            // The event gate's second fire: `$42D6` hit zero and reloaded
            // `$15` — the para and bomb halves both ran and stayed shut.
            assert_eq!(
                machine.drop_event_counter, 0x15,
                "frame {frame}: the drop-event gate did not reload"
            );
        }
    }
    // The span ends in lockstep with the wave still shut: no bomb ever
    // dropped (the budget stayed at zero), and the seeded flier is still
    // in flight, drifted left of its parked column.
    let final_machine = m.domain_snapshot();
    assert_eq!(snap, final_machine);
    assert!(
        final_machine.bombs.iter().all(|bomb| !bomb.is_active()),
        "a bomb dropped during the stall"
    );
    assert!(
        final_machine.fliers[0].is_active(),
        "the seeded flier retired during the stall"
    );
    assert!(
        final_machine.fliers[0].x_column < 30,
        "the seeded flier never drifted from its parked column"
    );
}

/// P44, the limit leg: the same reset with difficulty already at 5. The
/// `$40D9` check (`cpx #5`) sends the frame straight to the body — the
/// `$40DD` late-entry header, the threshold loads and the mode counter all
/// stay put — while the reset itself still runs (the stall loads, the wave
/// closes). The routine-level fixture pinned the skip head-first; this
/// rides it through a full frame. The contrast with the test above is the
/// witness: the mode counter stays at 1 (no increment) and the thresholds
/// keep their boot values (no table load).
#[test]
fn the_frame_diff_holds_at_the_bomber_reset_with_difficulty_at_the_limit() {
    let mut m = boot_quiet_game(2);
    seed_bomber_wave(&mut m);
    m.poke(BOMB_DROP_COUNTER, 0);
    m.poke(DIFFICULTY, 5);
    let mut snap = m.domain_snapshot();
    let input = quiet_input();

    tick(&mut snap, input);
    let pc = m.run_frame(400_000);
    assert_eq!(
        pc, MAIN,
        "the limit reset frame left the loop at pc=${pc:04X}"
    );
    let machine = m.domain_snapshot();
    assert_eq!(
        diff_fields(&snap, &machine),
        Vec::<String>::new(),
        "the limit reset frame diverged from the machine"
    );
    assert_eq!(
        machine.difficulty, 5,
        "the limit check let the difficulty step"
    );
    assert_eq!(
        machine.delay_counter, 100,
        "the reset did not load the stall"
    );
    assert_eq!(
        machine.bomber_mode, 0,
        "the reset did not close the bomber wave"
    );
    assert_eq!(
        machine.wave_counter, 0,
        "the reset did not zero the wave counter"
    );
    assert_eq!(
        machine.para_drop_threshold, 0x50,
        "the skipped fall-through loaded the para threshold"
    );
    assert_eq!(
        machine.flier_create_threshold, 0x40,
        "the skipped fall-through loaded the flier threshold"
    );
    assert_eq!(machine.heli_mode_counter, 1, "the skipped mode counter ran");
    assert_eq!(
        machine.active_bomber_count, 1,
        "the seeded flier left the bomber count"
    );

    for frame in 1..24u32 {
        tick(&mut snap, input);
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "frame {frame}: the machine left the loop at pc=${pc:04X}"
        );
        let machine = m.domain_snapshot();
        let diffs = diff_fields(&snap, &machine);
        assert!(
            diffs.is_empty(),
            "frame {frame}: the tick diverged from the machine: {diffs:?}"
        );
        assert_eq!(
            machine.delay_counter,
            (100 - frame) as u8,
            "frame {frame}: the stall did not count down"
        );
        assert_eq!(
            machine.heli_mode_counter, 1,
            "frame {frame}: the mode counter moved under the delay gate"
        );
        assert_eq!(machine.difficulty, 5, "frame {frame}: the difficulty moved");
    }
    let final_machine = m.domain_snapshot();
    assert_eq!(snap, final_machine);
    assert!(
        final_machine.bombs.iter().all(|bomb| !bomb.is_active()),
        "a bomb dropped during the stall"
    );
}

/// P45: the wave flip at frame level — the last frame-head path the
/// earlier spans never rode. The mode counters reach the third sub-count
/// only at the block boundary (every 768 frames), and the flip itself
/// (`$4113`, wave ≥ 6) needs the sixth boundary — ~4607 frames into a
/// natural game, past its end. The seed puts the counters there instead:
/// the mode word at 0x02FF (the next increment wraps into the third
/// sub-count) and the wave counter at 5. Frame 0's head runs the mode
/// counters, the wrap loads the stall and steps the wave to 6, and the
/// flip re-arms the bomber wave: wave ← 1, stall ← `$64`, bomber ←
/// `$64`, and the drop budget ← (difficulty + 1) * 4 = 4 — difficulty is
/// read, not written. The flip frame is divergence-free, and the stall
/// that follows holds the armed wave shut: the delay gate freezes the mode
/// counters, the bomb gate reads delay ≠ 0, and the flier-create gate reads
/// the same — no flier flies, so no bomb can drop and the budget stays
/// untouched.
#[test]
fn the_frame_diff_catches_the_wave_flip_and_rearms_the_bomber_wave() {
    let mut m = boot_quiet_game(2);
    // The block boundary with the wave counter one step short — the state
    // a natural game accumulates over six 768-frame rounds, seeded here
    // instead of waiting the ~4607 frames.
    m.poke(HELI_MODE_LO, 0xff);
    m.poke(HELI_MODE_HI, 0x02);
    m.poke(WAVE_COUNTER, 5);
    let mut snap = m.domain_snapshot();
    let input = quiet_input();

    // Frame 0 — the flip frame.
    tick(&mut snap, input);
    let pc = m.run_frame(400_000);
    assert_eq!(pc, MAIN, "the flip frame left the loop at pc=${pc:04X}");
    let machine = m.domain_snapshot();
    assert_eq!(
        diff_fields(&snap, &machine),
        Vec::<String>::new(),
        "the flip frame diverged from the machine"
    );
    // The flip witnesses — the empty diff above carries them to the
    // domain side field for field.
    assert_eq!(
        machine.wave_counter, 1,
        "the flip did not reset the wave counter"
    );
    assert_eq!(
        machine.delay_counter, 100,
        "the flip did not load the clear-out stall"
    );
    assert_eq!(
        machine.bomber_mode, 100,
        "the flip did not re-arm the bomber wave"
    );
    assert_eq!(
        machine.bomb_drop_counter, 4,
        "the flip did not arm the drop budget at (difficulty + 1) * 4"
    );
    assert_eq!(
        machine.heli_mode_counter, 0,
        "the flip did not reset the mode counters"
    );
    assert_eq!(machine.difficulty, 0, "the flip wrote the difficulty");

    // Frames 1..23 — the stall with the wave armed but every gate shut.
    for frame in 1..24u32 {
        tick(&mut snap, input);
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "frame {frame}: the machine left the loop at pc=${pc:04X}"
        );
        let machine = m.domain_snapshot();
        let diffs = diff_fields(&snap, &machine);
        assert!(
            diffs.is_empty(),
            "frame {frame}: the tick diverged from the machine: {diffs:?}"
        );
        assert_eq!(
            machine.delay_counter,
            (100 - frame) as u8,
            "frame {frame}: the stall did not count down"
        );
        assert_eq!(
            machine.bomber_mode, 100,
            "frame {frame}: the bomber wave moved"
        );
        assert_eq!(
            machine.bomb_drop_counter, 4,
            "frame {frame}: the drop budget was spent"
        );
        assert_eq!(
            machine.heli_mode_counter, 0,
            "frame {frame}: the mode counter ran under the delay gate"
        );
        assert_eq!(
            machine.wave_counter, 1,
            "frame {frame}: the wave counter moved"
        );
        assert_eq!(machine.difficulty, 0, "frame {frame}: the difficulty moved");
    }
    let final_machine = m.domain_snapshot();
    assert_eq!(snap, final_machine);
    // The armed wave never fired: no flier flew (the create gate reads the
    // stall), so the drop window stayed empty and no bomb exists.
    assert!(
        final_machine.fliers.iter().all(|flier| !flier.is_active()),
        "a flier flew during the stall"
    );
    assert!(
        final_machine.bombs.iter().all(|bomb| !bomb.is_active()),
        "a bomb dropped during the stall"
    );
}

/// P47: the full bomber cycle in one frame-level scenario. The P45 flip
/// seed re-arms the bomber wave at frame 0, the 100-frame stall runs, and
/// on the stall's last frame a mid-flight seed parks a leftward flier in
/// the drop window and opens the event gate: the head's delay decrement
/// lands on zero and the event gate runs the same frame (the bomber gate
/// only takes over from frame 101), so the first bomb commits off the
/// seeded flier — the stall-to-first-drop transition itself verifies
/// under strict equality (P42 poked the gate directly and skipped the
/// stall; P45 stopped before the stall). The bomb falls onto the lit
/// terrain block and the machine's `$81` contact flag detonates it at
/// frame 138 — the single registered divergence, classified and resynced
/// like P42's. The spawn gate keeps the cycle running: a rightward
/// follow-up flier drains the budget once more at frame 142, its bomb
/// detonates on the gun floor at frame 190 — the positional leg both
/// sides model — and the re-armed timer counts down through the span's
/// end. The span stops at frame 280: the re-armed timer hits zero at
/// frame 289 (warm init + key loop), past the span — P43 owns the
/// boundary.
#[test]
fn the_frame_diff_rides_the_full_bomber_cycle_through_contact_and_rearm() {
    let mut m = boot_quiet_game(2);
    m.poke(HELI_MODE_LO, 0xff);
    m.poke(HELI_MODE_HI, 0x02);
    m.poke(WAVE_COUNTER, 5);
    let mut snap = m.domain_snapshot();
    let input = quiet_input();
    let mut diverged_frames: Vec<u32> = Vec::new();
    let mut bomb_retirements = 0u32;
    let mut gun_explode_events = 0u32;
    for frame in 0..280u32 {
        if frame == 100 {
            // The mid-flight seed, on both sides. The machine takes the
            // pokes; the domain record mirrors the RAM one-to-one — the
            // layout P40's lockstep pins. The flier's row stays off
            // `FLIER_ROWS[0]` so the top-row lane check does not run.
            let flier = [4u8, 0x30, 0x1d, 0x00, 4, 0x30, 0x1d, 0x00, 0xfd, 0x00];
            for (field, &value) in flier.iter().enumerate() {
                m.poke(FLIER_BASE + field as u16, value);
            }
            m.poke(DROP_EVENT_COUNTER, 1);
            snap.fliers[0] = Flier {
                old_status: 4,
                old_y: 0x30,
                old_x_column: 0x1d,
                old_x_pixel: 0,
                status: 4,
                y: 0x30,
                x_column: 0x1d,
                x_pixel: 0,
                x_velocity: 0xfd,
                y_velocity: 0,
            };
            snap.drop_event_counter = 1;
        }
        let prev_shells_active: Vec<bool> = snap.shells.iter().map(|s| s.is_active()).collect();
        let prev_bombs_active: Vec<bool> = snap.bombs.iter().map(|b| b.is_active()).collect();
        tick(&mut snap, input);
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "frame {frame}: the machine left the loop at pc=${pc:04X}"
        );
        let machine = m.domain_snapshot();
        // The first-drop witness: on the stall's last frame the gate
        // spends the budget 4→3 and the bomb commits into slot 1 (the
        // slot scan probes slot 1 first) — status ← the flier's leftward
        // velocity, y ← old_y + `$0B`. Both sides ran this frame under
        // strict equality: the divergence set below excludes it.
        if frame == 100 {
            assert_eq!(
                machine.bomb_drop_counter, 3,
                "frame {frame}: the budget did not move"
            );
            assert!(
                machine.bombs[1].is_active(),
                "frame {frame}: no bomb committed"
            );
            assert_eq!(
                machine.bombs[1].status, 0xfd,
                "frame {frame}: the status is not the flier's velocity"
            );
            assert_eq!(
                machine.bombs[1].y, 59,
                "frame {frame}: the drop row is wrong"
            );
        }
        // The follow-up drop: the spawned rightward flier crossed its
        // `$694E` window on frame 142's gate (its old column mirror sat
        // in `4..=7`) — the budget 3→2 and the bomb drifts rightward off
        // the flier's velocity. The slot scan finds slot 1 free again:
        // the retire frame's `old_status` mirror refreshes to zero on the
        // first inactive frame.
        if frame == 142 {
            assert_eq!(
                machine.bomb_drop_counter, 2,
                "frame {frame}: the second drop missed"
            );
            assert_eq!(
                machine.bombs[1].status, 0x03,
                "frame {frame}: the follow-up is not rightward"
            );
            assert_eq!(
                machine.bombs[1].y, 29,
                "frame {frame}: the follow-up drop row is wrong"
            );
        }
        // The re-arm: the follow-up bomb reached the gun floor (`$AC`) at
        // frame 190 — the positional leg both sides model — and the
        // detonation stored `$FF` into the gun timer: the frame's tail
        // ran explode_gun and reloaded 100, DEC to 99 over the first
        // timer's countdown (48 at frame 189).
        if frame == 190 {
            assert_eq!(
                machine.exploding_gun_counter, 99,
                "frame {frame}: the re-arm did not land"
            );
            assert!(
                !machine.bombs[1].is_active(),
                "frame {frame}: the bomb is still falling"
            );
        }
        let diffs = diff_fields(&snap, &machine);
        if !diffs.is_empty() {
            diverged_frames.push(frame);
            let ev = collect_evidence(&prev_shells_active, &prev_bombs_active, &snap, &machine);
            bomb_retirements += ev.bomb_retired.len() as u32;
            if ev.gun_exploded {
                gun_explode_events += 1;
            }
            classify_frame(frame, &diffs, &ev);
            // Resync isolates the cascade: the next frame starts from the
            // machine's state, so the contact hit never chains into the
            // domain's later positional detonation.
            snap = machine;
        }
    }
    // The scenario witnesses: exactly one diverging frame — the contact
    // detonation — and the gun exploded once off it.
    assert_eq!(
        diverged_frames,
        vec![138],
        "expected the single bomb-contact frame"
    );
    assert_eq!(bomb_retirements, 1);
    assert_eq!(gun_explode_events, 1);
    let final_machine = m.domain_snapshot();
    assert_eq!(snap, final_machine);
    // The cycle witnesses past the contact: the follow-up flier retired
    // and the spawn gate's later draws stayed out of the windows (the
    // budget held at 2), the seeded flier's slot kept drifting as a dead
    // record (the machine's `$6304` motion leg has no status gate), and
    // the re-armed timer was still counting down at the span's end —
    // 99 − (279 − 190) = 10, ten frames of margin short of the frame-289
    // restart the P43 boundary test owns.
    assert_eq!(final_machine.bomb_drop_counter, 2);
    assert_eq!(final_machine.exploding_gun_counter, 10);
    assert_eq!(final_machine.wave_counter, 1);
    assert_eq!(final_machine.bomber_mode, 0x64);
}

/// P48: the registered-divergence framework under an eight-seed sweep —
/// the robustness pass over the framework the single-seed scenarios built.
///
/// The framework had only ever been ridden on hand-picked seeds (P41's
/// seed 2, the P42/P43 bomb scenario, P45's flip seed, P47's mid-flight
/// seed). This throws the fire scenario at seeds 0 through 7 — the RNG
/// word poked into `$42E4/E5` after boot (the boot seed is the high-score
/// restore, not the RNG; the formula below is arbitrary but deterministic) — and
/// demands every diverging frame carry a registered family and its
/// same-frame witness, exactly as the single-seed scenarios do.
///
/// The sweep lit the P48 family: seed 3's frames 374/375 are the
/// screen-gated shrapnel-para test `TestShrpHitPara` (`$5491`, called from
/// `UpdateShrapnel`'s `$5358` when a status ≥ 3 fragment's bitmap overlaps
/// the screen). Frame 374 — the chute leg: a fragment overlapping para[0]'s
/// chute rows strips it to `$FF` (the `old_status` mirror untouched) and
/// spawns a type-1 burst (five fragments into slots 5,7,8,9,11 — the slot
/// walk skips big fragments; the cursor tracks the last slot used, 4→11).
/// Frame 375 — the body leg: a second fragment retires the free-falling
/// record (status only, the mirror kept at `$FF` — the signature that
/// separates a shot from the landing's double clear), prices it at +2 and
/// spawns a type-0 burst. The sibling `CheckFallHit` (`$4CE6`, the
/// para-para draw-pass probe sharing the chute-loss signature) is
/// geometrically excluded here: the only other active para sits in column
/// 13, and the mark demands the mark column match.
///
/// The sweep also lit the shrapnel-flier family: seed 0's frame 542 (and
/// one hit in seed 4) retires a flier with no shell retirement in the same
/// frame — the `$5552` `TestShrpHitFlier` route, whose hit prices the
/// flier at +5 (`$562B`) and spawns the type-2 burst the witness demands.
/// The frame's score read `lo: 5 → lo: 16`, which cost a detour: `Bcd16`'s
/// Debug prints the raw bytes, and `lo: 16` is `$10` — BCD ten. The delta
/// was +5, a single hit; there is no +11 path in the score table (every
/// `IncreaseScore` caller adds 2 or 5, and the routine XORs the delta's
/// low byte into the RNG as a side effect, `$5BBE`).
///
/// The boundary seeds (0/1/2/5/6) run into the game over — the gun timer
/// arms on the saboteur's foundation breach (`$5995`) or a bomb
/// detonation (`$6A79`), both modeled on both sides — and the boundary
/// frame itself is the P43 family: the machine parks in the key loop at
/// pc=`$4044` and the single divergence is the domain-only
/// `restart_pending`. The span runs 900 frames; the non-boundary seeds
/// (3/4/7) must end in exact lockstep.
#[test]
fn the_registered_divergence_framework_holds_across_the_eight_seed_sweep() {
    const RNG_LO: u16 = 0x42e4;
    const RNG_HI: u16 = 0x42e5;

    struct Case {
        seed: u32,
        /// The diverging frames before the boundary, resync-per-frame order.
        diverged: Vec<u32>,
        /// The frame the machine left the loop at, if the span reached it.
        boundary: Option<u32>,
        shell_retirements: u32,
        flier_retirements: u32,
        para_chute_marks: u32,
        para_body_shots: u32,
        /// Frames where the shrapnel-flier family's witness held (a
        /// flier retirement with no shell retirement, priced and
        /// exploded the same frame).
        flier_shrapnel_hits: u32,
    }

    let cases = [
        Case {
            seed: 0,
            diverged: vec![229, 539, 542],
            boundary: Some(643),
            shell_retirements: 2,
            flier_retirements: 3,
            para_chute_marks: 0,
            para_body_shots: 0,
            flier_shrapnel_hits: 1,
        },
        Case {
            seed: 1,
            diverged: vec![74, 104, 229, 383],
            boundary: Some(702),
            shell_retirements: 4,
            flier_retirements: 4,
            para_chute_marks: 0,
            para_body_shots: 0,
            flier_shrapnel_hits: 0,
        },
        Case {
            seed: 2,
            diverged: vec![73],
            boundary: Some(577),
            shell_retirements: 1,
            flier_retirements: 1,
            para_chute_marks: 0,
            para_body_shots: 0,
            flier_shrapnel_hits: 0,
        },
        Case {
            seed: 3,
            diverged: vec![229, 353, 374, 375, 383, 445, 507, 570, 724],
            boundary: None,
            shell_retirements: 7,
            flier_retirements: 7,
            para_chute_marks: 1,
            para_body_shots: 1,
            flier_shrapnel_hits: 0,
        },
        Case {
            seed: 4,
            diverged: vec![135, 166, 445, 476, 570, 576, 724],
            boundary: None,
            shell_retirements: 6,
            flier_retirements: 7,
            para_chute_marks: 0,
            para_body_shots: 0,
            flier_shrapnel_hits: 1,
        },
        Case {
            seed: 5,
            diverged: vec![],
            boundary: Some(514),
            shell_retirements: 0,
            flier_retirements: 0,
            para_chute_marks: 0,
            para_body_shots: 0,
            flier_shrapnel_hits: 0,
        },
        Case {
            seed: 6,
            diverged: vec![476],
            boundary: Some(682),
            shell_retirements: 1,
            flier_retirements: 1,
            para_chute_marks: 0,
            para_body_shots: 0,
            flier_shrapnel_hits: 0,
        },
        Case {
            seed: 7,
            diverged: vec![229, 384, 663, 755],
            boundary: None,
            shell_retirements: 4,
            flier_retirements: 4,
            para_chute_marks: 0,
            para_body_shots: 0,
            flier_shrapnel_hits: 0,
        },
    ];

    for case in &cases {
        let mut m = boot_quiet_game(case.seed);
        // The RNG seed lives in `$42E4/E5` — the boot seed is the
        // high-score restore. Both sides read the same RAM, so the poke
        // keeps the oracle valid; the formula is arbitrary but fixed.
        m.poke(
            RNG_LO,
            case.seed.wrapping_mul(0x21).wrapping_add(0x13) as u8,
        );
        m.poke(
            RNG_HI,
            case.seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8,
        );
        let mut snap = m.domain_snapshot();
        let presses = 4u32;
        let mut diverged: Vec<u32> = Vec::new();
        let mut boundary = None;
        let mut shell_retirements = 0u32;
        let mut flier_retirements = 0u32;
        let mut para_chute_marks = 0u32;
        let mut para_body_shots = 0u32;
        let mut flier_shrapnel_hits = 0u32;
        for frame in 0..900u32 {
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
            let machine = m.domain_snapshot();
            if pc != MAIN {
                // The P43 boundary family: the gun timer's DEC hit zero,
                // the machine left the frame for warm init and parks in
                // the key loop; the single divergence is the domain-only
                // sticky flag. The arm route (saboteur breach or bomb
                // detonation) is modeled on both sides — the boundary is
                // the shared WarmInit entry, not a divergence family.
                assert_eq!(
                    pc, KEYLOOP,
                    "seed {}: unexpected exit pc=${pc:04X}",
                    case.seed
                );
                assert_eq!(
                    diff_fields(&snap, &machine),
                    vec!["restart_pending: domain=true machine=false"],
                    "seed {} frame {frame}: the boundary frame diverged \
                     beyond the sticky flag",
                    case.seed
                );
                boundary = Some(frame);
                break;
            }
            let diffs = diff_fields(&snap, &machine);
            if !diffs.is_empty() {
                diverged.push(frame);
                let ev = collect_evidence(&prev_shells_active, &prev_bombs_active, &snap, &machine);
                shell_retirements += ev.shell_retired.len() as u32;
                flier_retirements += ev.flier_retired.len() as u32;
                para_chute_marks += ev.para_chute_marked.len() as u32;
                para_body_shots += ev.para_body_shot.len() as u32;
                if shrapnel_flier_witness(&ev) {
                    flier_shrapnel_hits += 1;
                }
                classify_frame(frame, &diffs, &ev);
                // Resync isolates the cascade, exactly like the
                // single-seed scenarios.
                snap = machine;
            }
        }
        assert_eq!(
            diverged, case.diverged,
            "seed {}: the diverging frames moved",
            case.seed
        );
        assert_eq!(
            boundary, case.boundary,
            "seed {}: the boundary moved",
            case.seed
        );
        assert_eq!(
            shell_retirements, case.shell_retirements,
            "seed {}: the shell retirements moved",
            case.seed
        );
        assert_eq!(
            flier_retirements, case.flier_retirements,
            "seed {}: the flier retirements moved",
            case.seed
        );
        assert_eq!(
            para_chute_marks, case.para_chute_marks,
            "seed {}: the chute losses moved",
            case.seed
        );
        assert_eq!(
            para_body_shots, case.para_body_shots,
            "seed {}: the body shots moved",
            case.seed
        );
        assert_eq!(
            flier_shrapnel_hits, case.flier_shrapnel_hits,
            "seed {}: the shrapnel-flier hits moved",
            case.seed
        );
        if case.boundary.is_none() {
            // The span ends in lockstep: after the last resync the two
            // sides evolved identically to the end.
            let final_machine = m.domain_snapshot();
            assert_eq!(
                snap, final_machine,
                "seed {}: the span did not end in lockstep",
                case.seed
            );
        }
    }
}

/// P49: the bomb family's robustness across an eight-seed sweep — the
/// `$81` contact family's twin of P48's fire sweep. The bomber-wave
/// stimulus is poked identically for every seed (`seed_bomber_wave` parks
/// the leftward flier in the drop window and the drop budget); what varies
/// across seeds is only the RNG word (seed-derived, poked after boot) and
/// the boot high-score. The question: does the bomb family hold its shape —
/// exactly one diverging frame, one bomb retirement, one gun explosion —
/// across eight different RNG streams?
///
/// It does. Every seed diverges at exactly frame 38 — the machine's `$81`
/// contact flag detonates the bomb early inside the `$9B..$AC` band while
/// the tick keeps the record falling — and carries the bomb retirement plus
/// the gun-side cascade it arms (the timer arming and the latched angle,
/// both hanging off the bomb retirement). Four of the eight seeds fork the
/// flier-spawn gate at the same frame: the machine-side detonation spends
/// the frame's RNG draw, so the create gate reads a post-burst word on one
/// side and the pre-burst one on the other — the fork runs in either
/// direction (two seeds spawn on the machine only, two on the domain
/// only), and the `flier_spawn_cascade` witness (the same-frame bomb
/// retirement plus the RNG move) closes it; the spawn modeling itself is
/// correct (P47). `classify_frame` closes the frame's witnesses for all
/// eight seeds, and the resync at 38 isolates the cascade: no other frame
/// diverges, and the span ends in lockstep.
///
/// 【P77o】同一条场景把页面放进帧之后，这里的 `[38]` 变成空集、整页零漂移，
/// `flier_spawn_cascade` 也不再点亮（起爆两边同框，RNG 不再分叉）——见
/// [`the_bomb_contact_family_closes_when_the_page_is_in_the_frame`]。本条钉的是
/// pageless `tick`，它仍是公开入口。
///
/// The span stops at frame 120, before the earliest game-over boundary.
/// The boundary itself is the P43 family and stays out of this slice — and
/// it moves across seeds for a reason outside the bomb family: six seeds
/// reach it at frame 137, while the two whose RNG drops a second bomb
/// reach it at frame 213, where that second bomb's positional leg
/// (`y >= $AC`, modeled on both sides, never diverging) detonates at frame
/// 114 and re-arms the gun timer.
#[test]
fn the_bomb_contact_family_holds_across_the_eight_seed_sweep() {
    const RNG_LO: u16 = 0x42e4;
    const RNG_HI: u16 = 0x42e5;

    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        // The RNG seed lives in `$42E4/E5` — the boot seed is the
        // high-score restore, not the RNG. Both sides read the same RAM, so
        // the poke keeps the oracle valid; the formula is arbitrary but
        // fixed.
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        seed_bomber_wave(&mut m);
        let mut snap = m.domain_snapshot();
        let input = quiet_input();
        let mut diverged: Vec<u32> = Vec::new();
        let mut bomb_retirements = 0u32;
        let mut gun_explode_events = 0u32;
        for frame in 0..120u32 {
            let prev_shells_active: Vec<bool> = snap.shells.iter().map(|s| s.is_active()).collect();
            let prev_bombs_active: Vec<bool> = snap.bombs.iter().map(|b| b.is_active()).collect();
            tick(&mut snap, input);
            let pc = m.run_frame(400_000);
            assert_eq!(
                pc, MAIN,
                "seed {seed} frame {frame}: the machine left the loop at pc=${pc:04X}"
            );
            let machine = m.domain_snapshot();
            let diffs = diff_fields(&snap, &machine);
            if !diffs.is_empty() {
                diverged.push(frame);
                let ev = collect_evidence(&prev_shells_active, &prev_bombs_active, &snap, &machine);
                bomb_retirements += ev.bomb_retired.len() as u32;
                if ev.gun_exploded {
                    gun_explode_events += 1;
                }
                classify_frame(frame, &diffs, &ev);
                // Resync isolates the cascade, exactly like the single-seed
                // P42 span.
                snap = machine;
            }
        }
        assert_eq!(
            diverged,
            vec![38],
            "seed {seed}: the diverging frames moved"
        );
        assert_eq!(
            bomb_retirements, 1,
            "seed {seed}: the bomb retirements moved"
        );
        assert_eq!(
            gun_explode_events, 1,
            "seed {seed}: the gun explosions moved"
        );
        let final_machine = m.domain_snapshot();
        assert_eq!(
            snap, final_machine,
            "seed {seed}: the span did not end in lockstep"
        );
    }
}

/// P50: the para family's frame-level integration — the drop-event gate's
/// paratrooper half, the fall and the landing branch — across an
/// eight-seed sweep. The P48/P49 sweeps classified divergences in the fire
/// and bomb families; the para family had no frame-level stimulus of its
/// own — its drop plan, RNG slot selection, fall and landing were covered
/// at the routine level only (`domain_para_drop_tests` /
/// `domain_para_landing_tests`), and its frame-level appearances were the
/// incidental ones the fire sweep met (the chute loss and the body shot of
/// the shrapnel-para legs).
///
/// The stimulus (`seed_para_wave`): the quiet boot with the drop event
/// armed, the delay and bomber phases off (the `$441C` guard) and the
/// parked leftward flier feeding the drop plan. At wave 0 the parked
/// record's row lands outside the lane window, so the paras the sweep
/// witnesses come from the flier-create gate's row-0 spawns: the event
/// gate's every-21-frames census picks the drop slots, the drop plan walks
/// them, the para falls — the drop's countdown status (`$85`) decaying to
/// the open chute (`$7F`) within six frames — and the landing branch is
/// the SafeLanding one: the chute is open long before the ground, so the
/// ground column rises and no score ever moves.
///
/// The claim: zero divergence. Every frame of every seed matches field for
/// field — the drop gate, the lane census, the window and blocking checks,
/// the RNG slot selection, the fall, the SafeLanding ground raise, the
/// flier-create gate and the flier retirement all reproduce the machine
/// exactly across eight RNG streams. The witnesses keep the sweep from
/// going vacuous: every seed drops and lands at least one para, the flier
/// word moves, and the score never moves — the free-fall collateral leg
/// stays at the routine level, its frame-level appearances being the
/// registered P48 families.
///
/// The span stops at frame 450, short of the mode counter's third
/// sub-count wrap: the boot counter `$0001` reaches `$40FF`'s delay/wave
/// event only around frame 766, so the head's delay/wave leg stays out of
/// this slice, as it stays out of the P48/P49 spans.
#[test]
fn the_para_family_runs_divergence_free_across_the_eight_seed_sweep() {
    const RNG_LO: u16 = 0x42e4;
    const RNG_HI: u16 = 0x42e5;

    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        // The RNG seed lives in `$42E4/E5` — the same poke formula as the
        // P48 and P49 sweeps, before the snapshot so both sides read the
        // same RAM.
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        seed_para_wave(&mut m);
        let mut snap = m.domain_snapshot();
        let input = quiet_input();
        let mut para_drops = 0u32;
        let mut para_retires = 0u32;
        let mut score_moves = 0u32;
        let mut heli_moves = 0u32;
        let mut prev_para_active: Vec<bool> = snap.paras.iter().map(|p| p.status != 0).collect();
        let mut prev_score = snap.score;
        let mut prev_heli = snap.helicopter_count;
        for frame in 0..450u32 {
            tick(&mut snap, input);
            let pc = m.run_frame(400_000);
            assert_eq!(
                pc, MAIN,
                "seed {seed} frame {frame}: the machine left the loop at pc=${pc:04X}"
            );
            let machine = m.domain_snapshot();
            let diffs = diff_fields(&snap, &machine);
            assert!(
                diffs.is_empty(),
                "seed {seed} frame {frame}: the para family diverged — {diffs:?}"
            );
            for (i, p) in machine.paras.iter().enumerate() {
                if p.status != 0 && !prev_para_active[i] {
                    para_drops += 1;
                }
                if p.status == 0 && prev_para_active[i] {
                    para_retires += 1;
                }
            }
            prev_para_active = machine.paras.iter().map(|p| p.status != 0).collect();
            if machine.score != prev_score {
                score_moves += 1;
                prev_score = machine.score;
            }
            if machine.helicopter_count != prev_heli {
                heli_moves += 1;
                prev_heli = machine.helicopter_count;
            }
        }
        // The witnesses: the scenario ran the family on every seed.
        assert!(
            para_drops >= 1,
            "seed {seed}: no para dropped — the sweep is vacuous"
        );
        assert!(
            para_retires >= 1,
            "seed {seed}: no para landed — the sweep is vacuous"
        );
        assert!(
            heli_moves >= 1,
            "seed {seed}: the flier word never moved — the create gate stayed shut"
        );
        // Every landing was a SafeLanding — the drops open their chutes
        // long before the ground, so the score never moved (the free-fall
        // collateral leg is the routine level's, not this scenario's).
        assert_eq!(
            score_moves, 0,
            "seed {seed}: the score moved — a scoring landing fired"
        );
        let final_machine = m.domain_snapshot();
        assert_eq!(
            snap, final_machine,
            "seed {seed}: the span did not end in lockstep"
        );
    }
}

/// P51: the flier-create cascade's controlled forensics — the spawn
/// decision pinned to its RNG word, one-to-one.
///
/// The P49 sweep registered the flier-create family through its cascade
/// witness (the bomb retirement arms the burst, the create gate reads the
/// post-burst word). This slice closes the loop at the gate itself: the
/// machine is traced step by step to the gate entry (`$619A`, before the
/// guard and before the `$43` step), the gate word and the flier RAM are
/// snapshotted there, and the domain's own `update_flier_create` is then
/// replayed against both sides' gate words.
///
/// The measured timeline: the create counter boots at `$1D`, the gate
/// fires at frame 28 (ctr `$01`->`$00`, reload `$0A`), then every ten
/// frames — frame 38 under this stimulus is a gate frame, and the bomb's
/// contact detonation arms the gun timer in the same frame. On the
/// machine the bomb's contact detonation tail runs before the gate (the
/// `$81` flag, the tick's fourth step) and spends the burst's RNG there —
/// the gun's own explode edge belongs to the gun-timer tail, after the
/// gate, so the machine's frame end is not its gate word plus the `$43`
/// step and only the trace pins the word. On the domain the bomb never
/// detonates (no screen model) and the gate is the frame's only RNG
/// consumer after the constant shrapnel pass, so its word is the
/// frame-start word advanced by that constant step. The two gate words
/// differ by exactly the burst's pre-gate consumption — the fork root
/// cause — while the flier state entering the gate is identical on both
/// sides: the divergence family (the bomb retirement, the gun cascade,
/// the shrapnel burst) never touches a flier record.
///
/// The pinned fork pattern: seeds 1/2 spawn machine-only, 3/4 domain-only,
/// 5/6 agree on a spawn, 0/7 agree on a back-off — all four decision
/// regimes (spawned rightward, spawned leftward, backed off on both sides,
/// backed off in one and spawned in the other) in one sweep, so the
/// correspondence can never go vacuous.
///
/// 【P77o-b】这张 fork 表随页面进帧而塌成一致：[`the_flier_create_gate_reads_the_same_word_when_the_page_is_in_the_frame`]
/// 在同一个 `$619A` trace 点钉住机器的 post-burst 词（`GATE_WORDS_WITH_PAGE`），
/// 并证域自己的 flier 记录**就是**用这个词跑 `update_flier_create` 的输出。
/// 本条钉 pageless `tick`，fork 表原值不动。
#[test]
fn the_flier_create_gate_matches_its_rng_word_across_the_eight_seed_sweep() {
    const RNG_LO: u16 = 0x42e4;
    const RNG_HI: u16 = 0x42e5;
    const FLIER_CREATE_GATE: u16 = 0x619a;
    /// The shrapnel pass's per-frame RNG trail: one step per slot (slot 0
    /// enters the carry chain, +1) — constant, active slots or not.
    const SHRAPNEL_FRAME_RNG: u16 = (SHRAPNEL_SLOTS as u16)
        .wrapping_mul(SHRAPNEL_RNG_STEP)
        .wrapping_add(1);

    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        // The same stimulus the P49 sweep ran: the RNG poke, the opened
        // bomber wave and the parked flier.
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        seed_bomber_wave(&mut m);
        let mut snap = m.domain_snapshot();
        let input = quiet_input();
        // Frames 0..38: the P49 sweep pins frame 38 as this stimulus's
        // only diverging frame — the lockstep premise of the gate trace.
        for frame in 0..38u32 {
            tick(&mut snap, input);
            let pc = m.run_frame(400_000);
            assert_eq!(
                pc, MAIN,
                "seed {seed} frame {frame}: the machine left the loop at pc=${pc:04X}"
            );
            let machine = m.domain_snapshot();
            let diffs = diff_fields(&snap, &machine);
            assert!(
                diffs.is_empty(),
                "seed {seed} frame {frame}: the lockstep premise broke: {diffs:?}"
            );
        }
        // Frame 38: trace the machine to the gate entry. The snapshot
        // there carries the pre-guard RNG word and the pre-spawn flier
        // RAM — the exact inputs the create gate reads — then the frame
        // runs to completion.
        assert!(
            m.run_until(|pc| pc == FLIER_CREATE_GATE, 400_000).is_ok(),
            "seed {seed}: the machine never reached the flier-create gate on frame 38"
        );
        let at_gate = m.domain_snapshot();
        let machine_gate_word = at_gate.rng_state;
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "seed {seed}: the machine left the loop at pc=${pc:04X}"
        );
        let machine_final = m.domain_snapshot();
        // The domain: one tick over the same frame-start state. The
        // shrapnel pass runs before the create gate and steps the RNG a
        // constant amount per frame; the bomb never detonates on this side
        // and the gate is the frame's only consumer after it, so the gate
        // reads the frame-start word plus that constant step, and the
        // frame's whole RNG trail is the two amounts.
        let frame_start_word = snap.rng_state;
        let domain_gate_word = frame_start_word.wrapping_add(SHRAPNEL_FRAME_RNG);
        tick(&mut snap, input);
        let domain_final = snap;
        assert_eq!(
            domain_final.rng_state,
            domain_gate_word.wrapping_add(0x43),
            "seed {seed}: the domain's post-gate RNG trail moved — the create gate is not the frame's only late consumer"
        );
        // The reference replay: the domain's own create function over the
        // gate-entry flier RAM, once per side's word. The word is the only
        // input that differs — the spawn outcome must follow it one-to-one.
        let replay = |word: u16| {
            let mut fliers = at_gate.fliers;
            let mut rng = word;
            update_flier_create(
                &mut fliers,
                &mut rng,
                at_gate.sabotage_side,
                at_gate.delay_counter,
                at_gate.bomber_mode,
                at_gate.wave_counter,
                at_gate.flier_create_threshold,
            );
            fliers
        };
        let machine_expect = replay(machine_gate_word);
        let domain_expect = replay(domain_gate_word);
        assert_eq!(
            domain_expect, domain_final.fliers,
            "seed {seed}: the domain's spawn did not match the reference replay at the domain word"
        );
        assert_eq!(
            machine_expect, machine_final.fliers,
            "seed {seed}: the machine's spawn did not match the reference replay at the machine word"
        );
        // The fork root cause: the machine's burst ran before its gate
        // read, the domain's gate read the frame-start word advanced only
        // by the constant shrapnel step.
        assert_ne!(
            machine_gate_word, domain_gate_word,
            "seed {seed}: the gate words matched — the burst never reached the machine's create gate"
        );
        // The pinned fork pattern — slot 1's status at the frame boundary
        // (0 = the gate backed off, 6 = rightward bomber, 8 = leftward
        // bomber), domain side then machine side.
        let expected_fork: (u8, u8) = match seed {
            0 => (0, 0),
            1 => (0, 6),
            2 => (0, 8),
            3 => (8, 0),
            4 => (6, 0),
            5 => (6, 6),
            6 => (8, 8),
            _ => (0, 0),
        };
        assert_eq!(
            (
                domain_final.fliers[1].status,
                machine_final.fliers[1].status
            ),
            expected_fork,
            "seed {seed}: the fork pattern moved"
        );
    }
}

/// P52: the free-fall collateral leg's frame-level forensics — the landing
/// branch the P50 sweep only saw at the routine level — across an
/// eight-seed sweep.
///
/// The P50 para sweep's landings were all SafeLanding: a dropped para's
/// countdown opens its chute within six frames, long above the ground. The
/// free-fall branch (the `< 0` latch: collateral on a damaged unprotected
/// column, then the NoCollateral fall-through) needs a para that reaches its
/// stop row before the chute flips — and the drop plan cannot deliver one:
/// the drop allocation's ground guard refuses drops onto columns at height
/// 4 or more, so a dropped para's stop row stays at `$A5` (165) or lower,
/// while the longest free-fall reach across every (wave, lane) combination
/// tops out at row 102. The reachable free-fall state is the direct poke —
/// `$FF`, free fall without a chute, the state the para-para collision
/// `check_fall_hit` marks (wired in P57; the mark chain is pinned by
/// `the_check_fall_hit_mark_chain_holds_across_the_eight_seed_sweep`) —
/// parked in the `$436D` records before the first tick.
///
/// The stimulus (`seed_freefall_paras`): three free-fall paras at row 4 —
/// column 5 (damaged unprotected: ground 2), column 16 (the protected
/// column: ground 2) and column 3 (clean: ground 0) — with the drop-event
/// counter parked at `$FF` so the census never runs inside the span. The
/// sweep pins the whole landing decomposition: zero divergence on every
/// frame (the machine reproduces the landing branch, the collateral ground
/// decrement, the score adds with their RNG XOR and the shrapnel bursts
/// exactly), the score moving at frames 55 and 58 only — the two landing
/// moments (row 4 plus three rows a frame: stop row `$AA` crossed at frame
/// 55, `$B4` at frame 58) — the final score 08 (damaged column +4,
/// protected +2, clean +2), the ground table ending at 1 / 2 / 0 (collateral
/// lowered column 5; the protected column and the clean column never moved),
/// and the landing frame's shrapnel pool near saturation (three type-0
/// bursts).
#[test]
fn the_freefall_collateral_leg_holds_across_the_eight_seed_sweep() {
    const RNG_LO: u16 = 0x42e4;
    const RNG_HI: u16 = 0x42e5;

    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        // The RNG seed lives in `$42E4/E5` — the same formula the P49/P51
        // sweeps run; the landing arithmetic itself is seed-independent,
        // the RNG streams only feed the bursts' slot allocation and fizzle.
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        seed_freefall_paras(&mut m);
        let mut snap = m.domain_snapshot();
        let input = quiet_input();
        let mut score_moves: Vec<u32> = Vec::new();
        let mut shrapnel_at_landing = 0usize;
        for frame in 0..150u32 {
            let score_before = snap.score;
            tick(&mut snap, input);
            let pc = m.run_frame(400_000);
            assert_eq!(
                pc, MAIN,
                "seed {seed} frame {frame}: the machine left the loop at pc=${pc:04X}"
            );
            let machine = m.domain_snapshot();
            let diffs = diff_fields(&snap, &machine);
            assert!(
                diffs.is_empty(),
                "seed {seed} frame {frame}: the landing cascade diverged: {diffs:?}"
            );
            if snap.score != score_before {
                score_moves.push(frame);
            }
            if frame == 55 {
                shrapnel_at_landing = snap.shrapnel.iter().filter(|s| s.status != 0).count();
            }
        }
        // The two landing moments: the damaged/protected pair at frame 55
        // (stop row `$AA` at ground 2, row 4 + 3×56 = 172) and the clean
        // column at frame 58 (stop row `$B4` at ground 0, row 181).
        assert_eq!(
            score_moves,
            vec![55, 58],
            "seed {seed}: the score moves moved — the landing moments shifted"
        );
        // The score decomposition: +4 (collateral + NoCollateral), +2
        // (protected column), +2 (clean column) — BCD 08.
        assert_eq!(
            snap.score,
            Bcd16::new(8, 0),
            "seed {seed}: the final score moved"
        );
        // The ground table: collateral lowered column 5 (2 -> 1); the
        // protected column 16 and the clean column 3 never moved.
        assert_eq!(
            snap.ground[5], 1,
            "seed {seed}: column 5's collateral decrement moved"
        );
        assert_eq!(
            snap.ground[16], 2,
            "seed {seed}: the protected column moved"
        );
        assert_eq!(snap.ground[3], 0, "seed {seed}: the clean column moved");
        // The bursts: three type-0 spawns at the landing frame saturate the
        // fourteen-slot pool (the fizzle trims one or two by the boundary).
        assert!(
            shrapnel_at_landing >= 13,
            "seed {seed}: the landing frame's shrapnel pool never filled — the bursts never spawned"
        );
    }
}

/// P53: the natural saboteur chain under an eight-seed sweep — the
/// para landing raises the ground table, the detection arms the walk, the
/// scan stops at the gun boundary, the gun explodes, the timer runs out and
/// the machine leaves the frame — every frame in lockstep, on all eight
/// seeds.
///
/// The quiet scenario (the P40 stimulus, no pokes) is the natural home of
/// the saboteur family: SafeLanding paras raise their columns one at a
/// time, and the boot hill's column 16 starts at height 3 — one landing
/// short of the 4-high breach. The chain runs identically on all eight
/// seeds (the quiet boot's spawn schedule is seed-independent in this
/// span — the probe pinned the same frames on 0..=7):
///
/// - f225/f372/f414: earlier SafeLandings raise far columns (31, 6/14, 32)
///   — none near the gun.
/// - f525: the chute para on column 16 (status `$7F`, y 165) crosses its
///   stop row `$A5` (ground 3) — the record clears (status and mirror both
///   zero) and the column rises 3 → 4: the breach.
/// - f526: detection writes side 1, but the sky is busy (three paras, one
///   flier, the helicopter word nonzero) — the walk defers while the side
///   survives (the `$5B28` write precedes the busy scan).
/// - f619: the last para lands (column 6, ground 1 → 2) — the sky clears.
/// - f620: `check_sabotage` reads the quiet sky, arms the walk, and the
///   left scan stops at column 16 — the gun boundary — so the gun explodes
///   this frame: the `$FF` edge is consumed by the frame's own gun-timer
///   tail (angle 0, the type-4 burst saturates the 14-slot pool, timer
///   reload `$64`, DEC → `$63`). The walk block stays zeroed — the explode
///   path never seeds it, only the in-progress flag is set.
/// - f621..f718: the timer counts `$63` → `$01`; the walk stays frozen
///   (`check_sabotage` returns on the nonzero timer).
/// - f719: the timer hits zero — the machine leaves the frame for warm
///   init and parks in the key loop; the tick's only divergence is the
///   domain-only sticky `restart_pending` flag (the P43 boundary contract).
///
/// The whole 720-frame chain is divergence-free on every seed — the
/// machine reproduces the landing branch, the deferral, the boundary
/// explode, the burst and the timer exactly, field for field.
#[test]
fn the_saboteur_chain_holds_across_the_eight_seed_sweep() {
    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        let mut snap = m.domain_snapshot();
        let input = quiet_input();
        let mut landing_frame: Option<u32> = None;
        let mut side_frame: Option<u32> = None;
        let mut arm_frame: Option<u32> = None;
        for frame in 0..719u32 {
            let ground16_before = snap.ground[16];
            let side_before = snap.sabotage_side;
            let wip_before = snap.saboteur.walk_in_progress;
            let paras_before = snap.paras;
            let shrapnel_before = snap.shrapnel.iter().filter(|s| s.status != 0).count();
            tick(&mut snap, input);
            let pc = m.run_frame(400_000);
            assert_eq!(
                pc, MAIN,
                "seed {seed} frame {frame}: the machine left the loop at pc=${pc:04X}"
            );
            let machine = m.domain_snapshot();
            let diffs = diff_fields(&snap, &machine);
            assert!(
                diffs.is_empty(),
                "seed {seed} frame {frame}: the chain diverged: {diffs:?}"
            );
            // The landing: the chute para on column 16 clears its record
            // and the column rises 3 → 4 in the same frame.
            if landing_frame.is_none() && machine.ground[16] == 4 && ground16_before == 3 {
                let landed = (0..PARA_SLOTS).any(|slot| {
                    paras_before[slot].x == 16
                        && paras_before[slot].status != 0
                        && machine.paras[slot].status == 0
                });
                assert!(
                    landed,
                    "seed {seed} frame {frame}: column 16 rose with no para landing"
                );
                landing_frame = Some(frame);
            }
            // The detection: the side is written while the sky is busy —
            // the walk defers, the side survives.
            if side_frame.is_none() && machine.sabotage_side != side_before {
                let sky_busy = machine.paras.iter().any(|para| para.status != 0)
                    || machine.fliers.iter().any(|flier| flier.status != 0)
                    || machine.helicopter_count != 0
                    || machine.active_bomber_count != 0;
                assert!(
                    sky_busy,
                    "seed {seed} frame {frame}: the detection fired on a quiet sky"
                );
                side_frame = Some(frame);
            }
            // The arming frame: the walk arms and the gun explodes — the
            // `$FF` edge consumed by the frame's own tail, the burst
            // saturating the pool from empty.
            if arm_frame.is_none() && machine.saboteur.walk_in_progress != wip_before {
                assert_eq!(
                    machine.sabotage_side, 1,
                    "seed {seed} frame {frame}: the walk armed on the wrong side"
                );
                assert_eq!(
                    machine.exploding_gun_counter, 0x63,
                    "seed {seed} frame {frame}: the explode frame's timer did not reload"
                );
                assert_eq!(
                    machine.current_gun_angle, 0,
                    "seed {seed} frame {frame}: the gun angle did not latch to zero"
                );
                let shrapnel_after = machine.shrapnel.iter().filter(|s| s.status != 0).count();
                assert!(
                    shrapnel_after > shrapnel_before,
                    "seed {seed} frame {frame}: the explode frame spawned no burst"
                );
                arm_frame = Some(frame);
            }
            snap = machine;
        }
        // The chain's pinned frames — identical on all eight seeds.
        assert_eq!(
            landing_frame,
            Some(525),
            "seed {seed}: the column-16 landing moved"
        );
        assert_eq!(
            side_frame,
            Some(526),
            "seed {seed}: the detection frame moved"
        );
        assert_eq!(arm_frame, Some(620), "seed {seed}: the arming frame moved");
        // The walk block stays zeroed on the explode path — only the
        // in-progress flag is set.
        assert_eq!(
            snap.saboteur,
            SaboteurWalk {
                walk_in_progress: 1,
                ..SaboteurWalk::default()
            },
            "seed {seed}: the walk block moved on the explode path"
        );
        // The timer span: `$63` at frame 620 counts down to `$01` at frame
        // 718 (the reload `$64` minus the two DEC passes).
        assert_eq!(
            snap.exploding_gun_counter, 1,
            "seed {seed}: the timer did not reach $01 at the span's end"
        );
        assert_eq!(snap.sabotage_side, 1, "seed {seed}: the side moved");
        assert_eq!(snap.ground[16], 4, "seed {seed}: the breach column moved");
        // The boundary frame: the timer hits zero, the machine leaves the
        // frame for warm init, and the tick's only divergence is the
        // domain-only sticky flag (the P43 contract).
        tick(&mut snap, input);
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, KEYLOOP,
            "seed {seed}: the boundary frame did not leave the loop"
        );
        let machine = m.domain_snapshot();
        assert_eq!(
            diff_fields(&snap, &machine),
            vec!["restart_pending: domain=true machine=false"],
            "seed {seed}: the boundary frame diverged beyond the sticky flag"
        );
        assert!(
            snap.restart_pending,
            "seed {seed}: the tick did not raise the sticky flag"
        );
        assert_eq!(
            snap.exploding_gun_counter, 0,
            "seed {seed}: the timer did not reach zero"
        );
    }
}

/// P54: the dig-walk cycle — the saboteur's frame-level walk under the
/// natural tick loop. Candidate ① of the evaluation: a quiet sky with a
/// single over-tall column (15 → 5) beside an under-cut breach column
/// (16 → 1) drives the left-side detection on the first frame, and the
/// saboteur walks column 15 down three steps while raising its neighbour
/// 16, latching the anim mode and the extra-drop budget each cycle, until
/// the rescan reaches the boundary column 16 and the gun arms. The span
/// rides the whole chain — three dig cycles, the explosion, the timer
/// countdown — to the game-over boundary. The walk itself is deterministic
/// across the eight seeds (no RNG on the walk path); only the burst is
/// seed-dependent, so every seed walks the same frames and diverges from
/// the oracle nowhere.
#[test]
fn the_saboteur_dig_walk_holds_across_the_eight_seed_sweep() {
    const RNG_LO: u16 = 0x42e4;
    const RNG_HI: u16 = 0x42e5;
    const FLIER_CREATE_GATE: u16 = 0x42d7;

    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        // The RNG seed lives in `$42E4/E5` — the boot seed is the
        // high-score restore, not the RNG. Both sides read the same RAM, so
        // the poke keeps the oracle valid; the formula is arbitrary but
        // fixed. It only feeds the burst, never the walk.
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        // Press the para census and the flier generator so the sky stays
        // quiet and the detection fires on the first frame.
        m.poke(DROP_EVENT_COUNTER, 0xff);
        m.poke(FLIER_CREATE_GATE, 0xff);
        // Candidate ①: column 15 stands one tall (5), the breach column 16
        // stands low (1) — side 1's left scan stops at 15, and the walk digs
        // 15 / raises 16 until the rescan reaches the boundary column.
        m.poke(GROUND_BASE + 15, 5);
        m.poke(GROUND_BASE + 16, 1);
        let mut snap = m.domain_snapshot();
        let input = quiet_input();
        // One record per dig cycle: the frame, the two touched columns, the
        // latched anim mode and the extra-drop budget.
        let mut dig_records: Vec<(u32, u8, u8, u8, u8)> = Vec::new();
        let mut explode_frame: Option<u32> = None;
        let mut explode_side: u8 = 0;
        let mut explode_walk = SaboteurWalk::default();
        let mut explode_shrapnel: usize = 0;
        let mut explode_prev_shrapnel: usize = 0;
        let mut prev_shrapnel = snap.shrapnel.iter().filter(|s| s.status != 0).count();
        for frame in 0..125u32 {
            let g15_before = snap.ground[15];
            tick(&mut snap, input);
            let pc = m.run_frame(400_000);
            assert_eq!(
                pc, MAIN,
                "seed {seed} frame {frame}: the machine left the loop at pc=${pc:04X}"
            );
            let machine = m.domain_snapshot();
            let diffs = diff_fields(&snap, &machine);
            assert!(
                diffs.is_empty(),
                "seed {seed} frame {frame}: the walk diverged: {diffs:?}"
            );
            let cur_shrapnel = machine.shrapnel.iter().filter(|s| s.status != 0).count();
            if machine.ground[15] != g15_before {
                dig_records.push((
                    frame,
                    machine.ground[15],
                    machine.ground[16],
                    machine.saboteur.anim_mode,
                    machine.saboteur.extra_drop,
                ));
            }
            if explode_frame.is_none() && machine.exploding_gun_counter == 0x63 {
                explode_frame = Some(frame);
                explode_side = machine.sabotage_side;
                explode_walk = machine.saboteur;
                explode_shrapnel = cur_shrapnel;
                explode_prev_shrapnel = prev_shrapnel;
            }
            prev_shrapnel = cur_shrapnel;
            snap = machine;
        }
        // The three dig cycles — identical on all eight seeds. Cycle 1
        // raises the extra-drop budget (diff 4 → ed 10, mode 2); cycle 2
        // reuses mode 2 with an empty budget; cycle 3 flattens the column
        // (mode 0). Each cycle digs column 15 one step and raises 16 one.
        assert_eq!(
            dig_records,
            vec![(0, 4, 2, 2, 10), (12, 3, 3, 2, 0), (19, 2, 4, 0, 0),],
            "seed {seed}: the dig-walk cycles moved"
        );
        // The explosion: the rescan reaches the boundary column 16 and the
        // gun arms — the frame's own tail consumes the `$FF` edge and
        // reloads the timer `$63`.
        assert_eq!(
            explode_frame,
            Some(26),
            "seed {seed}: the explosion frame moved"
        );
        assert_eq!(
            explode_side, 1,
            "seed {seed}: the explosion armed the wrong side"
        );
        assert!(
            explode_shrapnel > explode_prev_shrapnel,
            "seed {seed}: the explosion frame spawned no burst"
        );
        // The walk block at the explosion: the walker reached column 16 and
        // its animation completed — in-progress stays set, the countdown and
        // the extra-drop budget are spent.
        assert_eq!(
            explode_walk.walk_in_progress, 1,
            "seed {seed}: the walk cleared its in-progress flag on the explode path"
        );
        assert_eq!(
            explode_walk.horizontal_mvmt, 0,
            "seed {seed}: the walk countdown did not reach zero at the explosion"
        );
        assert_eq!(
            explode_walk.walk_x_hi, 16,
            "seed {seed}: the walker did not reach the boundary column"
        );
        assert_eq!(
            explode_walk.anim_mode, 0,
            "seed {seed}: the anim mode did not flatten at the explosion"
        );
        assert_eq!(
            explode_walk.extra_drop, 0,
            "seed {seed}: the extra-drop budget did not empty at the explosion"
        );
        // The end-of-span state: the side holds, column 15 is dug down to 2
        // and 16 raised to 4, the walk block freezes through the countdown
        // (the tick returns early while the gun timer runs), and the timer
        // sits at `$01` one frame before the boundary.
        assert_eq!(snap.sabotage_side, 1, "seed {seed}: the side moved");
        assert_eq!(snap.ground[15], 2, "seed {seed}: column 15 moved");
        assert_eq!(snap.ground[16], 4, "seed {seed}: column 16 moved");
        assert_eq!(
            snap.saboteur, explode_walk,
            "seed {seed}: the walk block moved during the countdown"
        );
        assert_eq!(
            snap.exploding_gun_counter, 1,
            "seed {seed}: the timer did not reach $01 at the span's end"
        );
        // The boundary frame: the timer hits zero, the machine leaves the
        // frame for warm init and parks in the key loop, and the tick's only
        // divergence is the domain-only sticky flag (the P43 contract).
        tick(&mut snap, input);
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, KEYLOOP,
            "seed {seed}: the boundary frame did not leave the loop"
        );
        let machine = m.domain_snapshot();
        assert_eq!(
            diff_fields(&snap, &machine),
            vec!["restart_pending: domain=true machine=false"],
            "seed {seed}: the boundary frame diverged beyond the sticky flag"
        );
        assert!(
            snap.restart_pending,
            "seed {seed}: the tick did not raise the sticky flag"
        );
        assert_eq!(
            snap.exploding_gun_counter, 0,
            "seed {seed}: the timer did not reach zero"
        );
    }
}

/// P55: the saboteur chain completes across the restart boundary. P53
/// pinned the natural detection→explode chain and P54 the dig-walk cycles,
/// but both stopped at the game-over boundary — the post-restart side of
/// the saboteur was untested. This slice rides the P54 dig-walk span across
/// its boundary: the timer hits zero at frame 125, the machine parks in the
/// key loop, the steer key restarts through the late-entry header, and the
/// lockstep resumes. The new witness is the terrain reset — the saboteur's
/// dug column (15: 5→2) and raised neighbour (16: 1→4) return to the boot
/// heights (0 and 3) on the restart, so the damage is undone. The restart
/// frame and the 40 frames that follow match field for field on all eight
/// seeds.
#[test]
fn the_saboteur_chain_completes_across_the_restart_boundary() {
    const RNG_LO: u16 = 0x42e4;
    const RNG_HI: u16 = 0x42e5;
    const FLIER_CREATE_GATE: u16 = 0x42d7;

    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        // The P54 stimulus: the RNG poke only feeds the burst, the para
        // census and flier generator stay pressed so the sky is quiet, and
        // the over-tall column 15 beside the under-cut column 16 drive the
        // left-side detection and the dig walk.
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        m.poke(DROP_EVENT_COUNTER, 0xff);
        m.poke(FLIER_CREATE_GATE, 0xff);
        m.poke(GROUND_BASE + 15, 5);
        m.poke(GROUND_BASE + 16, 1);
        let mut snap = m.domain_snapshot();
        let input = quiet_input();
        // The P54 dig-walk span: three dig cycles, the boundary explosion
        // and the timer countdown, every frame lockstep.
        for frame in 0..125u32 {
            tick(&mut snap, input);
            let pc = m.run_frame(400_000);
            assert_eq!(
                pc, MAIN,
                "seed {seed} frame {frame}: the machine left the loop at pc=${pc:04X}"
            );
            let machine = m.domain_snapshot();
            let diffs = diff_fields(&snap, &machine);
            assert!(
                diffs.is_empty(),
                "seed {seed} frame {frame}: the walk diverged: {diffs:?}"
            );
            snap = machine;
        }
        // The saboteur's damage before the boundary: column 15 dug down to
        // 2 and its neighbour 16 raised up to 4.
        assert_eq!(
            snap.ground[15], 2,
            "seed {seed}: column 15 did not dig down"
        );
        assert_eq!(
            snap.ground[16], 4,
            "seed {seed}: column 16 did not raise up"
        );
        // The boundary frame: the timer hits zero, the machine leaves the
        // frame for warm init and parks in the key loop, and the tick's
        // only divergence is the domain-only sticky flag (the P43 contract).
        tick(&mut snap, input);
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, KEYLOOP,
            "seed {seed}: the boundary frame did not leave the loop"
        );
        let machine = m.domain_snapshot();
        assert_eq!(
            diff_fields(&snap, &machine),
            vec!["restart_pending: domain=true machine=false"],
            "seed {seed}: the boundary frame diverged beyond the sticky flag"
        );
        // The keyless pass: the machine spins in the key loop without
        // writing; the domain's still-wait outcome writes nothing either.
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, KEYLOOP,
            "seed {seed}: the keyless pass left the key loop"
        );
        let outcome = restart_step(
            &mut snap,
            RestartInput {
                keyboard: 0,
                paddle_counts: [0, 0],
            },
        );
        assert_eq!(
            outcome,
            RestartOutcome::StillWaiting,
            "seed {seed}: the keyless pass restarted"
        );
        assert_eq!(
            diff_fields(&snap, &m.domain_snapshot()),
            vec!["restart_pending: domain=true machine=false"],
            "seed {seed}: the keyless pass changed the board"
        );
        // The restart: the machine consumes the key and runs init_game +
        // the reload tail + the late-entry header + the frame body (no
        // frame head) and returns to MAIN; the domain replays the same
        // three steps and matches field for field.
        m.key_down(b'Y');
        assert_eq!(
            m.run_frame(400_000),
            MAIN,
            "seed {seed}: the restart did not return to MAIN"
        );
        m.key_up();
        let outcome = restart_step(
            &mut snap,
            RestartInput {
                keyboard: 0xd9,
                paddle_counts: [0, 0],
            },
        );
        assert_eq!(
            outcome,
            RestartOutcome::Restarted,
            "seed {seed}: the restart did not fire"
        );
        assert!(
            !snap.restart_pending,
            "seed {seed}: the restart did not consume the sticky flag"
        );
        late_entry_step(&mut snap, LateEntryInput { x: 0xff, a: 0x34 });
        update_game(&mut snap, input);
        let machine = m.domain_snapshot();
        assert_eq!(
            diff_fields(&snap, &machine),
            Vec::<String>::new(),
            "seed {seed}: the restart frame drifted from the machine"
        );
        // The terrain reset — the new witness: the saboteur's dug column
        // and raised neighbour return to the boot heights, so the damage
        // is undone by the restart.
        assert_eq!(
            machine.ground[15], 0,
            "seed {seed}: column 15 did not reset to the boot height"
        );
        assert_eq!(
            machine.ground[16], 3,
            "seed {seed}: column 16 did not reset to the boot height"
        );
        // The lockstep resumes: every frame from here on matches field for
        // field until the span ends (the next game-over sits far past the
        // span — the saboteur needs the walk-in cycle again).
        snap = machine;
        for frame in 1..=40u32 {
            tick(&mut snap, input);
            let pc = m.run_frame(400_000);
            assert_eq!(
                pc, MAIN,
                "seed {seed} post-restart frame {frame}: the machine left the loop at pc=${pc:04X}"
            );
            let diffs = diff_fields(&snap, &m.domain_snapshot());
            assert!(
                diffs.is_empty(),
                "seed {seed} post-restart frame {frame}: {diffs:?}"
            );
        }
    }
}

/// P56: the right-scan mirror of P54's dig-walk — candidate ③ of the
/// evaluation: P53/P54/P55 all walked side 1 (the left scan), so the side-2
/// path stays untested at frame level. A quiet sky with the tall column on
/// the right (22 → 5) beside an under-cut boundary column (21 → 1) drives
/// the right-side detection (`ground[22] >= 3`), the right scan steps over
/// the low boundary column and stops at 22, and the saboteur walks column
/// 22 down three steps while raising its neighbour 21 — the exact mirror of
/// P54, down to the diff sequence 4/2/0 and therefore the frame timing.
/// The side-2-specific witness is the horizontal step: side 2 decrements
/// `x_lo`, so the first step borrows (`x_lo` 0 → `$FF` → `x_hi` − 1,
/// `x_lo` = 6) where side 1's carry only fires on the seventh step; after
/// the seven steps the walker's `x_hi` reaches the boundary column 21, the
/// rescan stops there and the gun arms. The walk is deterministic across
/// the eight seeds (no RNG on the walk path); only the burst is
/// seed-dependent.
#[test]
fn the_saboteur_right_scan_walk_holds_across_the_eight_seed_sweep() {
    const RNG_LO: u16 = 0x42e4;
    const RNG_HI: u16 = 0x42e5;
    const FLIER_CREATE_GATE: u16 = 0x42d7;

    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        // The RNG seed lives in `$42E4/E5` — the boot seed is the
        // high-score restore, not the RNG. Both sides read the same RAM, so
        // the poke keeps the oracle valid; the formula is arbitrary but
        // fixed. It only feeds the burst, never the walk.
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        // Press the para census and the flier generator so the sky stays
        // quiet and the detection fires on the first frame.
        m.poke(DROP_EVENT_COUNTER, 0xff);
        m.poke(FLIER_CREATE_GATE, 0xff);
        // Candidate ③: column 22 stands one tall (5), the boundary column
        // 21 stands low (1) — side 2's right scan steps over 21 and stops
        // at 22, and the walk digs 22 / raises 21 until the rescan reaches
        // the boundary column.
        m.poke(GROUND_BASE + 22, 5);
        m.poke(GROUND_BASE + 21, 1);
        let mut snap = m.domain_snapshot();
        let input = quiet_input();
        // One record per dig cycle: the frame, the two touched columns, the
        // latched anim mode and the extra-drop budget.
        let mut dig_records: Vec<(u32, u8, u8, u8, u8)> = Vec::new();
        let mut explode_frame: Option<u32> = None;
        let mut explode_side: u8 = 0;
        let mut explode_walk = SaboteurWalk::default();
        let mut explode_shrapnel: usize = 0;
        let mut explode_prev_shrapnel: usize = 0;
        let mut prev_shrapnel = snap.shrapnel.iter().filter(|s| s.status != 0).count();
        for frame in 0..125u32 {
            let g22_before = snap.ground[22];
            tick(&mut snap, input);
            let pc = m.run_frame(400_000);
            assert_eq!(
                pc, MAIN,
                "seed {seed} frame {frame}: the machine left the loop at pc=${pc:04X}"
            );
            let machine = m.domain_snapshot();
            let diffs = diff_fields(&snap, &machine);
            assert!(
                diffs.is_empty(),
                "seed {seed} frame {frame}: the walk diverged: {diffs:?}"
            );
            if frame == 0 {
                // The side-2 borrow witness: the first horizontal step of
                // the cycle decrements `x_lo` from 0, the `$80` test fires
                // the borrow — `x_hi` drops to the boundary column 21 and
                // `x_lo` latches at 6. (Side 1's first step is the quiet
                // `x_lo` = 1; its carry only fires on the seventh step.)
                assert_eq!(
                    machine.saboteur.walk_x_hi, 21,
                    "seed {seed}: the first side-2 step did not borrow into the boundary column"
                );
                assert_eq!(
                    machine.saboteur.walk_x_lo, 6,
                    "seed {seed}: the borrow path did not latch x_lo at 6"
                );
            }
            let cur_shrapnel = machine.shrapnel.iter().filter(|s| s.status != 0).count();
            if machine.ground[22] != g22_before {
                dig_records.push((
                    frame,
                    machine.ground[22],
                    machine.ground[21],
                    machine.saboteur.anim_mode,
                    machine.saboteur.extra_drop,
                ));
            }
            if explode_frame.is_none() && machine.exploding_gun_counter == 0x63 {
                explode_frame = Some(frame);
                explode_side = machine.sabotage_side;
                explode_walk = machine.saboteur;
                explode_shrapnel = cur_shrapnel;
                explode_prev_shrapnel = prev_shrapnel;
            }
            prev_shrapnel = cur_shrapnel;
            snap = machine;
        }
        // The three dig cycles — identical on all eight seeds and identical
        // to P54's side-1 cycles (the diff sequence 4/2/0 is the mirror's
        // own): cycle 1 raises the extra-drop budget (diff 4 → ed 10, mode
        // 2); cycle 2 reuses mode 2 with an empty budget; cycle 3 flattens
        // the column (mode 0). Each cycle digs column 22 one step and
        // raises 21 one.
        assert_eq!(
            dig_records,
            vec![(0, 4, 2, 2, 10), (12, 3, 3, 2, 0), (19, 2, 4, 0, 0),],
            "seed {seed}: the right-scan dig-walk cycles moved"
        );
        // The explosion: the rescan reaches the boundary column 21 and the
        // gun arms — the frame's own tail consumes the `$FF` edge and
        // reloads the timer `$63`.
        assert_eq!(
            explode_frame,
            Some(26),
            "seed {seed}: the explosion frame moved"
        );
        assert_eq!(
            explode_side, 2,
            "seed {seed}: the explosion armed the wrong side"
        );
        assert!(
            explode_shrapnel > explode_prev_shrapnel,
            "seed {seed}: the explosion frame spawned no burst"
        );
        // The walk block at the explosion: the walker reached the boundary
        // column 21 through the borrow path — `x_lo` sits back at 0 (seven
        // steps: one borrow + six plain decrements) — and its animation
        // completed: in-progress stays set, the countdown and the
        // extra-drop budget are spent.
        assert_eq!(
            explode_walk.walk_in_progress, 1,
            "seed {seed}: the walk cleared its in-progress flag on the explode path"
        );
        assert_eq!(
            explode_walk.horizontal_mvmt, 0,
            "seed {seed}: the walk countdown did not reach zero at the explosion"
        );
        assert_eq!(
            explode_walk.walk_x_hi, 21,
            "seed {seed}: the walker did not reach the boundary column"
        );
        assert_eq!(
            explode_walk.walk_x_lo, 0,
            "seed {seed}: the borrow path did not return x_lo to zero"
        );
        assert_eq!(
            explode_walk.anim_mode, 0,
            "seed {seed}: the anim mode did not flatten at the explosion"
        );
        assert_eq!(
            explode_walk.extra_drop, 0,
            "seed {seed}: the extra-drop budget did not empty at the explosion"
        );
        // The end-of-span state: the side holds at 2, column 22 is dug down
        // to 2 and 21 raised to 4, the walk block freezes through the
        // countdown (the tick returns early while the gun timer runs), and
        // the timer sits at `$01` one frame before the boundary.
        assert_eq!(snap.sabotage_side, 2, "seed {seed}: the side moved");
        assert_eq!(snap.ground[22], 2, "seed {seed}: column 22 moved");
        assert_eq!(snap.ground[21], 4, "seed {seed}: column 21 moved");
        assert_eq!(
            snap.saboteur, explode_walk,
            "seed {seed}: the walk block moved during the countdown"
        );
        assert_eq!(
            snap.exploding_gun_counter, 1,
            "seed {seed}: the timer did not reach $01 at the span's end"
        );
        // The boundary frame: the timer hits zero, the machine leaves the
        // frame for warm init and parks in the key loop, and the tick's only
        // divergence is the domain-only sticky flag (the P43 contract).
        tick(&mut snap, input);
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, KEYLOOP,
            "seed {seed}: the boundary frame did not leave the loop"
        );
        let machine = m.domain_snapshot();
        assert_eq!(
            diff_fields(&snap, &machine),
            vec!["restart_pending: domain=true machine=false"],
            "seed {seed}: the boundary frame diverged beyond the sticky flag"
        );
        assert!(
            snap.restart_pending,
            "seed {seed}: the tick did not raise the sticky flag"
        );
        assert_eq!(
            snap.exploding_gun_counter, 0,
            "seed {seed}: the timer did not reach zero"
        );
    }
}

#[test]
fn the_check_fall_hit_mark_chain_holds_across_the_eight_seed_sweep() {
    const RNG_LO: u16 = 0x42e4;
    const RNG_HI: u16 = 0x42e5;
    const FLIER_CREATE_GATE: u16 = 0x42d7;

    fn poke_para(m: &mut SemanticMachine, slot: usize, status: u8, x: u8, y: u8) {
        let base = PARA_BASE + (slot as u16) * PARA_STRIDE;
        m.poke(base, status);
        m.poke(base + 1, status);
        m.poke(base + 2, x);
        m.poke(base + 3, y);
        m.poke(base + 4, y);
    }

    // The P57 probe sweep (58 observations) condensed into five lockstep
    // families: (name, the poked records as (status, x, y), the slots whose
    // status byte witnesses the mark, the frame the first mark must land
    // on). Every family runs the domain tick against the machine frame by
    // frame — the mark (`status = $FF`, the `old_status` mirror kept), the
    // type-1 burst and the shared-RNG interleaving all have to match.
    type Family = (&'static str, &'static [(u8, u8, u8)], &'static [usize], u32);
    let families: [Family; 5] = [
        // Catch-up: the faller (slot 1) closes at 2 rows/frame and its
        // draw marks the chute once the boundary window opens
        // (draw_row + 9 == cand_y).
        ("catch-up", &[(0x02, 7, 60), (0xff, 7, 48)], &[0], 2),
        // Below-start: the faller starts 5 rows under the chute — the
        // (cand_y + 4 >= draw_row) edge (61 + 4 == 65); gap 6 would miss.
        ("below-start", &[(0x02, 7, 60), (0xff, 7, 65)], &[0], 0),
        // Free-fall candidate: the countdown drawer's own scan skips the
        // $FF faller; the faller's draw marks the countdown at the
        // (draw_row + 9 == cand_y) edge (44 + 9 == 53).
        (
            "freefall-candidate",
            &[(0xfe, 7, 50), (0xff, 7, 44)],
            &[0],
            0,
        ),
        // Chute drawer over an unmoved countdown candidate (j > i): the
        // window reads the candidate's pre-motion y; delta 6 sits inside
        // the probed [-4, 9] band.
        ("chute-drawer", &[(0x02, 7, 50), (0xfe, 7, 56)], &[1], 0),
        // Multi-mark cascade: the drawer's single scan marks BOTH the
        // countdown and the faller (the loop does not stop at the first
        // hit), and the freshly marked faller's own draw marks the chute
        // back — all three records land on $FF within frame 0.
        (
            "multi-mark-cascade",
            &[(0x02, 7, 50), (0xfe, 7, 52), (0xff, 7, 55)],
            &[0, 1, 2],
            0,
        ),
    ];

    for (name, records, witness, mark_frame) in families {
        for seed in 0..8u32 {
            let mut m = boot_quiet_game(seed);
            // Same RNG formula as the P56 sweep: the seed only feeds the
            // burst allocation, never the window rule.
            m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
            m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
            // Keep the sky quiet: no drop events, no flier generation.
            m.poke(DROP_EVENT_COUNTER, 0xff);
            m.poke(FLIER_CREATE_GATE, 0xff);
            for (slot, (status, x, y)) in records.iter().enumerate() {
                poke_para(&mut m, slot, *status, *x, *y);
            }
            let mut snap = m.domain_snapshot();
            let input = quiet_input();
            let mut first_mark: Option<u32> = None;
            for frame in 0..60u32 {
                tick(&mut snap, input);
                let pc = m.run_frame(400_000);
                assert_eq!(
                    pc, MAIN,
                    "{name} seed {seed} frame {frame}: the machine left the loop at pc=${pc:04X}"
                );
                let machine = m.domain_snapshot();
                let diffs = diff_fields(&snap, &machine);
                assert!(
                    diffs.is_empty(),
                    "{name} seed {seed} frame {frame}: the mark chain diverged: {diffs:?}"
                );
                if first_mark.is_none()
                    && witness
                        .iter()
                        .any(|slot| m.peek(PARA_BASE + (*slot as u16) * PARA_STRIDE) == 0xff)
                {
                    first_mark = Some(frame);
                }
                snap = machine;
            }
            assert_eq!(
                first_mark,
                Some(mark_frame),
                "{name} seed {seed}: the mark landed on the wrong frame"
            );
        }
    }
}

/// P58: the para-para `check_fall_hit` (`$4CE6`) mark chain under natural
/// drop dynamics — the reachability fact the P57 pending-evidence left open.
///
/// The stimulus is the P50 para wave (`seed_para_wave`): the quiet boot with
/// the `$42D6` event gate armed, the delay and bomber phases off and the
/// parked flier feeding the drop plan. The drops come from the flier-create
/// gate's row-0 spawns — every drop is row 0 (initial status `$85`, the six
/// frame pre-chute countdown, spawn row `$0E`) — and the event gate fires
/// every 21 frames (`$15` reload).
///
/// The claim: the mark chain never fires. Two paras share a column only when
/// the gate drops them 21 frames apart; at the second drop the first has
/// already fallen 33 rows (six countdown frames at three rows each, then
/// fifteen chute frames at one), and the second's six frame countdown catches
/// up at most 12 rows (two rows per frame of differential) before `$80` decays
/// to `$7F` and flips it to the chute. The same-column gap therefore freezes
/// at 33 − 12 = 21 rows — above the `$4CE6` window's nine. The scan runs every
/// frame the paras draw, but a same-column candidate never sits inside the row
/// window, so no para is ever marked `$FF`.
///
/// The witnesses keep the claim from going vacuous: every seed drops at least
/// one para, the sweep arms the scan (two live paras share a column) on the
/// seeds whose RNG lines the drops up — in this sweep seeds 1 and 6 — and the
/// closest same-column gap never drops below ten.
///
/// The screen-door residual (P57) stays pending: natural drop dynamics never
/// close the window, so natural play cannot tell the always-open domain scan
/// from a screen-gated machine scan — the `$FF` state remains reachable only
/// by the direct poke the P57 sweep pinned. The span stops at frame 450, short
/// of the mode counter's wave event (~frame 766), as in the P50 sweep.
#[test]
fn the_para_mark_chain_stays_unreachable_across_the_eight_seed_sweep() {
    const RNG_LO: u16 = 0x42e4;
    const RNG_HI: u16 = 0x42e5;

    let mut armed_frames = 0u32;
    let mut closest_gap = u16::MAX;
    let mut marks = 0u32;

    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        // The RNG seed lives in `$42E4/E5` — the same poke formula as the P48
        // to P50 sweeps, before the snapshot so both sides read the same RAM.
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        seed_para_wave(&mut m);
        let mut snap = m.domain_snapshot();
        let input = quiet_input();
        let mut prev_status: Vec<u8> = snap.paras.iter().map(|p| p.status).collect();
        let mut seed_drops = 0u32;
        for frame in 0..450u32 {
            tick(&mut snap, input);
            let pc = m.run_frame(400_000);
            assert_eq!(
                pc, MAIN,
                "seed {seed} frame {frame}: the machine left the loop at pc=${pc:04X}"
            );
            let machine = m.domain_snapshot();
            let diffs = diff_fields(&snap, &machine);
            assert!(
                diffs.is_empty(),
                "seed {seed} frame {frame}: the para family diverged — {diffs:?}"
            );
            for (i, para) in machine.paras.iter().enumerate() {
                if para.status == 0xff && prev_status[i] != 0xff {
                    marks += 1;
                }
                if para.status != 0 && prev_status[i] == 0 {
                    seed_drops += 1;
                }
            }
            // The scan arms whenever two live paras share a column: the
            // drawer's own-sprite gate is open (P57), so a same-column
            // candidate would be marked if it sat in the row window.
            for i in 0..8 {
                for j in (i + 1)..8 {
                    let (a, b) = (machine.paras[i], machine.paras[j]);
                    if a.status != 0 && b.status != 0 && a.x == b.x {
                        armed_frames += 1;
                        let gap = a.y.max(b.y) - a.y.min(b.y);
                        closest_gap = closest_gap.min(u16::from(gap));
                    }
                }
            }
            prev_status = machine.paras.iter().map(|p| p.status).collect();
            snap = machine;
        }
        assert!(
            seed_drops >= 1,
            "seed {seed}: no para dropped — the sweep is vacuous"
        );
    }
    // The sweep-level witnesses and the reachability claim.
    assert_eq!(
        marks, 0,
        "a natural $FF mark fired — the same-column gap closed the window"
    );
    assert!(
        armed_frames >= 1,
        "the scan never armed — no two live paras ever shared a column"
    );
    assert!(
        closest_gap >= 10,
        "the closest same-column gap ({closest_gap}) entered the mark window (<= 9)"
    );
}

/// P59: the y-move modes 1 and 3 walk at frame level, and the neighbour-raise
/// scan rebound digs multiple columns. P54 pinned the frame-level dig-walk on
/// the mode-2/mode-0 tables (diff 4 → 2 → 0); the P22 routine fixtures pinned
/// the mode-1/mode-3 latches, but never rode them across frames. This slice
/// pokes the three one-high-diff terrain patterns the natural sweep cannot
/// reach (P53: natural breaches sit at the boundary columns, and the
/// multi-column dig is not naturally reachable) and locks the machine to the
/// domain frame for frame:
///
/// - **M1** digs column 15 at a one-high diff over zero — the dug column
///   would vanish, so the BEQ after the DEC keeps mode 1 (the all-zero
///   table): seven frames at the constant row `$B8` (stop_row[0] + 4), the
///   last step carrying x into column 16.
/// - **M3** rides the P22 cliff (columns 13..=17 = 1,1,2,1,2): the scan
///   passes 16 (1 < 2) and stops at 15 (2 ≥ 1); mode 3's cliff table walks
///   the row down two and back up (`$B1 $AF $AE $AE $AF $B1 $B3` — net
///   zero), the x carry lands on 16.
/// - **RB** is the rebound: with 16/15 flat the scan stops at 14, digs it
///   and raises 15; the rescan rebounds onto the raised column and digs 15
///   (mode 1 again) — the multi-column pattern — before the boundary column
///   arms the gun.
///
/// All three end with the rescan stopping at boundary column 16 (the raised
/// column stands at or above its right neighbour) and the gun arming on the
/// `$63` reload; the boot terrain (columns 10..=24 = 0,0,0,0,0,0,3,4,4,4,4,3,0,0,
/// identical across seeds) keeps the natural detection dark until the pokes.
/// The walk path carries no RNG: every seed walks the same frames; only the
/// burst is seed-dependent, so the records below exclude the shrapnel pool.
#[test]
fn the_saboteur_mode_walk_and_scan_rebound_hold_across_the_eight_seed_sweep() {
    const RNG_LO: u16 = 0x42e4;
    const RNG_HI: u16 = 0x42e5;
    const DROP_EVENT_COUNTER: u16 = 0x42d6;
    const FLIER_CREATE_GATE: u16 = 0x42d7;

    // One scenario per terrain pattern: the pokes for columns 13..=17, the
    // expected dig records (the frame, the terrain after the dig, the latched
    // mode, the extra-drop budget), the expected 20-frame walk trajectory
    // (x_hi, x_lo, walk_y, mvmt, ed, mode, exploding_gun_counter), the
    // expected boom frame, and the expected final terrain.
    type DigRecord = (u32, Vec<u8>, u8, u8);
    type WalkRecord = (u8, u8, u8, u8, u8, u8, u8);
    struct Scenario {
        name: &'static str,
        pokes: [(u16, u8); 5],
        digs: Vec<DigRecord>,
        walk: Vec<WalkRecord>,
        boom_frame: u32,
        terrain: Vec<u8>,
    }
    let scenarios = vec![
        Scenario {
            name: "M1",
            pokes: [(13, 1), (14, 2), (15, 1), (16, 0), (17, 0)],
            digs: vec![(0, vec![1, 2, 0, 1, 0], 1, 0)],
            walk: vec![
                (15, 1, 0xb8, 6, 0, 1, 0x00),
                (15, 2, 0xb8, 5, 0, 1, 0x00),
                (15, 3, 0xb8, 4, 0, 1, 0x00),
                (15, 4, 0xb8, 3, 0, 1, 0x00),
                (15, 5, 0xb8, 2, 0, 1, 0x00),
                (15, 6, 0xb8, 1, 0, 1, 0x00),
                (16, 0, 0xb8, 0, 0, 1, 0x00),
                (16, 0, 0xb8, 0, 0, 1, 0x63),
                (16, 0, 0xb8, 0, 0, 1, 0x62),
                (16, 0, 0xb8, 0, 0, 1, 0x61),
                (16, 0, 0xb8, 0, 0, 1, 0x60),
                (16, 0, 0xb8, 0, 0, 1, 0x5f),
                (16, 0, 0xb8, 0, 0, 1, 0x5e),
                (16, 0, 0xb8, 0, 0, 1, 0x5d),
                (16, 0, 0xb8, 0, 0, 1, 0x5c),
                (16, 0, 0xb8, 0, 0, 1, 0x5b),
                (16, 0, 0xb8, 0, 0, 1, 0x5a),
                (16, 0, 0xb8, 0, 0, 1, 0x59),
                (16, 0, 0xb8, 0, 0, 1, 0x58),
                (16, 0, 0xb8, 0, 0, 1, 0x57),
            ],
            boom_frame: 7,
            terrain: vec![1, 2, 0, 1, 0],
        },
        Scenario {
            name: "M3",
            pokes: [(13, 1), (14, 1), (15, 2), (16, 1), (17, 2)],
            digs: vec![(0, vec![1, 1, 1, 2, 2], 3, 0)],
            walk: vec![
                (15, 1, 0xb1, 6, 0, 3, 0x00),
                (15, 2, 0xaf, 5, 0, 3, 0x00),
                (15, 3, 0xae, 4, 0, 3, 0x00),
                (15, 4, 0xae, 3, 0, 3, 0x00),
                (15, 5, 0xaf, 2, 0, 3, 0x00),
                (15, 6, 0xb1, 1, 0, 3, 0x00),
                (16, 0, 0xb3, 0, 0, 3, 0x00),
                (16, 0, 0xb3, 0, 0, 3, 0x63),
                (16, 0, 0xb3, 0, 0, 3, 0x62),
                (16, 0, 0xb3, 0, 0, 3, 0x61),
                (16, 0, 0xb3, 0, 0, 3, 0x60),
                (16, 0, 0xb3, 0, 0, 3, 0x5f),
                (16, 0, 0xb3, 0, 0, 3, 0x5e),
                (16, 0, 0xb3, 0, 0, 3, 0x5d),
                (16, 0, 0xb3, 0, 0, 3, 0x5c),
                (16, 0, 0xb3, 0, 0, 3, 0x5b),
                (16, 0, 0xb3, 0, 0, 3, 0x5a),
                (16, 0, 0xb3, 0, 0, 3, 0x59),
                (16, 0, 0xb3, 0, 0, 3, 0x58),
                (16, 0, 0xb3, 0, 0, 3, 0x57),
            ],
            boom_frame: 7,
            terrain: vec![1, 1, 1, 2, 2],
        },
        Scenario {
            name: "RB",
            pokes: [(13, 3), (14, 1), (15, 0), (16, 0), (17, 0)],
            digs: vec![
                (0, vec![3, 0, 1, 0, 0], 1, 0),
                (7, vec![3, 0, 0, 1, 0], 1, 0),
            ],
            walk: vec![
                (14, 1, 0xb8, 6, 0, 1, 0x00),
                (14, 2, 0xb8, 5, 0, 1, 0x00),
                (14, 3, 0xb8, 4, 0, 1, 0x00),
                (14, 4, 0xb8, 3, 0, 1, 0x00),
                (14, 5, 0xb8, 2, 0, 1, 0x00),
                (14, 6, 0xb8, 1, 0, 1, 0x00),
                (15, 0, 0xb8, 0, 0, 1, 0x00),
                (15, 1, 0xb8, 6, 0, 1, 0x00),
                (15, 2, 0xb8, 5, 0, 1, 0x00),
                (15, 3, 0xb8, 4, 0, 1, 0x00),
                (15, 4, 0xb8, 3, 0, 1, 0x00),
                (15, 5, 0xb8, 2, 0, 1, 0x00),
                (15, 6, 0xb8, 1, 0, 1, 0x00),
                (16, 0, 0xb8, 0, 0, 1, 0x00),
                (16, 0, 0xb8, 0, 0, 1, 0x63),
                (16, 0, 0xb8, 0, 0, 1, 0x62),
                (16, 0, 0xb8, 0, 0, 1, 0x61),
                (16, 0, 0xb8, 0, 0, 1, 0x60),
                (16, 0, 0xb8, 0, 0, 1, 0x5f),
                (16, 0, 0xb8, 0, 0, 1, 0x5e),
            ],
            boom_frame: 14,
            terrain: vec![3, 0, 0, 1, 0],
        },
    ];

    for Scenario {
        name,
        pokes,
        digs: expected_digs,
        walk: expected_walk,
        boom_frame: expected_boom,
        terrain: expected_terrain,
    } in scenarios
    {
        for seed in 0..8u32 {
            let mut m = boot_quiet_game(seed);
            m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
            m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
            // Press the para census and the flier generator so the sky stays
            // quiet and the detection fires on the first frame (the P54
            // stimulus).
            m.poke(DROP_EVENT_COUNTER, 0xff);
            m.poke(FLIER_CREATE_GATE, 0xff);
            for (column, height) in pokes {
                m.poke(GROUND_BASE + column, height);
            }
            let mut snap = m.domain_snapshot();
            let input = quiet_input();
            let mut digs: Vec<DigRecord> = Vec::new();
            let mut walk: Vec<WalkRecord> = Vec::new();
            let mut prev_terrain = snap.ground[13..18].to_vec();
            let mut boom_frame: Option<u32> = None;
            let mut boom_grew = false;
            let mut prev_shrapnel = snap.shrapnel.iter().filter(|s| s.status != 0).count();
            for frame in 0..20u32 {
                tick(&mut snap, input);
                let pc = m.run_frame(400_000);
                assert_eq!(
                    pc, MAIN,
                    "scenario {name} seed {seed} frame {frame}: the machine left the loop at pc=${pc:04X}"
                );
                let machine = m.domain_snapshot();
                let diffs = diff_fields(&snap, &machine);
                assert!(
                    diffs.is_empty(),
                    "scenario {name} seed {seed} frame {frame}: the mode walk diverged: {diffs:?}"
                );
                let terrain = machine.ground[13..18].to_vec();
                if terrain != prev_terrain {
                    digs.push((
                        frame,
                        terrain.clone(),
                        machine.saboteur.anim_mode,
                        machine.saboteur.extra_drop,
                    ));
                    prev_terrain = terrain;
                }
                let w = &machine.saboteur;
                walk.push((
                    w.walk_x_hi,
                    w.walk_x_lo,
                    w.walk_y,
                    w.horizontal_mvmt,
                    w.extra_drop,
                    w.anim_mode,
                    machine.exploding_gun_counter,
                ));
                let cur_shrapnel = machine.shrapnel.iter().filter(|s| s.status != 0).count();
                if boom_frame.is_none() && machine.exploding_gun_counter == 0x63 {
                    boom_frame = Some(frame);
                    boom_grew = cur_shrapnel > prev_shrapnel;
                }
                prev_shrapnel = cur_shrapnel;
                snap = machine;
            }
            assert_eq!(
                digs, expected_digs,
                "scenario {name} seed {seed}: the dig records moved"
            );
            assert_eq!(
                walk, expected_walk,
                "scenario {name} seed {seed}: the walk trajectory moved"
            );
            assert_eq!(
                boom_frame,
                Some(expected_boom),
                "scenario {name} seed {seed}: the explosion frame moved"
            );
            assert!(
                boom_grew,
                "scenario {name} seed {seed}: the explosion frame spawned no burst"
            );
            // The end state: the side holds, the terrain stays frozen at the
            // last dig, and the walk block sits frozen through the countdown
            // (the trajectory tail above pins it frame for frame).
            assert_eq!(
                snap.sabotage_side, 1,
                "scenario {name} seed {seed}: the side moved"
            );
            assert_eq!(
                snap.ground[13..18].to_vec(),
                expected_terrain,
                "scenario {name} seed {seed}: the final terrain moved"
            );
        }
    }
}

/// P70a: the published mute gate `$6CD7`.
///
/// `$69D6` republishes `$6CD7` from scratch every frame (`stx` at `$69D8`, one
/// `inc` per live bomb at `$6A12`) and the player `$6C5C` mutes on it at `$6C6A`,
/// so the byte is contract rather than bookkeeping: the tick writes the count
/// back instead of dropping it. The claim is pinned per frame against the
/// machine's own byte with the domain snapshot **adopted from RAM every frame**,
/// so it is a single-byte lockstep and no unrelated field can chain into the
/// reading. That adoption is also why this test exists at all: in the two
/// scenarios above no bomb ever drops, so the shared `diff_fields` line for this
/// field compares zero against zero and carries no weight there.
///
/// The bomber-phase byte `$42DA` is poked at the frame boundary for the reason
/// P69a gives for the same poke: a natural tape never completes a wave, and the
/// wave-progress block at `$4113` is what arms the bomber wave. The gate byte
/// itself is never poked — `inc $6CD7` fills it from the machine's own live
/// bombs, which is what makes this a test rather than a tautology.
///
/// The band must also **close** the gate (`lit < frames`): a latch that kept the
/// previous value would match on the lit frames and still be wrong, because the
/// machine's `stx` at frame start is exactly what lets the sound through again.
#[test]
fn published_bomb_gate_locksteps_with_ram_under_the_bomber_phase() {
    // (label, seed, frames, fire-key stimulus) — the phase poke is on for both.
    for (label, seed, frames_want, fire) in [
        ("quiet", 4321u32, 600u32, false),
        ("aimed", 2u32, 900u32, true),
    ] {
        let mut m = boot_quiet_game(seed);
        let mut lit = 0u64;
        let mut mismatches = 0u64;
        let mut samples: Vec<String> = Vec::new();
        let mut ran = 0u64;
        for frame in 0..frames_want {
            m.poke(0x42da, 1);
            let keyboard = if !fire {
                0
            } else if frame < 8 && frame % 2 == 0 {
                0xC4
            } else if frame >= 24 && (frame - 24) % 31 == 0 {
                0xDA
            } else {
                0
            };
            if keyboard != 0 {
                m.key_down(keyboard);
            }
            let mut snap = m.domain_snapshot();
            tick(
                &mut snap,
                GunInput {
                    keyboard,
                    paddle_count: 0,
                    paddle_buttons: [false, false],
                },
            );
            let pc = m.run_frame(400_000);
            if pc != MAIN {
                // The band ends when the game does (the saboteur dies for real
                // once the bombers fly); the floor below keeps it a band.
                break;
            }
            ran += 1;
            let ram = m.domain_snapshot().active_bomb_count;
            if ram != 0 {
                lit += 1;
            }
            if snap.active_bomb_count != ram {
                mismatches += 1;
                if samples.len() < 6 {
                    samples.push(format!(
                        "frame {frame}: domain={:?} machine={:?}",
                        snap.active_bomb_count, ram
                    ));
                }
            }
        }
        println!(
            "[p70a-bomb-gate] band={label} seed={seed} frames={ran} lit={lit} mismatches={mismatches}"
        );
        assert!(
            ran >= 150,
            "{label}: the band only ran {ran} frames, too short to test anything"
        );
        assert_eq!(
            mismatches, 0,
            "{label}: {mismatches} frames where the tick's published $6CD7 disagreed with RAM: {samples:?}"
        );
        assert!(
            lit > 0,
            "{label}: the gate never opened, so the live-bomb path was never exercised"
        );
        assert!(
            lit < ran,
            "{label}: the gate was open on all {ran} frames, so the per-frame recompute was never \
             witnessed closing"
        );
    }
}

/// The P41 stimulus's machine-side census over its 900 frames, counted with the
/// page inside the frame: the shells the cadence fired, the frames on which a
/// fragment slot came alive, and the frames the score went **up** — the only
/// thing a kill buys, and the witness that the two flier kills still happen even
/// though they no longer diverge. The one-sided `ProbeEvidence` counters P41
/// leaned on stay empty by construction here, which is the closure, not a gap.
/// The burst census counts **frames** on which a fragment slot came alive, so it
/// runs one ahead of the kill count: two kills plus one non-kill burst.
const AIM_FIRE_SHOTS: u32 = 27;
const AIM_FIRE_SCORE_EVENTS: u32 = 2;
const AIM_FIRE_BURST_FRAMES: usize = 3;

/// Per-seed contact detonations inside the P77o span: the machine retires the
/// bomb it touched, and with the page in the frame the domain retires exactly the
/// same ones. Pinned so a scenario that quietly stops producing a contact fails
/// instead of passing vacuously.
const CONTACT_RETIREMENTS: [u32; 8] = [1, 2, 2, 1, 1, 1, 1, 1];
/// Per-seed gun explosions in the same span (the `$42E8` `$FF` edge consumed by
/// the gun-timer tail), counted machine-side.
const CONTACT_GUN_EXPLOSIONS: [u32; 8] = [1, 2, 2, 1, 1, 1, 1, 1];

/// The machine's RNG word traced at the `$619A` gate entry on frame 38 of the
/// bomb-wave stimulus, with the page inside the frame (P77o-b). Pinned so the
/// agreement below cannot be an unmeasured constant: these are the *machine's*
/// post-burst words, and the domain now hands the gate exactly these.
const GATE_WORDS_WITH_PAGE: [u16; 8] = [
    0xE6A8, 0x45C9, 0x43E0, 0xA301, 0x632C, 0xC24D, 0xF0E9, 0xEF00,
];
/// Slot 1's status at the frame-38 boundary, domain side then machine side.
/// P49's fork table `(0,0) (0,6) (0,8) (8,0) (6,0) (6,6) (8,8) (0,0)` collapsed to
/// agreement on the **machine's** column, which is the interesting direction: the
/// page-less tick was not merely uncertain here, it was wrong twice over — it
/// dropped the two bombers the machine really spawned (seeds 1/2) and spawned two
/// the machine never spawned (seeds 3/4). The pinned pairs keep both spawn regimes
/// (rightward 6, leftward 8) live, so the agreement cannot mean "nobody spawns".
const FORK_CLOSED_STATUSES: [(u8, u8); 8] = [
    (0, 0),
    (6, 6),
    (8, 8),
    (0, 0),
    (0, 0),
    (6, 6),
    (8, 8),
    (0, 0),
];

/// The HIRES page as the machine holds it, for the P77o page-bearing ride.
fn page_bytes(m: &SemanticMachine) -> Vec<u8> {
    (0..0x2000u16).map(|index| m.peek(0x2000 + index)).collect()
}

/// P77o: the P42 bomb-contact scenario rides again, this time with the page
/// **inside** the frame, and the registered `$81` family is asked to close.
///
/// The P42 span and the eight-seed sweep above both pinned `diverged == [38]`
/// and justified it with the `$81` witness chain: the page-less tick hands
/// `bomb_detonation_step` a `false` for every slot, so the domain keeps a
/// falling bomb alive while the machine's contact detonation retires it, arms
/// the `$42E8` edge, explodes the gun and spends the frame's RNG draw — and the
/// whole gun-side cascade then leaks into the flier-create gate as the
/// `flier_spawn_cascade` fork. That family was never a rule to implement; it
/// was the missing page, and since P77i/P77l/P77n the tick no longer has to
/// guess: [`tick_with_screen`] reads the page the frame itself painted.
///
/// The claim, per seed: **no diverging frame at all**, and the page the domain
/// holds stays byte-identical to the machine's `$2000-$3FFF` on every one of the
/// 120 frames. The scenario stays lit from the domain's own side — the domain
/// retires the contact bomb itself and its gun angle latches to zero — so the
/// zero is not the sweep having gone quiet.
#[test]
fn the_bomb_contact_family_closes_when_the_page_is_in_the_frame() {
    const RNG_LO: u16 = 0x42e4;
    const RNG_HI: u16 = 0x42e5;

    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        seed_bomber_wave(&mut m);
        let mut snap = m.domain_snapshot();
        let mut page = Screen::from_page(&page_bytes(&m)).expect("a page-sized buffer");
        let input = quiet_input();
        let mut diverged: Vec<u32> = Vec::new();
        let mut worst_page_diff = 0usize;
        let mut machine_bomb_retirements = 0u32;
        let mut domain_bomb_retirements = 0u32;
        let mut gun_explosions = 0u32;
        for frame in 0..120u32 {
            let prev_shells_active: Vec<bool> = snap.shells.iter().map(|s| s.is_active()).collect();
            let prev_bombs_active: Vec<bool> = snap.bombs.iter().map(|b| b.is_active()).collect();
            let prev_gun_angle = snap.current_gun_angle;
            let windows = flier_bmp_windows(&mut |addr| m.peek(addr), &snap.fliers);
            let legs = flier_leg_art(&mut |addr| m.peek(addr), &snap.fliers);
            {
                let mut frame_page = PageFrame::new(&mut page, &windows, &legs);
                tick_with_screen(&mut snap, &mut frame_page, input);
            }
            let pc = m.run_frame(400_000);
            assert_eq!(
                pc, MAIN,
                "seed {seed} frame {frame}: the machine left the loop at pc=${pc:04X}"
            );
            let machine = m.domain_snapshot();
            let machine_page = page_bytes(&m);
            worst_page_diff = worst_page_diff.max(
                page.page()
                    .iter()
                    .zip(machine_page.iter())
                    .filter(|(&ours, &theirs)| ours != theirs)
                    .count(),
            );
            let ev = collect_evidence(&prev_shells_active, &prev_bombs_active, &snap, &machine);
            // `ProbeEvidence::bomb_retired` is deliberately one-sided (the domain
            // still holds it, the machine dropped it), so it goes dark exactly when
            // the family closes; the non-vacuity witness has to count both sides'
            // retirements from the frame-start states.
            machine_bomb_retirements += prev_bombs_active
                .iter()
                .zip(machine.bombs.iter())
                .filter(|(&was, now)| was && !now.is_active())
                .count() as u32;
            domain_bomb_retirements += prev_bombs_active
                .iter()
                .zip(snap.bombs.iter())
                .filter(|(&was, now)| was && !now.is_active())
                .count() as u32;
            if machine.current_gun_angle == 0 && prev_gun_angle != 0 {
                gun_explosions += 1;
            }
            let diffs = diff_fields(&snap, &machine);
            if !diffs.is_empty() {
                diverged.push(frame);
                classify_frame(frame, &diffs, &ev);
                snap = machine;
                page = Screen::from_page(&machine_page).expect("a page-sized buffer");
            }
        }
        assert_eq!(
            diverged,
            Vec::<u32>::new(),
            "seed {seed}: the page-bearing tick still diverges (the page-less ride pinned [38])"
        );
        assert_eq!(
            worst_page_diff, 0,
            "seed {seed}: a frame left the domain's page away from the machine's"
        );
        assert_eq!(
            machine_bomb_retirements,
            CONTACT_RETIREMENTS[usize::try_from(seed).unwrap()],
            "seed {seed}: the contact detonations moved, so the span may have gone vacuous"
        );
        assert_eq!(
            domain_bomb_retirements, machine_bomb_retirements,
            "seed {seed}: the machine retired bombs the domain never retired itself"
        );
        assert_eq!(
            gun_explosions,
            CONTACT_GUN_EXPLOSIONS[usize::try_from(seed).unwrap()],
            "seed {seed}: the gun-stop cascade moved"
        );
        assert_eq!(
            snap,
            m.domain_snapshot(),
            "seed {seed}: the span did not end in lockstep"
        );
    }
}

/// P77o: the P41 aimed-fire scenario ridden the same way, page in the frame.
///
/// P41 pinned two diverging frames out of 900 and explained both as the
/// machine's `$5EAC` screen probe retiring a shell against a flier the domain
/// could not see, with the `$688A` flier test pricing the kill (`increase_score`,
/// the helicopter word) and the burst spending the frame's RNG and cursor. That
/// witness chain names a page: `$5F70` asks the page, and the page-less tick has
/// no page to ask. This span runs the identical stimulus — the same seed 2 boot,
/// the same four `$C4` aim strobes and the same every-31-frames `$DA` fire
/// cadence — with [`tick_with_screen`] holding the page the frame itself paints.
///
/// The claim: the two divergences are gone (zero diverging frames in 900), the
/// page never leaves the machine's, and the shells still retire and the fliers
/// still die — pinned per side so the closure cannot be a scenario that stopped
/// firing.
#[test]
fn the_aimed_fire_family_closes_when_the_page_is_in_the_frame() {
    let mut m = boot_quiet_game(2);
    let mut snap = m.domain_snapshot();
    let mut page = Screen::from_page(&page_bytes(&m)).expect("a page-sized buffer");
    let presses = 4u32;
    let mut diverged_frames = 0u32;
    let mut worst_page_diff = 0usize;
    let mut shots = 0u32;
    let mut burst_frames = 0usize;
    let mut score_events = 0u32;
    let mut prev_machine_score = snap.score;
    for frame in 0..900u32 {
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
        let prev_shrapnel_active: Vec<bool> = snap
            .shrapnel
            .iter()
            .map(|slot| slot.is_active() || slot.old_status != 0)
            .collect();
        let windows = flier_bmp_windows(&mut |addr| m.peek(addr), &snap.fliers);
        let legs = flier_leg_art(&mut |addr| m.peek(addr), &snap.fliers);
        {
            let mut frame_page = PageFrame::new(&mut page, &windows, &legs);
            tick_with_screen(
                &mut snap,
                &mut frame_page,
                GunInput {
                    keyboard,
                    paddle_count: 0,
                    paddle_buttons: [false, false],
                },
            );
        }
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "frame {frame}: the machine left the loop at pc=${pc:04X}"
        );
        let machine = m.domain_snapshot();
        let machine_page = page_bytes(&m);
        worst_page_diff = worst_page_diff.max(
            page.page()
                .iter()
                .zip(machine_page.iter())
                .filter(|(&ours, &theirs)| ours != theirs)
                .count(),
        );
        let ev = collect_evidence(&prev_shells_active, &prev_bombs_active, &snap, &machine);
        // Every `ProbeEvidence` counter this span would need is one-sided (domain
        // holds it, machine dropped it), so all of them go dark exactly when the
        // family closes. The scenario's census is machine-side only, from the
        // frame-start states: a retirement on its own is not a kill (motion retires
        // fliers and off-screen shells all the time), so the census prices what only
        // a kill buys — the score going **up** — and what only a burst does.
        if (machine.score.hi, machine.score.lo) > (prev_machine_score.hi, prev_machine_score.lo) {
            score_events += 1;
        }
        prev_machine_score = machine.score;
        shots += prev_shells_active
            .iter()
            .zip(machine.shells.iter())
            .filter(|(&was, now)| !was && now.is_active())
            .count() as u32;
        burst_frames += usize::from(
            (0..SHRAPNEL_SLOTS)
                .filter(|&i| {
                    !prev_shrapnel_active[i]
                        && (machine.shrapnel[i].is_active() || machine.shrapnel[i].old_status != 0)
                })
                .count()
                > 0,
        );
        let diffs = diff_fields(&snap, &machine);
        if !diffs.is_empty() {
            diverged_frames += 1;
            classify_frame(frame, &diffs, &ev);
            snap = machine;
            page = Screen::from_page(&machine_page).expect("a page-sized buffer");
        }
    }
    assert_eq!(
        diverged_frames, 0,
        "the page-bearing tick still diverges (P41 pinned 2 diverging frames in 900)"
    );
    assert_eq!(
        worst_page_diff, 0,
        "a frame left the domain's page away from the machine's over the fire span"
    );
    // The scenario stayed lit: shells flew, fragments flew, and the score went up
    // exactly on the kills (P41's two flier kills). With zero diverging frames the
    // domain did every one of those itself — the equality above is asserted on the
    // whole snapshot at every frame, so it cannot be inheriting the machine's work.
    assert_eq!(shots, AIM_FIRE_SHOTS, "no shells flew");
    assert_eq!(
        score_events, AIM_FIRE_SCORE_EVENTS,
        "the kills stopped pricing the score, so the span went vacuous"
    );
    assert_eq!(
        burst_frames, AIM_FIRE_BURST_FRAMES,
        "no burst was witnessed"
    );
    assert_eq!(
        snap,
        m.domain_snapshot(),
        "the span did not end in lockstep"
    );
}

/// P77o-b: the P49 flier-create-gate trace, ridden with the page in the frame.
///
/// P49 traced the machine into `$619A` on frame 38 of the bomb-wave stimulus and
/// pinned the fork: the machine's contact detonation spent the burst's RNG
/// **before** the gate read, so its gate word was ahead of the domain's
/// (`frame-start word + the constant shrapnel step`), and the spawn decision came
/// apart seed by seed — `(0,0) (0,6) (0,8) (8,0) (6,0) (6,6) (8,8) (0,0)`,
/// domain side then machine side. Nothing about the spawn rule was wrong (P47);
/// only the word it read was, and the word was wrong because the domain had no
/// page to detonate on.
///
/// So this span keeps the same stimulus, the same frame-38 trace point and the
/// same reference replay, and asks the one question the closure turns on: does
/// the domain now hand the gate **the machine's word**? The replay at the
/// machine's traced word must reproduce the domain's own flier records, the fork
/// table must collapse to agreement on all eight seeds, and the machine must
/// still burn the burst before its gate (otherwise the agreement would just mean
/// the bomb stopped falling).
#[test]
fn the_flier_create_gate_reads_the_same_word_when_the_page_is_in_the_frame() {
    const RNG_LO: u16 = 0x42e4;
    const RNG_HI: u16 = 0x42e5;
    const FLIER_CREATE_GATE: u16 = 0x619a;
    const SHRAPNEL_FRAME_RNG: u16 = (SHRAPNEL_SLOTS as u16)
        .wrapping_mul(SHRAPNEL_RNG_STEP)
        .wrapping_add(1);

    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        seed_bomber_wave(&mut m);
        let mut snap = m.domain_snapshot();
        let mut page = Screen::from_page(&page_bytes(&m)).expect("a page-sized buffer");
        let input = quiet_input();
        // Frames 0..38 with the page in the frame: the lockstep premise, now
        // carrying the page as well as the state.
        for frame in 0..38u32 {
            let windows = flier_bmp_windows(&mut |addr| m.peek(addr), &snap.fliers);
            let legs = flier_leg_art(&mut |addr| m.peek(addr), &snap.fliers);
            {
                let mut frame_page = PageFrame::new(&mut page, &windows, &legs);
                tick_with_screen(&mut snap, &mut frame_page, input);
            }
            let pc = m.run_frame(400_000);
            assert_eq!(
                pc, MAIN,
                "seed {seed} frame {frame}: the machine left the loop at pc=${pc:04X}"
            );
            let diffs = diff_fields(&snap, &m.domain_snapshot());
            assert!(
                diffs.is_empty(),
                "seed {seed} frame {frame}: the lockstep premise broke: {diffs:?}"
            );
            assert_eq!(
                page.page(),
                page_bytes(&m).as_slice(),
                "seed {seed} frame {frame}: the page the frame painted is not the machine's"
            );
        }
        let frame_start_word = snap.rng_state;
        assert!(
            m.run_until(|pc| pc == FLIER_CREATE_GATE, 400_000).is_ok(),
            "seed {seed}: the machine never reached the flier-create gate on frame 38"
        );
        let at_gate = m.domain_snapshot();
        let machine_gate_word = at_gate.rng_state;
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "seed {seed}: the machine left the loop at pc=${pc:04X}"
        );
        let machine_final = m.domain_snapshot();
        let windows = flier_bmp_windows(&mut |addr| m.peek(addr), &snap.fliers);
        let legs = flier_leg_art(&mut |addr| m.peek(addr), &snap.fliers);
        {
            let mut frame_page = PageFrame::new(&mut page, &windows, &legs);
            tick_with_screen(&mut snap, &mut frame_page, input);
        }
        // The machine's word is still ahead of the constant shrapnel step: the
        // burst is being spent before the gate, so the agreement below cannot be
        // the bomb having stopped falling.
        assert_ne!(
            machine_gate_word,
            frame_start_word.wrapping_add(SHRAPNEL_FRAME_RNG),
            "seed {seed}: the machine's burst no longer reaches its create gate — the span went vacuous"
        );
        // The reference replay, now run at the **machine's** traced word: if the
        // domain reads that same word, its own records must be the replay's output.
        let mut fliers = at_gate.fliers;
        let mut rng = machine_gate_word;
        update_flier_create(
            &mut fliers,
            &mut rng,
            at_gate.sabotage_side,
            at_gate.delay_counter,
            at_gate.bomber_mode,
            at_gate.wave_counter,
            at_gate.flier_create_threshold,
        );
        assert_eq!(
            fliers, snap.fliers,
            "seed {seed}: the domain's spawn is not the replay at the machine's gate word"
        );
        assert_eq!(
            snap.fliers[1].status, machine_final.fliers[1].status,
            "seed {seed}: the fork survived — domain ${:02X} vs machine ${:02X}",
            snap.fliers[1].status, machine_final.fliers[1].status
        );
        assert_eq!(snap, machine_final, "seed {seed}: frame 38 did not close");
        assert_eq!(
            machine_gate_word,
            GATE_WORDS_WITH_PAGE[usize::try_from(seed).unwrap()],
            "seed {seed}: the machine's traced gate word moved"
        );
        assert_eq!(
            (snap.fliers[1].status, machine_final.fliers[1].status),
            FORK_CLOSED_STATUSES[usize::try_from(seed).unwrap()],
            "seed {seed}: the agreed fork outcome moved"
        );
    }
}
