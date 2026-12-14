//! P77u-P77x: one `Game` session rides several games and the restarts between
//! them.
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
//! 4. **a restart resets almost everything, and the census says what it does
//!    not.** [`assert_post_restart`] pins the state every one of the eight
//!    restarts this file measures leaves behind: the mode counter back to `1`,
//!    the wave to `0`, the drop/flier counters to `$1E`, the thresholds to
//!    `$50`/`$40`, the score to zero — and the RNG latch (`$42E5:$42E4`) *not*
//!    reset, different at every one of the eight boundaries. 【P77x 勘正】 the
//!    earlier note here blamed the ride-length divergence on the `$40F0`
//!    increment surviving the restart; it does not survive, because `init_game`
//!    zeroes the counter and the late entry then moves it from `0` to `1`, which
//!    is the value read on all eight boundaries. The carrier is the RNG, which
//!    the next item proves rather than asserts.
//! 5. **the ride a restart starts is a function of the RNG latch it starts
//!    with.** [`the_restarted_ride_is_a_function_of_the_rng_latch_it_starts_with`]
//!    overwrites `$42E5:$42E4` with the same value on both sides at three
//!    consecutive restart boundaries of each seed. All six injected rides then
//!    end on frame `493` — where the un-injected ones run `850/850/1335/843` and
//!    `1359/1003/1496/1016` — with the whole page and every field still agreeing
//!    on every one of those frames. The ride has no hidden history beyond its
//!    state.
//!
//! What this file does **not** prove:
//!
//! * **A fifth restart.** Eight latch measurements now, on two seeds and four
//!   restarts each; "the same 46 steps again" is still not proven for a key
//!   pressed while the paddles are held or at another point of the loop.
//! * The device readings the restart consumes (the strobe byte, the paddle
//!   counter counts) are handed in as measured constants. A caller pressing a
//!   different key or holding a paddle hands in different values; nothing here
//!   proves the domain derives them from the hardware latch.
//! * Whether the machine counts lives at all. The score is zeroed by every
//!   restart and no lives field exists in the state the two sides diff, so a
//!   "second ride" here is either life two or game two — the measurement cannot
//!   tell, and both readings of the numbers stay open.
//! * That the RNG is the *only* survivor. The saboteur's walk record, the high
//!   score and the sound latch also survive the clear (seed 2 carries a walk
//!   record at `$5B26` through four restarts); the injected rides still differ
//!   slightly in page-write tally (`17,383/17,264/17,281` on seed 0) while
//!   agreeing on length and end state, which says those survivors move pixels
//!   without moving the death. Which of them accounts for the residue is open.
//! * Two seeds, both with the seeded bomber wave: the phase table in
//!   `domain_page_long_sweep_tests` is what says which phases a stimulus reaches,
//!   and this file inherits that limit.

use crate::domain_ground_band_tests::page_of;
use crate::domain_tick_frame_tests::{boot_quiet_game, diff_fields, quiet_input, seed_bomber_wave};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::{
    Bcd16, DomainSnapshot, Game, LateEntryInput, RestartInput, RestartOutcome, Screen,
};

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

/// Where each seed's rides end under the bomber-wave stimulus:
/// `(seed, [ride one..ride five])`, measured on this harness (ride one seeded,
/// the rest natural). Ride one is much shorter than the rest because the wave we
/// seeded ends with it; after that the rides are 850/850/1335/843 on seed 0 and
/// 1359/1003/1496/1016 on seed 2 — no repeat, no period. The RNG latch at each
/// ride's start is different every time (see [`assert_post_restart`]), and
/// pinning the latch makes the length repeat ([`RNG_INJECT`]).
const FIVE_RIDES: [(u32, [u32; 5]); 2] = [
    (0, [137, 850, 850, 1335, 843]),
    (2, [213, 1359, 1003, 1496, 1016]),
];
/// How far a ride may run before the harness calls it a hang.
const LIFE_LIMIT: u32 = 4_000;
/// `$40DD`: the late-entry header, where the latch is measured.
const LATE_ENTRY: u16 = 0x40DD;
/// The `$40DD` latch as **measured on eight restarts** (two seeds x four
/// restarts): from the strobed key loop the machine takes exactly this many
/// instructions to reach the late-entry header and arrives with the same
/// registers every time. That is why a second, third or fourth restart needs no
/// new values, and why the harness can hand the measured ones straight to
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

