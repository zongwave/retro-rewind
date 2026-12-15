//! 【P137a】the paddle behind the restart latch, measured on the board.
//!
//! P134a derived [`sabotage_domain::restart_late_entry`]'s `A` from the domain's own state
//! and *reasoned* that it is the **second** of the tail's two calibration readings,
//! because the reload tail at `$4094-$40A9` writes `paddle_num ← 0`, reads, writes
//! `paddle_num ← 1`, reads. P136a turned the pair into a pin for the opening. Both
//! stayed one notch short of a measurement: every ride in the repo parks both paddles
//! (`set_paddle(i, 0.0)`), so the two readings were always the same byte and no board
//! could ever have told them apart. [`sabotage_domain::read_paddle_value`] had the same
//! hole from the other side — it had only ever been compared with the board at a count
//! of `0`.
//!
//! This module moves a paddle and asks the board.
//!
//! ```text
//! booted key loop → set_paddle(port, v) → steer → stop at $40DD mid-restart-frame
//!                                        → run the frame out to MAIN
//! ```
//!
//! Four things the board then says out loud, in [`the_paddle_behind_the_restart_latch`]:
//!
//! 1. **the bus's timing model does reach the game's counter.** `$C064` answers high
//!    while `accesses - trigger < port × PADDLE_SCALE` (2,756 bus accesses at full
//!    travel), and the game's own busy-wait at `$421C` turns that into the `Y` count the
//!    normalizer eats. So the caveat [`crate::SemanticMachine::device_readings`] carries
//!    — "a moved paddle needs the front end's timing model" — is wrong as written: the
//!    model is in the bus. What is genuinely missing between frames is different, and the
//!    assert stays for the reason restated there.
//! 2. **the tail reads port 0 first and port 1 second**, in that order, on every band:
//!    stopped at `$4225` with the fused layer off, `X` (`$42DE`, which is also the port
//!    index `$C064,X`) walks `0, 1`.
//! 3. **`A` at `$40DD` carries the second reading, and only the second.** Move port 0
//!    hard over (count 150, which the normalizer turns into `$17`) and `A` still reads
//!    the resting `$34`; move port 1 and `A` follows it down to `$04`. That is the
//!    ordering claim P134a could only reason about, and it is not vacuous — the first-port
//!    band is exactly the case where "second" and "first" differ.
//! 4. **`read_paddle_value` is the board's arithmetic, not just a plausible copy of it.**
//!    On every band `A == read_paddle_value(count₁)` for a count that is not `0`
//!    (25 / 75 / 150 / 225 / 255), including both clamps: the dead band under `$24` counts
//!    that still reads `$34`, and the `$30` clamp the top of the travel saturates into.
//!
//! The byte that byte becomes is compared too: at the frame boundary the board leaves
//! `$42DB` = that same `A`, and a domain handed the board's own two counts derives the
//! same [`sabotage_domain::DomainSnapshot::bomb_drop_counter`] with
//! [`sabotage_domain::DomainSnapshot::difficulty`] still 0.
//!
//! What this does **not** prove:
//!
//! * that the counts are a real Apple's. 250 counts per unit of port travel is this
//!   emulator's `PADDLE_SCALE` over the loop's instruction cost, and the numbers are
//!   quoted only to pin *this* board. What carries over is what the 6502 does with a
//!   count once it has one — items 2 to 4 are emulator-independent in that narrow sense.
//! * that a moved paddle shows up on the screen. The opening frame's whole 8 KiB page is
//!   **byte-identical across the entire port travel** (measured, 8,192 compared bytes per
//!   band), because `$42DB` only spends itself when the first bomber is picked ~284 ticks
//!   later. Like P135a's latch probe, this is a state-axis witness and a page differential
//!   cannot see it.
//! * that the game *steers* with a moved paddle. The turret-input path is still
//!   park-only ground (`domain_turret_input_tests`), and the first frame body reads the
//!   port a third time — that reading, and the move detection around it, are unmeasured.
//! * anything about the paddle buttons (`$C061`/`$C062`) or the keyboard half of the
//!   latch.

use crate::domain_ground_band_tests::page_of;
use crate::domain_opening_tests::booted_machine;
use crate::domain_tick_frame_tests::quiet_input;
use crate::{SemanticMachine, MAIN};
use sabotage_domain::{read_paddle_value, Bcd16, DomainSnapshot, Game, RestartInput};

