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
//!    state. 【P78a 勘正】 the latch alone was not enough: the three injected
//!    rides of a seed still disagreed on how many page bytes they painted
//!    (`17,383/17,264/17,281` on seed 0). The missing carrier is `$52E5`, the
//!    fragment scan cursor, which the domain already models as
//!    [`DomainSnapshot::shrapnel_cursor`]; item 6 is the attribution.
//! 6. **and the second carrier is a slot order, not a stream.** With the latch
//!    pinned, [`the_fragment_cursor_rotates_the_burst_and_leaves_the_rng_alone`]
//!    pins `$52E5` too and shows *how* it works: the ride's first fragment burst
//!    lands on frame 394 and is the same set of fragments laid out exactly
//!    `cursor` slots further round the pool. The RNG latch stays equal on all
//!    493 frames, so the cursor never moves the stream; what it moves is which
//!    slot carries which fragment, and the legs that scan the pool in slot order
//!    turn that into different pixels from frame 396 on. Pinned on both bytes,
//!    all three rides of a seed paint the same tally and the same page frame for
//!    frame, and [`no_other_survivor_moves_the_restarted_page_residue`] shows no
//!    other surviving byte group changes the spread at all.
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
//! * That the two pinned bytes are all a boundary carries *in general*. P77x
//!   left the tally residue (`17,383/17,264/17,281` on seed 0) unattributed;
//!   P78a attributes it to `$52E5` and closes it on these two seeds. What that
//!   leaves unproven is the general case: the saboteur's walk record, the high
//!   score and the sound latch still differ across a pinned boundary, and what
//!   the witnesses show is that they move no pixels *given* an agreed cursor —
//!   a boundary whose pool is not empty at the restart starts its burst from a
//!   different place in the walk, and nothing here measures that.
//! * Two seeds, both with the seeded bomber wave: the phase table in
//!   `domain_page_long_sweep_tests` is what says which phases a stimulus reaches,
//!   and this file inherits that limit.

use crate::domain_ground_band_tests::page_of;
use crate::domain_opening_tests::domain_opening_seeded;
use crate::domain_tick_frame_tests::{boot_quiet_game, diff_fields, quiet_input, seed_bomber_wave};
use crate::domain_title_screen_tests::TextAxis;
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::{
    read_paddle_value, restart_late_entry, Bcd16, DomainSnapshot, Game, LateEntryInput,
    RestartInput, RestartOutcome, Screen, RESTART_LATE_ENTRY_X,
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
        game.tick(0, [false, false]);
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
    let mut text = TextAxis::new();
    for frame in 0..limit {
        let before = game.page().page().to_vec();
        game.tick(0, [false, false]);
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
            // The axis that goes live on this very frame: the machine ran `$400E`
            // inside it, and so did `Game::tick` (P86a).
            text.boundary(game, m, &format!("{tag} frame {frame} (the death frame)"));
            assert_eq!(frame, pin, "{tag}: the life ended on a different frame");
            return writes;
        }
        assert!(
            diffs.is_empty(),
            "{tag} frame {frame}: the state family opened: {diffs:?}"
        );
        text.boundary(game, m, &format!("{tag} frame {frame}"));
    }
    panic!("{tag}: the life never ended within {limit} frames");
}

/// Ride a life that is not expected to end: the same per-frame contract, with
/// `MAIN` required on every frame. Returns the domain's page writes.
fn ride_frames(m: &mut SemanticMachine, game: &mut Game, frames: u32, tag: &str) -> usize {
    let mut writes = 0usize;
    let mut text = TextAxis::new();
    for frame in 1..=frames {
        let before = game.page().page().to_vec();
        game.tick(0, [false, false]);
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
        text.boundary(game, m, &format!("{tag} frame {frame}"));
    }
    writes
}

