//! P77z: the opening boundary, authored by the domain instead of handed in by
//! a booted emulator.
//!
//! Every ride in this suite so far began from a machine the test had already
//! booted: [`crate::domain_tick_frame_tests::boot_quiet_game`] parks the CPU in
//! the main loop, the test reads that state back, and the domain is *handed* it
//! through [`Game::new`]. That proves the domain carries a game correctly, but
//! it leaves the first boundary of a game outside the model — a front end that
//! wants to open a game without an Apple II in the room has nowhere to start.
//!
//! This module closes that gap by measuring what boot actually contributes:
//!
//! 1. [`the_domain_attracts_where_the_booted_machine_sits`] — the boundary the
//!    CPU rests at (`$4044`, the key loop) is `DomainSnapshot::default()` plus
//!    the restored high score, field for field, and its HIRES page has no lit
//!    byte on either side. So the domain's empty state is not a placeholder
//!    standing in for boot; it *is* the attract state, and the one value boot
//!    hands over is the battery-backed high score (`$42E6/$42E7`).
//! 2. [`the_cold_open_and_the_restart_are_the_same_transition`] — the frame that
//!    leaves the key loop for a first game is the frame that leaves a destroyed
//!    gun, so [`Game::opening`] and [`Game::restart_frame`] are one transition.
//!    The page the domain writes for it matches the machine byte for byte
//!    (228 lit bytes), including the RNG latch, which the domain reaches by
//!    running its own rules — nothing pokes it.
//! 3. [`a_ride_from_the_domains_own_opening_holds_the_page`] — steered and fired
//!    through the device ports from that self-authored first boundary, 600
//!    frames hold the whole 8 KiB page and every field.
//!
//! 4. 【P89a】[`the_board_free_script_rides_the_board_to_its_first_death`] takes the
//!    script `sabotage-domain`'s board-free ride plays (P87a) and rides it on the
//!    board: 1,107 boundaries of HIRES page + text page + every field, through the
//!    death, the key loop and the restart into life two. It pins the death frame
//!    (1046), the `$40DD` latch `(46, $FF, $34)` that ride hard-codes, and - frame by
//!    frame - that the board's device ports hand over the very keyboard-latch byte
//!    that ride feeds itself. So the board-free ride is not a replay of a machine
//!    nobody booted.
//!
//! What this module does **not** prove: a life opened this way does not end on its
//! own inside 600 frames — with no board injected nothing destroys the gun, so the
//! end-of-life exit stays [`crate::domain_device_ride_tests`] ground (which injects
//! a bomber wave to get one).
//!
//! 【P82a】the first item of this list used to read "the attract *screen* is not
//! modelled … the text page (`$0400-$07FF`), where the score board lives, is not in
//! the domain at all". That is no longer true: `sabotage-domain` carries the text
//! page (`text.rs`), `$6D8C`'s script (`title.rs`) and prints it from
//! [`Game::attract`], and `domain_title_screen_tests` compares all 960 displayed
//! cells — plus `$78`/`$7E` — against the machine at this same boundary, with the
//! fused layer both on and off. What stays as it was: at this boundary the machine
//! has lit nothing on HIRES, so darkness is all there is to agree on there.

use crate::domain_device_ride_tests::scripted_key;
use crate::domain_ground_band_tests::page_of;
use crate::domain_tick_frame_tests::tick_on_record;
use crate::domain_tick_frame_tests::{diff_fields, quiet_input, seed_bomber_wave};
use crate::domain_title_screen_tests::TextAxis;
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::{
    paddle_count_for_position, read_paddle_value, restart_late_entry, Bcd16, DomainSnapshot, Game,
    GunInput, LateEntryInput, RestartInput, RestartOutcome, Screen, RELOAD_TAIL_BODY_PADDLE,
};

/// The steer key the key loop accepts: `$D9` ("Y").
const STEER_KEY: u8 = 0xd9;
/// ★【P182a】The **code** under that byte — what the latch keeps answering after the key
/// loop spent the strobe at `$404B`. Both constructors below **press** this instead of
/// handing a reading over, so the session's latch rests on the same byte the board's does
/// (and a ride that starts here can compare the two latches from its very first frame).
const STEER_CODE: u8 = STEER_KEY & sabotage_domain::KEY_CODE_BITS;

