//! 【P184a】 one frame from two trimpot **positions** and one button: the input a front end owns.
//!
//! Every ride in [`crate::domain_paddle_band_tests`] rides on a **count**. A count is a fact about
//! a `read_paddle` *call*, and 【P137a】 measured that one frame body makes two of them against
//! two ports, so a harness riding a live 6502 can always get one — it stops the board at `$4225`,
//! or it derives it from a port it set itself through
//! [`sabotage_domain::read_paddle_count_in_window`] and the emulator's `PADDLE_SCALE`. A mouse, a
//! touch drag, or an analog stick has neither. It owns two positions and a button, and the two
//! questions that were left on the emulator's side of that door were never its to answer:
//!
//! * **which port this frame reads** — the session's own `$42DE`, which 【P139a】 found
//!   alternating every frame while the movement gate is unarmed, so a host that guessed a port
//!   feeds the wrong count on every other frame;
//! * **what count that port's position produces** — one multiply by the bus's full-travel scale.
//!
//! 【P184a】 moved both onto the domain's side: [`Game::tick_positions`] asks the session which
//! port it is about to read and converts the position with
//! [`sabotage_domain::PADDLE_FULL_TRAVEL_WINDOW_ACCESS`], which is a copy of the emulator's
//! number held in a crate that does not depend on the emulator at all. Two witnesses keep the
//! copy honest, and the second one is the ride:
//!
//! 1. [`the_domain_and_the_bus_quote_the_same_full_travel_scale`] holds the domain's copy against
//!    `apple2-machine`'s own across a battery of positions, saturation and negative clamp included.
//! 2. [`sixty_frames_of_two_moving_trimpots_and_one_button`] drives a sixty-frame life with
//!    **both** ports moving on every frame — one port parked would let a driver that always reads
//!    port 1 pass unnoticed, which is exactly the failure the first bullet is about — with no
//!    count, no window, and no emulator constant anywhere on the domain's side of the ride. Three
//!    oracles run per boundary: the `$C000` latch byte each side reports for itself, the
//!    field-by-field [`diff_fields`], and the whole 8,192-byte page.
//!
//! What this does **not** prove:
//!
//! * that a death and its restart ride on positions. Nothing in this plan dies inside sixty
//!   frames, and the axis stays with 【P147a】's `a_whole_life_rides_on_derived_counts_alone`,
//!   which walks the same chain from a count. The two gates share
//!   [`Game::restart_from_press_by_hand`], and the opening leg below does enter it through
//!   positions ([`paddle_counts_for_positions`]), so the calibration pair is position-fed; the
//!   tail and body counts of a *real* death are not.
//! * that a real Apple II trimpot holds `$C064,X` high for 2,756 accesses at full travel. That is
//!   this emulator's `PADDLE_SCALE` over the poll loop's instruction cost, and witness 1 pins the
//!   two copies of it to each other, not to hardware.
//! * anything about the paddle *buttons* beyond that a press reaches the page at all: the fire
//!   plan below is a plan, not a measurement of the shot rules, which stay with
//!   [`crate::domain_fire_tests`].
//!
//! Two mutations of 【P184a】's own code were run against the ride and rolled back. Both went red
//! where they had to:
//!
//! * driving [`Game::tick_positions`] from `position[1]` instead of `position[paddle_num]` fails
//!   frame 1 with `(0, 75)` where the session named port 0 and its knob answered `12` — the port
//!   the driver picks is load-bearing, and a witness with one port parked could not have said so;
//! * dropping the button (`tick(count, [false, false])`) fails frame 7 on the whole-page compare,
//!   so the presses in this plan are not decoration: they reach the page.
//!
//! The death/restart half of the paddle chain, the page-collision readers, and the hardware claim
//! are all deliberately left to the witnesses named above.

use crate::domain_ground_band_tests::page_of;
use crate::domain_opening_tests::booted_machine;
use crate::domain_tick_frame_tests::diff_fields;
use crate::{KEYLOOP, MAIN};
use sabotage_domain::{
    paddle_count_for_position, paddle_counts_for_positions, read_paddle_count_in_window, Bcd16,
    Game, PADDLE_FULL_TRAVEL_WINDOW_ACCESS, STEERING_PADDLE,
};

/// `$4044`'s accepted steer key, and the code the latch keeps after bit 7 is spent.
const STEER_KEY: u8 = 0xd9;
const STEER_CODE: u8 = STEER_KEY & sabotage_domain::KEY_CODE_BITS;
/// The reload tail's latch: the last stop before the restart frame's body.
const LATE_ENTRY: u16 = 0x40DD;