/// Park at the key loop, press `Y`, **measure** the `$40DD` latch mid-restart-frame,
/// let the machine finish that frame, and answer with the same session's
/// `Game::restart_frame` fed by the values just measured (the strobe byte is the
/// one the key produces, `$D9`). Returns `(steps, x, a)` for the pinning test.
fn park_and_restart(m: &mut SemanticMachine, game: &mut Game, tag: &str) -> (u64, u8, u8) {
    let mut text = TextAxis::new();
    for park in 1..=PARKED_FRAMES {
        assert_eq!(m.run_frame(400_000), KEYLOOP, "{tag}: park {park}");
        assert_eq!(
            game.page().page(),
            page_of(m).as_slice(),
            "{tag}: the parked page drifted before the restart (park {park})"
        );
        // The printout the death frame made stands through the key loop, cell for
        // cell - on both sides.
        text.boundary(game, m, &format!("{tag}: park {park}"));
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
    // `init_game` prints nothing (P82a: the only `$6D8C` call site is `$402C`), so
    // the restart frame leaves the death frame's printout hanging on both sides.
    text.boundary(game, m, &format!("{tag}: the restart frame"));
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
    let mut text = TextAxis::new();
    for park in 1..=PARKED_FRAMES {
        assert_eq!(m.run_frame(400_000), KEYLOOP, "{tag}: park {park}");
        text.boundary(&game, m, &format!("{tag}: park {park}"));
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
    text.boundary(&game, m, &format!("{tag}: the restart frame"));
    m.poke(RNG_LO, RNG_INJECT as u8);
    m.poke(RNG_HI, (RNG_INJECT >> 8) as u8);
    let (mut snapshot, page) = game.into_parts();
    snapshot.rng_state = RNG_INJECT;
    assert_eq!(
        snapshot.rng_state,
        m.domain_snapshot().rng_state,
        "{tag}: the two sides disagree about what the latch bytes mean"
    );
    // Re-adopting drops the printout on purpose ([`Game::new`] starts pageless):
    // from here the axis is graded as "the board's text page must not move".
    let mut game = Game::new(snapshot, page);
    let mut writes = 0usize;
    for frame in 0..LIFE_LIMIT {
        let before = game.page().page().to_vec();
        game.tick(0, [false, false]);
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
            text.boundary(&game, m, &format!("{tag} frame {frame} (the death frame)"));
            return (game, writes);
        }
        assert!(diffs.is_empty(), "{tag} frame {frame}: {diffs:?}");
        text.boundary(&game, m, &format!("{tag} frame {frame}"));
    }
    panic!("{tag}: the injected ride never ended within {LIFE_LIMIT} frames");
}

/// **The length and end state of a restarted ride are a function of the RNG
/// latch it starts with** (its *picture* needs one more byte: see the
/// correction at the foot of this comment).
/// Without injection the four restarted rides of these two seeds run
/// `850/850/1335/843` and `1359/1003/1496/1016`. Overwrite the latch with the
/// same value at three consecutive restart boundaries of each seed and all six
/// injected rides end on frame `493`, ~2,500 boundaries per seed, with the whole
/// page and every field agreeing on every frame. So the divergence the rides
/// show is carried by state the restart does not clear, not by history the model
/// has to remember — the domain reproduces an injected history exactly.
///
/// The page-write tallies of the injected rides still differ a little
/// (`17,383/17,264/17,281` on seed 0) while length and end state match, so this
/// witness as it stands bounds the ride, not its picture.
///
/// 【P78a 勘正】 the residue this note left open is owned by none of the three
/// survivors it names. It is `$52E5`, the fragment scan cursor — a byte the
/// domain already carries — and pinning it beside the latch makes all three
/// rides of a seed paint the same number of page bytes *and the same page on
/// every frame*, walk record, high score and sound pair notwithstanding. See
/// [`the_fragment_cursor_rotates_the_burst_and_leaves_the_rng_alone`].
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

/// `$52E5`: the **fragment scan cursor** — the byte `update_shrapnel` (`$52EE`)
/// walks the pool with and `add_shrapnel` (`$510E`) starts its search for a free
/// slot from. In the domain it is [`DomainSnapshot::shrapnel_cursor`].
const FRAG_CURSOR: u16 = 0x52e5;
/// What the cursor pinned to zero costs: every such ride paints exactly this
/// many page bytes, on either seed, from whichever history it arrived.
const PINNED_TALLY: usize = 17_264;
/// P77x's un-pinned tallies, now kept as numbers instead of prose: the residue
/// this file closes, per seed.
const RESIDUE_TALLIES: [[usize; 3]; 2] = [[17_383, 17_264, 17_281], [17_242, 17_166, 17_206]];
/// The page trace each cursor value buys: `(cursor, page writes)`. Three of
/// these numbers are exactly the un-pinned tallies above, which is what makes
/// this an attribution rather than a coincidence — the residue of a ride that
/// arrived with cursor `$04` is what a ride *started* with `$04` costs.
const CURSOR_TALLY_TABLE: [(u8, usize); 6] = [
    (0, 17_264),
    (1, 17_206),
    (2, 17_183),
    (4, 17_281),
    (7, 17_242),
    (11, 17_166),
];

/// The surviving bytes that differ at a pinned restart boundary and own nothing,
/// as P78a measured them: the leftover block whose addresses differ on seed 0
/// (64 bytes) and seed 2 (67 bytes) once the latch and `$52E5` are pinned.
/// Everything here is a leftover the machine overwrites before it reads it again
/// (the `$45A1` per-column para-occupancy cache `try_drop_para` rebuilds on
/// entry, the `$0083` fragment-column scratch, `$42BB` the copy-protection
/// frame counter, the `$52E1`/`$52E3` shrapnel scratch), a coordinate tail
/// behind an already-dead record (the para leftovers, the fragment records), or
/// the sound pair. `$6CD7` is deliberately *not* in the sound group: the machine
/// republishes it from the bomb records every frame at `$69D6`, so it is a
/// per-frame derived count rather than something the boundary hands over.
fn survivor_group(name: &str) -> Vec<u16> {
    fn block(range: std::ops::RangeInclusive<u16>) -> Vec<u16> {
        range.collect()
    }
    match name {
        // Live-para records: `para_status $436D` through the fifth slot's `para_ypos`.
        "paras" => block(0x436d..=0x4385),
        // The fragment pool itself: the records and their `old_*` mirrors.
        "shrapnel" => [block(0x5850..=0x58a4), block(0x58b2..=0x5906)].concat(),
        // The sound pair `$6CD5:$6CD6`.
        "sound" => block(0x6cd5..=0x6cd6),
        "scratch" => [
            block(0x0083..=0x0083),
            block(0x42bb..=0x42bb),
            block(0x45a1..=0x45dc),
            block(0x52e1..=0x52e3),
        ]
        .concat(),
        unknown => panic!("unknown survivor group {unknown}"),
    }
}

/// What a pinned restart boundary is asked to hold in common, beyond the RNG
/// latch that every injected ride pins anyway.
#[derive(Clone, Copy)]
enum Extra<'a> {
    /// Latch only — P77x's experiment, the one that leaves the residue open.
    None,
    /// The fragment scan cursor `$52E5`, which the domain models as
    /// [`DomainSnapshot::shrapnel_cursor`].
    Cursor(u8),
    /// Kill a whole surviving byte group at the boundary: zero it on the board
    /// and re-read the same fields into the domain from the board, so the
    /// boundary still agrees field for field and the experiment changes the
    /// survivor rather than opening a diff.
    ZeroGroup(&'a str),
}

impl Extra<'_> {
    /// The board pokes this asks for.
    fn pokes(self) -> Vec<(u16, u8)> {
        match self {
            Extra::None => Vec::new(),
            Extra::Cursor(cursor) => vec![(FRAG_CURSOR, cursor)],
            Extra::ZeroGroup(group) => survivor_group(group)
                .into_iter()
                .map(|address| (address, 0))
                .collect(),
        }
    }

    /// The same instruction for the domain's copy of the boundary, read back
    /// from the board *after* [`Extra::pokes`] ran, so a partial group poke
    /// mirrors exactly. An address the domain does not model has nothing to
    /// mirror — and the boundary assert that follows then proves the group is
    /// unmodelled rather than assuming it.
    fn mirror_into(self, snapshot: &mut DomainSnapshot, fresh: &DomainSnapshot) {
        match self {
            Extra::None => {}
            Extra::Cursor(cursor) => snapshot.shrapnel_cursor = cursor,
            Extra::ZeroGroup(group) => match group {
                "paras" => snapshot.paras = fresh.paras,
                "shrapnel" => snapshot.shrapnel = fresh.shrapnel,
                "sound" => snapshot.sound_pair = fresh.sound_pair,
                "scratch" => {}
                unknown => panic!("unknown survivor group {unknown}"),
            },
        }
    }
}

