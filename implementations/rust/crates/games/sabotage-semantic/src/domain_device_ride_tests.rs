//! P77y: the domain frame driven by *device* state instead of a hand-written
//! `GunInput`, plus the shell pool's real width.
//!
//! Everything before this batch handed the domain its readings by
//! construction: a test built a [`GunInput`] and both sides were fed the same
//! numbers, which proves the domain reads the input correctly but says nothing
//! about whether a player's keys do anything. This module asks the other
//! question: what the hardware latches (`$C000`, `$C061/$C062`) is sampled once
//! per frame through [`SemanticMachine::device_readings`], and the domain lives
//! or dies on what those readings produce.
//!
//! Four things are pinned here:
//!
//! 1. [`a_device_driven_ride_holds_the_page_to_the_end_of_the_life`] — a
//!    steer-and-fire key script, driven only through the device ports, holds
//!    the whole 8 KiB HIRES page and every snapshot field byte-for-byte from the
//!    first frame to the frame the machine *leaves the main loop* on its own
//!    (the life ending). Nothing in the test decides when the ride stops.
//! 2. [`one_key_press_strobes_exactly_one_frame`] — the latch: a held key is one
//!    strobe, not one strobe per frame, because the frame body clears bit 7
//!    while the low seven bits stay latched.
//! 3. [`the_shell_pool_is_eight_wide_and_a_full_pool_burns_nothing`] — the slot
//!    walk at `$5DEF-$5DFD` really walks eight records (X = 0, 9, …, 63;
//!    `CPX #$48`), so a sixth and seventh shell are reachable; and once all
//!    eight are live the request returns at `$5DFF` *ahead* of the three RNG
//!    mixes and `JSR $5BE6`, so a refused shot burns neither the RNG nor the
//!    score.
//! 4. [`a_hand_that_presses_into_the_domain_keeps_the_boards_latch`] — 【P175a】 the
//!    latch itself, not just the dispatch: a hand tells each side "a key was
//!    pressed" and each resolves that into its own `$C000` byte, which are then
//!    equal at every one of the ride's 138 boundaries, and the key still held when
//!    the life ended is **spent** — `$4173` ate its strobe, so neither the board's
//!    key loop nor the domain's `restart_after_death` will take it.
//!
//! What this module does **not** prove: the paddle axis is parked in every
//! scenario here (the `debug_assert` in [`SemanticMachine::device_readings`]
//! requires it), so paddle movement and the paddle fire button stay the business
//! of [`crate::domain_button_tests`]; and no scenario here reaches a restart
//! boundary, which is [`crate::domain_game_restart_tests`] ground.

use crate::domain_ground_band_tests::page_of;
use crate::domain_tick_frame_tests::tick_on_record;
use crate::domain_tick_frame_tests::{boot_quiet_game, diff_fields, seed_bomber_wave};
use crate::domain_title_screen_tests::TextAxis;
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::machine_shape::MachineShape;

const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
/// `$42F5`, the first shell record's status byte; records are nine bytes apart.
const SHELL_BASE: u16 = 0x42f5;
/// `$42E8`, the gun-destroy timer that gates the whole fire routine.
const GUN_TIMER: u16 = 0x42e8;
/// The `$5DEA` fire routine's first instruction, the only place the routine's
/// own decision can be observed mid-frame.
const FIRE_ENTRY: u16 = 0x5dea;

/// The key script both rides run: two frames of left, two of right, one space
/// (the fire key), three frames of nothing — an eight-frame cycle that keeps the
/// gun swinging and asks for a shell every cycle.
pub(crate) fn scripted_key(frame: u32) -> Option<u8> {
    match frame % 8 {
        0 | 1 => Some(0x44),
        2 | 3 => Some(0x46),
        4 => Some(0x20),
        _ => None,
    }
}

/// The eight shell status bytes, as the machine holds them.
fn machine_shell_states(m: &SemanticMachine) -> Vec<u8> {
    (0..8)
        .map(|slot| m.peek(SHELL_BASE + (slot as u16) * 9))
        .collect()
}