/// The domain's copy of the bus's full-travel scale must be the bus's number, not a near miss.
///
/// `sabotage-domain` has zero dependencies, so nothing in the dependency graph can enforce this
/// and no test inside that crate is allowed to name `apple2_machine`: the assertion has to live on
/// this side, where both crates are in scope. It is stated for every position rather than only
/// for the constant, because the two sides round in different places — the bus floors the window,
/// the poll loop then charges whole passes only — and a copy that agreed at one point on the
/// travel could still disagree at another.
#[test]
fn the_domain_and_the_bus_quote_the_same_full_travel_scale() {
    const POSITIONS: [f64; 14] = [
        -0.5, 0.0, 0.005, 0.05, 0.10, 0.25, 0.30, 0.45, 0.60, 0.80, 0.85, 0.99, 1.01, 1.60,
    ];

    assert_eq!(
        PADDLE_FULL_TRAVEL_WINDOW_ACCESS,
        apple2_machine::bus::PADDLE_SCALE,
        "the domain's full-travel scale drifted from the bus's"
    );
    for &position in &POSITIONS {
        // The bus's own route: a one-shot held high for `position × PADDLE_SCALE` accesses, then
        // the poll loop at `$4220` charging whole passes of `PADDLE_POLL_LOOP_ACCESS` each.
        let window = (position * apple2_machine::bus::PADDLE_SCALE)
            .floor()
            .max(0.0) as u32;
        assert_eq!(
            paddle_count_for_position(position),
            read_paddle_count_in_window(window),
            "position {position} answers differently through the domain's forward door as through \
             the bus's own arithmetic"
        );
    }

    // The pair-shaped door indexes the way a host holds its knobs — `[port 0, port 1]` — and each
    // half answers exactly what the single-port door answers for that knob.
    let pair = [0.05, 0.60];
    assert_eq!(
        paddle_counts_for_positions(pair),
        [
            paddle_count_for_position(pair[0]),
            paddle_count_for_position(pair[1])
        ],
        "the two-knob door no longer matches the one-knob door"
    );
    assert_eq!(
        paddle_counts_for_positions([0.0, 0.60]),
        [0, 150],
        "the resting/left pair no longer calibrates as 【P142a】 measured it"
    );
}