/// What a restart leaves behind, measured at all **eight** boundaries this file
/// rides. Everything `init_game` owns lands on the same constant on every
/// restart, so those values are pinned here; the one field that is *not* reset
/// is the RNG latch, and it is different at every boundary, so the values are
/// collected and required to be distinct instead.
///
/// The mode counter reading `1` is the point of the pin: `init_game` zeroes it
/// (`$4070` family) and the late entry's `INC $42E2` moves `0 -> 1`, so the
/// restart frame leaves `1` on all eight boundaries. The earlier note that the
/// `$40F0` step survives a restart and changes the next ride's length was wrong;
/// the ride-length divergence rides on the RNG instead.
fn assert_post_restart(snapshot: &DomainSnapshot, tag: &str, rng_seen: &mut Vec<u16>) {
    assert_eq!(snapshot.heli_mode_counter, 1, "{tag}: mode counter");
    assert_eq!(snapshot.wave_counter, 0, "{tag}: wave counter");
    assert_eq!(snapshot.difficulty, 0, "{tag}: difficulty");
    assert_eq!(snapshot.delay_counter, 0, "{tag}: delay");
    assert_eq!(
        snapshot.para_drop_threshold, 80,
        "{tag}: para threshold (late entry, difficulty 0)"
    );
    assert_eq!(
        snapshot.flier_create_threshold, 64,
        "{tag}: flier threshold (late entry, difficulty 0)"
    );
    assert_eq!(snapshot.drop_event_counter, 29, "{tag}: drop event gate");
    assert_eq!(
        snapshot.flier_create_counter, 29,
        "{tag}: flier create gate"
    );
    assert_eq!(
        snapshot.bomb_drop_counter, 52,
        "{tag}: bomb drop budget should be the A handed to the late entry"
    );
    assert_eq!(
        snapshot.score,
        Bcd16 { lo: 0, hi: 0 },
        "{tag}: score should not survive a restart — which is why a ride after a \
         restart may be a new game rather than a new life"
    );
    assert!(
        !rng_seen.contains(&snapshot.rng_state),
        "{tag}: the RNG latch repeated ({:#06x}) after a restart that was supposed \
         to carry the previous ride's state — the census and the ride lengths would \
         need rereading",
        snapshot.rng_state
    );
    rng_seen.push(snapshot.rng_state);
}

/// Five rides and four restarts on **one** `Game`, on the domain's two frame
/// entries, with every ride ridden to its own end: `137/850/850/1335/843` on
/// seed 0 and `213/1359/1003/1496/1016` on seed 2. Every one of the ~4,000/5,100
/// boundaries per seed keeps the whole 8 KiB page byte-equal, and the `$40DD`
/// latch is pinned as measured — four times per seed this time, eight in all.
///
/// The session claim is unchanged since P77w: nothing here rebuilds the `Game`
/// after boot. It is constructed once from the booted state and survives four
/// `init_game` resets in place, which is what "the domain runs a game" looks
/// like while the forensics still get their between-frame reads.
#[test]
fn the_domain_game_rides_four_restarts_and_five_rides() {
    for (seed, pins) in FIVE_RIDES {
        let mut m = boot_quiet_game(seed);
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        seed_bomber_wave(&mut m);
        let mut game = Game::new(
            m.domain_snapshot(),
            Screen::from_page(&page_of(&m)).expect("a page-sized buffer"),
        );

        let mut writes = Vec::new();
        let mut latches = Vec::new();
        let mut rng_seen: Vec<u16> = Vec::new();
        for (index, pin) in pins.iter().enumerate() {
            writes.push(ride_life(
                &mut m,
                &mut game,
                *pin,
                LIFE_LIMIT,
                &format!("seed {seed} ride {}", index + 1),
            ));
            if index + 1 == pins.len() {
                break;
            }
            let tag = format!("seed {seed} restart {}", index + 1);
            let latch = park_and_restart(&mut m, &mut game, &tag);
            assert_eq!(
                latch,
                (LATE_ENTRY_STEPS, LATE_ENTRY_X, LATE_ENTRY_A),
                "{tag}: did not leave the measured $40DD latch"
            );
            assert_post_restart(game.snapshot(), &tag, &mut rng_seen);
            latches.push(latch);
        }

        assert_eq!(latches.len(), pins.len() - 1, "seed {seed}: restart count");
        assert_eq!(rng_seen.len(), pins.len() - 1, "seed {seed}: census");
        for (index, &write_count) in writes.iter().enumerate() {
            assert!(
                write_count >= 2_000,
                "seed {seed}: ride {} painted only {write_count} page bytes — the zero-drift \
                 verdict would be vacuous",
                index + 1
            );
        }
        println!(
            "seed {seed}: rides {pins:?}, writes {writes:?}, {} latches {latches:?}",
            latches.len()
        );
    }
}

/// The RNG latch forced at a restart boundary, and the frame every injected ride
/// then ends on. Both measured on this harness: with the latch pinned, the ride
/// is the same ride on both seeds and on both repeats.
const RNG_INJECT: u16 = 0xbeef;
const INJECTED_END: u32 = 493;