/// The steer key the key loop accepts: `$D9` ("Y").
const STEER_KEY: u8 = 0xd9;
/// The late-entry header, where the latch is read off the CPU.
const LATE_ENTRY: u16 = 0x40DD;
/// `$4225` — `TYA`, the first instruction after the count loop, so `Y` is still the raw
/// count and `X` is still the port index the call was made with. Only visible with the
/// fused routine layer off, because with it on the whole of `$4212` is one `step`.
const COUNT_EXIT: u16 = 0x4225;
/// `$42DB` — the drop budget the late entry arms with `A`.
const DROP_BUDGET: u16 = 0x42DB;
/// `$42E0` — the difficulty the late entry restacks from `X`.
const DIFFICULTY: u16 = 0x42E0;
/// `X` at `$40DD` on every band, moved paddle or not: the same
/// [`sabotage_domain::RESTART_LATE_ENTRY_X`] P134a pinned for parked ones.
const LATE_X: u8 = 0xff;

/// One paddle band: where the two ports sit, and what the board leaves behind.
struct PaddleBand {
    label: &'static str,
    /// `bus.paddle[0]` — the port `$C064` answers, which `$42DE = 0` selects.
    port0: f64,
    /// `bus.paddle[1]` — `$C065`, selected by `$42DE = 1`.
    port1: f64,
    /// The `Y` the count loop leaves, per calibration call, **in the order the calls
    /// happen**. Pinned, not recomputed: the emulator's timing model is a dependency of
    /// these numbers, so a change to `PADDLE_SCALE` has to show up here as a failure.
    counts: [u8; 2],
    /// The `A` the tail hands `$40DD`.
    late_a: u8,
}

/// The bands. Every one of the six count/`A` pairs is a board reading, taken with both
/// the fused layer on and off (they agree, which is asserted per band).
const BANDS: [PaddleBand; 8] = [
    // Both paddles parked: what every ride in the repo has always ridden, and the only
    // row here whose two readings are indistinguishable.
    PaddleBand {
        label: "parked",
        port0: 0.0,
        port1: 0.0,
        counts: [0, 0],
        late_a: 0x34,
    },
    // The dead band: 25 counts still normalizes to the resting $34, so the opening every
    // ride has been riding is not balanced on a knife edge — the reading survives the
    // first ~14% of the port's travel ($24 counts / 250 counts per unit).
    PaddleBand {
        label: "port 1 just off rest",
        port0: 0.0,
        port1: 0.10,
        counts: [0, 25],
        late_a: 0x34,
    },
    // ★ The discriminating band. Port 0 is hard over and its count is far past the dead
    // band — read_paddle_value(150) = $17 — yet the latch still reads $34.
    PaddleBand {
        label: "port 0 hard over",
        port0: 0.60,
        port1: 0.0,
        counts: [150, 0],
        late_a: 0x34,
    },
    PaddleBand {
        label: "port 1 at a third",
        port0: 0.0,
        port1: 0.30,
        counts: [0, 75],
        late_a: 0x2a,
    },
    PaddleBand {
        label: "port 1 at two thirds",
        port0: 0.0,
        port1: 0.60,
        counts: [0, 150],
        late_a: 0x17,
    },
    PaddleBand {
        label: "port 1 near the end",
        port0: 0.0,
        port1: 0.90,
        counts: [0, 225],
        late_a: 0x04,
    },
    // Past the end of the model: the count loop runs out of `Y` first, so the count
    // clamps at $FF and the normalizer's other clamp ($30) is what bounds `A` at $04 —
    // the same byte the 0.90 band reaches, i.e. the top of the travel saturates.
    PaddleBand {
        label: "port 1 past the end",
        port0: 0.0,
        port1: 1.60,
        counts: [0, 255],
        late_a: 0x04,
    },
    // Both ports moved together, so the two counts differ from every single-port row and
    // the row cannot be satisfied by reading the wrong one of them.
    PaddleBand {
        label: "both ports",
        port0: 0.45,
        port1: 0.45,
        counts: [112, 112],
        late_a: 0x20,
    },
];

/// Park the CPU at the key loop, hold the steer key, and stop mid-restart-frame at
/// `$40DD` with the latch in the registers.
fn ride_to_the_latch(m: &mut SemanticMachine) -> (u8, u8) {
    m.key_down(STEER_KEY);
    let reached = m.run_until(|pc| pc == LATE_ENTRY, 100_000);
    assert!(
        reached.is_ok(),
        "the steer key never reached the late-entry header"
    );
    (m.cpu.x, m.cpu.a)
}