/// The register values the late-entry header (`$40DD`) is entered with on the
/// frame that leaves the key loop: `X` after the reload tail's walk, `A` from
/// the last paddle reading. Fixed by the code path, not by the score or the
/// seed — pin 2 checks them by failing the whole page if they are wrong.
///
/// ★【P136a】this stopped being an **input** and became the **pin**. Both constructors below
/// derive the pair the way a restart does ([`Game::opening_from_press_by_hand`] /
/// [`Game::restart_from_press_by_hand`], ★【P182a】the hand doors) and then assert the byte that reached the drop budget
/// (`$42DB`) is `LATE_AT_OPENING.a`, so "the value has not drifted" and "the model computes
/// it" remain two separate claims — and the board-compared openings in this file are
/// themselves witnesses for the derivation, because a wrong derivation now moves their page.
const LATE_AT_OPENING: LateEntryInput = LateEntryInput { x: 0xff, a: 0x34 };

/// The one boundary a booted machine offers before a game exists: `boot_to_title`
/// parks the CPU in the key loop with the paddles parked and no buttons held.
pub(crate) fn booted_machine(high_score: u32) -> SemanticMachine {
    let mut m = SemanticMachine::new();
    assert_eq!(
        m.boot_to_title(Some(high_score)),
        KEYLOOP,
        "boot should hand us the key-loop boundary"
    );
    m.set_paddle(0, 0.0);
    m.set_paddle(1, 0.0);
    m.button_down(0, false);
    m.button_down(1, false);
    m
}

/// The domain's own opening frame, for the same steer key and parked paddles.
pub(crate) fn domain_opening(high_score: Bcd16) -> Game {
    // ★【P182a】the **hand** door: press the steer code once and let the session's own
    // latch answer both the `$4044` key loop and the opening frame's body. The byte door
    // this replaces handed the body a `keyboard:` reading, which is the half the board
    // has already spent by then (【P180a】: `$404B` and `$4173` each take one).
    let game = Game::opening_from_press_by_hand(high_score, STEER_CODE, [0, 0], 0, [false, false]);
    assert_eq!(
        game.snapshot().bomb_drop_counter,
        LATE_AT_OPENING.a,
        "the opening latch the session derived for itself no longer arms $42DB with the \
         byte the board leaves there, so the pin above has stopped describing this path"
    );
    game
}

/// `$42E4`/`$42E5`: the game's RNG word, and the step the frame body adds to it.
///
/// The word is **never initialized** by the opening path — the frame that leaves
/// the key loop only steps it, so the value at the opening boundary is whatever
/// the machine arrived with. P94b measures the step directly
/// (`the_opening_frame_steps_the_rng_word_by_a_fixed_amount`): five arbitrary
/// power-on values each come back `seed + $291B` (mod 2^16), which is what makes
/// an arbitrary word a *legal* game start rather than a corrupted one — and what
/// makes it a seed the whole game can be replayed from. The value the emulator's
/// boot leaves there is `$0000`, which is what [`Game::attract`] carries, so the
/// unseeded ride is this law's zeroth case.
pub(crate) const RNG_WORD: u16 = 0x42e4;
/// The step: `+ $291B` per frame body, `mod 2^16`, independent of the seed.
pub(crate) const RNG_STEP: u16 = 0x291b;

/// The booted key loop with the RNG word parked at `rng_seed` instead of the
/// value the boot leaves there.
pub(crate) fn booted_machine_seeded(high_score: u32, rng_seed: u16) -> SemanticMachine {
    let mut m = booted_machine(high_score);
    m.poke(RNG_WORD, (rng_seed & 0xff) as u8);
    m.poke(RNG_WORD + 1, (rng_seed >> 8) as u8);
    assert_eq!(
        m.domain_snapshot().rng_state,
        rng_seed,
        "the poke did not reach the exported RNG word"
    );
    m
}

/// The domain's opening frame from the same seed [`booted_machine_seeded`] parks.
///
/// Not a second implementation: this is [`Game::opening`] with the seed applied
/// where the machine applies it — to the state the opening frame *consumes*, not
/// to the state it produced. Seeding after the fact (overwriting the produced
/// word) breaks both sides at once, which is how this file learned that the
/// frame body's draws read the word before it steps.
pub(crate) fn domain_opening_seeded(high_score: Bcd16, rng_seed: u16) -> Game {
    let (mut snapshot, page) = Game::attract(high_score).into_parts();
    snapshot.rng_state = rng_seed;
    let mut game = Game::new(snapshot, page);
    // ★【P182a】same hand door as `domain_opening`: one press, then the session reads its
    // own latch on both halves of the restart.
    game.press_key(STEER_CODE);
    assert_eq!(
        game.restart_from_press_by_hand([0, 0], 0, [false, false]),
        RestartOutcome::Restarted,
        "a seeded opening still needs the steer key the loop accepts"
    );
    assert_eq!(
        game.snapshot().bomb_drop_counter,
        LATE_AT_OPENING.a,
        "the seeded opening's derived latch armed $42DB with something other than the byte \
         the board leaves there"
    );
    game
}

