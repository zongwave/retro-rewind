//! P87a: the domain plays a whole game with **no board in the room**.
//!
//! `sabotage-domain` has zero dependencies (its `Cargo.toml` `[dependencies]`
//! is empty), so nothing here can reach an emulator — but until P87a that fact
//! was only structural: every witness of what a [`Game`] does compared itself to
//! `sabotage-semantic`'s board, so the board was still load-bearing for knowing
//! whether the domain *plays* at all. This module asks the other question, the
//! one the end state of this crate is about: given nothing but a high score, a
//! scripted player, and its own rules, does one [`Game`] value live, score, die,
//! print, restart, and go on living — and does it do the same thing twice?
//!
//! Two witnesses:
//!
//! * [`six_board_free_lives_print_the_score_they_died_with`] rides 6,000 frames
//!   (six deaths, six restarts) and pins what the run contains: the frame each
//!   life ended on and the score it died with, the page each death printed, that
//!   every printed cell is Apple II text (bit 7 set), that the high score never
//!   falls, that every entity class the rules own gets on the board, that the
//!   sound pair moves, and that a parked key loop writes nothing.
//! * [`a_board_free_ride_replays_itself_state_after_state`] runs the same script
//!   twice and re-seats a mid-run session with [`Game::into_parts`]/[`Game::new`].
//!   It grades the **state**, not a picture of it: every field of the re-seated
//!   snapshot byte for byte, then a fingerprint of the snapshot at every one of the
//!   thousand frames after the fork. That difference matters — this witness used to
//!   compare page digests only and passed while `Game::new` quietly zeroed the wave
//!   counter, which needs ~768 frames to reach the page at all (measured by
//!   mutation, P87a). It also measures the one thing the boundary really drops: the
//!   40-column printout is not in [`crate::DomainSnapshot`], so a session adopted
//!   mid-game shows nothing until the death reprint rebuilds it, which takes 46
//!   frames from this fork. Both halves are pinned, so a change in either direction
//!   is a fact and not a surprise.
//!
//! P176a/P177a added the press side: [`the_press_and_the_byte_open_the_same_life`]
//! (a [`Game::press_key`] and a hand-typed `$C000` byte open one and the same life) and
//! [`a_quiet_opening_key_moves_the_whole_run`] (what happens when the press that opened a
//! life is *not* followed by a second offer). With [`ride`] now running on presses and
//! [`Game::tick`] alone — every death-frame pin of P87a-P112a unmoved, which is what
//! makes that a transcription and not a new stimulus — no board-free path in this module names
//! a `$C000` reading any more — with one deliberate exception: ★【P180a】's
//! [`the_restart_bodies_on_the_latch_not_on_the_callers_byte`] names two bytes on purpose, because
//! what it proves is that the byte door still bites while the hand door does not.
//! The paddle half stays a reading on purpose ([`Game::tick`] says why).
//!
//! What this module does **not** prove: that any of it matches the Apple II.
//! That is what the `sabotage-semantic` rides are for, and they pin the same
//! rules frame by frame against the board. A board-free run can only be checked
//! against a replay of itself and against the invariants it cannot violate.
//!
//! ★【P226b】correcting this file's own P87a-era closing line ("the long-run verdict
//! against the machine is still open"): as a global statement that went stale with
//! P114a and nobody amended it. The board-cross-checked ride
//! `domain_survival_bot_tests::the_board_ride_holds_through_the_whole_game` runs a
//! **whole game** — [`Game::tick`] driving every frame, page bytes, every exported
//! field, the text axis and the speaker compared at all 5,128 boundaries up to game
//! over. What stays open is *this module's own* claim to length: 6,000 frames and six
//! lives, pinned to the frame, but never machine-verified at that length, because no
//! board is in the room here by design.

use crate::game::Game;
use crate::input::{
    paddle_count_for_position, paddle_counts_for_positions, read_paddle_value, GunInput, KeyLatch,
    KEY_CODE_BITS,
};
use crate::machine_shape::{MachineShape, OpeningInput};
use crate::restart::{
    restart_late_entry, LateEntryInput, RestartInput, RestartOutcome, RELOAD_TAIL_BODY_PADDLE,
    RESTART_LATE_ENTRY_X,
};
use crate::score::Bcd16;
use crate::state::DomainSnapshot;
use crate::text::TextPage;

/// The `$C000` byte the steer key answers with at `$4044` (`Y` strobes as `$D9`).
const STEER_KEY: u8 = 0xd9;
/// ★【P177a】The steer key's seven-bit **code** — what a hand offers, as opposed to the
/// strobed [`STEER_KEY`] a board's `$C000` answers with. The two spell the same key from
/// the two sides of the bus, and [`Game::restart_from_press_by_hand`] is where one becomes the
/// other.
const STEER_CODE: u8 = STEER_KEY & KEY_CODE_BITS;
/// ★【P177a】What the scripted hand does with the key that opened a life, on the frame
/// **after** the restart frame.
///
/// [`Game::restart_from_press_by_hand`] spends the press it accepted (【P175a】: `$404B` clears the
/// strobe before it compares the code), so whatever the next frame reads is a **new**
/// event, and there are two legal answers:
///
/// * [`Repress::Yes`] — the hand offers the steer key once more. This is what the ride did
///   all along while it still typed the byte itself: the old `latched = STEER_KEY` left
///   bit 7 armed for exactly one more frame body, and the frame body's `_ => fire_requested`
///   branch turned it into a shell. It is a legal player (a second press), and it is the one
///   whose trajectory 【P87a】-【P112a】 pinned, so [`ride`] keeps it and the transcription
///   below has to reproduce it event for event — every pin staying where it was **is** that
///   proof.
/// * [`Repress::No`] — the press is spent and the hand is quiet. Same rules, same script,
///   one fewer shell per life, and the lives get measurably longer
///   ([`a_quiet_opening_key_moves_the_whole_run`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Repress {
    /// Offer the steer key again on the first frame body after the restart.
    Yes,
    /// Let the accepted press be the only one.
    No,
}

/// What a front end with **parked** paddles hands `late_entry_step`: `$34` is
/// `read_paddle_value(0)`, and `$FF` is what the key loop leaves in X.
const PARKED_LATE: LateEntryInput = LateEntryInput { x: 0xff, a: 0x34 };
/// The saved game the machine restores from battery-backed RAM before the
/// attract loop, which is the one thing a cold open inherits rather than computes.
const SAVED_HIGH: Bcd16 = Bcd16::new(0x34, 0x12);
/// Frames of the long ride: enough for six lives, short enough to stay a unit test.
const RIDE_FRAMES: u32 = 6_000;
/// How long the scripted player leaves the key loop spinning before answering.
const PARKED_PER_DEATH: u32 = 3;

/// The scripted player: two frames of left, two of right, one fire, three of
/// nothing — the same eight-frame cycle `sabotage-semantic`'s device rides use,
/// so the two stimulus classes are comparable.
fn scripted_key(frame: u32) -> Option<u8> {
    match frame % 8 {
        0 | 1 => Some(0x44),
        2 | 3 => Some(0x46),
        4 => Some(0x20),
        _ => None,
    }
}

/// The opening frame of a cold game, produced by the domain alone.
///
/// ★【P136a】 it is built by [`Game::opening_after_keyloop`], i.e. from a latch the session
/// derived for itself, so every board-free ride in this module starts without anyone
/// handing it a 6502. The pinned pair [`PARKED_LATE`] is still what the board shows at
/// `$40DD`; [`the_opening_frame_needs_no_cpu_registers`] is where the two readings are
/// compared, and it is the reason flipping this constructor is a witness rather than a
/// silent swap of constants.
fn cold_open() -> Game {
    // ★【P177a】a **press**, not a byte: the first life opens through the same door as the
    // five that follow it in [`ride`], so nothing in this module's board-free path names a
    // `$C000` reading any more.
    Game::opening_from_press_by_hand(SAVED_HIGH, STEER_CODE, [0, 0], 0, [false, false])
}

/// A paddle count that is **not** parked: [`read_paddle_value`] maps it to a reading
/// different from the resting `$34`, which is what lets the third reading below tell the
/// tail’s *second* calibration reading apart from cold init’s resting byte.
const POKED_PADDLE_COUNT: u8 = 0x40;

/// ★【P136a】The first frame of the first game needs no CPU registers either.
///
/// 【P134a】 deleted the handed latch from the **restart**; the opening kept one, and it was
/// the load-bearing copy: [`Game::opening`] is how every board-free session in this
/// workspace begins, so each of them started life with two bytes of an absent machine.
/// Three readings, all of them board-free, say the deriving constructor is the same frame:
///
/// 1. **derived vs handed**: same snapshot, same 8,192 page bytes.
/// 2. **the derived A landed where the machine puts A**: the late-entry header stores it at
///    `$42DB`, the first wave’s drop budget, and that byte is the pinned [`PARKED_LATE`]
///    reading (and therefore `read_paddle_value(0)`, 【P131a】’s arming byte) — plus the
///    `INX` law 【P134a】 pinned: `RESTART_LATE_ENTRY_X + 1` is the difficulty the opening
///    leaves.
/// 3. **where the A half is read from**, which parked paddles cannot express: the reload
///    tail calibrates paddle 0 *then* paddle 1 and hands the **second** reading to `A`, so
///    with an uneven count pair the opening’s drop budget has to follow paddle 1’s
///    reading. A derivation that took the resting byte from [`Game::attract`]’s snapshot,
///    or the first reading, passes readings 1 and 2 and dies here.
#[test]
fn the_opening_frame_needs_no_cpu_registers() {
    let parked = RestartInput {
        keyboard: STEER_KEY,
        paddle_counts: [0, 0],
    };
    // Reading 1: the two constructors open one and the same session.
    let derived = Game::opening_after_keyloop(SAVED_HIGH, parked, GunInput::default());
    let handed = Game::opening(
        SAVED_HIGH,
        OpeningInput {
            restart: parked,
            late: PARKED_LATE,
            frame: GunInput::default(),
        },
    );
    assert_eq!(
        derived.snapshot(),
        handed.snapshot(),
        "deriving the opening latch moved a state field against the handed latch"
    );
    assert_eq!(
        derived.page().page(),
        handed.page().page(),
        "deriving the opening latch moved the page against the handed latch"
    );
    // Reading 2: the derived A is the byte the header stores at $42DB, and it is the
    // pinned reading rather than a restatement of whatever the code now computes.
    assert_eq!(derived.snapshot().bomb_drop_counter, PARKED_LATE.a);
    assert_eq!(
        derived.snapshot().bomb_drop_counter,
        read_paddle_value(0),
        "the opening arms its first drop budget with the resting paddle reading"
    );
    assert_eq!(
        derived.snapshot().difficulty,
        RESTART_LATE_ENTRY_X.wrapping_add(1),
        "the late-entry header opens with INX, so the latch is one below the difficulty \
         the opening leaves"
    );
    // ★Where the latch may **not** be read from, measured rather than argued: the attract
    // snapshot's `paddle_prev` is still zero there, because no `read_paddle` has run yet —
    // cold init authors no resting reading into it. So "derive it once, from the state the
    // constructor starts with" is not a quieter equivalent of this constructor, it is a
    // different frame, and it arms the first drop budget with **0** — which 【P132a】 showed
    // is itself a legal but *different* world (an empty budget lets the bomber reset run on
    // the frame body, so the opening would land on difficulty 1). This pin keeps that move
    // from ever looking like a simplification.
    assert_ne!(
        restart_late_entry(Game::attract(SAVED_HIGH).snapshot()),
        PARKED_LATE,
        "the attract snapshot is expected NOT to carry the latch yet — it reads paddle_prev \
         as zero until the reload tail calibrates"
    );
    assert_eq!(
        Game::attract(SAVED_HIGH).snapshot().paddle_prev,
        [0, 0],
        "the reading above is about the tail not having run yet, not about a value drifting"
    );
    // Reading 3: poke the counts apart.
    assert_ne!(
        read_paddle_value(POKED_PADDLE_COUNT),
        read_paddle_value(0),
        "the poke is no longer a different reading, so this witness asks nothing"
    );
    let uneven = Game::opening_after_keyloop(
        SAVED_HIGH,
        RestartInput {
            keyboard: STEER_KEY,
            paddle_counts: [0, POKED_PADDLE_COUNT],
        },
        GunInput::default(),
    );
    assert_eq!(
        uneven.snapshot().bomb_drop_counter,
        read_paddle_value(POKED_PADDLE_COUNT),
        "the tail reads paddle 0 then paddle 1 and leaves the SECOND reading in A, so an \
         uneven count pair must arm the drop budget with paddle 1’s reading; anything \
         else here means the latch was read from the resting byte or from the first reading"
    );
}