/// A sixty-frame life whose **only** input is two trimpot positions and one button.
///
/// Both ports move on every frame, on plans that are deliberately different from each other, so
/// that feeding the wrong port's count changes the count rather than merely the label: with port 0
/// parked at `0.0` — the harness habit every ride in the repo used to have — a driver that always
/// read port 1 would still feed `0` on a port-0 frame and this witness would stay green.
///
/// The per-frame `(port, count)` column is written down by hand from
/// `floor(position × 2756) / 11` rather than recomputed, and then compared with the record
/// [`Game::tick_positions`] returns: the harness predicts which port the frame reads, the domain
/// says which port it actually read, and neither is quoted to the board.
#[test]
fn sixty_frames_of_two_moving_trimpots_and_one_button() {
    const FRAMES: usize = 60;
    /// Where each port sits, re-aimed every third frame so a single-port driver cannot hide
    /// behind a steady position.
    const PORT0_PLAN: [f64; 4] = [0.05, 0.45, 0.85, 0.25];
    const PORT1_PLAN: [f64; 4] = [0.30, 0.60, 0.60, 0.10];
    /// The same four positions' counts, computed by hand: `floor(p × 2756)` over `11`, floored.
    const PORT0_COUNTS: [u8; 4] = [12, 112, 212, 62];
    const PORT1_COUNTS: [u8; 4] = [75, 150, 150, 25];
    /// Where both knobs sit while the board spins in the key loop, and therefore what the reload
    /// tail calibrates from. 【P147a】 parked port 0 here; this does not, which is the point — the
    /// opening enters [`Game::restart_from_press_by_hand`] with a moved first knob, so the
    /// tail's two readings stop being interchangeable.
    const PARK: [f64; 2] = [0.05, 0.30];
    /// ★【P184a】 How many times the two `$C000` latches are held against each other across the
    /// ride, pinned so that "every boundary" stays a number rather than a claim.
    const LATCH_BYTE_CHECKS: usize = 119;
    /// ★【P184a】 How many of the sixty frames read port 0. Measured, not assumed: the free
    /// alternation is only law while the movement gate is unarmed (【P139a】), and a moving port 0
    /// arms it almost at once — after frame 2 the index sits on port 0 for the rest of the ride.
    /// Two frames is still enough to make both naive drivers fail: always-port-1 misreads
    /// fifty-eight frames, always-port-0 misreads the two that are not its own.
    const PORT0_FRAMES: usize = 58;
    /// The frames where the index is still walking, and the settled tail, both hand-written from
    /// the plans above. The head is the part that carries the port-selection claim.
    const LIFE_HEAD: [(u8, u8); 12] = [
        (1, 75),
        (0, 12),
        (1, 75),
        (0, 112),
        (0, 112),
        (0, 112),
        (0, 212),
        (0, 212),
        (0, 212),
        (0, 62),
        (0, 62),
        (0, 62),
    ];
    const LIFE_TAIL: [(u8, u8); 6] = [(0, 212), (0, 212), (0, 212), (0, 62), (0, 62), (0, 62)];

    let position_for = |frame: usize| {
        let step = (frame / 3) % PORT0_PLAN.len();
        (
            [PORT0_PLAN[step], PORT1_PLAN[step]],
            [PORT0_COUNTS[step], PORT1_COUNTS[step]],
        )
    };

    let mut m = booted_machine(0);
    m.set_paddle(0, PARK[0]);
    m.set_paddle(1, PARK[1]);
    m.key_down(STEER_KEY);
    assert!(
        m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok(),
        "the steer key never reached the late-entry header"
    );

    let mut game = Option::<Game>::None;
    let mut column: Vec<(u8, u8)> = Vec::new();
    let mut latch_checks = 0usize;
    for frame in 0..FRAMES {
        let (position, counts) = position_for(frame);
        // A press on the fourth frame of each step, never on the frame that opens the life.
        let fire = frame % 4 == 3;
        // Which port the frame body is about to read, according to the side that owns the answer.
        // Frame 0 has no session yet — the opening press *is* its construction — so it carries
        // the port the restart frame's body performs, which is the one 【P137a】 measured.
        let num_before = game
            .as_ref()
            .map_or(STEERING_PADDLE, |g| g.snapshot().paddle_num);
        let predicted = (
            num_before,
            if num_before == STEERING_PADDLE {
                counts[usize::from(STEERING_PADDLE)]
            } else {
                counts[0]
            },
        );
        // One hand, two latches: each side is asked what its own `$C000` answers, before anything
        // runs, and nothing here hands either side a keyboard byte.
        let asked = if let Some(g) = game.as_ref() {
            let domain_byte = g.keyboard_reading();
            let board_byte = m.key_latch_byte();
            assert_eq!(
                domain_byte, board_byte,
                "frame {frame}: the domain's latch reads {domain_byte:#04x} where the board's \
                 reads {board_byte:#04x}"
            );
            latch_checks += 1;
            Some(domain_byte)
        } else {
            None
        };

        // The board: two knobs and a button, then one frame body.
        m.set_paddle(0, position[0]);
        m.set_paddle(1, position[1]);
        m.button_down(0, fire);
        m.button_down(1, fire);
        let pc = m.run_frame(400_000);
        assert!(
            pc == MAIN || pc == KEYLOOP,
            "frame {frame}: the ride left the frame loop at {pc:#06x}"
        );

        // The domain: the same two knobs, and no number from the board.
        let game = game.get_or_insert_with(|| {
            // The opening is the restart gate, so the tail's calibration pair comes out of the
            // knobs the same way the frame's count does.
            Game::opening_from_press_by_hand(
                Bcd16::ZERO,
                STEER_CODE,
                paddle_counts_for_positions(PARK),
                paddle_count_for_position(PARK[usize::from(STEERING_PADDLE)]),
                [false, false],
            )
        });
        if let Some(asked) = asked {
            // The frame runs on the knob positions and on the byte the latch just reported.
            let ran = game.tick_positions(position, fire);
            assert_eq!(
                ran.keyboard, asked,
                "frame {frame}: the frame did not run on the latch the domain reported"
            );
            assert_eq!(
                (num_before, ran.paddle_count),
                predicted,
                "frame {frame}: the frame ran on a count for a port the session did not name \
                 before it"
            );
        }

        assert_eq!(
            game.keyboard_reading(),
            m.key_latch_byte(),
            "frame {frame}: after the frame body the two latches disagree — one side cleared a \
             strobe at `$4173` that the other kept"
        );
        latch_checks += 1;
        let board = m.domain_snapshot();
        let diffs = diff_fields(game.snapshot(), &board);
        assert_eq!(
            game.page().page(),
            page_of(&m).as_slice(),
            "frame {frame}: the domain's page is not the board's"
        );
        if pc == KEYLOOP {
            assert_eq!(
                diffs,
                vec![String::from("restart_pending: domain=true machine=false")],
                "frame {frame}: the death frame carried something besides the latch"
            );
        } else {
            assert!(
                diffs.is_empty(),
                "frame {frame}: two knob positions steered the gun differently: {diffs:?}",
            );
        }
        column.push(predicted);
    }

    assert_eq!(
        latch_checks, LATCH_BYTE_CHECKS,
        "the ride stopped holding the two latches against each other on every boundary"
    );
    let port0_frames = column
        .iter()
        .filter(|(num, _)| *num != STEERING_PADDLE)
        .count();
    assert_eq!(
        port0_frames, PORT0_FRAMES,
        "the plan stopped reading port 0 often enough for a single-port driver to matter"
    );
    // The column is the rider's prediction; the counts in it are the hand-written ones above, so a
    // change in the position door shows up here before it shows up in a differential.
    assert_eq!(
        &column[..LIFE_HEAD.len()],
        LIFE_HEAD,
        "the head of the (port, count) column moved — including the only two frames on which the
         index was still walking, which is where a driver that guesses a port would show up"
    );
    assert_eq!(
        column[column.len() - LIFE_TAIL.len()..],
        LIFE_TAIL,
        "the settled half of the (port, count) column moved"
    );
}