/// ★【P201a】The same seeded opening with **both trimpots parked apart**.
///
/// [`domain_opening_seeded`] calibrates the restart through
/// [`Game::restart_from_press_by_hand`]`([0, 0], 0, _)`: the reload tail's two readings and the
/// frame body's count are all the byte a **resting** port answers, so an opening built that way
/// cannot tell port 0 from port 1 however it picked them. With the knobs parked apart the tail's
/// two readings stop being interchangeable, so this door takes **positions** (the same door
/// 【P185a】's whole-life position ride uses) and the ordering 【P137a】 measured on the board —
/// port 0 first, port 1 second, the body reading the second — is what decides which number the
/// latch arms `$42DB` with.
///
/// The expectation below is therefore **derived**, not copied: `LATE_AT_OPENING.a` is the resting
/// `$34` and does not apply once a knob has moved, so the byte is stated as the reading of the
/// port the tail ends on at the position that port sits at. A ride that ended the tail on the
/// other knob would arm `$42DB` with the other port's reading and fail here, at the opening,
/// rather than ~284 frames later when the byte spends itself on the first bomber.
pub(crate) fn domain_opening_seeded_at_positions(
    high_score: Bcd16,
    rng_seed: u16,
    position: [f64; 2],
) -> Game {
    let (mut snapshot, page) = Game::attract(high_score).into_parts();
    snapshot.rng_state = rng_seed;
    let mut game = Game::new(snapshot, page);
    game.press_key(STEER_CODE);
    assert_eq!(
        game.restart_from_press_at_positions(position, false),
        RestartOutcome::Restarted,
        "a seeded opening with parked knobs still needs the steer key the loop accepts"
    );
    let tail_count = paddle_count_for_position(position[usize::from(RELOAD_TAIL_BODY_PADDLE)]);
    assert_eq!(
        game.snapshot().bomb_drop_counter,
        read_paddle_value(tail_count),
        "the parked opening armed $42DB with something other than the reading the reload tail's \
         own port answers at its parked position (count {tail_count}) — either the tail's port \
         ordering moved or the normalizer is not the board's arithmetic"
    );
    game
}

/// Pin 1: an empty domain *is* the boundary the booted machine sits at.
#[test]
fn the_domain_attracts_where_the_booted_machine_sits() {
    // The high score is what boot restores, so it is the one thing varied here.
    // 1_234 arrives as packed BCD: `$42E6 = $34`, `$42E7 = $12`.
    for (score, expected) in [(0u32, Bcd16::ZERO), (1_234, Bcd16::new(0x34, 0x12))] {
        let m = booted_machine(score);
        let machine = m.domain_snapshot();
        assert_eq!(
            machine.high_score, expected,
            "score {score} should reach the high-score pair as packed BCD"
        );

        let attract = Game::attract(expected);
        let diffs = diff_fields(attract.snapshot(), &machine);
        assert!(
            diffs.is_empty(),
            "score {score}: the domain's attract state should equal the machine at {KEYLOOP:#06x}, got {diffs:?}"
        );

        // ★【P214a】Only three things separate an untouched snapshot from this
        // boundary: the restored high score, the **printout claim**, and the **wait
        // flag**. The first two are 【P90a】's — the attract page is domain state the
        // RAM export cannot show, so a default snapshot (claim: nothing) and an
        // attract snapshot (claim: 0 / restored high) differ there even at score 0.
        // The third is new and is the point: `restart_pending` means "the board sits
        // at `$4044` awaiting a strobed key", the booted machine *does* sit there
        // (`boot_to_title` returns `KEYLOOP`, asserted above by the empty
        // `diffs`), so an attract snapshot raises it and a bare mid-life snapshot does
        // not. No field here is a boot residue the domain would have to guess.
        let from_default = diff_fields(&DomainSnapshot::default(), attract.snapshot());
        let names: Vec<&str> = from_default
            .iter()
            .map(|entry| entry.split(':').next().unwrap_or_default())
            .collect();
        let expected_names: Vec<&str> = if score == 0 {
            vec!["restart_pending", "printout"]
        } else {
            vec!["high_score", "restart_pending", "printout"]
        };
        assert_eq!(
            names, expected_names,
            "score {score}: only the restored high score, the wait flag and the printout \
             claim may separate default from attract"
        );

        // And the page agrees: the machine has drawn nothing on HIRES yet, and
        // the domain's blank page is the same 8 KiB of zeros.
        let page = page_of(&m);
        assert_eq!(
            page.iter().filter(|byte| **byte != 0).count(),
            0,
            "score {score}: the machine's HIRES page should be dark at the key loop"
        );
        assert_eq!(
            attract.page().page(),
            page.as_slice(),
            "score {score}: the domain's blank page and the machine's page differ"
        );
    }
}