/// ★【P176a】The last door that asked for a **reading** now also opens on a **press**.
///
/// [`Game::restart_after_death`] takes the `$C000` byte the key loop saw;
/// [`Game::restart_from_press_by_hand`] takes nothing of the kind and reads that byte out of the
/// session's own [`KeyLatch`]. Four readings say the two doors are one door:
///
/// 1. **the press answers with the byte**: `press_key(0x59)` makes the latch answer
///    `0xD9`, which is exactly what the rides in this module have always typed by hand
///    ([`STEER_KEY`]) — so the press replaces the constant instead of joining it.
/// 2. **one and the same life opens**: snapshot field for field, and all 8,192 page
///    bytes — the fresh page is authored by the restart pass (P77h lineage), so a
///    byte read at the wrong moment shows up here as a page difference, not as prose.
/// 3. **the press is spent exactly once**: what the latch keeps afterwards is the
///    seven-bit code with the strobe down, which is the same shape a board's `$C000`
///    answers with after the loop's `STX $C010`. The byte-opened session has no code to
///    keep, and that is the one difference between the two sessions — the latch is
///    session state, deliberately **not** in [`DomainSnapshot`] (【P175a】).
/// 4. **a declined press is spent too**: `$4049/$404B` run before the `$CE`/`$D9`
///    compares, so a strobed key the loop does not accept leaves `StillWaiting`, an
///    untouched page, and a latch whose strobe is gone — and a later press still opens
///    the next pass, which is what keeps "spent" from meaning "stuck".
#[test]
fn the_press_and_the_byte_open_the_same_life() {
    // Door A: a hand. Nothing on this side names a $C000 byte.
    let mut pressed = Game::attract(SAVED_HIGH);
    pressed.press_key(STEER_CODE);
    assert_eq!(
        pressed.keyboard_reading(),
        STEER_KEY,
        "a hand's press has to answer with the byte the rides type by hand, or this
         witness compares two different keys"
    );
    // Door B: the byte, exactly as every board-free ride here has always handed it.
    let mut handed = Game::attract(SAVED_HIGH);
    assert_eq!(
        handed.keyboard_reading(),
        0,
        "a session nobody has pressed answers at rest"
    );

    assert_eq!(
        pressed.restart_from_press_by_hand([0, 0], 0, [false, false]),
        RestartOutcome::Restarted,
        "the press was refused by a pass the byte opens"
    );
    assert_eq!(
        handed.restart_after_death(
            RestartInput {
                keyboard: STEER_KEY,
                paddle_counts: [0, 0],
            },
            GunInput::default(),
        ),
        RestartOutcome::Restarted,
        "the byte door is no longer opening either, so this witness asks nothing"
    );
    assert_eq!(
        pressed.snapshot(),
        handed.snapshot(),
        "the press opened a different life than the byte did"
    );
    assert_eq!(
        pressed.page().page(),
        handed.page().page(),
        "the press drew a different opening page than the byte did"
    );

    // The press bought exactly this one pass, and left its code behind.
    let mut spent = KeyLatch::at_rest();
    spent.press(STEER_CODE);
    spent.clear_strobe();
    assert_eq!(
        pressed.keyboard(),
        spent,
        "the pass that accepted the key also spent it ($404B, and again at the restart
         frame's $4173) — what survives is the code, not the strobe"
    );
    assert_eq!(pressed.keyboard_reading(), STEER_CODE);
    assert_eq!(
        handed.keyboard_reading(),
        0,
        "the byte door clears a latch that was never armed; it must not invent a code"
    );

    // A strobed key the loop declines: nothing opens, nothing draws, and the press is
    // still gone — which is the machine's order, not a convenience.
    let mut declined = Game::attract(SAVED_HIGH);
    declined.press_key(0x20);
    assert_eq!(
        declined.restart_from_press_by_hand([0, 0], 0, [false, false]),
        RestartOutcome::StillWaiting,
        "space is not a steer key"
    );
    assert_eq!(
        declined.page().page(),
        Game::attract(SAVED_HIGH).page().page(),
        "a pass that accepted no key drew something; the key loop spins without writing"
    );
    assert_eq!(
        declined.keyboard_reading(),
        0x20,
        "$404B clears the strobe before the code is compared, so a declined key is spent
         rather than left over for the next pass"
    );

    // And spent is not stuck: the next pass takes a fresh press.
    let mut idle = Game::attract(SAVED_HIGH);
    assert_eq!(
        idle.restart_from_press_by_hand([0, 0], 0, [false, false]),
        RestartOutcome::StillWaiting,
        "a pass with no press is the loop spinning on nothing"
    );
    assert_eq!(
        idle.keyboard(),
        KeyLatch::at_rest(),
        "a pass with no strobe clears nothing"
    );
    idle.press_key(STEER_CODE);
    assert_eq!(
        idle.restart_from_press_by_hand([0, 0], 0, [false, false]),
        RestartOutcome::Restarted
    );
    assert_eq!(
        idle.snapshot(),
        handed.snapshot(),
        "the press that arrived after an empty spin opened a different life than the
         byte did; the empty pass must leave the session free to be opened"
    );
}

/// ★【P177a】The same script with the opening key **spent once** is a different player.
///
/// 【P175a】 says the press that opened a life is spent (`$404B` clears the strobe before
/// the code is even compared), so the frame after a restart reads whatever the hand does
/// **next**. [`Repress::Yes`] answers "one more offer of the same key" — that is the
/// stimulus 【P87a】-【P112a】 pinned, and the press transcription now reproduces it event
/// for event, which is exactly what "every pin above stayed where it was" proves — and the
/// frame body's `_ => fire_requested` branch turns that offer into a shell. This witness
/// answers "nothing", and the run is not a rounding difference: the first two deaths land
/// identically (they precede the first frame the re-offer was ever spent on), then the
/// trajectory separates and the lives get longer — **five** deaths inside the same 6,000
/// frames where the pinned run has six, the third life alone 619 frames longer, and the
/// wave counter 699 → 459 because the script simply has not scored enough to get through
/// its waves.
///
/// Pinned because "a legal player, not a bug" is only prose until the numbers are on the
/// table. These are measurements of this deterministic run, **not** of the Apple II — the
/// machine-side anchor for the underlying law is 【P175a】's death-frame witness, which read
/// the board's own latch back at `$59` after accepting the key.
#[test]
fn a_quiet_opening_key_moves_the_whole_run() {
    /// Which lives end, and when, with the re-offer taken out.
    const QUIET_DEATH_FRAMES: [u32; 5] = [1050, 2109, 3289, 4385, 5541];
    /// What each of those lives dies owning.
    const QUIET_DEATH_SCORES: [u16; 5] = [0, 1, 0, 0, 0];
    /// The wave counter the shorter scoring reaches, and the busiest each entity class got.
    const QUIET_MODE_COUNTER: u16 = 459;
    const QUIET_MAX_LIVE: [usize; 5] = [2, 4, 5, 0, 14];

    let mut game = cold_open();
    let run = ride(&mut game, RIDE_FRAMES, 0, Repress::No);
    let frames: Vec<u32> = run.deaths.iter().map(|death| death.frame).collect();
    let scores: Vec<u16> = run.deaths.iter().map(|death| death.score).collect();
    assert_eq!(
        frames, QUIET_DEATH_FRAMES,
        "which lives end, and when, for the quiet hand"
    );
    assert_eq!(
        scores, QUIET_DEATH_SCORES,
        "what the quiet hand dies owning"
    );
    assert_eq!(run.mode_counter, QUIET_MODE_COUNTER);
    assert_eq!(run.max_live, QUIET_MAX_LIVE);
    // ★Where the two runs separate is the claim itself: the first two deaths are shared
    // (nothing has been re-offered yet), and the third one is where the re-offer used to
    // buy a shell on the frame right after the second restart.
    assert_eq!(
        &frames[..2],
        &PIN_DEATH_FRAMES[..2],
        "the quiet hand is expected to agree with the pinned one until the first restart the
         re-offer was spent on; agreeing past that would mean this run is the same run"
    );
    assert!(
        frames[2] > PIN_DEATH_FRAMES[2],
        "one shell per life is worth {} frames here, so the quiet hand should live longer,
         not die at the same moment",
        frames[2] - PIN_DEATH_FRAMES[2]
    );
    assert_eq!(
        run.deaths.len(),
        QUIET_DEATH_FRAMES.len(),
        "the pinned run spends six lives in {RIDE_FRAMES} frames; this one spends {}",
        run.deaths.len()
    );
}

/// One life's end, as the run itself reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Death {
    /// The frame whose tick raised the restart latch.
    frame: u32,
    /// The score the life died with, as the printout shows it.
    score: u16,
    /// The high score in force at that print.
    high: u16,
    /// The HIRES page the life ended on — the residue the next life opens with.
    page: u32,
}

/// Everything a board-free ride leaves behind for a pin table to hold.
struct Ride {
    deaths: Vec<Death>,
    /// The HIRES digest after every frame, including the parked ones.
    digests: Vec<u32>,
    /// The full frame-boundary state after every frame (see [`frame_fingerprint`]).
    states: Vec<u64>,
    /// The same reading as of P111a, i.e. with the byte P112a added taken back out
    /// (see [`frame_fingerprint_p111a`]). Its pins are what separate "the reading
    /// got longer" from "the trajectory moved".
    states_p111a: Vec<u64>,
    /// The same readings with the wait flag's pre-【P229a】 name put back (see
    /// [`frame_fingerprint_pre_p229a`]) — the bridge that says the rename moved a name.
    states_pre_p229a: Vec<u64>,
    /// The pre-P112a reading with the pre-【P229a】 name put back (see
    /// [`frame_fingerprint_p111a_pre_p229a`]).
    states_p111a_pre_p229a: Vec<u64>,
    /// The tallest ground column this ride ever held, with the frame and column that set
    /// it (see [`ground_high_water`]) — 【P230a】's answer to "how close does a legal board
    /// come to walking a `$4D4A` index off its 16 entries".
    max_ground: (u8, u32, usize),
    /// The snapshot alone after every frame (see [`snapshot_fingerprint`]) - the
    /// part a save game built on [`Game::into_parts`] actually carries.
    snapshots: Vec<u64>,
    /// Frame boundaries where the printout the session shows is **not** what the
    /// live score pair would print: the page is stale memory, as on the machine.
    stale_prints: u32,
    /// Frame boundaries where the session had **no** printout mounted. A board-free
    /// ride authors one at its opening frame and never loses it, so this reads zero —
    /// and it is read, not asserted in prose, because [`Game::text`] is an `Option`
    /// and a ride that silently lost the page would otherwise keep passing every
    /// other witness in this module (P120a).
    pageless_frames: u32,
    /// The frames in which the mounted printout was **replaced**: the printout
    /// event. [`Game::text`] can move on exactly one kind of frame — the one whose
    /// [`Game::tick`] runs the warm-init boundary itself (【P86a】) — so this counter
    /// is the printout's write log, and [`Ride::printout_event_frames`] says which.
    printout_events: u32,
    /// Which frames those events landed on, for the law in
    /// [`the_printout_is_authored_once_and_replaced_once_per_death`].
    printout_event_frames: Vec<u32>,
    write_frames: u32,
    parked_frames: u32,
    distinct_sounds: usize,
    lit_flier_frames: u32,
    max_live: [usize; 5],
    final_high: u16,
    mode_counter: u16,
}

