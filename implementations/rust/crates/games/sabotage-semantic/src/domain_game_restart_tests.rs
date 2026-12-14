//! P77u/P77v/P77w: one `Game` session rides several lives and the restarts
//! between them.
//!
//! [`crate::domain_game_tick_tests`] proved `Game::tick` equals the machine
//! frame; [`crate::domain_page_long_sweep_tests`] proved a restarted life keeps
//! its page, but on one seed and on the debt/foreign ledger. This file is the
//! marker for the rest of that shape: **every frame shape the machine has** —
//! ordinary frames, the parked key loop, the restart frame, and the frames after
//! it — comes from `Game`, and since P77w from **one** `Game`: the session is
//! built once from the booted state, and a restart resets it *in place* rather
//! than the harness opening a new one. The board only runs and is only `peek`ed
//! at the boundaries, for the witness — no board read happens inside a frame.
//!
//! Things beyond byte equality that are being asked here:
//!
//! 1. **the restart frame is not an ordinary frame.** `Game::restart_frame`
//!    enters the frame body *without* the frame head, because on the machine the
//!    reload tail falls into the late-entry header `$40DD` and from there into
//!    `$412A`. That difference is one `heli_mode_counter` step, so a wrong entry
//!    here opens the state diff on that very frame rather than drifting slowly.
//! 2. **the opening page the restart paints is a working picture, not a lucky
//!    blank.** Every life after a restart paints thousands of page bytes
//!    (asserted), and the counter keeps zero drift from being vacuous. The
//!    *later* restarts are the interesting ones: `init_game`'s clear has to wipe
//!    a page the domain has been painting for hundreds of frames (43,683 and
//!    57,142 write events on the second restart) and land byte-exact on the
//!    machine's fresh screen.
//! 3. **the latch the restart consumes is measured, not assumed.** The harness
//!    stops the machine mid-restart-frame at `$40DD` and reads X and A there;
//!    every restart of both seeds measures the same 46 instructions and the same
//!    `X=$FF`/`A=$34`, and those measured values are what the domain is fed.
//! 4. **a restart is not a clean slate, and the model knows.** Life two and life
//!    three are the same length on seed 0 (both 850) and different on seed 2
//!    (1359 then 1003) — the `$40F0` mode-counter increment that
//!    `late_entry_step` carries is visible in the machine's own life lengths, and
//!    the domain follows both the repeat and the divergence.
//!
//! What this file does **not** prove:
//!
//! * **A fourth restart.** Six latch measurements say the restart path is
//!   life-independent for the two seeds and three lives measured here; nobody has
//!   ridden a fourth game over, and "the same 46 steps again" is not proven for a
//!   key pressed while the paddles are held or at another point of the loop.
//! * The device readings the restart consumes (the strobe byte, the paddle
//!   counter counts) are handed in as measured constants. A caller pressing a
//!   different key or holding a paddle hands in different values; nothing here
//!   proves the domain derives them from the hardware latch.
//! * Life four is ridden 300 frames, not to its own end.
//! * Two seeds, both with the seeded bomber wave: the phase table in
//!   `domain_page_long_sweep_tests` is what says which phases a stimulus reaches,
//!   and this file inherits that limit.

use crate::domain_ground_band_tests::page_of;
use crate::domain_tick_frame_tests::{boot_quiet_game, diff_fields, quiet_input, seed_bomber_wave};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::{Game, LateEntryInput, RestartInput, RestartOutcome, Screen};

const SEEDS: [u32; 2] = [0, 2];
/// The frame each seed's machine stops returning `MAIN` under the bomber-wave
/// stimulus, same table as `domain_page_long_sweep_tests`.
const BOUNDARY: [u32; 8] = [137, 213, 213, 137, 137, 137, 137, 137];
/// How long life one may ride before the test calls it a hang, and how long the
/// last life is ridden for.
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