/// One visit to the fire routine (`$5DEA`), seen from inside the frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FireStep {
    /// How many shell records were live at the instant the routine read them.
    live_before: usize,
    /// The slot the walk handed out, or `None` when it returned at `$5DFF`.
    took: Option<usize>,
    /// Whether `$42E8` was zero, i.e. whether the routine's own entry gate was
    /// open. Without this a `None` could be the gun-destroy timer refusing the
    /// shot instead of a full pool.
    gate_open: bool,
    /// The RNG word (`$42E5:$42E4`) before and after the routine.
    rng_before: u16,
    rng_after: u16,
    /// The score before and after the routine.
    score_before: u32,
    score_after: u32,
}

/// Run one machine frame — the same step loop [`SemanticMachine::run_frame`]
/// uses, so the boundary is the same — while logging every visit to the fire
/// routine.
///
/// A frame-boundary sample cannot answer what the routine decided. A shell
/// killed by `update_shells` and a shell allocated by the fire leg inside the
/// same frame leave the boundary state looking untouched, which is exactly how
/// the opening window first read as a five-shell ceiling.
fn frame_with_fire_log(m: &mut SemanticMachine, max_steps: u64) -> (u16, Vec<FireStep>) {
    let read_rng = |machine: &SemanticMachine| {
        u16::from(machine.peek(RNG_LO)) | (u16::from(machine.peek(RNG_HI)) << 8)
    };
    let mut log = Vec::new();
    let mut steps = 0u64;
    loop {
        if steps >= max_steps {
            return (m.cpu.pc, log);
        }
        let watch = m.cpu.pc == FIRE_ENTRY;
        let before = if watch {
            (
                machine_shell_states(m),
                read_rng(m),
                m.current_score(),
                m.peek(GUN_TIMER) == 0,
            )
        } else {
            (Vec::new(), 0, 0, true)
        };
        m.step();
        steps += 1;
        if watch {
            let after = machine_shell_states(m);
            log.push(FireStep {
                live_before: before.0.iter().filter(|state| **state != 0).count(),
                took: (0..8).find(|slot| before.0[*slot] == 0 && after[*slot] != 0),
                gate_open: before.3,
                rng_before: before.1,
                rng_after: read_rng(m),
                score_before: before.2,
                score_after: m.current_score(),
            });
        }
        let pc = m.cpu.pc;
        if pc == MAIN || pc == KEYLOOP {
            return (pc, log);
        }
    }
}