/// Boot, seed, and ride the first life to its own end: the shared front of every
/// restart-boundary experiment in this file.
fn restart_session(seed: u32, pins: &[u32; 5]) -> (SemanticMachine, Game) {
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
    (m, game)
}

/// What one frame's page should be compared against while riding an injected
/// ride: nothing, a trace being written, or a trace being checked.
enum Trace<'a> {
    /// Compare nothing (the P77x behaviour).
    Off,
    /// Append every frame's page, for a later ride to be compared against.
    Record(&'a mut Vec<Vec<u8>>),
    /// Require every frame's page to equal the recorded ride's.
    Compare(&'a [Vec<u8>]),
}

/// Park, press, restart, pin `$42E5:$42E4` on both sides **plus** whatever
/// `extra` pins, then ride to the end with the usual per-frame contract.
///
/// Re-seating with `into_parts`/`Game::new` is deliberate (see
/// [`ride_injected`]): it is how a latch the board was poked to reaches the
/// domain, and the assert after re-seating is what proves the poke landed on the
/// field the domain thinks it did — a pinned `$52E5` that the domain mapped
/// anywhere else would open the field diff on that very frame.
fn ride_injected_pinned(
    m: &mut SemanticMachine,
    game: &mut Game,
    tag: &str,
    extra: Extra<'_>,
    mut trace: Trace<'_>,
) -> usize {
    let mut text = TextAxis::new();
    for park in 1..=PARKED_FRAMES {
        assert_eq!(m.run_frame(400_000), KEYLOOP, "{tag}: park {park}");
        text.boundary(game, m, &format!("{tag}: park {park}"));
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
    text.boundary(game, m, &format!("{tag}: the restart frame"));
    m.poke(RNG_LO, RNG_INJECT as u8);
    m.poke(RNG_HI, (RNG_INJECT >> 8) as u8);
    for (address, value) in extra.pokes() {
        m.poke(address, value);
    }
    let placeholder = Game::new(DomainSnapshot::default(), Screen::default());
    let (mut snapshot, page) = std::mem::replace(game, placeholder).into_parts();
    snapshot.rng_state = RNG_INJECT;
    extra.mirror_into(&mut snapshot, &m.domain_snapshot());
    *game = Game::new(snapshot, page);
    let pinned_diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
    assert!(
        pinned_diffs.is_empty(),
        "{tag}: the pinned boundary disagrees field for field: {pinned_diffs:?}"
    );

    let mut writes = 0usize;
    for frame in 0..LIFE_LIMIT {
        let before = game.page().page().to_vec();
        game.tick(0, [false, false]);
        writes += before
            .iter()
            .zip(game.page().page().iter())
            .filter(|(was, now)| *was != *now)
            .count();
        let pc = m.run_frame(400_000);
        let page = page_of(m);
        assert_eq!(
            game.page().page(),
            page.as_slice(),
            "{tag} frame {frame}: the injected ride left the machine's page"
        );
        match &mut trace {
            Trace::Off => {}
            Trace::Record(rows) => rows.push(page.clone()),
            Trace::Compare(rows) => assert_eq!(
                page.as_slice(),
                rows[frame as usize].as_slice(),
                "{tag} frame {frame}: a different history drew a different page"
            ),
        }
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
            text.boundary(game, m, &format!("{tag} frame {frame} (the death frame)"));
            return writes;
        }
        assert!(diffs.is_empty(), "{tag} frame {frame}: {diffs:?}");
        text.boundary(game, m, &format!("{tag} frame {frame}"));
    }
    panic!("{tag}: the injected ride never ended within {LIFE_LIMIT} frames");
}

/// Ride three injected rides from three consecutive restart boundaries, each
/// from the same boot and the same first life. Returns the three page tallies.
fn three_injected_rides(
    seed: u32,
    pins: &[u32; 5],
    extra: Extra<'_>,
    cross_check: bool,
) -> Vec<usize> {
    let (mut m, mut game) = restart_session(seed, pins);
    let mut recorded: Vec<Vec<u8>> = Vec::new();
    let mut tallies = Vec::new();
    for nth in 2..=4usize {
        let tag = format!("seed {seed} boundary {nth}");
        let writes = if !cross_check {
            ride_injected_pinned(&mut m, &mut game, &tag, extra, Trace::Off)
        } else if nth == 2 {
            ride_injected_pinned(&mut m, &mut game, &tag, extra, Trace::Record(&mut recorded))
        } else {
            ride_injected_pinned(&mut m, &mut game, &tag, extra, Trace::Compare(&recorded))
        };
        assert!(
            writes >= 2_000,
            "{tag}: only {writes} page writes — the comparison would be vacuous"
        );
        tallies.push(writes);
    }
    tallies
}

/// **The residue is one byte: `$52E5`, the fragment scan cursor — and the domain
/// already carries it.**
///
/// P77x left this open: with the RNG latch pinned, the three injected rides of a
/// seed still painted different numbers of page bytes
/// (`17,383/17,264/17,281` on seed 0) while ending on the same frame with the
/// same final state. This witness pins one more byte and the difference is gone:
///
/// * un-pinned, the tallies are P77x's numbers, and the spread is nonzero;
/// * with `$52E5` pinned to zero as well, **both** seeds' three rides each paint
///   exactly [`PINNED_TALLY`] bytes, and the three page traces are equal
///   **frame by frame**, not just in tally — a ride that arrived with a
///   different board, a different sound latch and a different scratch tail draws
///   the same picture as its siblings once the scan cursor agrees.
///
/// So a restarted ride is a function of two bytes at the boundary — the RNG
/// latch `$42E5:$42E4` and the fragment cursor `$52E5` — both of which the domain
/// models (`rng_state`, [`DomainSnapshot::shrapnel_cursor`]). Nothing had to be
/// added to close the residue: it was never an unmodelled carrier, it was a
/// carried byte nobody had thought to pin.
#[test]
fn the_fragment_cursor_alone_carries_the_restarted_page_residue() {
    for (index, (seed, pins)) in FIVE_RIDES.into_iter().enumerate() {
        let unpinned = three_injected_rides(seed, &pins, Extra::None, false);
        assert_eq!(
            unpinned, RESIDUE_TALLIES[index],
            "seed {seed}: P77x's residue should still reproduce, or this witness is chasing nothing"
        );
        let spread = unpinned.iter().max().unwrap_or(&0) - unpinned.iter().min().unwrap_or(&0);
        assert!(
            spread > 0,
            "seed {seed}: the residue this witness attributes is gone ({unpinned:?})"
        );

        let pinned = three_injected_rides(seed, &pins, Extra::Cursor(0), true);
        assert_eq!(
            pinned,
            [PINNED_TALLY; 3],
            "seed {seed}: with the scan cursor pinned the three rides should paint the same picture"
        );
    }
}

/// **`tally = f(cursor)`, measured rather than asserted from one value.**
///
/// Each row of [`CURSOR_TALLY_TABLE`] is an injected ride started at the same
/// boundary with `$52E5` pinned to that cursor: the ride still ends on frame
/// [`INJECTED_END`], and its page tally is the table's number. Three of those
/// numbers are the un-pinned rides' own tallies, so the cursor does not merely
/// perturb the residue — it *is* the residue's coordinate. (`$28` and `$FF` both
/// land on a ride costing 17,226 bytes, so the byte is consumed through the
/// pool's own wrap rather than as an index; that is a registered observation,
/// not a claim about which instruction does it.)
#[test]
fn the_restarted_page_trace_is_a_function_of_the_fragment_cursor() {
    for (cursor, expected) in CURSOR_TALLY_TABLE {
        let (seed, pins) = FIVE_RIDES[0];
        let tallies = three_injected_rides(seed, &pins, Extra::Cursor(cursor), false);
        assert_eq!(
            tallies, [expected; 3],
            "cursor {cursor:#04x}: the ride's page tally should depend on the cursor alone"
        );
    }
}

/// **Exclusivity: nothing else that survives the restart moves the residue.**
///
/// Each group below differs at all three pinned boundaries (P78a measured 64
/// differing bytes on seed 0 and 67 on seed 2, and these are all of them but the
/// cursor). Zeroing a whole group at every boundary leaves the spread exactly
/// where P77x found it, so the residue does not live in the live-para leftovers,
/// the fragment records themselves, the sound pair, or the scratch/counter/
/// occupancy block.
#[test]
fn no_other_survivor_moves_the_restarted_page_residue() {
    let (seed, pins) = FIVE_RIDES[0];
    for group in ["paras", "shrapnel", "sound", "scratch"] {
        let bytes = survivor_group(group);
        assert!(
            bytes.len() >= 2,
            "group {group}: killed only {} bytes, so this would prove nothing",
            bytes.len()
        );
        let tallies = three_injected_rides(seed, &pins, Extra::ZeroGroup(group), false);
        let spread = tallies.iter().max().unwrap_or(&0) - tallies.iter().min().unwrap_or(&0);
        assert_eq!(
            spread,
            RESIDUE_TALLIES[0][0] - RESIDUE_TALLIES[0][1],
            "group {group}: zeroing this group should leave the residue exactly as P77x left it ({tallies:?})"
        );
    }
}

/// What the ride's RNG latch reads on its last frame — on every cursor this
/// file tries, which is the point: the cursor does not move the stream.
const LATCH_AT_INJECTED_END: u16 = 0xc48d;
/// The frame the ride's first fragment burst lands on after the pinned restart,
/// the frame the burst's fragment *set* first stops being shared, and the frame
/// the page first shows it. Frames counted from the restart frame's successor,
/// as every other frame number in this file is.
const FIRST_BURST_FRAME: usize = 394;
const FIRST_FRAGMENT_SET_SPLIT: usize = 395;
const FIRST_PAGE_SPLIT_FRAME: usize = 396;

/// One cursor's ride from the pinned boundary: per frame the RNG latch, the sum
/// of the page's bytes (cheap per-frame page identity), and the live fragment
/// records in slot order; plus the ride's page-write tally.
struct CursorRide {
    latches: Vec<u16>,
    page_sums: Vec<u32>,
    slots: Vec<Vec<(u8, u8, u8, u8)>>,
    writes: usize,
}

/// Ride the pinned boundary with `$52E5` pinned to `cursor` and record what the
/// ride did. Both sides of the board are pinned, and the field diff is checked
/// every frame, so this reads one ride, not two.
fn ride_signature(pins: &[u32; 5], cursor: u8) -> CursorRide {
    let (mut m, mut game) = pinned_boundary(FIVE_RIDES[0].0, pins, cursor);
    let mut ride = CursorRide {
        latches: Vec::new(),
        page_sums: Vec::new(),
        slots: Vec::new(),
        writes: 0,
    };
    for frame in 0..LIFE_LIMIT {
        let before = game.page().page().to_vec();
        game.tick(0, [false, false]);
        ride.writes += before
            .iter()
            .zip(game.page().page().iter())
            .filter(|(was, now)| *was != *now)
            .count();
        let pc = m.run_frame(400_000);
        let snap = game.snapshot();
        ride.latches.push(snap.rng_state);
        ride.page_sums.push(
            game.page()
                .page()
                .iter()
                .fold(0u32, |acc, byte| acc.wrapping_add(u32::from(*byte))),
        );
        ride.slots.push(
            snap.shrapnel
                .iter()
                .filter(|slot| slot.is_active())
                .map(|slot| (slot.status, slot.x_column, slot.y, slot.color))
                .collect(),
        );
        let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
        if pc != MAIN {
            assert_eq!(
                diffs,
                vec!["restart_pending: domain=true machine=false".to_string()],
                "cursor {cursor:#04x} frame {frame}: the leaving frame opened more than the restart latch"
            );
            return ride;
        }
        assert!(
            diffs.is_empty(),
            "cursor {cursor:#04x} frame {frame}: {diffs:?}"
        );
    }
    panic!("cursor {cursor:#04x}: the pinned ride never ended within {LIFE_LIMIT} frames");
}

/// If `other` is `base` walked forward `d` slots — the same fragments, each one
/// slot further along — return `d`.
fn rotation_of(base: &[(u8, u8, u8, u8)], other: &[(u8, u8, u8, u8)]) -> Option<usize> {
    (base.len() == other.len()).then(|| {
        (0..base.len()).find(|shift| {
            let len = base.len();
            (0..len).all(|index| other[index] == base[(index + len - shift) % len])
        })
    })?
}

/// **The cursor is the fragment pool's placement phase, not an RNG dial.**
///
/// This is the mechanism behind
/// [`the_fragment_cursor_alone_carries_the_restarted_page_residue`], measured
/// rather than assumed — and the measurement killed the assumption that came
/// first. `add_shrapnel` (`$510E`) starts looking for a free slot at the cursor
/// and walks forward, so the cursor decides **which slot each burst fragment
/// lands in**. What it does *not* do is change how much RNG the ride spends:
///
/// * the first burst of the pinned ride lands on frame [`FIRST_BURST_FRAME`],
///   and before it the two rides hold the pool slot for slot;
/// * on that frame the burst is the same set of fragments, laid out exactly as
///   many slots further round the pool as the cursor reads: every row of
///   [`CURSOR_TALLY_TABLE`] rotates it by its own value — `$01` by one, `$02` by
///   two, `$04` by four, `$07` by seven, and `$0B` by eleven (which is three
///   short of a full lap of the fourteen slots);
/// * the rotation costs the ride nothing at first, because a rotation preserves
///   the *set* of live fragments and therefore the pixels: the page stays
///   identical until frame [`FIRST_PAGE_SPLIT_FRAME`], two frames after the
///   fragment set itself splits on frame [`FIRST_FRAGMENT_SET_SPLIT`] when the
///   legs that walk the pool in slot order start retiring and scoring different
///   fragments;
/// * and the RNG latch is **equal on every one of the 493 frames** and ends on
///   [`LATCH_AT_INJECTED_END`] for every cursor. `update_shrapnel` steps the
///   latch the same number of times regardless of where the fragments sit, so
///   the residue is not an RNG phase difference.
///
/// So the residue of P77x is an **ordering** effect, not a stream effect: two
/// restarted rides that agree on the latch and on every fragment differ only in
/// which slot carries which, and the frame legs that scan the pool in slot
/// order turn that into different pixels from frame 396 on. The page tallies of
/// [`CURSOR_TALLY_TABLE`] are the bill for those last ~100 frames.
///
/// What this does **not** prove: that the rotation offset is always the raw
/// cursor difference (a boundary arriving with a partly full pool starts its
/// burst from a different place in the walk, and `$28`/`$FF` already showed the
/// byte is consumed through the pool's own wrap); which slot-order leg — the
/// `$5460` screen gate, the ordered para/flier tests, or the retirement and
/// fizzle — is the first to act on the rotated layout; and any of this on a
/// seed other than [`SEEDS`]`[0]`, where one burst is all this ride contains.
#[test]
fn the_fragment_cursor_rotates_the_burst_and_leaves_the_rng_alone() {
    let (seed, pins) = FIVE_RIDES[0];
    let base = ride_signature(&pins, 0);
    assert_eq!(
        base.writes, PINNED_TALLY,
        "the cursor-$00 ride recorded here should be the same ride the tally witness measured"
    );
    assert_eq!(
        base.latches.len(),
        usize::try_from(INJECTED_END).unwrap() + 1,
        "seed {seed}: the pinned ride should end on frame {INJECTED_END}"
    );
    assert!(
        base.slots[..FIRST_BURST_FRAME].iter().all(Vec::is_empty),
        "the pool should stay empty until the burst on frame {FIRST_BURST_FRAME}"
    );
    for (cursor, tally) in CURSOR_TALLY_TABLE {
        let ride = ride_signature(&pins, cursor);
        assert_eq!(
            ride.writes, tally,
            "cursor {cursor:#04x}: the ride recorded here should match the tally table"
        );
        assert_eq!(
            ride.latches, base.latches,
            "cursor {cursor:#04x}: the cursor should not move the RNG stream on any frame"
        );
        assert_eq!(
            ride.latches[usize::try_from(INJECTED_END).unwrap()],
            LATCH_AT_INJECTED_END,
            "cursor {cursor:#04x}: the ride's last latch"
        );
        if cursor == 0 {
            continue;
        }
        assert_eq!(
            base.slots[..FIRST_BURST_FRAME],
            ride.slots[..FIRST_BURST_FRAME],
            "cursor {cursor:#04x}: the pool should be identical until the first burst"
        );
        assert_eq!(
            rotation_of(&base.slots[FIRST_BURST_FRAME], &ride.slots[FIRST_BURST_FRAME]),
            Some(usize::from(cursor)),
            "cursor {cursor:#04x}: the burst should be the same fragments, {cursor} slots further round"
        );
        assert_eq!(
            base.page_sums[..FIRST_PAGE_SPLIT_FRAME], ride.page_sums[..FIRST_PAGE_SPLIT_FRAME],
            "cursor {cursor:#04x}: a rotated pool paints the same pixels, so the page should stay shared until frame {FIRST_PAGE_SPLIT_FRAME}"
        );
        assert_ne!(
            base.page_sums[FIRST_PAGE_SPLIT_FRAME], ride.page_sums[FIRST_PAGE_SPLIT_FRAME],
            "cursor {cursor:#04x}: the page should split on the frame the witness names"
        );
        assert_ne!(
            base.slots[FIRST_FRAGMENT_SET_SPLIT], ride.slots[FIRST_FRAGMENT_SET_SPLIT],
            "cursor {cursor:#04x}: the fragment set itself should split one frame before the page"
        );
    }
}

/// Park, press, restart, pin the latch **and** `$52E5 = cursor` on both sides,
/// and hand back the session sitting on the restart boundary.
fn pinned_boundary(seed: u32, pins: &[u32; 5], cursor: u8) -> (SemanticMachine, Game) {
    let (mut m, mut game) = restart_session(seed, pins);
    for park in 1..=PARKED_FRAMES {
        assert_eq!(m.run_frame(400_000), KEYLOOP, "park {park}");
    }
    m.key_down(b'Y');
    m.run_until(|pc| pc == LATE_ENTRY, 200_000)
        .expect("the restart path never reached the late-entry header");
    let latch = LateEntryInput {
        x: m.cpu.x,
        a: m.cpu.a,
    };
    let pc = m.run_frame(400_000);
    m.key_up();
    assert_eq!(pc, RESTART_ENTRY);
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
    m.poke(FRAG_CURSOR, cursor);
    let placeholder = Game::new(DomainSnapshot::default(), Screen::default());
    let (mut snapshot, page) = std::mem::replace(&mut game, placeholder).into_parts();
    snapshot.rng_state = RNG_INJECT;
    snapshot.shrapnel_cursor = cursor;
    let game = Game::new(snapshot, page);
    (m, game)
}

/// ★【P134a】Restarting a game **without a 6502 standing next to it**.
///
/// Until this batch every caller of a restart had to arrive holding the X and A registers
/// of a live CPU: the harness stopped the board mid-restart at `$40DD`, read the two
/// registers, and handed them over — that measured pair is [`LATE_ENTRY_X`]/[`LATE_ENTRY_A`],
/// and it is what every ride in this file has been fed. A model you cannot restart without
/// wiring an emulator to it is not yet a game, so this batch asks the smaller question the
/// 去模拟器 end state turns on: **can the session produce that pair from its own state?**
///
/// There is no board in this test. Two identical machine-free sessions — `domain_opening_seeded`
/// plus [`Game::warm_init`], the same pair 【P132a】 rode without a board — are walked to a death
/// with the phase seam, and each is then restarted with the *same* device bytes:
///
/// * the **derived** session gets [`Game::restart_after_death`], which asks
///   [`crate::restart::restart_late_entry`] what the reload tail left in X and A;
/// * the **handed** session gets [`Game::restart_frame`] with the measured latch, i.e. the
///   behaviour this file has pinned for fifty-odd batches.
///
/// Both halves of the derivation are pinned against the session's own bytes rather than
/// assumed: [`RESTART_LATE_ENTRY_X`] is exactly one below the difficulty the restart leaves
/// (the header's first instruction is `INX`), and the A the restart stores as the new wave's
/// first drop budget is 【P131a】's arming byte — `read_paddle_value(0)`, the last reading of the
/// `$4094-$40A9` calibration pair, which the restart keeps in the snapshot.
///
/// What this does **not** prove: that the derivation matches a *board* — that is
/// [`crate::domain_survival_bot_tests::cross_the_boundary`], which now cross-checks the derived
/// pair against the machine's own registers on every death of every band; and a paddle that is
/// not resting, where the A half stops being `read_paddle_value(0)` by construction of the
/// calibration pair.
#[test]
fn a_restart_needs_no_cpu_registers() {
    let mut derived = domain_opening_seeded(Bcd16::new(0x34, 0x12), 0x8ACE);
    let mut handed = domain_opening_seeded(Bcd16::new(0x34, 0x12), 0x8ACE);
    derived.warm_init();
    handed.warm_init();
    assert_eq!(
        diff_fields(derived.snapshot(), handed.snapshot()),
        Vec::<String>::new(),
        "two machine-free openings on one seed must be identical before the restart, or the \
         comparison below proves nothing"
    );

    // Walk to a death with no board: the phase seam 【P132a】 used, nothing else. Both
    // sessions keep their own drop budget, so this is that batch's *control* shape, which
    // died on frame 【RELEASE_WINDOW_TICKS】 — the same world, reached here twice.
    let mut ticks = 0u32;
    while ticks < DEATH_TICK_CAP {
        if derived.snapshot().restart_pending {
            break;
        }
        derived.park_bomber_phase(1);
        handed.park_bomber_phase(1);
        derived.tick(0, [false, false]);
        handed.tick(0, [false, false]);
        ticks += 1;
    }
    assert!(
        derived.snapshot().restart_pending,
        "no death inside {DEATH_TICK_CAP} machine-free ticks — the ride changed shape, so the \
         restart below is not the one this witness was written against"
    );
    assert_eq!(
        ticks, DEATH_TICK_8ACE,
        "the machine-free session died on tick {ticks} instead of {DEATH_TICK_8ACE} — the death \
         this witness restarts is no longer 【P132a】's control death, and the pins after it \
         describe a different world"
    );
    assert!(
        handed.snapshot().restart_pending,
        "the two machine-free sessions diverged before either died"
    );

    // The key loop runs no frame body: a press the loop refuses must leave the session
    // exactly where it was, page included, even through the new entry point.
    let page_before = derived.page().page().to_vec();
    let snapshot_before = derived.snapshot().clone();
    assert_eq!(
        derived.restart_after_death(
            RestartInput {
                keyboard: 0x00,
                paddle_counts: [0, 0],
            },
            quiet_input(),
        ),
        RestartOutcome::StillWaiting,
        "a pass with no strobed key must sit in the key loop"
    );
    assert_eq!(
        derived.snapshot(),
        &snapshot_before,
        "a refused restart ran something after the key loop"
    );
    assert_eq!(
        derived.page().page(),
        page_before.as_slice(),
        "a refused restart wrote to a page the machine leaves alone"
    );

    let derived_outcome = derived.restart_after_death(
        RestartInput {
            keyboard: STEER_KEY,
            paddle_counts: [0, 0],
        },
        quiet_input(),
    );
    let handed_outcome = handed.restart_frame(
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
    assert_eq!(
        (derived_outcome, handed_outcome),
        (RestartOutcome::Restarted, RestartOutcome::Restarted),
        "one of the two restart paths stopped restarting: derived {derived_outcome:?}, handed \
         {handed_outcome:?}"
    );

    // ★The two halves of the derivation, read off the restarted session.
    assert_eq!(
        restart_late_entry(derived.snapshot()),
        LateEntryInput {
            x: RESTART_LATE_ENTRY_X,
            a: read_paddle_value(0),
        },
        "the session's own state no longer yields the measured latch — X should be \
         {RESTART_LATE_ENTRY_X:#04X} and A should be the resting paddle reading \
         {:#04X}",
        read_paddle_value(0)
    );
    assert_eq!(
        RESTART_LATE_ENTRY_X.wrapping_add(1),
        derived.snapshot().difficulty,
        "X is supposed to be one below the difficulty the late entry stores (the header opens \
         with INX): the constant says {}, the session read {}",
        RESTART_LATE_ENTRY_X.wrapping_add(1),
        derived.snapshot().difficulty
    );
    assert_eq!(
        derived.snapshot().bomb_drop_counter,
        read_paddle_value(0),
        "the restart's `$40E1` store is what arms a new wave's first drop budget (【P131a】: 52 \
         on 18 of 18 crossings); the derived path left {:#04X} instead of {:#04X}",
        derived.snapshot().bomb_drop_counter,
        read_paddle_value(0)
    );

    // ★Derived vs handed: one and the same session, on the restart frame and for the
    // whole ride after it.
    let diffs = diff_fields(derived.snapshot(), handed.snapshot());
    assert!(
        diffs.is_empty(),
        "deriving the latch opened the state against the measured latch: {diffs:?}"
    );
    assert_eq!(
        derived.page().page(),
        handed.page().page(),
        "the derived restart painted a page the measured restart did not"
    );
    let mut frames = 0u32;
    while frames < POST_RESTART_QUIET_FRAMES {
        if derived.snapshot().restart_pending || handed.snapshot().restart_pending {
            break;
        }
        derived.tick(0, [false, false]);
        handed.tick(0, [false, false]);
        frames += 1;
        let diffs = diff_fields(derived.snapshot(), handed.snapshot());
        assert!(
            diffs.is_empty(),
            "frame {frames} after the restart the two paths split: {diffs:?}"
        );
        assert_eq!(
            derived.page().page(),
            handed.page().page(),
            "frame {frames} after the restart the two paths painted different pages"
        );
    }
    assert_eq!(
        frames, POST_RESTART_QUIET_FRAMES,
        "the restarted machine-free ride died after {frames} frames instead of riding \
         {POST_RESTART_QUIET_FRAMES} — shorten the pin, or say why the ride got shorter"
    );
}

/// How long to walk the machine-free session looking for its death.
const DEATH_TICK_CAP: u32 = 600;

/// The tick 【P132a】's control session — same seed, same seam, budget left alone — died on.
const DEATH_TICK_8ACE: u32 = 284;

/// Frames ridden after the restart before the witness stops comparing.
const POST_RESTART_QUIET_FRAMES: u32 = 300;