/// One Game-driven run through one restart. Returns
/// `(life_one_boundary, life_two_page_writes, life_two_frames)`.
fn restart_ride(seed: u32) -> (u32, usize, u32) {
    let mut m = boot_quiet_game(seed);
    m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
    m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
    seed_bomber_wave(&mut m);
    let mut game = Game::new(
        m.domain_snapshot(),
        Screen::from_page(&page_of(&m)).expect("a page-sized buffer"),
    );

    // Life one: the ordinary frame shape, up to the key loop.
    let mut boundary = None;
    for frame in 0..LIFE_ONE_FRAMES {
        game.tick(quiet_input());
        let pc = m.run_frame(400_000);
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "seed {seed} life one frame {frame}: the Game-driven page left the machine's"
        );
        let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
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

    // The key loop: the machine parks, and so does the session — a pass with no
    // steer key runs no frame body, which is what keeps these frames still.
    for park in 1..=PARKED_FRAMES {
        assert_eq!(m.run_frame(400_000), KEYLOOP, "seed {seed}: park {park}");
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "seed {seed}: the parked page drifted before the restart (park {park})"
        );
    }

    // The restart frame, as one domain call on the same session.
    m.key_down(b'Y');
    let pc = m.run_frame(400_000);
    m.key_up();
    assert_eq!(
        pc, RESTART_ENTRY,
        "seed {seed}: the key did not enter the restart path"
    );
    let outcome = game.restart_frame(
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
        game.page().page(),
        page_of(&m).as_slice(),
        "seed {seed}: the restart frame left the machine's page"
    );
    let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
    assert!(
        diffs.is_empty(),
        "seed {seed}: the restart frame opened the state: {diffs:?}"
    );

    // Life two, on the ordinary entry again, on the same session, with a fresh
    // page the restart drew.
    let writes = ride_frames(
        &mut m,
        &mut game,
        LIFE_TWO_FRAMES,
        &format!("seed {seed} life two"),
    );
    (boundary, writes, LIFE_TWO_FRAMES)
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

/// Where each seed's life ends under the bomber-wave stimulus:
/// `(seed, life one, life two, life three)`, measured on this harness (life one
/// seeded, the rest natural). Two things worth pinning in the numbers: life two
/// is much longer than the seeded life one (the wave is gone after `init_game`),
/// and life three repeats life two exactly on seed 0 (850/850) but not on seed 2
/// (1359/1003) — the `$40F0` mode counter survives the restart.
const FOUR_LIVES: [(u32, u32, u32, u32); 2] = [(0, 137, 850, 850), (2, 213, 1359, 1003)];
/// How far a life may run before the harness calls it a hang, and how long the
/// last life is ridden for.
const LIFE_LIMIT: u32 = 4_000;
const LAST_LIFE_FRAMES: u32 = 300;
/// `$40DD`: the late-entry header, where the latch is measured.
const LATE_ENTRY: u16 = 0x40DD;
/// The `$40DD` latch as **measured on six restarts** (two seeds x three
/// restarts): from the strobed key loop the machine takes exactly this many
/// instructions to reach the late-entry header and arrives with the same
/// registers every time. That is why a second or third restart needs no new
/// values, and why the harness can hand the measured ones straight to
/// `Game::restart_frame`.
const LATE_ENTRY_STEPS: u64 = 46;

/// Ride one life: the domain ticks, the machine runs a frame, and the two must
/// still agree on the whole page and on every field. Ends when the machine
/// leaves `MAIN`, which must be frame `pin`. Returns the domain's page writes.
fn ride_life(m: &mut SemanticMachine, game: &mut Game, pin: u32, limit: u32, tag: &str) -> usize {
    let mut writes = 0usize;
    for frame in 0..limit {
        let before = game.page().page().to_vec();
        game.tick(quiet_input());
        writes += before
            .iter()
            .zip(game.page().page().iter())
            .filter(|(was, now)| *was != *now)
            .count();
        let pc = m.run_frame(400_000);
        assert_eq!(
            game.page().page(),
            page_of(m).as_slice(),
            "{tag} frame {frame}: the Game-driven page left the machine's"
        );
        let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "{tag}: left the loop at {pc:#06x}");
            assert_eq!(
                diffs,
                vec!["restart_pending: domain=true machine=false".to_string()],
                "{tag} frame {frame}: the leaving frame opened more than the restart latch"
            );
            assert_eq!(frame, pin, "{tag}: the life ended on a different frame");
            return writes;
        }
        assert!(
            diffs.is_empty(),
            "{tag} frame {frame}: the state family opened: {diffs:?}"
        );
    }
    panic!("{tag}: the life never ended within {limit} frames");
}

/// Ride a life that is not expected to end: the same per-frame contract, with
/// `MAIN` required on every frame. Returns the domain's page writes.
fn ride_frames(m: &mut SemanticMachine, game: &mut Game, frames: u32, tag: &str) -> usize {
    let mut writes = 0usize;
    for frame in 1..=frames {
        let before = game.page().page().to_vec();
        game.tick(quiet_input());
        writes += before
            .iter()
            .zip(game.page().page().iter())
            .filter(|(was, now)| *was != *now)
            .count();
        let pc = m.run_frame(400_000);
        assert_eq!(pc, MAIN, "{tag} frame {frame}: the machine left the loop");
        assert_eq!(
            game.page().page(),
            page_of(m).as_slice(),
            "{tag} frame {frame}: the page drifted"
        );
        let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
        assert!(
            diffs.is_empty(),
            "{tag} frame {frame}: the state disagreed: {diffs:?}"
        );
    }
    writes
}