/// Pin 1: a life steered and fired through the device ports, held byte-for-byte
/// on the whole page and every field until the machine leaves the loop itself.
#[test]
fn a_device_driven_ride_holds_the_page_to_the_end_of_the_life() {
    for seed in [0u32, 2] {
        let mut m = boot_quiet_game(seed);
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        seed_bomber_wave(&mut m);
        let mut game = sabotage_domain::Game::new(
            m.domain_snapshot(),
            sabotage_domain::Screen::from_page(&page_of(&m)).unwrap(),
        );

        let mut strobes = 0u32;
        let mut fire_strobes = 0u32;
        let mut allocations = 0u32;
        let mut live_max = 0usize;
        let mut angles = std::collections::BTreeSet::new();
        let mut explosions = 0u32;
        let mut touched = 0usize;
        let mut previous_page = page_of(&m);
        let mut text = TextAxis::new();
        let mut exit_pc = MAIN;
        let mut end_frame = 0u32;
        for frame in 0..3_000u32 {
            if let Some(key) = scripted_key(frame) {
                m.key_down(key);
            }
            let input = m.device_readings();
            if input.keyboard & 0x80 != 0 {
                strobes += 1;
                if input.keyboard != 0xc4 && input.keyboard != 0xc6 {
                    fire_strobes += 1;
                }
            }
            let live_before = game
                .snapshot()
                .shells
                .iter()
                .filter(|shell| shell.active != 0)
                .count();
            let timer_before = game.snapshot().exploding_gun_counter;
            tick_on_record(&mut game, input);
            let snapshot = game.snapshot();
            let live = snapshot
                .shells
                .iter()
                .filter(|shell| shell.active != 0)
                .count();
            if live > live_before {
                allocations += 1;
            }
            live_max = live_max.max(live);
            angles.insert(snapshot.current_gun_angle);
            if snapshot.exploding_gun_counter != 0 && timer_before == 0 {
                explosions += 1;
            }
            let pc = m.run_frame(400_000);
            m.key_up();
            let page = page_of(&m);
            touched += page
                .iter()
                .enumerate()
                .filter(|(index, byte)| **byte != previous_page[*index])
                .count();
            previous_page = page;
            let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
            if pc == MAIN {
                assert!(
                    diffs.is_empty(),
                    "seed {seed} frame {frame}: fields diverged: {diffs:?}"
                );
            } else {
                // 【P88a 勘正】This is no longer a lag. Since P86a `Game::tick` runs
                // the warm-init boundary itself on the rising edge of
                // `awaits_key`, i.e. **inside** the frame whose gun-timer `DEC`
                // reaches zero — which is where the machine is too: it leaves `MAIN`
                // for `$400E` and parks in the key loop. So the only field that can
                // differ at this boundary is the flag the domain has already raised
                // while the machine snapshot read at `KEYLOOP` has already cleared it
                // by other means; every other field, the whole page, **and the
                // printout** still have to agree on the exiting frame.
                assert_eq!(
                    diffs,
                    Vec::<String>::new(),
                    "seed {seed} frame {frame}: the exiting frame should differ only by the restart flag the domain already raised"
                );
                text.boundary(
                    &game,
                    &m,
                    &format!("seed {seed} frame {frame} (the death frame)"),
                );
                exit_pc = pc;
                end_frame = frame;
                break;
            }
            assert_eq!(
                game.page().page(),
                page_of(&m).as_slice(),
                "seed {seed} frame {frame}: the domain page and the machine page differ"
            );
            text.boundary(&game, &m, &format!("seed {seed} frame {frame}"));
        }
        assert_ne!(exit_pc, MAIN, "seed {seed}: the ride never ended");
        assert_eq!(
            exit_pc, KEYLOOP,
            "seed {seed}: the life should end by leaving the loop for the key loop"
        );
        assert_eq!(
            end_frame, 137,
            "seed {seed}: the scripted life runs out on frame 137 on both seeds"
        );
        assert_eq!(strobes, 87, "seed {seed}: frames with the strobe bit set");
        assert_eq!(
            fire_strobes, 17,
            "seed {seed}: fire requests the keyboard strobed"
        );
        assert_eq!(
            allocations, 2,
            "seed {seed}: shells the device fire key put on the board"
        );
        assert_eq!(live_max, 2, "seed {seed}: most shells live at once");
        assert_eq!(
            angles,
            std::collections::BTreeSet::from([0, 4, 6, 8, 10, 12]),
            "seed {seed}: the gun angles the two steer keys visited"
        );
        assert_eq!(explosions, 1, "seed {seed}: gun-destroy edges");
        // The page churn is the strongest of these: it is the count of page
        // bytes that changed at some point in the life, so the ride cannot pass
        // by holding an untouched screen.
        let churn = if seed == 0 { 5_276 } else { 7_846 };
        assert_eq!(
            touched, churn,
            "seed {seed}: page bytes changed across the life"
        );
    }
}

