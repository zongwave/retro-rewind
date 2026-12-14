//! P77u: one `Game` rides a life, a restart, and the life after it.
//!
//! [`crate::domain_game_tick_tests`] proved `Game::tick` equals the machine
//! frame; [`crate::domain_page_long_sweep_tests`] proved a restarted life keeps
//! its page, but on one seed and on the debt/foreign ledger. This file is the
//! marker for the other half of P77u: **every frame shape the machine has** —
//! ordinary frames, the parked key loop, the restart frame, and the frames after
//! it — is now produced by `Game`, on two seeds, with no board read anywhere
//! inside a frame (the board only runs and is only `peek`ed at the boundaries,
//! for the witness).
//!
//! Two things beyond byte equality are being asked here:
//!
//! 1. **the restart frame is not an ordinary frame.** `Game::restart_frame`
//!    enters the frame body *without* the frame head, because on the machine the
//!    reload tail falls into the late-entry header `$40DD` and from there into
//!    `$412A`. That difference is one `heli_mode_counter` step, so a wrong entry
//!    here opens the state diff on that very frame rather than drifting slowly.
//! 2. **the opening page the restart paints is a working picture, not a lucky
//!    blank.** The life after it paints thousands of page bytes (asserted), and
//!    the counter is what keeps the zero-drift verdict from being vacuous.
//!
//! What this file does **not** prove:
//!
//! * **A second restart.** After the first one the `$40DD` latch values the
//!   reload tail leaves (X=`$FF`, A=`$34`) are measured; nobody has measured them
//!   for a *second* key press, so this stops at one restart rather than guessing
//!   the values are the same.
//! * The two device readings the restart consumes (the strobe byte, the paddle
//!   counter counts) are handed in as measured constants. A caller playing a
//!   different key or holding the paddle would hand in different values; nothing
//!   here proves the domain derives them.
//! * Two seeds, both with the seeded bomber wave: the phase table in
//!   `domain_page_long_sweep_tests` is what says which phases a stimulus reaches,
//!   and this file inherits that limit.

use crate::domain_ground_band_tests::page_of;
use crate::domain_tick_frame_tests::{boot_quiet_game, diff_fields, quiet_input, seed_bomber_wave};
use crate::{KEYLOOP, MAIN};
use sabotage_domain::{Game, LateEntryInput, RestartInput, RestartOutcome, Screen};

const SEEDS: [u32; 2] = [0, 2];
/// The frame each seed's machine stops returning `MAIN` under the bomber-wave
/// stimulus, same table as `domain_page_long_sweep_tests`.
const BOUNDARY: [u32; 8] = [137, 213, 213, 137, 137, 137, 137, 137];
/// How long life one may ride before the test calls it a hang, and how long
/// life two must last.
const LIFE_ONE_FRAMES: u32 = 600;
const PARKED_FRAMES: u32 = 8;
const LIFE_TWO_FRAMES: u32 = 300;
const RNG_LO: u16 = 0x42E4;
const RNG_HI: u16 = 0x42E5;
/// The boundary the restart frame is measured to. `$40b4` is both the main-loop
/// entry and the address the restart path lands on, which is why
/// `domain_page_long_sweep_tests` names it `RESTART_ENTRY`.
const RESTART_ENTRY: u16 = 0x40b4;
/// The device state the restart frame consumes, as measured on the board:
/// `Y` strobes as `$D9`, and the reload tail reaches `$40DD` with X=`$FF` and
/// the last paddle reading in A=`$34`.
const STEER_KEY: u8 = 0xd9;
const LATE_ENTRY_X: u8 = 0xff;
const LATE_ENTRY_A: u8 = 0x34;