/// Pin 2: opening a first game is the same machine transition as restarting one,
/// and the domain produces its page without being told any pixels.
#[test]
fn the_cold_open_and_the_restart_are_the_same_transition() {
    for score in [0u32, 1_234] {
        let mut m = booted_machine(score);
        let attract = m.domain_snapshot();

        // The machine's side: one accepted key in the loop, one frame.
        m.key_down(STEER_KEY);
        let pc = m.run_frame(400_000);
        m.key_up();
        assert_eq!(
            pc, MAIN,
            "score {score}: the key-loop frame should end inside the main loop"
        );
        let machine = m.domain_snapshot();
        let machine_page = page_of(&m);

        // The domain's side: the same key, from its own attract state.
        let game = domain_opening(attract.high_score);
        let diffs = diff_fields(game.snapshot(), &machine);
        assert!(
            diffs.is_empty(),
            "score {score}: the domain's opening frame should equal the machine's, got {diffs:?}"
        );

        // The page is the part that cannot be satisfied by copying a snapshot:
        // the opening frame draws the ground, the gun and the score line, and
        // the domain has to author all of it from its own tables and art.
        let lit = machine_page.iter().filter(|byte| **byte != 0).count();
        assert_eq!(
            lit, 228,
            "score {score}: the opening frame lights 228 page bytes, so this comparison is not vacuous"
        );
        let residual: Vec<(u16, u8, u8)> = machine_page
            .iter()
            .enumerate()
            .filter(|(index, byte)| game.page().page()[*index] != **byte)
            .map(|(index, byte)| (0x2000 + index as u16, game.page().page()[index], *byte))
            .collect();
        assert_eq!(
            residual,
            Vec::new(),
            "score {score}: page bytes the domain wrote differently: {residual:?}"
        );

        // The RNG latch is part of that: the frame mixes it while allocating the
        // opening board, and both sides land on the same word. The domain side is
        // never poked, so an agreement here is the domain computing the latch.
        assert_eq!(
            game.snapshot().rng_state,
            machine.rng_state,
            "score {score}: the opening frame's RNG latch should be authored, not handed over"
        );
        assert_eq!(
            game.snapshot().rng_state,
            0x291b,
            "score {score}: the opening latch is the same word whatever boot restored"
        );
    }
}