/// Pin 2: the `$C000` strobe bit belongs to the *press*, not to the frame.
///
/// `$C010` — which the frame body reads — clears bit 7 of the latch, so a key
/// that is simply still being held offers nothing to the next frame: the low
/// seven bits stay (the machine can still read *which* key) but the strobe is
/// gone until something presses again. That is why a front end holding a key
/// down across ten frames asks for ten gun steps in no game at all, and it is
/// the difference between a replay of readings and a replay of inputs.
#[test]
fn one_key_press_strobes_exactly_one_frame() {
    let mut m = boot_quiet_game(1);
    let mut game = sabotage_domain::Game::new(
        m.domain_snapshot(),
        sabotage_domain::Screen::from_page(&page_of(&m)).unwrap(),
    );

    // Hold the left arrow and never release it for four frames.
    let baseline = game.snapshot().desired_gun_angle;
    m.key_down(0x44);
    let mut seen = Vec::new();
    let mut desired = Vec::new();
    for _ in 0..4 {
        let input = m.device_readings();
        seen.push(input.keyboard);
        tick_on_record(&mut game, input);
        desired.push(game.snapshot().desired_gun_angle);
        assert_eq!(m.run_frame(400_000), MAIN);
    }
    assert_eq!(
        seen,
        vec![0xc4, 0x44, 0x44, 0x44],
        "a held key must offer the strobe bit on the first frame only"
    );
    // Six units, once: the raise happens on the strobing frame and the three
    // frames that follow it hold the angle, so a held key buys one step.
    assert_eq!(
        desired,
        vec![baseline.wrapping_add(6); 4],
        "four frames of a held left-arrow should raise the desired angle exactly once          (baseline {baseline})"
    );

    // Release, press again: the same key, freshly strobed, moves the gun again.
    m.key_up();
    m.key_down(0x44);
    let again = m.device_readings();
    assert_eq!(again.keyboard, 0xc4, "a fresh press re-arms bit 7");
    tick_on_record(&mut game, again);
    assert_ne!(
        game.snapshot().desired_gun_angle,
        desired[3],
        "the second press should move the gun a second time"
    );

    // The same latch carries the fire key: `$A0` while strobing, `$20` after the
    // frame has read it, and the space code is what the fire leg consumes.
    m.key_up();
    m.key_down(0x20);
    let fired = m.device_readings();
    assert_eq!(fired.keyboard, 0xa0);
    tick_on_record(&mut game, fired);
    assert_eq!(m.run_frame(400_000), MAIN);
    assert_eq!(
        m.device_readings().keyboard,
        0x20,
        "the frame body clears bit 7 and leaves the ascii code latched"
    );
    m.key_up();
    assert_eq!(
        m.device_readings().keyboard,
        0x20,
        "releasing the key leaves the code latched too — only bit 7 was ever the strobe"
    );
}

/// Pin 3: the fire routine's slot walk is eight records wide, and a shot the
/// pool refuses costs nothing.
///
/// `$5DEF-$5DFD` starts at X = 0 and steps X by 9 while `CPX #$48` keeps the
/// carry clear, so it offers X = 0, 9, …, 63: the eight records at `$42F5` and
/// nothing beyond. Firing every frame is what makes the width observable — a
/// calmer key script recycles a freed slot long before the walk ever reaches
/// record 5, which is how a five-shell steady state first masqueraded as a
/// five-shell pool.
///
/// The refusal half is the sharper claim: with all eight live the walk falls
/// through to `$5DFF` `RTS`, and that return sits *ahead* of the three RNG mixes
/// (`$5E38`/`$5E4A`/`$5E55`) and ahead of `JSR $5BE6` reduce_score. A shot that
/// launches nothing therefore burns no randomness and no point — the score is
/// seeded to 9,999 here precisely so "the score was not touched" cannot be an
/// artifact of the clamp at zero.
#[test]
fn the_shell_pool_is_eight_wide_and_a_full_pool_burns_nothing() {
    let mut m = boot_quiet_game(1);
    m.poke(RNG_LO, 0x34);
    m.poke(RNG_HI, 0x9c);
    m.poke(crate::CUR_LO, 0x99);
    m.poke(crate::CUR_HI, 0x99);
    let mut game = sabotage_domain::Game::new(
        m.domain_snapshot(),
        sabotage_domain::Screen::from_page(&page_of(&m)).unwrap(),
    );

    let mut visits: Vec<FireStep> = Vec::new();
    for frame in 0..12u32 {
        m.key_down(0x20);
        let input = m.device_readings();
        tick_on_record(&mut game, input);
        let (pc, log) = frame_with_fire_log(&mut m, 400_000);
        m.key_up();
        assert_eq!(pc, MAIN, "frame {frame}: the ride should stay in the loop");
        assert_eq!(
            log.len(),
            1,
            "frame {frame}: the keyboard leg visits `$5DEA` once per frame"
        );
        assert!(
            diff_fields(game.snapshot(), &m.domain_snapshot()).is_empty(),
            "frame {frame}: the domain's pool decision and the machine's must agree"
        );
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "frame {frame}: the pages differ"
        );
        visits.extend(log);
    }

    let expected: Vec<Option<usize>> = (0..8)
        .map(Some)
        .chain(std::iter::repeat_n(None, 4))
        .collect();
    let took: Vec<Option<usize>> = visits.iter().map(|visit| visit.took).collect();
    assert_eq!(
        took, expected,
        "the walk should hand out records 0..8 and then refuse"
    );
    let live: Vec<usize> = visits.iter().map(|visit| visit.live_before).collect();
    assert_eq!(
        live,
        vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 8, 8, 8],
        "the pool should fill one record per frame and then stay full"
    );

    for (frame, visit) in visits.iter().enumerate().take(8) {
        assert_ne!(
            visit.rng_before, visit.rng_after,
            "frame {frame}: an accepted shot runs the three RNG mixes"
        );
        assert_eq!(
            visit.score_after,
            visit.score_before - 1,
            "frame {frame}: an accepted shot pays `JSR $5BE6`"
        );
    }
    assert!(
        visits.iter().all(|visit| visit.gate_open),
        "every visit ran with `$42E8` clear, so the refusals below are the pool talking and          not the gun-destroy gate"
    );
    for (frame, visit) in visits.iter().enumerate().skip(8) {
        assert_eq!(
            visit.rng_before, visit.rng_after,
            "frame {frame}: a refused shot must not spend the RNG"
        );
        assert_eq!(
            visit.score_after, visit.score_before,
            "frame {frame}: a refused shot must not pay for a shell"
        );
    }

    // The domain's own pool is the same width: after eight accepted shots every
    // record it owns is live, and it refused the ninth for the same reason.
    assert_eq!(
        game.snapshot()
            .shells
            .iter()
            .filter(|shell| shell.active != 0)
            .count(),
        sabotage_domain::SHELL_SLOTS,
        "the domain pool filled to its declared width"
    );
    assert_eq!(
        sabotage_domain::SHELL_SLOTS,
        8,
        "`$5DFB` compares against #$48 with a stride of 9: eight records"
    );
}