/// Stop at every `$4225` until the late entry, and hand back the `(port index, count)`
/// pair of each calibration call in the order the tail makes them. Needs the fused layer
/// off; the latch is re-read here too, and the test asserts it is the same byte.
fn count_calls_in_order(m: &mut SemanticMachine) -> (Vec<(u8, u8)>, (u8, u8)) {
    m.key_down(STEER_KEY);
    let mut visits = Vec::new();
    let mut late = (0u8, 0u8);
    for _ in 0..8 {
        if m.run_until(|pc| pc == COUNT_EXIT || pc == LATE_ENTRY, 100_000)
            .is_err()
        {
            break;
        }
        if m.cpu.pc != COUNT_EXIT {
            late = (m.cpu.x, m.cpu.a);
            break;
        }
        visits.push((m.cpu.x, m.cpu.y));
        m.step();
    }
    (visits, late)
}

/// **The reload tail's latch follows port 1, and the board's normalizer is the domain's
/// normalizer.** Pinned per band; see the module header for the four claims and the four
/// things they stop short of.
#[test]
fn the_paddle_behind_the_restart_latch() {
    let mut parked_page: Option<Vec<u8>> = None;
    for band in BANDS {
        // ---- the fused layer on: the byte the game actually carries ---------------
        let mut m = booted_machine(0);
        m.set_paddle(0, band.port0);
        m.set_paddle(1, band.port1);
        let late = ride_to_the_latch(&mut m);
        assert_eq!(
            late.0, LATE_X,
            "{}: the X half of the latch moved with the paddle",
            band.label
        );
        assert_eq!(
            late,
            (LATE_X, band.late_a),
            "{}: the $40DD latch the board left moved",
            band.label
        );
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "{}: the latch's frame did not land in MAIN",
            band.label
        );
        assert_eq!(
            (m.peek(DROP_BUDGET), m.peek(DIFFICULTY)),
            (band.late_a, 0),
            "{}: the late entry did not arm $42DB with its own A, or restacked $42E0 as \
             well",
            band.label
        );

        // ---- the same opening, authored by the domain with the board's own counts --
        let game = Game::opening_after_keyloop(
            Bcd16::ZERO,
            RestartInput {
                keyboard: STEER_KEY,
                paddle_counts: band.counts,
            },
            quiet_input(),
        );
        let board: DomainSnapshot = m.domain_snapshot();
        assert_eq!(
            game.snapshot().bomb_drop_counter,
            board.bomb_drop_counter,
            "{}: handed the board's own two counts, the domain armed its drop budget with \
             a different byte",
            band.label
        );
        assert_eq!(
            (
                game.snapshot().bomb_drop_counter,
                game.snapshot().difficulty
            ),
            (band.late_a, 0),
            "{}: the domain's byte is not the byte the board's latch became",
            band.label
        );

        // ---- the fused layer off: the two calls, in order, with raw counts ---------
        let mut d = booted_machine(0);
        d.defuse_routines(true);
        d.set_paddle(0, band.port0);
        d.set_paddle(1, band.port1);
        let (visits, defused_late) = count_calls_in_order(&mut d);
        assert_eq!(
            visits,
            vec![(0, band.counts[0]), (1, band.counts[1])],
            "{}: the calibration calls are not the pinned (port, count) pair in the \
             pinned order",
            band.label
        );
        assert_eq!(
            defused_late, late,
            "{}: the fused routine layer changed a timing reading",
            band.label
        );

        // ---- the normalizer, at a count that is not zero --------------------------
        assert_eq!(
            read_paddle_value(band.counts[1]),
            band.late_a,
            "{}: read_paddle_value({:#04x}) is not the byte the board's own shift/subtract/\
             clamp chain left in A",
            band.label,
            band.counts[1]
        );
        // ---- the picture: nothing at all moves ------------------------------------
        let page = page_of(&m);
        assert_eq!(
            page.len(),
            8_192,
            "{}: not the whole HIRES page",
            band.label
        );
        match &parked_page {
            None => parked_page = Some(page),
            Some(base) => assert_eq!(
                page.as_slice(),
                base.as_slice(),
                "{}: a moved paddle changed the opening frame's page, so the claim that \
                 the latch byte spends itself only later is wrong",
                band.label
            ),
        }
    }

    // The discriminating band has to stay discriminating: if the first reading ever
    // normalizes to the same byte as the latch, the ordering claim above is vacuous.
    let first = BANDS
        .iter()
        .find(|b| b.port0 > 0.0)
        .expect("the band table lost its first-port band");
    assert_ne!(
        read_paddle_value(first.counts[0]),
        first.late_a,
        "port 0's count no longer normalizes away from the latch, so no band here can \
         tell the first reading from the second"
    );
}