/// Pin 3: a life steered through the device ports from a boundary the domain
/// authored itself, held frame by frame for ten seconds.
#[test]
fn a_ride_from_the_domains_own_opening_holds_the_page() {
    let mut m = booted_machine(0);
    let attract = m.domain_snapshot();
    m.key_down(STEER_KEY);
    assert_eq!(m.run_frame(400_000), MAIN);
    m.key_up();
    let mut game = domain_opening(attract.high_score);
    let mut previous_page = page_of(&m);

    let mut strobes = 0u32;
    let mut fire_requests = 0u32;
    let mut allocations = 0u32;
    let mut live_max = 0usize;
    let mut angles = std::collections::BTreeSet::new();
    let mut gun_timer_frames = 0u32;
    let mut touched = 0usize;
    let mut frames = 0u32;
    for frame in 0..600u32 {
        if let Some(key) = scripted_key(frame) {
            m.key_down(key);
        }
        let input = m.device_readings();
        if input.keyboard & 0x80 != 0 {
            strobes += 1;
            if input.keyboard != 0xc4 && input.keyboard != 0xc6 {
                fire_requests += 1;
            }
        }
        let live_before = game
            .snapshot()
            .shells
            .iter()
            .filter(|shell| shell.active != 0)
            .count();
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
        assert_eq!(pc, MAIN, "frame {frame}: the ride should stay in the main loop, and the fields should agree: {diffs:?}");
        assert!(
            diffs.is_empty(),
            "frame {frame}: fields diverged after a domain-authored opening: {diffs:?}"
        );
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "frame {frame}: the domain page and the machine page differ"
        );
        gun_timer_frames += u32::from(snapshot.exploding_gun_counter != 0);
        frames = frame + 1;
    }
    assert_eq!(frames, 600, "the ride should have run its full length");
    assert_eq!(
        strobes, 375,
        "frames where the keyboard latch carried a strobe"
    );
    assert_eq!(fire_requests, 75, "fire requests the space key strobed");
    assert_eq!(
        allocations, 5,
        "shells the device fire key put on the board from this opening"
    );
    assert_eq!(live_max, 2, "most shells live at once");
    assert_eq!(
        angles,
        std::collections::BTreeSet::from([4, 6, 8, 10, 12]),
        "gun angles the two steer keys visited"
    );
    assert_eq!(
        gun_timer_frames, 0,
        "with no board injected nothing destroys the gun, so this ride never reaches the restart boundary"
    );
    assert_eq!(
        touched, 49_803,
        "page bytes changed at some point in the ride, so the ride cannot pass by holding an untouched screen"
    );
}

/// The key loop spins until a key arrives; eight frames is what the other
/// game-over rides count before they press one.
const PARKED_FRAMES: u32 = 8;
/// Where the reload tail's late-entry header sits, and where a frame that took
/// the restart key ends.
const LATE_ENTRY: u16 = 0x40_dd;
const RESTART_ENTRY: u16 = 0x40_b4;

/// The keyboard model `sabotage-domain`'s board-free ride (P87a) feeds itself: the
/// strobe bit on the frame a scripted key is pressed, the bare key code on every
/// frame after, until the next key. Nothing else about it is invented - the eight
/// frame schedule is [`scripted_key`], shared with the device rides.
fn board_free_latch(frame: u32, latched: &mut u8) -> GunInput {
    if let Some(key) = scripted_key(frame) {
        *latched = 0x80 | key;
    }
    let input = GunInput {
        keyboard: *latched,
        paddle_count: 0,
        paddle_buttons: [false, false],
    };
    *latched &= 0x7f;
    input
}

/// The frame whose `tick` raises the restart latch, for the board-free script from
/// a cold open. `sabotage-domain`'s `lifecycle_tests` (P87a) cannot see this number -
/// it only notices the latch at the **top** of the next turn, and its scripted player
/// parks three times before answering, which is why that module's pin table says the
/// steer happens on frame 1050. 1050 - 3 - 1 = here.
const BOARD_FREE_DEATH_FRAME: u32 = 1_046;
/// Page bytes that changed at some point before the death, so the ride cannot pass
/// by holding an untouched screen.
const BOARD_FREE_PAGE_TOUCHED: usize = 68_430;
/// The `$40DD` latch the board-free ride hard-codes, measured at this boundary.
const OPEN_LATE_ENTRY: (u64, u8, u8) = (46, 0xff, 0x34);
/// Frames of life two ridden after the restart, on both sides at once.
const SECOND_LIFE_FRAMES: u32 = 60;