/// 【P175a】The press, not the reading: the same ride with the hand pressing into
/// the **domain's** latch while the board keeps its own.
///
/// Every ride in this ledger feeds the domain `device_readings()` — the byte the
/// emulator's bus had latched — which proves the domain *dispatches* a key
/// correctly and says nothing about whether the domain knows a key was pressed at
/// all. Here neither side is handed a byte: the harness tells each of them that a
/// hand pressed `scripted_key(frame)`, and each resolves that into its own `$C000`
/// reading. The two readings are then compared **before** every frame, and the
/// frame runs on the domain's own.
///
/// What makes this more than a tautology is where the two could disagree: the
/// strobe is set by the hand and cleared by the *program*, at three different
/// sites (`$4173`, `$4041`, `$404B`), so a domain that forgot to clear would read
/// `$C4` where the board reads `$44` on the very next frame, and a domain that
/// cleared the *code* as well would read `$80`. Both sides are then held to the
/// same boundary the P77y ride holds: every field, the whole 8 KiB page, and the
/// frame the life ends on.
#[test]
fn a_hand_that_presses_into_the_domain_keeps_the_boards_latch() {
    for seed in [0u32, 2] {
        let mut m = boot_quiet_game(seed);
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        seed_bomber_wave(&mut m);
        let mut game = sabotage_domain::Game::new(
            m.domain_snapshot(),
            sabotage_domain::Screen::from_page(&page_of(&m)).unwrap(),
        );

        let mut boundaries = 0u32;
        let mut domain_strobes = 0u32;
        let mut board_strobes = 0u32;
        let mut domain_fire = 0u32;
        let mut board_fire = 0u32;
        let mut exit_pc = MAIN;
        let mut end_frame = 0u32;
        let mut text = TextAxis::new();
        for frame in 0..3_000u32 {
            // One hand, two latches. Nothing here names a byte.
            if let Some(key) = scripted_key(frame) {
                m.key_down(key);
                game.press_key(key);
            }
            let board_byte = m.device_readings().keyboard;
            let domain_byte = game.keyboard_reading();
            assert_eq!(
                domain_byte, board_byte,
                "seed {seed} frame {frame}: the domain's latch and the board's disagree \
                 (domain read {domain_byte:#04x}, board read {board_byte:#04x})"
            );
            boundaries += 1;
            for (byte, strobes, fire) in [
                (domain_byte, &mut domain_strobes, &mut domain_fire),
                (board_byte, &mut board_strobes, &mut board_fire),
            ] {
                if byte & 0x80 != 0 {
                    *strobes += 1;
                    if byte != 0xc4 && byte != 0xc6 {
                        *fire += 1;
                    }
                }
            }

            // The paddle half stays a reading (a count belongs to a call, not a
            // frame — P137a), and in this ride it is a resting one either way.
            let ran = game.tick(0, [false, false]);
            assert_eq!(
                ran.keyboard, domain_byte,
                "seed {seed} frame {frame}: the frame did not run on the latch the domain reported"
            );
            let pc = m.run_frame(400_000);
            m.key_up();
            let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
            if pc == MAIN {
                assert!(
                    diffs.is_empty(),
                    "seed {seed} frame {frame}: fields diverged: {diffs:?}"
                );
                assert_eq!(
                    game.page().page(),
                    page_of(&m).as_slice(),
                    "seed {seed} frame {frame}: the domain page and the machine page differ"
                );
                text.boundary(&game, &m, &format!("seed {seed} frame {frame}"));
            } else {
                assert_eq!(
                    diffs,
                    Vec::<String>::new(),
                    "seed {seed} frame {frame}: the exiting frame should differ only by the restart flag"
                );
                text.boundary(
                    &game,
                    &m,
                    &format!("seed {seed} frame {frame} (the death frame)"),
                );
                exit_pc = pc;
                end_frame = frame;
                break;
            }
        }

        assert_eq!(
            exit_pc, KEYLOOP,
            "seed {seed}: the hand-driven ride should end the way the reading-driven one does"
        );
        assert_eq!(
            end_frame, 137,
            "seed {seed}: pressing into the domain must not buy the life a single frame"
        );
        assert_eq!(
            (domain_strobes, board_strobes),
            (87, 87),
            "seed {seed}: frames with the strobe set, domain vs board"
        );
        assert_eq!(
            (domain_fire, board_fire),
            (17, 17),
            "seed {seed}: fire requests the strobe carried, domain vs board"
        );
        assert_eq!(domain_strobes, board_strobes);
        assert_eq!(domain_fire, board_fire);
        assert!(boundaries > 100, "seed {seed}: the ride never got going");

        // ★The other half of the law: the key still held when the life ended is
        // **spent**, and cannot be the key that opens the next life. `$4173` ate its
        // strobe on the death frame, so both latches answer the bare code, the board
        // keeps spinning at `$4044`, and the domain's own restart declines the same
        // byte. (Which byte the loop then *does* accept, and what the restarted
        // board looks like down to the page, is `domain_game_restart_tests'` ground;
        // this ride only pins that both sides stop waiting on the same event.)
        let parked = m.device_readings().keyboard;
        assert_eq!(
            parked & 0x80,
            0,
            "seed {seed}: the death frame's `$4173` should have eaten the strobe"
        );
        assert_eq!(game.keyboard_reading(), parked);
        assert_ne!(parked, 0, "seed {seed}: a code should still be latched");
        assert_eq!(
            m.run_frame(20_000),
            KEYLOOP,
            "seed {seed}: a latched code without its stroke must not restart the board"
        );
        assert_eq!(
            game.restart_after_death(
                sabotage_domain::machine_shape::RestartInput {
                    keyboard: parked,
                    paddle_counts: [0, 0],
                },
                sabotage_domain::machine_shape::GunInput::default(),
            ),
            sabotage_domain::RestartOutcome::StillWaiting,
            "seed {seed}: the domain should decline the byte the board declines"
        );
        assert_eq!(
            game.keyboard_reading(),
            parked,
            "seed {seed}: a declined byte that never carried the strobe clears nothing"
        );

        m.key_down(0x59);
        game.press_key(0x59);
        assert_eq!(game.keyboard_reading(), 0xd9);
        assert_eq!(m.device_readings().keyboard, 0xd9);
        assert_eq!(
            game.restart_after_death(
                sabotage_domain::machine_shape::RestartInput {
                    keyboard: 0xd9,
                    paddle_counts: [0, 0],
                },
                sabotage_domain::machine_shape::GunInput::default(),
            ),
            sabotage_domain::RestartOutcome::Restarted,
            "seed {seed}: a fresh press is what the loop was waiting for"
        );
        assert_eq!(
            game.keyboard_reading(),
            0x59,
            "seed {seed}: `$404B` spends the key it accepted"
        );
        m.key_up();
        assert_ne!(
            m.run_frame(400_000),
            KEYLOOP,
            "seed {seed}: the board should leave the loop on the same press"
        );
    }
}