/// Ride the injected ride: park, press, measure the latch, restart on the same
/// session, then overwrite `$42E5:$42E4` **on both sides** before the first frame
/// of the new ride runs, and ride to the end with the usual per-frame contract.
///
/// Re-seating the world with `into_parts`/`Game::new` is deliberate here: this
/// witness is about *state determining behaviour*, not about one session riding
/// everything (that is the witness above), and it is the only way to hand the
/// domain an RNG latch the machine was poked to.
fn ride_injected(m: &mut SemanticMachine, mut game: Game, tag: &str) -> (Game, usize) {
    for park in 1..=PARKED_FRAMES {
        assert_eq!(m.run_frame(400_000), KEYLOOP, "{tag}: park {park}");
    }
    m.key_down(b'Y');
    let steps = m
        .run_until(|pc| pc == LATE_ENTRY, 200_000)
        .expect("the restart path never reached the late-entry header");
    let latch = LateEntryInput {
        x: m.cpu.x,
        a: m.cpu.a,
    };
    let pc = m.run_frame(400_000);
    m.key_up();
    assert_eq!(
        pc, RESTART_ENTRY,
        "{tag}: the key did not enter the restart path"
    );
    assert_eq!(steps, LATE_ENTRY_STEPS, "{tag}: latch steps");
    game.restart_frame(
        RestartInput {
            keyboard: STEER_KEY,
            paddle_counts: [0, 0],
        },
        latch,
        quiet_input(),
    );
    m.poke(RNG_LO, RNG_INJECT as u8);
    m.poke(RNG_HI, (RNG_INJECT >> 8) as u8);
    let (mut snapshot, page) = game.into_parts();
    snapshot.rng_state = RNG_INJECT;
    assert_eq!(
        snapshot.rng_state,
        m.domain_snapshot().rng_state,
        "{tag}: the two sides disagree about what the latch bytes mean"
    );
    let mut game = Game::new(snapshot, page);
    let mut writes = 0usize;
    for frame in 0..LIFE_LIMIT {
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
            "{tag} frame {frame}: the injected ride left the machine's page"
        );
        let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "{tag}: left the loop at {pc:#06x}");
            assert_eq!(
                frame, INJECTED_END,
                "{tag}: the injected ride ended elsewhere"
            );
            assert_eq!(
                diffs,
                vec!["restart_pending: domain=true machine=false".to_string()],
                "{tag} frame {frame}: the leaving frame opened more than the restart latch"
            );
            return (game, writes);
        }
        assert!(diffs.is_empty(), "{tag} frame {frame}: {diffs:?}");
    }
    panic!("{tag}: the injected ride never ended within {LIFE_LIMIT} frames");
}

/// **The ride a restart starts is a function of the RNG latch it starts with.**
/// Without injection the four restarted rides of these two seeds run
/// `850/850/1335/843` and `1359/1003/1496/1016`. Overwrite the latch with the
/// same value at three consecutive restart boundaries of each seed and all six
/// injected rides end on frame `493`, ~2,500 boundaries per seed, with the whole
/// page and every field agreeing on every frame. So the divergence the rides
/// show is carried by state the restart does not clear, not by history the model
/// has to remember — the domain reproduces an injected history exactly.
///
/// The page-write tallies of the injected rides still differ a little
/// (`17,383/17,264/17,281` on seed 0) while length and end state match: the
/// survivors that are *not* the RNG (the saboteur's walk record, the high score,
/// the sound latch) move pixels without moving the death. Which one owns the
/// residue is open.
#[test]
fn the_restarted_ride_is_a_function_of_the_rng_latch_it_starts_with() {
    for (seed, pins) in FIVE_RIDES {
        assert!(
            !pins.contains(&INJECTED_END),
            "seed {seed}: the injected length now equals an un-injected one, so the \
             witness proves nothing"
        );
        let mut m = boot_quiet_game(seed);
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        seed_bomber_wave(&mut m);
        let mut game = Game::new(
            m.domain_snapshot(),
            Screen::from_page(&page_of(&m)).expect("a page-sized buffer"),
        );
        ride_life(
            &mut m,
            &mut game,
            pins[0],
            LIFE_LIMIT,
            &format!("seed {seed} ride one"),
        );
        let mut tallies = Vec::new();
        for nth in 2..=4 {
            let (next, writes) = ride_injected(&mut m, game, &format!("seed {seed} ride {nth}"));
            game = next;
            assert!(
                writes >= 2_000,
                "seed {seed} ride {nth}: only {writes} page writes — the per-frame page \
                 equality would be vacuous"
            );
            tallies.push(writes);
        }
        println!("seed {seed}: three injected rides all ended on frame {INJECTED_END}, writes {tallies:?}");
    }
}