/// One Game-driven run through the restart. Returns
/// `(life_one_boundary, life_two_page_writes, life_two_frames)`.
fn restart_ride(seed: u32) -> (u32, usize, u32) {
    let mut m = boot_quiet_game(seed);
    m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
    m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
    seed_bomber_wave(&mut m);
    let mut snap = m.domain_snapshot();
    let mut page = Screen::from_page(&page_of(&m)).expect("a page-sized buffer");

    // Life one: the ordinary frame shape, up to the key loop.
    let mut boundary = None;
    for frame in 0..LIFE_ONE_FRAMES {
        Game::new(&mut snap, &mut page).tick(quiet_input());
        let pc = m.run_frame(400_000);
        assert_eq!(
            page.page(),
            page_of(&m).as_slice(),
            "seed {seed} life one frame {frame}: the Game-driven page left the machine's"
        );
        let diffs = diff_fields(&snap, &m.domain_snapshot());
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "seed {seed}: left the loop at {pc:#06x}");
            assert_eq!(
                diffs,
                vec!["restart_pending: domain=true machine=false".to_string()],
                "seed {seed} frame {frame}: the leaving frame opened more than the restart latch"
            );
            boundary = Some(frame);
            break;
        }
        assert!(
            diffs.is_empty(),
            "seed {seed} life one frame {frame}: the state family opened: {diffs:?}"
        );
    }
    let boundary = boundary.expect("life one never ended");
    assert_eq!(
        boundary,
        BOUNDARY[usize::try_from(seed).unwrap()],
        "seed {seed}: the game ended on a different frame"
    );

    // The key loop: the machine parks, and so does the domain — a pass with no
    // steer key runs no frame body, which is what keeps these frames still.
    for park in 1..=PARKED_FRAMES {
        assert_eq!(m.run_frame(400_000), KEYLOOP, "seed {seed}: park {park}");
        assert_eq!(
            page.page(),
            page_of(&m).as_slice(),
            "seed {seed}: the parked page drifted before the restart (park {park})"
        );
    }

    // The restart frame, as one domain call.
    m.key_down(b'Y');
    let pc = m.run_frame(400_000);
    m.key_up();
    assert_eq!(
        pc, RESTART_ENTRY,
        "seed {seed}: the key did not enter the restart path"
    );
    let outcome = Game::new(&mut snap, &mut page).restart_frame(
        RestartInput {
            keyboard: STEER_KEY,
            paddle_counts: [0, 0],
        },
        LateEntryInput {
            x: LATE_ENTRY_X,
            a: LATE_ENTRY_A,
        },
        quiet_input(),
    );
    assert_eq!(outcome, RestartOutcome::Restarted);
    assert_eq!(
        page.page(),
        page_of(&m).as_slice(),
        "seed {seed}: the restart frame left the machine's page"
    );
    let diffs = diff_fields(&snap, &m.domain_snapshot());
    assert!(
        diffs.is_empty(),
        "seed {seed}: the restart frame opened the state: {diffs:?}"
    );

    // Life two, on the ordinary entry again, with a fresh page the domain drew.
    let mut writes = 0usize;
    let mut frames = 0u32;
    for extra in 1..=LIFE_TWO_FRAMES {
        let before = page.page().to_vec();
        Game::new(&mut snap, &mut page).tick(quiet_input());
        writes += before
            .iter()
            .zip(page.page().iter())
            .filter(|(was, now)| *was != *now)
            .count();
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "seed {seed} life two frame {extra}: left the loop"
        );
        assert_eq!(
            page.page(),
            page_of(&m).as_slice(),
            "seed {seed} life two frame {extra}: the page drifted"
        );
        let diffs = diff_fields(&snap, &m.domain_snapshot());
        assert!(
            diffs.is_empty(),
            "seed {seed} life two frame {extra}: the state disagreed: {diffs:?}"
        );
        frames = extra;
    }
    (boundary, writes, frames)
}

/// Two runs, each: life one → parked key loop → one restart → 300 frames, with
/// the whole 8 KiB page byte-equal at every boundary and no state diff anywhere
/// but the known restart latch on the leaving frame.
#[test]
fn one_domain_game_rides_a_life_a_restart_and_the_life_after() {
    for seed in SEEDS {
        let (boundary, writes, frames) = restart_ride(seed);
        println!("seed {seed}: life one to frame {boundary}, life two {frames} frames, {writes} page writes");
        assert_eq!(
            frames, LIFE_TWO_FRAMES,
            "seed {seed}: the restarted life did not run the span"
        );
        assert!(
            writes >= 2_000,
            "seed {seed}: the restarted life painted only {writes} page bytes — the zero-drift \
             verdict would be vacuous"
        );
    }
}