/// One number carrying the **whole** frame-boundary state: every snapshot field,
/// the text page if one is mounted, and the HIRES page.
///
/// The replay witness used to compare page digests alone, and that turned out to be
/// blind. A session re-seated with one snapshot field corrupted can go on printing
/// the same page for a long time, because most state reaches the page only
/// indirectly - `heli_mode_counter` has to run ~768 frames before it moves a wave -
/// so a page-only witness passes while the save game is already wrong. Reading the
/// state instead makes the witness grade the thing the claim is actually about.
/// The page digest is the single lossy part, folded in for size; nothing else here
/// is a projection.
fn frame_fingerprint(game: &Game) -> u64 {
    fold_reading(&format!("{:?}", game.snapshot()), game)
}

/// What every frame-boundary digest in this module folds, in this order: one
/// snapshot reading, then the mounted printout, then the HIRES digest. Split out so a
/// reading taken under an older `Debug` impl ([`frame_fingerprint_pre_p229a`]) folds
/// through **the same** rest of the state rather than a copy that can drift.
fn fold_reading(reading: &str, game: &Game) -> u64 {
    let mut hash = fold(SNAPSHOT_READING_SEED, reading.as_bytes());
    if let Some(text) = game.text() {
        hash = fold(hash, &text.displayed());
    }
    fold(hash, &game.page().page_digest().to_le_bytes())
}

/// 【P230a】Track the tallest ground column seen so far, frame by frame.
///
/// Two rules hang off the 16-entry stop-row table `PARA_STOP_ROW` (RAM `$4D4A`): the para
/// landing check indexes it with the **ground height** of the column being landed on, and
/// the walker's reseat indexes it with the height of the column it dug. Both sites in the
/// domain sit behind an `assert` that the height is `< 16`, which is a claim about what a
/// legal game can build — the ground table is RAM that the landing dig lowers, the safe
/// landing raises back, and the walker's reseat raises a neighbour, so nothing in the code
/// says a column cannot climb. Until now that bound was prose. This is the reading.
fn ground_high_water(game: &Game, frame: u32, mark: &mut (u8, u32, usize)) {
    for (column, height) in game.snapshot().ground.iter().enumerate() {
        if *height > mark.0 {
            mark.0 = *height;
            mark.1 = frame;
            mark.2 = column;
        }
    }
}

/// The seed every snapshot reading in this module starts from.
const SNAPSHOT_READING_SEED: u64 = 0xcbf2_9ce4_8422_2325;

/// The same reading without the printout or the page: what a save game made of
/// [`DomainSnapshot`] plus a [`crate::Screen`] is able to carry.
fn snapshot_fingerprint(snapshot: &DomainSnapshot) -> u64 {
    fold(SNAPSHOT_READING_SEED, format!("{snapshot:?}").as_bytes())
}

/// The frame reading **as of P111a**: the same text with the byte P112a added
/// (`DomainSnapshot::shell_window_tail`, RAM `$4340`) taken back out of the snapshot
/// reading.
///
/// A new field moves every fold in this module even when the ride changed nothing,
/// and "the reading got longer" must not be confused with "the trajectory moved" —
/// the second is a claim about the game, the first about a `Debug` impl. Stripping is
/// a fair separation here rather than a cover-up because that byte has exactly one
/// writer, `$6AFF LDA #$00` with `$6B01 STA $431D,X`: it is only ever written
/// **zero**, so a board-free ride that starts at zero can never move it. The machine
/// side of the same byte rides `sabotage-semantic`'s per-frame field census instead.
fn frame_fingerprint_p111a(game: &Game) -> u64 {
    let reading = strip_snapshot_field(&format!("{:?}", game.snapshot()), "shell_window_tail");
    fold_reading(&reading, game)
}

/// The ride read the way it read **before 【P229a】 renamed the wait flag** — the same
/// `Debug` text with the field's historical name put back ([`rename_snapshot_field`]).
///
/// A rename moves every digest in this module for exactly the reason an added byte moved
/// them at P112a: the reading folds the `Debug` text, and that text spells the field's
/// name. So the pre-rename pins ride on as live witnesses instead of being thrown away.
/// Reproducing them byte for byte is the whole point: had the ride's trajectory moved
/// along with the name, no amount of renaming would put those numbers back.
fn frame_fingerprint_pre_p229a(game: &Game) -> u64 {
    let stripped = rename_snapshot_field(
        &format!("{:?}", game.snapshot()),
        "awaits_key",
        "restart_pending",
    );
    fold_reading(&stripped, game)
}

/// The same bridge on the pre-P112a reading: take the byte P112a added back out, then put
/// the wait flag's pre-【P229a】 name back. Both older readings are reproducible at once.
fn frame_fingerprint_p111a_pre_p229a(game: &Game) -> u64 {
    let stripped = strip_snapshot_field(&format!("{:?}", game.snapshot()), "shell_window_tail");
    let reading = rename_snapshot_field(&stripped, "awaits_key", "restart_pending");
    fold_reading(&reading, game)
}

/// Take one field back out of a derived [`Debug`] rendering of a struct, byte-exact.
///
/// `Debug` for a struct renders `Name { a: 1, b: 2 }` in declaration order, so a field
/// added since a pin was taken contributes exactly `name: value, `. The value here is a
/// `u8`, whose `Debug` never contains `", "`, so the segment ends at the first separator
/// after it and the deletion reproduces the older rendering byte for byte — which is what
/// makes the pre-P112a pins reproducible rather than merely close. A field that vanished,
/// appeared twice, or became the last field trips an assert instead of silently folding a
/// different string.
fn strip_snapshot_field(reading: &str, field: &str) -> String {
    let marker = format!("{field}: ");
    let at = reading.find(&marker).unwrap_or_else(|| {
        panic!(
            "the snapshot reading stopped carrying {field}, so the pre-P112a pins are meaningless"
        )
    });
    assert_eq!(
        reading[at + marker.len()..].find(&marker),
        None,
        "{field} appears twice in the snapshot reading; the strip helper needs updating"
    );
    let value_start = at + marker.len();
    let value_end = reading[value_start..]
        .find(", ")
        .map(|offset| value_start + offset)
        .unwrap_or_else(|| {
            panic!("{field} became the last field; the strip helper needs updating")
        });
    let mut stripped = String::with_capacity(reading.len() - (value_end + 2 - at));
    stripped.push_str(&reading[..at]);
    stripped.push_str(&reading[value_end + 2..]);
    assert!(
        stripped.len() < reading.len(),
        "stripping {field} changed nothing"
    );
    stripped
}

/// Put a field's **historical name** back into a derived `Debug` rendering, byte-exact.
///
/// 【P229a】renamed `DomainSnapshot`'s wait flag `restart_pending` -> `awaits_key` on the
/// strength of a measurement, and no rule. The readings here hash the `Debug` text, and
/// that text spells the name, so the rename moves every digest while moving no state.
/// Restoring the old token reproduces the older rendering exactly, because a rename
/// changes nothing else in it: same declaration order, same value text. The guards are
/// live — a field that vanished, appears twice, or already carries the historical name
/// trips an assert instead of silently folding a different string.
fn rename_snapshot_field(reading: &str, current: &str, historical: &str) -> String {
    let marker = format!("{current}: ");
    let older = format!("{historical}: ");
    let hits = reading.matches(&marker).count();
    assert_eq!(
        hits, 1,
        "{current} appeared {hits} times in the snapshot reading; the rename bridge needs updating"
    );
    assert_eq!(
        reading.matches(&older).count(),
        0,
        "the reading already carries {historical}, so the rename bridge points the wrong way"
    );
    let renamed = reading.replace(&marker, &older);
    assert_ne!(
        renamed, *reading,
        "putting {historical} back changed nothing"
    );
    renamed
}