/// Park at the key loop, press `Y`, **measure** the `$40DD` latch mid-restart-frame,
/// let the machine finish that frame, and answer with the same session's
/// `Game::restart_frame` fed by the values just measured (the strobe byte is the
/// one the key produces, `$D9`). Returns `(steps, x, a)` for the pinning test.
fn park_and_restart(m: &mut SemanticMachine, game: &mut Game, tag: &str) -> (u64, u8, u8) {
    for park in 1..=PARKED_FRAMES {
        assert_eq!(m.run_frame(400_000), KEYLOOP, "{tag}: park {park}");
        assert_eq!(
            game.page().page(),
            page_of(m).as_slice(),
            "{tag}: the parked page drifted before the restart (park {park})"
        );
    }
    m.key_down(b'Y');
    let steps = m
        .run_until(|pc| pc == LATE_ENTRY, 200_000)
        .expect("the restart path never reached the late-entry header");
    let latch = (steps, m.cpu.x, m.cpu.a);
    let pc = m.run_frame(400_000);
    m.key_up();
    assert_eq!(
        pc, RESTART_ENTRY,
        "{tag}: the key did not enter the restart path"
    );
    let outcome = game.restart_frame(
        RestartInput {
            keyboard: STEER_KEY,
            paddle_counts: [0, 0],
        },
        LateEntryInput {
            x: latch.1,
            a: latch.2,
        },
        quiet_input(),
    );
    assert_eq!(outcome, RestartOutcome::Restarted, "{tag}");
    assert_eq!(
        game.page().page(),
        page_of(m).as_slice(),
        "{tag}: the restart frame left the machine's page"
    );
    let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
    assert!(
        diffs.is_empty(),
        "{tag}: the restart frame opened the state: {diffs:?}"
    );
    latch
}

/// Four lives and three restarts on **one** `Game`, on the domain's two frame
/// entries: the seeded life, two natural-length lives, and a 300-frame last one.
/// Every one of the ~2,100/2,900 boundaries per seed keeps the whole 8 KiB page
/// byte-equal, and the `$40DD` latch is pinned as measured six times over.
///
/// The session claim is the new part since P77w: nothing here rebuilds the
/// `Game` after boot. It is constructed once from the booted state and survives
/// three `init_game` resets in place, which is what "the domain runs a game"
/// looks like while the forensics still get their between-frame reads.
#[test]
fn the_domain_game_rides_three_restarts_and_four_lives() {
    for (seed, pin_one, pin_two, pin_three) in FOUR_LIVES {
        let mut m = boot_quiet_game(seed);
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        seed_bomber_wave(&mut m);
        let mut game = Game::new(
            m.domain_snapshot(),
            Screen::from_page(&page_of(&m)).expect("a page-sized buffer"),
        );

        let one = ride_life(
            &mut m,
            &mut game,
            pin_one,
            LIFE_ONE_FRAMES,
            &format!("seed {seed} life one"),
        );
        let first = park_and_restart(&mut m, &mut game, &format!("seed {seed} restart one"));
        let two = ride_life(
            &mut m,
            &mut game,
            pin_two,
            LIFE_LIMIT,
            &format!("seed {seed} life two"),
        );
        let second = park_and_restart(&mut m, &mut game, &format!("seed {seed} restart two"));
        let three = ride_life(
            &mut m,
            &mut game,
            pin_three,
            LIFE_LIMIT,
            &format!("seed {seed} life three"),
        );
        let third = park_and_restart(&mut m, &mut game, &format!("seed {seed} restart three"));
        let four = ride_frames(
            &mut m,
            &mut game,
            LAST_LIFE_FRAMES,
            &format!("seed {seed} life four"),
        );

        for (tag, latch) in [
            ("restart one", first),
            ("restart two", second),
            ("restart three", third),
        ] {
            assert_eq!(
                latch,
                (LATE_ENTRY_STEPS, LATE_ENTRY_X, LATE_ENTRY_A),
                "seed {seed}: {tag} did not leave the measured $40DD latch"
            );
        }
        for (tag, writes) in [
            ("life two", two),
            ("life three", three),
            ("life four", four),
        ] {
            assert!(
                writes >= 2_000,
                "seed {seed}: {tag} painted only {writes} page bytes — the zero-drift verdict \
                 would be vacuous"
            );
        }
        println!(
            "seed {seed}: lives {pin_one}/{pin_two}/{pin_three}/+{LAST_LIFE_FRAMES}, writes {one}/{two}/{three}/{four}, latch {first:?}=={second:?}=={third:?}"
        );
    }
}