/// **The long ride `sabotage-domain` plays with no board in the room is the same
/// game the board plays** - over a thousand frames instead of a hundred.
///
/// P87a gave the domain a high score, an eight-frame script, and its own rules, and
/// rode 6,000 frames of it. Every number that ride pinned was a reading of itself.
/// Here the **same** script, the same restored high score (3412), the same steer key
/// and the same parked paddles open a game on the board instead, and the two sides
/// are compared at every one of the 1,047 boundaries up to the death: the whole 8 KiB
/// HIRES page, the whole 960-cell text page, and every field of the snapshot.
///
/// Three things that were arithmetic in P87a are measurements here:
///
/// * the **input model** - the domain feeds itself a keyboard latch (strobe on the
///   press frame, bare code after). On all 1,046 frames the board's `$C000`/`$C061`
///   family handed over exactly that byte, so the board-free ride is not replaying a
///   machine nobody booted;
/// * the **death frame** - the board leaves `MAIN` on frame 1046, which is the frame
///   whose `tick` raised the domain's latch, and 1050 - 3 parked - 1 is exactly that;
/// * the **`$40DD` latch** - `(46, X=$FF, A=$34)`, the pair the board-free ride hard
///   codes, measured at this boundary.
///
/// What this does **not** prove: that the ride is non-vacuous on the *text* axis at
/// the death - this life dies with 0 points, so the death reprint prints the digits
/// the opening already printed, and only `domain_game_over_tests`' 0500-score ride can
/// tell a reprint from a stale page; and that the 6,000-frame trajectory holds, which
/// would need the board ridden through the ~4,608 uninterrupted frames the bomber
/// phase wants (P87a: with a death every ~1,050 frames no bomb is ever dropped).
#[test]
fn the_board_free_script_rides_the_board_to_its_first_death() {
    const SAVED_HIGH: u32 = 3_412;
    let mut m = booted_machine(SAVED_HIGH);
    let attract = m.domain_snapshot();
    let mut text = TextAxis::new();
    m.key_down(STEER_KEY);
    assert_eq!(
        m.run_frame(400_000),
        MAIN,
        "the steer key should open a game"
    );
    m.key_up();
    let mut game = domain_opening(attract.high_score);
    text.boundary(&game, &m, "the opening frame");
    let mut latched = STEER_KEY;
    let mut death_frame = 0u32;
    let mut touched = 0usize;
    let mut previous_page = page_of(&m);
    for frame in 0..1_200u32 {
        if let Some(key) = scripted_key(frame) {
            m.key_down(key);
        }
        let reading = m.device_readings();
        let input = board_free_latch(frame, &mut latched);
        assert_eq!(
            reading, input,
            "frame {frame}: the device ports did not hand over the byte the board-free latch predicts"
        );
        tick_on_record(&mut game, input);
        let pc = m.run_frame(400_000);
        m.key_up();
        let page = page_of(&m);
        touched += page
            .iter()
            .enumerate()
            .filter(|(index, byte)| **byte != previous_page[*index])
            .count();
        assert_eq!(
            game.page().page(),
            page.as_slice(),
            "frame {frame}: the domain page and the machine page differ"
        );
        text.boundary(&game, &m, &format!("frame {frame}"));
        previous_page = page;
        let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "frame {frame}: left the loop at {pc:#06x}");
            assert_eq!(
                diffs,
                Vec::<String>::new(),
                "frame {frame}: the leaving frame opened more than the restart latch"
            );
            death_frame = frame;
            break;
        }
        assert!(
            diffs.is_empty(),
            "frame {frame}: fields diverged: {diffs:?}"
        );
    }
    assert_eq!(
        death_frame, BOARD_FREE_DEATH_FRAME,
        "the board ended the scripted life elsewhere than the board-free ride's latch frame"
    );
    assert_eq!(
        game.snapshot().score,
        sabotage_domain::Bcd16::ZERO,
        "the scripted player scored on the way to its death, so the pins below no longer \
         describe the ride P87a measured"
    );
    assert_eq!(
        touched, BOARD_FREE_PAGE_TOUCHED,
        "page bytes changed at some point before the death"
    );

    for park in 1..=PARKED_FRAMES {
        assert_eq!(m.run_frame(400_000), KEYLOOP, "park {park} left the loop");
        assert_eq!(
            game.restart_after_death(
                RestartInput {
                    keyboard: 0,
                    paddle_counts: [0, 0],
                },
                quiet_input(),
            ),
            RestartOutcome::StillWaiting,
            "park {park}: the domain ran a frame body the key loop does not have"
        );
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "park {park}: the death frame's residue did not stand still"
        );
        text.boundary(&game, &m, &format!("park {park}"));
    }

    m.key_down(STEER_KEY);
    let steps = m
        .run_until(|pc| pc == LATE_ENTRY, 200_000)
        .expect("the restart never reached the late-entry header");
    let latch = LateEntryInput {
        x: m.cpu.x,
        a: m.cpu.a,
    };
    let pc = m.run_frame(400_000);
    m.key_up();
    assert_eq!(pc, RESTART_ENTRY, "the key did not enter the restart path");
    assert_eq!(
        (steps, latch.x, latch.a),
        OPEN_LATE_ENTRY,
        "the late-entry latch the board-free ride hard-codes moved at this boundary"
    );
    assert_eq!(
        game.restart_after_death(
            RestartInput {
                keyboard: STEER_KEY,
                paddle_counts: [0, 0],
            },
            quiet_input(),
        ),
        RestartOutcome::Restarted,
        "the steer key was refused at the key loop"
    );
    // ★【P136a】the pair above is still read off the CPU at `$40DD`, but it is no longer what
    // the session is handed: the session derived its own, and this is where the opening's
    // derivation is checked against the board's registers instead of being compared with a
    // copied constant. (The old `OPEN_LATE_ENTRY` pin still says the board's own bytes did
    // not move, which is the other half of the claim.)
    assert_eq!(
        restart_late_entry(game.snapshot()),
        latch,
        "the session derived a different $40DD pair than the one the board left at the \
         opening boundary"
    );
    assert_eq!(
        game.page().page(),
        page_of(&m).as_slice(),
        "the restart frame left the machine's page"
    );
    let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
    assert!(
        diffs.is_empty(),
        "the restart frame opened the state: {diffs:?}"
    );
    text.boundary(&game, &m, "the restart frame");

    // And the restarted session goes on playing in step: `init_game` printed
    // nothing, so the death frame's printout still hangs over life two on both
    // sides, and the page the restart left behind is the page life two draws on.
    for frame in 0..SECOND_LIFE_FRAMES {
        if let Some(key) = scripted_key(frame) {
            m.key_down(key);
        }
        let reading = m.device_readings();
        let input = board_free_latch(frame, &mut latched);
        assert_eq!(
            reading, input,
            "life two frame {frame}: the device ports stopped matching the latch"
        );
        tick_on_record(&mut game, input);
        assert_eq!(
            m.run_frame(400_000),
            MAIN,
            "life two frame {frame}: the restarted game left the main loop"
        );
        m.key_up();
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "life two frame {frame}: the page drifted after the restart"
        );
        let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
        assert!(
            diffs.is_empty(),
            "life two frame {frame}: the restarted state opened: {diffs:?}"
        );
        text.boundary(&game, &m, &format!("life two frame {frame}"));
    }
}
/// word is never initialized. Poked with the steer key held: the frame that
/// leaves the key loop adds `$291B` to the word, and that step does not depend on
/// the seed. Measured over five words, including both ends of the byte range and
/// the value boot leaves behind.
///
/// The second claim is the one that makes this a **seed** rather than noise: at
/// this boundary nothing else moves. The state diff, the whole HIRES page, and
/// all 960 text cells are identical for every seed, so the seed buys an
/// identical opening frame and a different game from the next frame on — which
/// is what makes a whole-game replay over seeds a test of the domain's own
/// integration and not of the opening path replayed five times.
#[test]
fn the_opening_frame_steps_the_rng_word_by_a_fixed_amount() {
    for seed in [RNG_STEP, 0x0001u16, 0xFFFF, 0x7FFF, 0x8ACE] {
        let mut m = booted_machine_seeded(3_412, seed);
        let attract = m.domain_snapshot();
        m.key_down(STEER_KEY);
        assert_eq!(
            m.run_frame(400_000),
            MAIN,
            "seed {seed:#06x}: the steer key should open a game"
        );
        m.key_up();
        let machine = m.domain_snapshot();
        assert_eq!(
            machine.rng_state,
            seed.wrapping_add(RNG_STEP),
            "seed {seed:#06x}: the opening frame did not add $291B to the word"
        );

        let game = domain_opening_seeded(attract.high_score, seed);
        assert_eq!(
            game.snapshot().rng_state,
            machine.rng_state,
            "seed {seed:#06x}: the domain's opening frame stepped its own word elsewhere"
        );
        let diffs = diff_fields(game.snapshot(), &machine);
        assert!(
            diffs.is_empty(),
            "seed {seed:#06x}: the opening boundary is not seed-independent: {diffs:?}",
        );
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "seed {seed:#06x}: the opening frame drew a different page per seed",
        );
        TextAxis::new().boundary(&game, &m, &format!("seed {seed:#06x} opening"));
    }
}