/// FNV-1a, 64-bit.
fn fold(mut hash: u64, bytes: &[u8]) -> u64 {
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// Ride `frames` frames of the scripted player, starting at frame number
/// `frame0` (only the script cares). The session answers its own key loops:
/// a parked pass reports [`RestartOutcome::StillWaiting`] and must change
/// nothing, then a press of the steer key restarts the world in place.
///
/// P177a: the keyboard reaches the session as **presses** only — [`Game::press_key`] when the
/// script says a key, [`Game::tick`] to run the frame, [`Game::restart_from_press_by_hand`]
/// at every key loop — where before it was a byte this function maintained by hand. The
/// stimulus is unchanged and the unchanged pins are the evidence; see [`Repress`] for the one
/// frame class where the old byte meant more than the code alone (the frame after a restart).
fn ride(game: &mut Game, frames: u32, frame0: u32, repress: Repress) -> Ride {
    // Set when a life has just been opened by a press and the hand still owes that one
    // extra offer [`Repress::Yes`] describes. [`scripted_key`] outranks it, exactly as the
    // old single `latched` slot let the script's key overwrite the steer byte.
    let mut owed = false;
    let mut deaths = Vec::new();
    let mut digests = Vec::with_capacity(frames as usize);
    let mut states = Vec::with_capacity(frames as usize);
    let mut states_p111a = Vec::with_capacity(frames as usize);
    let mut states_pre_p229a = Vec::with_capacity(frames as usize);
    let mut states_p111a_pre_p229a = Vec::with_capacity(frames as usize);
    let mut snapshots = Vec::with_capacity(frames as usize);
    let mut stale_prints = 0u32;
    let mut pageless_frames = 0u32;
    let mut printout_event_frames: Vec<u32> = Vec::new();
    let mut write_frames = 0u32;
    let mut parked_frames = 0u32;
    let mut sounds = std::collections::BTreeSet::new();
    let mut lit_flier_frames = 0u32;
    let mut max_live = [0usize; 5];
    let mut max_ground = (0u8, 0u32, 0usize);
    let mut high_water = game.snapshot().high_score.value();
    let mut parked = 0u32;

    for index in 0..frames {
        let frame = frame0 + index;
        let snapshot = game.snapshot();
        sounds.insert(snapshot.sound_pair);
        snapshots.push(snapshot_fingerprint(snapshot));
        if let Some(printed) = game.text() {
            let mut fresh = TextPage::new();
            fresh.print_title(snapshot.score, snapshot.high_score);
            stale_prints += u32::from(printed.displayed() != fresh.displayed());
        }
        pageless_frames += u32::from(game.text().is_none());
        let live = [
            snapshot.shells.iter().filter(|s| s.active != 0).count(),
            snapshot.fliers.iter().filter(|f| f.status != 0).count(),
            snapshot.paras.iter().filter(|p| p.status != 0).count(),
            snapshot.bombs.iter().filter(|b| b.status != 0).count(),
            snapshot.shrapnel.iter().filter(|s| s.status != 0).count(),
        ];
        for (slot, count) in max_live.iter_mut().zip(live) {
            *slot = (*slot).max(count);
        }
        lit_flier_frames += u32::from(
            snapshot
                .fliers
                .iter()
                .any(|flier| flier.status != 0 && flier.old_status != 0),
        );
        assert!(
            snapshot.high_score.value() >= high_water,
            "frame {frame}: the high score fell from {high_water} to {}",
            snapshot.high_score.value()
        );
        high_water = snapshot.high_score.value();

        let before_page = game.page().page_digest();
        let before_text = game.text().map(|text| text.displayed());

        if snapshot.awaits_key {
            if parked < PARKED_PER_DEATH {
                parked += 1;
                parked_frames += 1;
                assert_eq!(
                    // The accepted key's strobe was spent by the pass that died with the
                    // frame body's `$4173`, so a pass with nobody pressing answers from the
                    // bare code the latch keeps: [`RestartOutcome::StillWaiting`].
                    game.restart_from_press_by_hand([0, 0], 0, [false, false]),
                    RestartOutcome::StillWaiting,
                    "frame {frame}: the key loop ran a frame body it does not have"
                );
                assert_eq!(
                    game.page().page_digest(),
                    before_page,
                    "frame {frame}: a parked key-loop pass drew or erased"
                );
                assert_eq!(
                    game.text().map(|text| text.displayed()),
                    before_text,
                    "frame {frame}: a parked key-loop pass printed"
                );
                digests.push(game.page().page_digest());
                states.push(frame_fingerprint(game));
                states_p111a.push(frame_fingerprint_p111a(game));
                states_pre_p229a.push(frame_fingerprint_pre_p229a(game));
                states_p111a_pre_p229a.push(frame_fingerprint_p111a_pre_p229a(game));
                ground_high_water(game, frame, &mut max_ground);
                continue;
            }
            // The life is over and the death frame has already printed (P86a):
            // the printout must be the live pair, and printable text.
            let printed = game
                .text()
                .unwrap_or_else(|| panic!("frame {frame}: the death frame printed nothing"))
                .displayed();
            let score = game.snapshot().score;
            let high = game.snapshot().high_score;
            let mut expected = TextPage::new();
            expected.print_title(score, high);
            assert_eq!(
                printed,
                expected.displayed(),
                "frame {frame}: the printout is not the live score pair"
            );
            assert!(
                printed.iter().all(|cell| cell & 0x80 != 0),
                "frame {frame}: a printed cell lost bit 7, which Apple II text needs to be lit"
            );
            deaths.push(Death {
                frame,
                score: score.value(),
                high: high.value(),
                page: before_page,
            });
            parked = 0;
            // A **new** press opens the next life: the key that died with the last one has
            // been spent (`$404B`), so the hand has to press again — which is what
            // 【P175a】's death-frame law says the board does, and what the old hand-typed
            // `latched = STEER_KEY` silently did not (it left the strobe armed one more
            // frame, i.e. a fire the loop had already paid for).
            game.press_key(STEER_CODE);
            assert_eq!(
                game.restart_from_press_by_hand([0, 0], 0, [false, false]),
                RestartOutcome::Restarted,
                "frame {frame}: the steer key was refused after a death"
            );
            owed = repress == Repress::Yes;
            printout_event_frames
                .extend((game.text().map(|text| text.displayed()) != before_text).then_some(frame));
            digests.push(game.page().page_digest());
            states.push(frame_fingerprint(game));
            states_p111a.push(frame_fingerprint_p111a(game));
            states_pre_p229a.push(frame_fingerprint_pre_p229a(game));
            states_p111a_pre_p229a.push(frame_fingerprint_p111a_pre_p229a(game));
            ground_high_water(game, frame, &mut max_ground);
            continue;
        }

        if let Some(key) = scripted_key(frame) {
            game.press_key(key);
        } else if owed {
            game.press_key(STEER_CODE);
        }
        owed = false;
        // The scripted player's paddle stays parked at count 0; only the keyboard half
        // comes from the hand, which is the whole claim of this call ([`Game::tick`]).
        game.tick(0, [false, false]);
        let after = game.page().page_digest();
        write_frames += u32::from(after != before_page);
        printout_event_frames
            .extend((game.text().map(|text| text.displayed()) != before_text).then_some(frame));
        digests.push(after);
        states.push(frame_fingerprint(game));
        states_p111a.push(frame_fingerprint_p111a(game));
        states_pre_p229a.push(frame_fingerprint_pre_p229a(game));
        states_p111a_pre_p229a.push(frame_fingerprint_p111a_pre_p229a(game));
        ground_high_water(game, frame, &mut max_ground);
    }

    Ride {
        deaths,
        digests,
        states,
        states_p111a,
        states_pre_p229a,
        states_p111a_pre_p229a,
        snapshots,
        stale_prints,
        pageless_frames,
        printout_events: printout_event_frames.len() as u32,
        printout_event_frames,
        write_frames,
        parked_frames,
        distinct_sounds: sounds.len(),
        lit_flier_frames,
        max_live,
        max_ground,
        final_high: game.snapshot().high_score.value(),
        mode_counter: game.snapshot().heli_mode_counter,
    }
}

/// The ride, measured (not estimated): every number below is a reading of this
/// deterministic run, and a silent move in any of them means a rule, an order, or
/// a gate changed. The machine-side witnesses in `sabotage-semantic` are what tie
/// these readings to the Apple II; what they do **not** cover is a run this long,
/// so a divergence that only shows up over six lives would be caught here first
/// and could then be re-checked against the board.
const PIN_DEATH_FRAMES: [u32; 6] = [1050, 2109, 2670, 3479, 4572, 5301];
/// The score each of those six lives died with. Two of them are not zero: the
/// scripted player's fire key did kill something, so the printouts below are not
/// all the same page and the reprint is not being graded against a constant.
const PIN_DEATH_SCORES: [u16; 6] = [0, 1, 0, 2, 0, 0];
/// The HIRES page each life ended on — the residue the next life opens with.
const PIN_DEATH_PAGES: [u32; 6] = [
    3_190_923_718,
    3_872_224_628,
    3_269_983_829,
    16_369_224,
    2_395_151_367,
    2_502_420_013,
];
/// The page the run leaves behind after 6,000 frames.
const PIN_FINAL_PAGE: u32 = 1_894_730_493;
/// Frames that changed the page, frames spent parked in a key loop, distinct
/// sound pairs seen, frames with a flier drawn on two consecutive frames, and
/// the most shells / fliers / paras / bombs / shrapnel ever live at once.
const PIN_WRITE_FRAMES: u32 = 5_571;
const PIN_LIT_FLIER_FRAMES: u32 = 4_088;
const PIN_DISTINCT_SOUNDS: usize = 24;
/// Shells / fliers / paras / **bombs** / shrapnel, most live at once.
///
/// The zero in the fourth slot is a reading, not a hole in the model: a bomb can
/// only drop during the **bomber phase** (`$6928`, [`crate::rules::bomb_drop_gate_open`]),
/// and that phase opens at the wave flip — six waves, one per ~768 frames of
/// `heli_mode_counter` (`$42E3:$42E2`), so ~4,608 frames *without dying*, while
/// `init_game` zeroes the counter on every restart. This script's lives end at
/// ~1,050 frames, so the phase is unreachable from here — which is exactly why
/// the board-side rides seed a bomber wave (`seed_bomber_wave`) instead of waiting
/// for one. Open question this pins down rather than hides: **what does a natural
/// game have to look like before it ever drops a bomb**, given that the gun died
/// six times in this run with no bomb on the board.
const PIN_MAX_LIVE: [usize; 5] = [3, 4, 7, 0, 14];
/// The difficulty-progression counter, still counting after six lives.
const PIN_MODE_COUNTER: u16 = 699;
/// The whole frame-boundary state at the end of the ride, and how many of the
/// 6,000 boundaries were distinct. The count is the witness's own non-vacuity:
/// a reading that changed only on the 6 restarts would pin nothing.
// 【P90a】re-pinned: `DomainSnapshot` gained `printout`, and the reading hashes
// the snapshot's Debug — the pre-P90a value (4_011_990_053_542_839_233) is not
// reproducible under the extended contract.
// 【P112a】re-pinned again for the same reason: the snapshot gained the `$4340`
// tail byte (`shell_window_tail`), which this reading hashes. Unlike P90a, the
// displaced value survives as a live pin — see [`PIN_FINAL_STATE_P111A`] — because
// P112a moved the **frame path** as well as the reading, and the ride has to be
// shown to have not moved.
// 【P229a】re-pinned for a **name**, not a rule: this reading folds the snapshot's
// `Debug` text, and P229a renamed the wait flag that text spells. The displaced pair is
// kept alive as [`PIN_FINAL_STATE_PRE_P229A`] / [`PIN_DISTINCT_STATES_PRE_P229A`] and
// reproduces byte-for-byte out of the renamed snapshot — see the bridge in
// [`six_board_free_lives_print_the_score_they_died_with`] — which is what licenses these
// two to move at all. Both **counts** stayed put — a relabel renames every reading the
// same way, so it cannot merge two of them — which is a second, independent sign that
// only the spelling moved.
const PIN_FINAL_STATE: u64 = 187_431_159_768_285_327;
const PIN_DISTINCT_STATES: usize = 5_982;
/// The ride read the way P111a read it — the same `Debug` text with the byte P112a
/// added taken back out ([`frame_fingerprint_p111a`]) — and the count of distinct
/// readings under that older, shorter reading.
///
/// These two numbers are the separation the fold re-pin would otherwise destroy: the
/// pre-P112a value reproducing exactly says the six lives, their frames, their score
/// pages, and every page digest still come out where P111a left them, i.e. wiring the
/// `$6AE2` kill scan into the frame body moved no state on this ride. The count riding
/// along is the witness that the stripped reading is not a degenerate one.
// 【P229a】re-pinned with the pair above, for the same reason: the older reading folds
// the same `Debug` text, so it spells the same renamed flag. Its pre-rename values ride
// on as [`PIN_FINAL_STATE_P111A_PRE_P229A`] / [`PIN_DISTINCT_STATES_P111A_PRE_P229A`].
const PIN_FINAL_STATE_P111A: u64 = 12_275_570_029_000_279_931;
const PIN_DISTINCT_STATES_P111A: usize = 5_982;

/// The two readings above **as they read before 【P229a】 renamed the wait flag**, reached
/// by putting the historical field name back into the `Debug` text
/// ([`frame_fingerprint_pre_p229a`], [`frame_fingerprint_p111a_pre_p229a`]).
///
/// These are the rename's teeth. A rename is a claim about a `Debug` impl, and a claim
/// about a `Debug` impl must be separable from a claim about the game: reproducing both
/// pre-rename digests exactly says the six lives, the frames they end on, the score pages
/// they print, every page digest and both full-state readings come out where P228a left
/// them. Had the ride moved, renaming the field could not put these numbers back.
const PIN_FINAL_STATE_PRE_P229A: u64 = 7_318_575_651_520_553_909;
const PIN_DISTINCT_STATES_PRE_P229A: usize = 5_982;
const PIN_FINAL_STATE_P111A_PRE_P229A: u64 = 7_851_826_885_677_602_913;
const PIN_DISTINCT_STATES_P111A_PRE_P229A: usize = 5_982;
/// 【P230a】The tallest ground column this 6,000-frame, six-life board-free ride ever
/// held, with the frame and column that set it. Measured, not declared: it is the reading
/// that says how much room the domain's two `assert`s on the 16-entry stop-row table
/// actually have when nothing is watching over the domain's shoulder.
/// ★Measured 【P230a】: **4, on frame 0, in column 17** — the crown `init_game` paints, and
/// as tall as the ground got across all 6,000 frames and six lives. Same triple the
/// machine-verified ride reports, from the other side of the wall.
const PIN_MAX_GROUND: (u8, u32, usize) = (4, 0, 17);
/// Frame boundaries where the printout the session holds is not what the live
/// score pair prints — i.e. the 40-column page is **stale memory**, exactly as the
/// machine's `$0400-$07FF` is stale during play (no store into it while a game
/// runs, per `domain_text_author_tests`). Over a third of the ride is spent
/// showing a score that is no longer the live one, so the printout is state, and
/// it is state that [`crate::DomainSnapshot`] does not carry.
const PIN_STALE_PRINT_FRAMES: u32 = 2_178;

#[test]
fn six_board_free_lives_print_the_score_they_died_with() {
    let mut game = cold_open();
    let run = ride(&mut game, RIDE_FRAMES, 0, Repress::Yes);

    let frames: Vec<u32> = run.deaths.iter().map(|death| death.frame).collect();
    let scores: Vec<u16> = run.deaths.iter().map(|death| death.score).collect();
    let pages: Vec<u32> = run.deaths.iter().map(|death| death.page).collect();
    assert_eq!(frames, PIN_DEATH_FRAMES, "which lives end, and when");
    assert_eq!(scores, PIN_DEATH_SCORES, "what each life dies owning");
    assert_eq!(pages, PIN_DEATH_PAGES, "the page each life ends on");
    assert_eq!(
        *run.digests.last().expect("the ride ran"),
        PIN_FINAL_PAGE,
        "the page the ride ends on"
    );
    assert_eq!(
        (run.write_frames, run.distinct_sounds, run.mode_counter),
        (PIN_WRITE_FRAMES, PIN_DISTINCT_SOUNDS, PIN_MODE_COUNTER),
        "the ride painted nothing, played nothing, or progressed nothing"
    );
    assert_eq!(
        run.parked_frames,
        u32::from(PARKED_PER_DEATH as u8) * PIN_DEATH_FRAMES.len() as u32,
        "every death should have been parked on, and nothing else parked"
    );
    assert_eq!(
        run.max_live, PIN_MAX_LIVE,
        "the entity classes the run reached"
    );
    // 【P230a】the same ceiling read on the ride nobody reconciles against a board: the
    // domain's own longest run, where nothing reconciles it to a board. The assert below is
    // the safety half — it would fire the moment a legal game outgrew the table — so what
    // this pair adds is the *distance*: measured headroom, and which way the ride moves.
    assert_eq!(
        run.max_ground, PIN_MAX_GROUND,
        "the board-free ride's ground ceiling moved: column {} reached height {} at frame {}          (was {:?}) — the city grew taller than this batch measured",
        run.max_ground.2,
        run.max_ground.0,
        run.max_ground.1,
        PIN_MAX_GROUND
    );
    assert!(
        run.max_ground.0 < crate::PARA_STOP_ROW.len() as u8,
        "the ride reached ground height {}, which the stop-row table has no entry for",
        run.max_ground.0
    );
    assert!(
        run.lit_flier_frames >= PIN_LIT_FLIER_FRAMES,
        "the fliers were drawn on {} frames, not a live game's {}",
        run.lit_flier_frames,
        PIN_LIT_FLIER_FRAMES
    );

    let mut distinct = run.states.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(
        run.states[run.states.len() - 1],
        PIN_FINAL_STATE,
        "the state the ride ends in is not the pinned one"
    );
    assert_eq!(
        distinct.len(),
        PIN_DISTINCT_STATES,
        "the state reading this ride pinned is not as discriminating as it was"
    );
    // The same ride under the pre-P112a reading: P112a wired the kill scan into the
    // frame body and the reading gained a byte at the same time, and these two pins
    // are what say the first changed nothing while the second only got longer.
    let mut distinct_p111a = run.states_p111a.clone();
    distinct_p111a.sort_unstable();
    distinct_p111a.dedup();
    assert_eq!(
        run.states_p111a[run.states_p111a.len() - 1],
        PIN_FINAL_STATE_P111A,
        "the ride's trajectory moved: read without the P112a byte, it no longer ends          where P111a left it - the frame-body change is not state-neutral"
    );
    assert_eq!(
        distinct_p111a.len(),
        PIN_DISTINCT_STATES_P111A,
        "the pre-P112a reading stopped discriminating the ride it was pinned on"
    );
    // 【P229a】's own teeth: the four pins above moved because the reading spells a field
    // name. Put the historical name back and both older readings reproduce their
    // pre-rename numbers exactly, which is the only thing that makes re-pinning them a
    // measurement rather than a re-tune.
    let mut distinct_pre = run.states_pre_p229a.clone();
    distinct_pre.sort_unstable();
    distinct_pre.dedup();
    let mut distinct_pre_p111a = run.states_p111a_pre_p229a.clone();
    distinct_pre_p111a.sort_unstable();
    distinct_pre_p111a.dedup();
    assert_eq!(
        run.states_pre_p229a[run.states_pre_p229a.len() - 1],
        PIN_FINAL_STATE_PRE_P229A,
        "the rename bridge does not reproduce P228a's end-of-ride digest: 【P229a】 moved          the ride, not just the field's name"
    );
    assert_eq!(
        distinct_pre.len(),
        PIN_DISTINCT_STATES_PRE_P229A,
        "the renamed reading discriminates {}/{} boundaries where P228a read {} — the          rename was not state-neutral",
        distinct.len(),
        run.states.len(),
        PIN_DISTINCT_STATES_PRE_P229A
    );
    assert_eq!(
        run.states_p111a_pre_p229a[run.states_p111a_pre_p229a.len() - 1],
        PIN_FINAL_STATE_P111A_PRE_P229A,
        "read the way P111a read it and with the pre-P229a name, the ride no longer ends          where P228a left it"
    );
    assert_eq!(
        distinct_pre_p111a.len(),
        PIN_DISTINCT_STATES_P111A_PRE_P229A,
        "the pre-P112a + pre-P229a reading stopped discriminating the ride it was pinned on"
    );
    assert_eq!(
        run.stale_prints, PIN_STALE_PRINT_FRAMES,
        "the printout a session carries is stale on a third of its frames; if that changed, \
         something now refreshes it - and the save-game hole below may have closed"
    ); // The non-vacuous parts, spelled out so the pin table cannot hide them.
    assert!(
        scores.iter().any(|score| *score != 0),
        "a ride in which nothing ever dies scoring cannot test what gets printed"
    );
    assert!(
        scores.windows(2).any(|pair| pair[0] != pair[1]),
        "the six deaths should not all print the same page"
    );
    assert_eq!(
        run.deaths
            .iter()
            .map(|death| death.high)
            .collect::<Vec<_>>(),
        vec![SAVED_HIGH.value(); PIN_DEATH_FRAMES.len()],
        "no life beat the restored high score, so the printed high is the saved one"
    );
    assert_eq!(
        run.final_high,
        SAVED_HIGH.value(),
        "six lives scoring a handful of points never beat the saved high score: the frame by \
         frame monotonicity says it never fell, and this says there was never anything to promote"
    );
    // Two different scores really do print two different pages — otherwise the
    // "the printout is the live pair" assertion above would be vacuous.
    let mut zero = TextPage::new();
    zero.print_title(Bcd16::ZERO, SAVED_HIGH);
    let mut one = TextPage::new();
    one.print_title(Bcd16::from_value(1), SAVED_HIGH);
    assert_ne!(
        zero.displayed(),
        one.displayed(),
        "the score digits are not on the page the death prints"
    );
}

/// The replay half of the same claim, and the one a front end actually needs: the
/// state at a frame boundary is a save game. Two cold opens of the same script are
/// identical frame by frame, and a session re-seated mid-run with
/// [`Game::into_parts`]/[`Game::new`] keeps playing the same game across the death
/// boundary that falls inside the tail — in state, not just in what the page looks
/// like. The one exception is measured rather than glossed: the printout is not in
/// the snapshot, so the re-seated session is blind for the frames up to the death
/// reprint.
#[test]
fn a_board_free_ride_replays_itself_state_after_state() {
    const REPLAY_FRAMES: u32 = 2_000;
    /// Deliberately before the first death (the latch rises at frame 1046), so the
    /// tail crosses it.
    const FORK_AT: u32 = 1_000;
    /// 【P90a】The dropped printout is no longer droppable: the fork instant's
    /// snapshot carries the attract claim, so the re-seated session shows the
    /// same page from the first boundary. Zero lost frames *is* the claim's
    /// teeth — the pre-P90a pin here was 46 (the fork to the death reprint).
    const PIN_PRINT_LOSS_FRAMES: usize = 0;

    let mut whole = cold_open();
    let first = ride(&mut whole, REPLAY_FRAMES, 0, Repress::Yes);
    assert!(
        !first.deaths.is_empty(),
        "the replay would be vacuous without a death inside it"
    );

    let mut repeat = cold_open();
    let second = ride(&mut repeat, REPLAY_FRAMES, 0, Repress::Yes);
    assert_eq!(
        first.digests, second.digests,
        "the same script and start state did not produce the same page"
    );
    assert_eq!(
        first.deaths, second.deaths,
        "the same script and start state did not end the same lives"
    );
    assert_eq!(
        first.states, second.states,
        "the same script left a different state, even where the page looked the same"
    );

    // --- hand a running session through the save-game boundary and back ---
    let mut head = cold_open();
    let before = ride(&mut head, FORK_AT, 0, Repress::Yes);
    assert_eq!(
        before.digests,
        first.digests[..FORK_AT as usize],
        "the head of the split run left the whole run"
    );
    assert_eq!(
        frame_fingerprint(&head),
        first.states[FORK_AT as usize - 1],
        "the fork instant is not a frame boundary the unbroken run also stood at"
    );
    let carried_text = head.text().cloned();
    let (snapshot, page) = head.into_parts();
    // What the boundary promises to carry, compared byte for byte instead of
    // through a digest: a field lost on the round trip is silent otherwise.
    let (carried_snapshot, carried_page) = (snapshot.clone(), page.clone());
    let mut tail = Game::new(snapshot, page);
    assert_eq!(
        tail.snapshot(),
        &carried_snapshot,
        "[`Game::into_parts`] and [`Game::new`] did not hand back the same world"
    );
    assert_eq!(
        tail.page().page(),
        carried_page.page(),
        "the save game lost a HIRES byte on the round trip"
    );
    let reseeded_text = tail.text().cloned();

    let after = ride(&mut tail, REPLAY_FRAMES - FORK_AT, FORK_AT, Repress::Yes);
    assert_eq!(
        after.digests,
        first.digests[FORK_AT as usize..],
        "a session re-seated at frame {FORK_AT} did not replay the rest of the ride"
    );
    // The teeth the page-only witness lacked. A page digest cannot see a snapshot
    // field that needs hundreds of frames to reach the page, so the old witness
    // compared what the run *looks like*; this compares what it *is*, which is the
    // difference between a replay witness and a tautology.
    assert_eq!(
        after.snapshots,
        first.snapshots[FORK_AT as usize..],
        "a session re-seated at frame {FORK_AT} drifted in state the page cannot show"
    );
    // 【P90a】the boundary loses nothing any more, and the claim is measured, not
    // argued: the snapshot carries the attract pair, [`Game::new`] rebuilds the
    // page from it, and the rebuilt page equals the page the unbroken session
    // carried - byte for byte over the displayed cells. If `Game::new` ignored
    // the claim this equality is the first thing to go red (the pre-P90a witness
    // asserted the opposite here: a pageless adoption and a 46-frame loss).
    assert!(
        carried_text.is_some(),
        "the unbroken session should have carried a printout into the fork"
    );
    assert_eq!(
        reseeded_text.as_ref(),
        carried_text.as_ref(),
        "adoption did not rebuild the claimed page from the snapshot"
    );
    let lost: Vec<u32> = (0..after.states.len())
        .filter(|i| after.states[*i] != first.states[FORK_AT as usize + *i])
        .map(|i| FORK_AT + u32::try_from(i).expect("frame count fits a u32"))
        .collect();
    assert_eq!(
        lost.len(),
        PIN_PRINT_LOSS_FRAMES,
        "the printout a save game drops is now visible for {} frames instead of {PIN_PRINT_LOSS_FRAMES}",
        lost.len()
    );
    assert_eq!(
        (lost.first().copied(), lost.last().copied()),
        (None, None),
        "with an empty census there can be no first or last lost frame"
    );
    assert_eq!(
        after.deaths.len(),
        first.deaths.iter().filter(|d| d.frame >= FORK_AT).count(),
        "the split ride ended a different number of lives after the fork"
    );
}

/// 【P120a】The printout is a **once-authored, once-per-death event**, read off the
/// board-free ride instead of asserted in prose.
///
/// [`Game::text`] is an `Option`, and two kinds of caller live on whichever side of
/// that `Option` a frame falls. A save game built on [`Game::into_parts`] loses the
/// page, and [`a_board_free_ride_replays_itself_state_after_state`] counts how long
/// it stays lost. The rides in `sabotage-semantic` do the opposite: they read the
/// mounted page as a **prediction** — every boundary they close compares the
/// session's own 960 displayed cells against the board's — and that is only a
/// two-sided claim on a frame where a page is mounted at all. Until this batch that
/// "on a frame where…" rested on the harness noticing, not on the domain.
///
/// So the law is stated where it belongs, on the domain's own ride:
///
/// * a session that has played its opening frame mounts a printout and **nothing
///   clears it** — `pageless_frames` reads zero across all six lives;
/// * the only frames that **replace** it are the frames whose [`Game::tick`] runs
///   the warm-init boundary (【P86a】): exactly one per death, landing on the frame
///   *before* the ride records that death, because the frame body that dies raises
///   [`DomainSnapshot::awaits_key`] and prints in the same frame.
///
/// What this does **not** prove: that the page matches the Apple II's `$0400-$07FF`.
/// That is the `sabotage-semantic` rides' claim, and they close it cell by cell
/// against the board; this witness only fixes *when the domain is allowed to change
/// its own mind about the page*.
#[test]
fn the_printout_is_authored_once_and_replaced_once_per_death() {
    /// The frame a death is recorded on, minus the frame whose `tick` died: the
    /// dying frame body prints, then the key loop spins `PARKED_PER_DEATH` parked
    /// passes, and only on the following frame does this ride record the death.
    const DEATH_RECORD_DELAY: u32 = PARKED_PER_DEATH + 1;
    let mut game = cold_open();
    assert!(
        game.text().is_some(),
        "the opening frame mounted no printout, so the ride below would measure nothing"
    );
    let opening_pair = (
        game.snapshot().score.value(),
        game.snapshot().high_score.value(),
    );
    let run = ride(&mut game, RIDE_FRAMES, 0, Repress::Yes);
    assert_eq!(
        run.pageless_frames, 0,
        "a board-free ride rode {} boundaries without a printout: the page is authored at \
         the opening frame and nothing in a frame body clears it",
        run.pageless_frames
    );
    // Which deaths are *visible*: `print_title` is a pure function of the score pair,
    // so a death that dies with the pair already mounted reprints byte-identical
    // bytes and moves nothing (【P84a】 states this for the machine's reboot; this is
    // the same fact read off the domain's own page).
    let mut visible: Vec<u32> = Vec::new();
    let mut mounted = opening_pair;
    for death in &run.deaths {
        let printed = (death.score, death.high);
        if printed != mounted {
            visible.push(death.frame - DEATH_RECORD_DELAY);
            mounted = printed;
        }
    }
    assert_eq!(
        run.printout_event_frames,
        visible,
        "the printout moved on {} frames, the deaths explain {} of them: every visible \
         replacement must belong to a dying frame, and every dying frame whose score pair \
         differs must show",
        run.printout_event_frames.len(),
        visible.len()
    );
    assert_eq!(
        run.printout_events as usize,
        visible.len(),
        "the event counter and the event ledger disagree"
    );
    assert!(
        run.deaths.len() > visible.len(),
        "with no invisible reprint this witness would not be separating an event from a byte"
    );
    println!(
        "printout law: authored at frame 0 and never cleared across {} boundaries; replaced \
         on {} of {} deaths at {:?} ({} reprints were byte-identical because the score pair \
         was already mounted: opening {:04}/{:04}, deaths {:?})",
        RIDE_FRAMES,
        visible.len(),
        run.deaths.len(),
        run.printout_event_frames,
        run.deaths.len() - visible.len(),
        opening_pair.0,
        opening_pair.1,
        run.deaths
            .iter()
            .map(|death| (death.frame, death.score))
            .collect::<Vec<_>>()
    );
}

/// ★【P180a】The restart frame's body runs on **this session's latch**, and the byte door is
/// still a door — both halves matter, so this witness compares three openings of one and the
/// same life.
///
/// The machine spends the accepted key's strobe twice before the restart frame's body reads
/// `$C000` (`$404B` in the wait loop, `$4173` inside the body), so the board answers the rest of
/// that frame with the **bare code** — a byte that asks for nothing. ★【P186a】 moved where a byte can
/// be named at all: the press door ([`Game::restart_from_press_by_hand`]) has no byte parameter any
/// more, so the only way to hand the body a byte is [`Game::restart_after_death`], the machine-shaped
/// door. The difference is observable, because a strobed byte that reaches the body falls into its
/// `_ => fire_requested` branch and asks for a shot — and since 【P186a】 the three doors below differ
/// in **one** degree of freedom (the body's byte), because all three take the loop's byte from the
/// same latch.
#[test]
fn the_restart_bodies_on_the_latch_not_on_the_callers_byte() {
    let shells = |game: &Game| {
        game.snapshot()
            .shells
            .iter()
            .filter(|s| s.active != 0)
            .count()
    };

    // Door A — the hand: the press plus the paddle half, no byte named anywhere.
    let mut hand = Game::attract(SAVED_HIGH);
    hand.press_key(STEER_CODE);
    assert_eq!(
        hand.restart_from_press_by_hand([0, 0], 0, [false, false]),
        RestartOutcome::Restarted,
        "the hand door still has to open the life"
    );

    // Door B1 — the byte door fed the byte a witness reads if it looks at `$C000` **before**
    // `$404B` spends the strobe: the accepted key with bit 7 still armed.
    let mut strobed = Game::attract(SAVED_HIGH);
    strobed.press_key(STEER_CODE);
    let strobed_loop = strobed.keyboard_reading();
    assert_eq!(
        strobed.restart_after_death(
            RestartInput {
                keyboard: strobed_loop,
                paddle_counts: [0, 0],
            },
            GunInput {
                keyboard: STEER_KEY,
                ..GunInput::default()
            },
        ),
        RestartOutcome::Restarted,
        "the machine-shaped door has to accept the same key, or the two sides are not comparable"
    );

    // Door B2 — the byte door fed a quiet zero, which is the shape every ride's opening used
    // before its opening could move to the hand.
    let mut quiet = Game::attract(SAVED_HIGH);
    quiet.press_key(STEER_CODE);
    let quiet_loop = quiet.keyboard_reading();
    assert_eq!(
        quiet.restart_after_death(
            RestartInput {
                keyboard: quiet_loop,
                paddle_counts: [0, 0],
            },
            GunInput::default(),
        ),
        RestartOutcome::Restarted,
        "a quiet byte at the machine-shaped door still opens the life"
    );

    // Half 1 — the hand and the quiet byte door open **one and the same** life. This is the
    // machine-free reason the rides could move their openings to the hand without a single
    // pinned number moving.
    assert_eq!(
        shells(&hand),
        shells(&quiet),
        "the hand door and a quiet byte door disagree about how many shells the restart frame has"
    );
    assert_eq!(
        frame_fingerprint(&hand),
        frame_fingerprint(&quiet),
        "a hand's opening is no longer the state the byte door's opening produced"
    );

    // Half 2 — the byte door still bites: bit 7 is a **request**, not decoration, so handing the
    // body the still-strobed byte buys the life a shot the latch never asked for. The hand door
    // cannot be talked into that, which is the point of it existing.
    assert_eq!(
        shells(&hand),
        0,
        "the restart frame's body asked for a shot on a door that named no byte: the latch is no \
         longer answering with the bare code"
    );
    assert!(
        shells(&strobed) > shells(&hand),
        "a strobed byte handed to the body no longer fires — either the fire branch moved, or the \
         byte door has quietly stopped reading the caller's byte, and then the door should be gone \
         rather than lying (strobed: {}/hand: {})",
        shells(&strobed),
        shells(&hand)
    );
    assert_ne!(
        frame_fingerprint(&strobed),
        frame_fingerprint(&hand),
        "the two doors now open the same life, so this witness has stopped telling them apart"
    );
}

/// ★【P185a】The restart frame with **knobs** in it: which knob the body reads is load-bearing, and
/// the answer is the reload tail's, not the dead session's.
///
/// [`Game::restart_from_press_at_positions`] takes two positions and no port index, which means the
/// crate has to answer 【P134a】/【P137a】's question itself: the tail writes `$42DE` twice
/// (`← 0`, read; `← 1`, read) before the body runs, so the body reads port
/// [`RELOAD_TAIL_BODY_PADDLE`]. A caller *could* ask the more obvious question — "which port was
/// this session reading when it died" — and that is a different question, so this witness asks both
/// and shows the two answers open different lives. It is the domain-side half of
/// `sabotage-semantic`'s `a_whole_life_rides_on_positions_alone`, which dies a life that had read
/// port 0 on all but two of its frames and therefore cannot confuse the two on a board.
///
/// The control half matters as much as the difference: with **one** knob position on both ports the
/// two doors open the same life again, so what this proves is "the port choice changes the life",
/// not "the two doors are unrelated code paths".
#[test]
fn the_restart_door_at_positions_reads_the_tails_knob_not_the_dead_sessions() {
    // Two knobs a hand actually holds, parked apart. The counts are the by-hand ones —
    // `floor(0.05 × 2756) / 11 == 12`, `floor(0.30 × 2756) / 11 == 75` — which is the pair
    // 【P142a】 read off the board at the same two parked positions.
    const KNOBS: [f64; 2] = [0.05, 0.30];
    const KNOB_COUNTS: [u8; 2] = [12, 75];
    assert_eq!(
        paddle_counts_for_positions(KNOBS),
        KNOB_COUNTS,
        "the knobs no longer calibrate to the pair 【P142a】 measured, so nothing below compares \
         the readings it claims to"
    );

    // The fixture has to be one where the two questions differ, or the witness asks nothing.
    let num_before = Game::attract(SAVED_HIGH).snapshot().paddle_num;
    assert_ne!(
        num_before, RELOAD_TAIL_BODY_PADDLE,
        "an attract session is expected to stand on the port the tail does NOT end on; if that \
         moved, the two doors below are the same door and this witness is a tautology"
    );

    // Door A: the position door answers the tail's question.
    let mut tail_door = Game::attract(SAVED_HIGH);
    tail_door.press_key(STEER_CODE);
    assert_eq!(
        tail_door.restart_from_press_at_positions(KNOBS, false),
        RestartOutcome::Restarted,
        "the position door stopped opening a life at all"
    );
    // The tail's own byte is **not** readable afterwards — the body it just armed flips the index
    // again on a small move (【P139a】's alternation), so the session opens on the other port. That
    // is exactly why this door has to know 【P134a】's order instead of looking it up: by the time
    // anyone can ask, the answer has been written once more.
    assert_eq!(
        tail_door.snapshot().paddle_num,
        1 - RELOAD_TAIL_BODY_PADDLE,
        "the restart body's small-move flip stopped firing, so the byte after a restart is no \
         longer the alternation's answer to the tail's byte"
    );

    // Door B: the same positions, but the body's count taken from the port the session was on
    // **before** the pass — the mistake this door exists to prevent.
    let mut stale_door = Game::attract(SAVED_HIGH);
    stale_door.press_key(STEER_CODE);
    assert_eq!(
        stale_door.restart_from_press_by_hand(
            paddle_counts_for_positions(KNOBS),
            paddle_count_for_position(KNOBS[usize::from(num_before)]),
            [false, false],
        ),
        RestartOutcome::Restarted,
        "the stale-port door stopped opening a life, so the comparison below asks nothing"
    );
    assert_ne!(
        tail_door.snapshot(),
        stale_door.snapshot(),
        "the restart frame's body no longer cares which knob it reads — either the paddle half of \
         the body stopped writing, or both doors quietly converged on one port"
    );
    assert_ne!(
        tail_door.snapshot().paddle_prev,
        stale_door.snapshot().paddle_prev,
        "the field that carries the body's own paddle reading stopped separating the two ports, so \
         the assert above is being satisfied by something else and this witness should say so"
    );

    // Control: one position on both ports puts the two doors back in the same place.
    let mut tail_one_knob = Game::attract(SAVED_HIGH);
    tail_one_knob.press_key(STEER_CODE);
    tail_one_knob.restart_from_press_at_positions([0.30, 0.30], false);
    let mut stale_one_knob = Game::attract(SAVED_HIGH);
    stale_one_knob.press_key(STEER_CODE);
    stale_one_knob.restart_from_press_by_hand(
        paddle_counts_for_positions([0.30, 0.30]),
        paddle_count_for_position([0.30, 0.30][usize::from(num_before)]),
        [false, false],
    );
    assert_eq!(
        tail_one_knob.snapshot(),
        stale_one_knob.snapshot(),
        "with both knobs at one position the two doors opened different lives: the difference above \
         is not the port choice after all"
    );
}

/// ★【P185a】What the position door actually buys: the restart's paddle chain runs from the **pair**
/// of knobs in port order, and the frame after the restart is back under the ordinary law.
///
/// Nothing on this door names a count, a window, a port index, or a 6502 register, yet the session
/// ends up holding exactly the bytes the board was measured holding at the same two knob positions
/// (【P142a】's `(1, 75)` body read, 【P137a】's "the **second** reading is the one that survives"):
/// `paddle_prev` answers both knobs, and it answers them in port order — `[$42DC, $42DD]` = `[knob 0,
/// knob 1]`, never the other way round, which a door that took a single count could not express at
/// all.
///
/// The last assert is the seam between the two laws: the restart frame reads the tail's port, and
/// from the **next** frame the session reads the port its own `$42DE` names (【P139a】) — which for
/// this knob pair is still the same port, so the alternation resumes rather than restarting.
#[test]
fn the_position_door_arms_the_restart_with_the_measured_pair() {
    const KNOBS: [f64; 2] = [0.05, 0.30];
    let mut game = Game::attract(SAVED_HIGH);
    game.press_key(STEER_CODE);
    assert_eq!(
        game.restart_from_press_at_positions(KNOBS, false),
        RestartOutcome::Restarted
    );

    assert_eq!(
        game.snapshot().paddle_prev,
        [read_paddle_value(12), read_paddle_value(75)],
        "the tail reads knob 0 into `$42DC` and knob 1 into `$42DD`; a pair that came back \
         transposed or single-valued means the door stopped feeding the calibration in port order"
    );
    // The body's own alternation then moves the session off the tail's port (【P139a】), and the
    // board-side ride sees the same thing: its new life opens on **port 0**, not on the port the
    // restart frame just read.
    assert_eq!(
        game.snapshot().paddle_num,
        1 - RELOAD_TAIL_BODY_PADDLE,
        "the session no longer opens its next frame on the port the ride measured"
    );

    // The ordinary door from here: the frame reads the knob its own `$42DE` names — knob 0 here.
    // `75` is `floor(0.30 × 2756) / 11` and `212` is the same for `0.85`, both by hand so the assert
    // does not merely re-call the door: the pair says *which* knob the frame answered from.
    let ran = game.tick_positions([0.30, 0.85], false);
    assert_eq!(
        ran.paddle_count, 75,
        "the frame after the restart stopped reading the knob its own `$42DE` names (212 would mean \
         it stayed on the tail's port, which is the restart frame's law, not this one's)"
    );
}

/// 【P192a】The frame's three speaker bursts arrive **on** the frame's effects axis,
/// in machine order, inside the write stream — and the page-write count in the same
/// record is the session's own stream length. A one-frame witness for the unified
/// view: page writes, `$C030` reads and score events out of a single call.
#[test]
fn the_frame_effects_view_places_the_three_bursts_on_the_write_axis() {
    use crate::screen::{PageWriter, SoundSite};
    let mut game = cold_open();
    game.page_mut().arm_page_change_log();
    game.page_mut().arm_sound_arrivals();
    game.tick_positions([0.0, 0.0], false);
    let effects = game.frame_effects();
    let arrivals = game.page().sound_arrivals();
    assert_eq!(arrivals.overflow(), 0, "three bursts, no overflow");
    assert_eq!(
        effects.spkr_reads as u64,
        game.frame_sound().expect("a frame body ran").spkr_reads(),
        "the effects view and the speaker axis are one number"
    );
    assert_eq!(
        effects.spkr_reads as u64,
        arrivals
            .arrivals()
            .iter()
            .map(|arrival| u64::from(arrival.strobes))
            .sum::<u64>(),
        "the window's bursts sum to the frame's budget"
    );
    assert_eq!(
        effects.page_writes,
        game.page().page_changes().len(),
        "the effects view reads the session's own write stream"
    );
    assert_eq!(effects.score_events, 0, "an opening frame pays no score");
    assert!(
        game.score_arrivals().arrivals().is_empty(),
        "no $5BB8 visit on an opening frame"
    );
    let mut seen: Vec<SoundSite> = Vec::new();
    let mut last_position = 0u32;
    for arrival in arrivals.arrivals() {
        seen.push(arrival.site);
        assert!(
            arrival.position <= effects.page_writes as u32,
            "a burst placed itself outside the frame's write stream: {arrival:?}"
        );
        assert!(
            arrival.position >= last_position,
            "arrivals came out of order: {arrivals:?}"
        );
        last_position = arrival.position;
    }
    assert_eq!(
        seen,
        vec![SoundSite::CallA, SoundSite::Rotor, SoundSite::CallB],
        "the machine's frame is call A - rotor - call B, and the effects axis says so"
    );
    let writers: Vec<PageWriter> = game
        .page()
        .page_changes()
        .iter()
        .map(|change| change.writer)
        .collect();
    assert_eq!(
        writers.len(),
        effects.page_writes,
        "census agrees with the stream"
    );
    assert!(
        writers.iter().all(|writer| *writer != PageWriter::Untagged),
        "every byte the frame stored names its drawer: {writers:?}"
    );
}

/// 【P192a】The score drawer's honesty on frames that do not score: empty while the
/// world is young, and empty means the recorder is armed, not absent — the write
/// stream next to it is not empty.
#[test]
fn an_opening_frame_reports_no_score_event_but_a_live_write_stream() {
    let mut game = cold_open();
    game.page_mut().arm_page_change_log();
    for _ in 0..8 {
        game.tick_positions([0.0, 0.0], false);
        let effects = game.frame_effects();
        assert_eq!(effects.score_events, 0, "no kill, no landing, no payment");
        assert!(game.score_arrivals().arrivals().is_empty());
        assert!(game.page().score_arrivals().overflow() == 0);
    }
}

/// One death of [`p343_death_order`], read at the tick whose frame body raised the wait flag.
struct P343Death {
    /// The frame whose `tick` raised [`DomainSnapshot::awaits_key`].
    frame: u32,
    /// The score the frame body left behind — the value the high-score copy had to read.
    score: u16,
    /// The high score before that tick.
    high_before: u16,
    /// The high score **at the instant the tick returned**, before any key-loop pass ran.
    high_after: u16,
    /// The HIRES digest at that instant: the residue the frame body drew.
    page: u32,
    /// The digest of the 40-column printout mounted at that instant.
    printed: u32,
    /// The score the frame body started with, kept so a move registers with both ends.
    score_before: u16,
    /// Whether `score` moved inside the frame. `false` on every death this class produces
    /// (★盲142★), so the ride cannot tell a closing-score copy from an opening-score one.
    score_moved_in_frame: bool,
}

/// Fold a printed page to a digest, so a failed assertion stays readable.
fn p343_fold(cells: &[u8]) -> u32 {
    let mut hash: u32 = 2_166_136_261;
    for byte in cells {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(16_777_619);
    }
    hash
}

/// The digest of the attract page a session should be showing for a score pair.
fn p343_title_digest(score: u16, high: u16) -> u32 {
    let mut page = TextPage::new();
    page.print_title(Bcd16::from_value(score), Bcd16::from_value(high));
    p343_fold(&page.displayed())
}

/// Ride [`RIDE_FRAMES`] frames with the steer cycle of [`scripted_key`] and a fire cadence of
/// `(period, phase)` — the key lands when `(frame + phase) % period == 0`, so `(8, 4)` *is*
/// [`scripted_key`] — opening with saved high `saved`, and report each death as
/// [`P343Death`].
///
/// The restart protocol is [`ride`]'s, so the `(8, 4)` ride is the pinned trajectory; the extra
/// cadences exist to answer a measurement question ([`no_dying_frame_in_this_class_also_moves_the_score`]).
///
/// Every relational claim the ride can make at the dying tick is asserted **here**, in the loop,
/// because that is where the session is still at the instant being described:
///
/// * the copy has run — `high_after == promote_high_score(score, high_before)`;
/// * the claim the tick hands over agrees with the pair it reprinted — the [`crate::Printout`]
///   the dying tick leaves in the snapshot is `(score, high_after)`, never `(score, high_before)`.
///
/// Which of the two copies did the work is **not** something this ride can say, and 【P343】
/// measured it instead of assuming it: the dying frame copies for itself (`$4020-$4029`, see
/// [`crate::clock`]) and [`Game::warm_init`] copies **and re-declares the claim** again on the
/// same tick, so a ride standing outside the door sees one write. Deleting the frame body's line
/// (fang F8) reddens only `clock`'s own witnesses, which stop a board at `$400E` and call the
/// boundary by hand; deleting the boundary's copy (fang F5) reddens nothing here either — the door
/// witness [`the_high_copy_reads_the_score_in_front_of_it`] is the only place the boundary's own
/// copy can be graded. That hole is 盲143.
/// * the reprint sits behind the copy — the mounted page is `print_title(score, high_after)`;
/// * the copy and the reprint drew no HIRES — a hand-run [`Game::warm_init`] at that instant
///   moves the page, the printout, the score and the high score by nothing, which is what makes
///   it "already done" rather than "will be done later";
/// * the key loop copies nothing — each following parked pass answers
///   [`RestartOutcome::StillWaiting`] and leaves all four readings where the tick left them.
fn p343_death_order(saved: Bcd16, cadences: &[(u32, u32)]) -> Vec<P343Death> {
    let mut out: Vec<P343Death> = Vec::new();
    for &(period, phase) in cadences {
        let mut game =
            Game::opening_from_press_by_hand(saved, STEER_CODE, [0, 0], 0, [false, false]);
        let mut owed = false;
        let mut parked = 0u32;
        for frame in 0..RIDE_FRAMES {
            if game.snapshot().awaits_key {
                if parked < PARKED_PER_DEATH {
                    parked += 1;
                    let row = out.last().expect("a parked pass follows a death");
                    let held = (row.score, row.high_after, row.page, row.printed);
                    let outcome = game.restart_from_press_by_hand([0, 0], 0, [false, false]);
                    let now = game.snapshot();
                    let after = (
                        now.score.value(),
                        now.high_score.value(),
                        game.page().page_digest(),
                        game.text()
                            .map(|text| p343_fold(&text.displayed()))
                            .unwrap_or(0),
                    );
                    assert_eq!(
                        outcome,
                        RestartOutcome::StillWaiting,
                        "f{frame}: the key loop ran a frame body it does not have"
                    );
                    assert_eq!(
                        after, held,
                        "f{frame}: a parked key-loop pass moved the score, the high score, the \
                         page or the printout"
                    );
                } else {
                    parked = 0;
                    game.press_key(STEER_CODE);
                    game.restart_from_press_by_hand([0, 0], 0, [false, false]);
                    owed = true;
                }
                continue;
            }
            let steer = match frame % 8 {
                0 | 1 => Some(0x44),
                2 | 3 => Some(0x46),
                _ => None,
            };
            let fire = if (frame + phase) % period == 0 {
                Some(0x20)
            } else {
                None
            };
            if let Some(key) = steer.or(fire) {
                game.press_key(key);
            } else if owed {
                game.press_key(STEER_CODE);
            }
            owed = false;
            let before = game.snapshot();
            let (score_before, high_before) = (before.score.value(), before.high_score.value());
            game.tick(0, [false, false]);
            if !game.snapshot().awaits_key {
                continue;
            }
            let now = game.snapshot();
            let score = now.score.value();
            let high_after = now.high_score.value();
            assert_eq!(
                high_after,
                crate::rules::promote_high_score(
                    Bcd16::from_value(score),
                    Bcd16::from_value(high_before)
                )
                .value(),
                "f{frame}: the high score the dying tick returned is not the copy of the score \
                 that frame ended with (score {score}, high was {high_before})"
            );
            let mounted = game
                .text()
                .map(|text| p343_fold(&text.displayed()))
                .expect("the dying tick mounted no printout");
            // The claim as the **tick** hands it over: `warm_init` re-declares it on the same
            // tick, so this is the pair the boundary stood behind, not the frame body's first
            // draft — see the 盲143 note above.
            let claim = now
                .printout
                .as_ref()
                .map(|printed| (printed.score.value(), printed.high_score.value()))
                .expect("the dying tick declared no printout claim");
            assert_eq!(
                claim,
                (score, high_after),
                "f{frame}: the dying tick handed over a reprint claim written against high {} \
                 while the tick ended on {high_after}, and the page it mounts was reprinted from \
                 {high_after} — the claim and the printout have to agree, or a save taken at this \
                 instant would reprint {high_before} next to {score}",
                claim.1
            );
            assert_eq!(
                mounted,
                p343_title_digest(score, high_after),
                "f{frame}: the printout the dying tick mounted is not the promoted pair — a \
                 reprint that runs before the copy prints {score} with the old high score"
            );
            let page_at_death = game.page().page_digest();
            game.warm_init();
            let now = game.snapshot();
            assert_eq!(
                (
                    now.score.value(),
                    now.high_score.value(),
                    game.page().page_digest(),
                    game.text()
                        .map(|text| p343_fold(&text.displayed()))
                        .unwrap_or(0),
                ),
                (score, high_after, page_at_death, mounted),
                "f{frame}: running the warm-init boundary by hand moved something, so the dying \
                 tick had not run it — the machine runs `$400E` inside the frame that dies"
            );
            out.push(P343Death {
                frame,
                score,
                high_before,
                high_after,
                page: page_at_death,
                printed: mounted,
                score_before,
                score_moved_in_frame: score != score_before,
            });
        }
    }
    out
}

/// The six deaths of the board-free ride when the session boots with **no** battery-backed high
/// score. `SAVED_HIGH` (1234) sits above every score this script ever reaches, so the ride
/// 【P87a】..【P342】 rode never promoted anything: the pinned table below is the first one in
/// this module where the copy has something to do, which is exactly what makes the ordering
/// above a witness instead of a tautology.
const P343_DEATH_FRAMES: [u32; 6] = [1_046, 2_105, 2_666, 3_475, 4_568, 5_297];
/// The score each of those lives died with.
const P343_DEATH_SCORES: [u16; 6] = [0, 1, 0, 2, 0, 0];
/// The high score entering each of those ticks.
const P343_HIGH_BEFORE: [u16; 6] = [0, 0, 1, 1, 2, 2];
/// The high score at the instant each of those ticks returned.
const P343_HIGH_AFTER: [u16; 6] = [0, 1, 1, 2, 2, 2];
/// The HIRES digest each of those ticks left behind.
const P343_DEATH_PAGES: [u32; 6] = [
    3_190_923_718,
    3_872_224_628,
    3_269_983_829,
    16_369_224,
    2_395_151_367,
    2_502_420_013,
];

/// ★【P343】盲134 — what the machine does with a death **below** the resolution a host can see.
///
/// A host pays per pump and cannot open one, so 【P341】/【P342】 could say only "the promotion
/// and the death live in the same pump". This opens the pump on the domain core: it rides the
/// scripted player with a zero saved high score and, at each of the six dying ticks, reads the
/// session before any key-loop pass has run. The relational half (copy done, reprint behind the
/// copy, board untouched, parked passes silent) is asserted inside [`p343_death_order`]; this
/// witness adds the literal table, so a boundary that moved by a frame or a death that died at a
/// different score goes red on the reading as well as on the rule.
///
/// What this ride-level witness does **not** decide, said plainly: both copies and both claim
/// writes live inside the tick it cannot open, so it can pin that a copy happened and that the
/// tick ends on a reprint of the promoted pair, but not *which* copy did it. 【P343】 fang F5
/// (the boundary stops copying) and fang F8 (the frame body stops copying) both leave this
/// witness green — the first is caught only by the door witness, the second only by `clock`'s
/// unit witnesses. That hole is registered as 盲143, not written off.
#[test]
fn the_dying_tick_promotes_and_reprints_before_the_key_loop_ever_runs() {
    let rows = p343_death_order(Bcd16::ZERO, &[(8, 4)]);
    assert_eq!(
        rows.len(),
        P343_DEATH_FRAMES.len(),
        "the zero-saved-high ride died {} times: {:?}",
        rows.len(),
        rows.iter().map(|row| row.frame).collect::<Vec<_>>()
    );
    for (index, row) in rows.iter().enumerate() {
        assert_eq!(
            (
                row.frame,
                row.score,
                row.high_before,
                row.high_after,
                row.page
            ),
            (
                P343_DEATH_FRAMES[index],
                P343_DEATH_SCORES[index],
                P343_HIGH_BEFORE[index],
                P343_HIGH_AFTER[index],
                P343_DEATH_PAGES[index]
            ),
            "death {index} moved: {:?}",
            rows.iter()
                .map(|row| (
                    row.frame,
                    row.score,
                    row.high_before,
                    row.high_after,
                    row.page
                ))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            row.printed,
            p343_title_digest(P343_DEATH_SCORES[index], P343_HIGH_AFTER[index]),
            "death {index}: the printout mounted by the dying tick is not the pinned pair {:?}",
            (P343_DEATH_SCORES[index], P343_HIGH_AFTER[index])
        );
        assert!(
            !row.score_moved_in_frame,
            "death {index}: the frame body moved the score from {} to {}, which the cadence \
             sweep of 【P343】 never saw — the reading blind142 pins is no longer the whole story",
            row.score_before, row.score
        );
    }
    assert!(
        P343_HIGH_AFTER
            .iter()
            .zip(P343_HIGH_BEFORE)
            .any(|(after, before)| *after > before),
        "with no death that actually raises the high score this witness grades two constants \
         against each other, which is the mistake 【P341】 made about the HUD column"
    );
}

/// ★【P343】The other half of 盲142: a ride cannot ask "which score did the copy read", because
/// no death this stimulus class produces moves the score inside its own frame.
///
/// So the question is asked of the ride anyway, over eight fire cadences, and the answer is
/// pinned as a reading: `score_moved_in_frame` is `false` at every death. That is a fact about
/// the boundary (the frame that dies does not also pay or charge), and it is also the honest
/// limit of the witness — the closing-versus-opening question is answered at the door itself in
/// [`the_high_copy_reads_the_score_in_front_of_it`], not here.
#[test]
fn no_dying_frame_in_this_class_also_moves_the_score() {
    let rows = p343_death_order(
        Bcd16::ZERO,
        &[
            (3, 0),
            (5, 3),
            (7, 0),
            (8, 4),
            (9, 3),
            (11, 3),
            (12, 6),
            (13, 9),
        ],
    );
    assert!(
        rows.len() >= 20,
        "eight cadences should die plenty; saw {}",
        rows.len()
    );
    let moving: Vec<(u32, u16)> = rows
        .iter()
        .filter(|row| row.score_moved_in_frame)
        .map(|row| (row.frame, row.score))
        .collect();
    assert!(
        moving.is_empty(),
        "these deaths moved the score inside the dying frame: {moving:?}"
    );
    let raised: usize = rows
        .iter()
        .filter(|row| row.high_after > row.high_before)
        .count();
    assert!(
        raised >= 5,
        "the sweep is only interesting because deaths raise the high score; saw {raised} of {}",
        rows.len()
    );
}

/// ★【P343】"The copy reads the score that is in front of it" — the half a ride cannot ask.
///
/// A session is adopted mid-life with [`Game::into_parts`]/[`Game::new`], so it has no printout
/// at all (【P87a】: an adopted session shows nothing until a death reprint builds the page).
/// The score is then set **after** the adoption, which is the only way this module can put two
/// different scores in front of the copy and say which one it used.
///
/// Both directions are pinned, because the rule is a comparison and a one-sided test would pass
/// on "copy always": above the stored high the copy takes the live score, below it the store
/// stands while the reprint still prints the live score next to it. Neither case may touch the
/// HIRES page — that is what puts the board *before* the copy and the print *after* it on one
/// frame.
#[test]
fn the_high_copy_reads_the_score_in_front_of_it() {
    let mut game = cold_open();
    for _ in 0..60 {
        game.tick(0, [false, false]);
    }
    assert!(!game.snapshot().awaits_key, "the fixture life died early");
    let (snapshot, page) = game.into_parts();
    assert_eq!(snapshot.score.value(), 0, "the fixture scored early");
    assert_eq!(
        snapshot.high_score.value(),
        SAVED_HIGH.value(),
        "the fixture lost the saved high score"
    );

    let mut above = snapshot.clone();
    above.score = Bcd16::from_value(6_000);
    let mut session = Game::new(above, page.clone());
    assert_eq!(
        session.snapshot().high_score.value(),
        SAVED_HIGH.value(),
        "adoption itself promoted, which would let a stale printout pass as the copy"
    );
    // The snapshot rode 60 frames before adoption, so it carries the attract
    // [`crate::Printout`] (live-at-boot pair), and [`Game::new`] honours the claim rather than
    // the live score (【P90a】). That is the point: at this instant the mounted page and the live
    // score disagree on purpose, so a copy that read the *printed* score would promote from 0
    // and leave the stored high where it was, instead of taking the 6000 in front of it.
    assert_eq!(
        session
            .text()
            .map(|text| p343_fold(&text.displayed()))
            .expect("an adopted session with a printout claim mounted no page"),
        p343_title_digest(0, SAVED_HIGH.value()),
        "adoption is documented to author the page from the claim, not from the live score"
    );
    let page_before = session.page().page_digest();
    session.warm_init();
    assert_eq!(
        session.snapshot().high_score.value(),
        6_000,
        "the copy did not take the score in front of it"
    );
    assert_eq!(
        session
            .text()
            .map(|text| p343_fold(&text.displayed()))
            .expect("warm init mounted no printout"),
        p343_title_digest(6_000, 6_000),
        "the reprint is not the promoted pair — printing before the copy prints 6000 with 1234"
    );
    assert_eq!(
        session.page().page_digest(),
        page_before,
        "the copy or the reprint drew on HIRES: the warm-init boundary writes text only, so the \
         frame body's residue is what stands"
    );
    session.warm_init();
    assert_eq!(
        (
            session.snapshot().score.value(),
            session.snapshot().high_score.value(),
            session
                .text()
                .map(|text| p343_fold(&text.displayed()))
                .unwrap_or(0),
            session.page().page_digest(),
        ),
        (6_000, 6_000, p343_title_digest(6_000, 6_000), page_before),
        "the boundary is not idempotent"
    );

    let mut below = snapshot;
    below.score = Bcd16::from_value(500);
    let mut session = Game::new(below, page);
    let page_before = session.page().page_digest();
    session.warm_init();
    assert_eq!(
        session.snapshot().high_score.value(),
        SAVED_HIGH.value(),
        "a lower score replaced the stored high"
    );
    assert_eq!(
        session
            .text()
            .map(|text| p343_fold(&text.displayed()))
            .expect("warm init mounted no printout"),
        p343_title_digest(500, SAVED_HIGH.value()),
        "a death below the stored high must still reprint the live score beside the stored high"
    );
    assert_eq!(
        session.page().page_digest(),
        page_before,
        "the reprint drew on HIRES on a frame that promoted nothing"
    );
}