/// ★【P214a】**One loop, two waits — and the wait is a reading, not a favour.**
///
/// The board sits at `$4044` twice around a life: once before any game has been played
/// (the attract boundary [`the_domain_attracts_where_the_booted_machine_sits`] measures)
/// and once after the gun timer expires. `restart_pending` used to be the domain's private
/// word for the second visit only, which is why every field diff in this suite carried a
/// standing exemption on the death frame. 【P214a】reads the word off the board instead
/// ([`crate::machine_restart_pending`]: the program counter **is** the byte), and this
/// witness pins the four things that makes true or false:
///
/// * the boot park answers **true on both sides** with nobody raising a flag — the machine
///   from its own pc, the domain from [`Game::attract`], whose whole claim is "this is where
///   the booted machine sits";
/// * the death park answers true on both sides too, and it is *ridden* to, not poked;
/// * the two parks are still **not** the same state — the gun-timer byte and the page say
///   why — so nothing here collapses a death into a boot;
/// * both waits leave through the **same door**: one press, `Restarted`, and the flag falls
///   on both sides on the frame the pc leaves `$4044`.
#[test]
fn p214a_one_loop_two_waits_answers_on_both_sides() {
    // The law itself, on the two addresses the harness stops at.
    assert!(
        crate::machine_restart_pending(KEYLOOP),
        "the key loop is the wait"
    );
    assert!(
        !crate::machine_restart_pending(MAIN),
        "a frame body is not a wait"
    );

    // Park one: cold boot. Nothing has been played, and the flag is still the board's own
    // answer — the reading is what `domain_snapshot` returns, not something a caller adds.
    let mut m = booted_machine(3_412);
    assert_eq!(m.cpu.pc, KEYLOOP, "boot should rest at the key loop");
    let boot = m.domain_snapshot();
    assert!(
        boot.restart_pending,
        "a board parked at $4044 must answer its own wait flag before any game exists"
    );
    let boot_timer = boot.exploding_gun_counter;
    let attract = Game::attract(boot.high_score);
    assert!(
        attract.snapshot().restart_pending,
        "the domain's attract state claims the same boundary, so it must claim the wait too"
    );

    // Open a life and ride it with no hand on the gun until the board leaves MAIN on its
    // own — the death is the world's doing, not a poke.
    m.key_down(STEER_KEY);
    assert_eq!(
        m.run_frame(400_000),
        MAIN,
        "the steer key should open a game"
    );
    m.key_up();
    seed_bomber_wave(&mut m);
    let mut death = 0u32;
    loop {
        death += 1;
        let pc = m.run_frame(400_000);
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "frame {death}: left MAIN to {pc:#06x}");
            break;
        }
        assert!(death < 20_000, "the seeded wave never destroyed the gun");
    }
    let park = m.domain_snapshot();
    assert!(
        park.restart_pending,
        "frame {death}: the board just left the frame body for the key loop and says so"
    );
    // Pin the ride itself, so this stays the same measurement next time someone reads it.
    assert_eq!(death, 138, "the seeded wave's death frame moved");
    assert_eq!(
        park.exploding_gun_counter, boot_timer,
        "★both parks answer the same gun-timer byte, so the flag cannot mean 'the timer \
         expired' — it means 'the pc is at $4044'"
    );
    // What *does* say which visit this is: the page. The boot park has no lit byte at all
    // (【P83a】's measurement); this one still carries the life that died (the residue that
    // stands through the loop and becomes life two's opening picture).
    let lit = page_of(&m).iter().filter(|byte| **byte != 0).count();
    assert_eq!(
        lit, 224,
        "the death park's HIRES residue is what separates the two waits, not any snapshot field"
    );

    // Door two. The domain adopts the reading the board just handed it — the wait came
    // across *with* the reading, unraised by any caller — and one press spends it on both
    // sides on the same frame.
    let mut game = Game::new(
        park,
        Screen::from_page(&page_of(&m)).expect("a page-sized buffer"),
    );
    assert!(
        game.snapshot().restart_pending,
        "adopting the board's boundary brought the wait with it"
    );
    game.press_key(STEER_CODE);
    assert_eq!(
        game.restart_from_press_by_hand([0, 0], 0, [false, false]),
        RestartOutcome::Restarted,
        "the death park leaves through the same door as the boot park"
    );
    m.key_down(STEER_KEY);
    assert_eq!(
        m.run_frame(400_000),
        MAIN,
        "the board left the key loop on the press frame too"
    );
    m.key_up();
    assert!(
        !game.snapshot().restart_pending,
        "the domain spent its wait on the restart"
    );
    assert!(
        !m.domain_snapshot().restart_pending,
        "and so did the board, on the same frame"
    );
}
