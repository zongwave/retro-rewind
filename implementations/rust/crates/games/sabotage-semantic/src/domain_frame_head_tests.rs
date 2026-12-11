//! D4 differential: the frame-head state machine (`$40B4`–`$4127`) against
//! `frame_head_step`.
//!
//! The frame head never RTSes — it dispatches into the frame body — so the
//! board runs a whole machine frame from `MAIN` (`$40B4`, the harness's
//! frame boundary) and compares only the nine bytes the head owns. The body
//! is seeded inert: `$4263` = 0 skips the `$412F` group (and with it the
//! `$42D6` drop gate whose `try_drop_bomb` halves the `$42DB` budget), the
//! flier-create counter stays above its gate, the gun timer is mid-count
//! (no redraw, no explode, no warm-init jump), the copy-protection counter
//! stays clear of its wrap, the paddle sel flag keeps `check_button`
//! inert, and the flier footprint is zeroed (the boot image leaks ROM bytes
//! into `$4345`, and `update_fliers` moves the records every frame). Nothing
//! outside the head writes the compared bytes in that configuration.
//!
//! The late-entry cases also pin the `$440D`/`$4413` boot tables against
//! the domain constants: the machine loads its thresholds from the tables,
//! the pure function from `PARA_THRESHOLDS`/`FLIER_THRESHOLDS`.

use crate::{SemanticMachine, MAIN};
use sabotage_domain::{frame_head_step, FrameHeadWorld};

const DELAY_COUNTER: u16 = 0x42d9;
const BOMBER_MODE: u16 = 0x42da;
const BOMB_DROP_COUNTER: u16 = 0x42db;
const DIFFICULTY: u16 = 0x42e0;
const HELI_MODE_LO: u16 = 0x42e2;
const HELI_MODE_HI: u16 = 0x42e3;
const PARA_DROP_THRESHOLD: u16 = 0x42ed;
const FLIER_CREATE_THRESHOLD: u16 = 0x42ee;
const WAVE_COUNTER: u16 = 0x42ef;
const SET_TO_ONE: u16 = 0x4263;
const FLIER_CREATE_COUNTER: u16 = 0x42d7;
const GUN_TIMER: u16 = 0x42e8;
const PADDLE_SEL_FLAG: u16 = 0x42df;
const CP_CHECK_CTR: u16 = 0x42bb;
const FLIER_BASE: u16 = 0x4345;
const FLIER_FOOTPRINT: u16 = 4 * 10;

/// The diffed board: the nine bytes the frame head owns, with the two mode
/// counters packed the way the snapshot export reads them.
#[derive(Clone, Debug, PartialEq, Eq)]
struct FrameHeadBoard {
    delay_counter: u8,
    bomber_mode: u8,
    bomb_drop_counter: u8,
    difficulty: u8,
    heli_mode_counter: u16,
    para_drop_threshold: u8,
    flier_create_threshold: u8,
    wave_counter: u8,
}

impl Default for FrameHeadBoard {
    fn default() -> Self {
        Self {
            delay_counter: 0,
            bomber_mode: 0,
            bomb_drop_counter: 0,
            difficulty: 0,
            heli_mode_counter: 0,
            para_drop_threshold: 0,
            flier_create_threshold: 0,
            wave_counter: 0,
        }
    }
}

/// Seeds the machine from `board`, runs one whole frame, then applies the
/// pure function to a copy of the board and compares the nine bytes.
fn diff_case(name: &str, board: &FrameHeadBoard) {
    let mut expected = board.clone();
    frame_head_step(&mut FrameHeadWorld {
        delay_counter: &mut expected.delay_counter,
        bomber_mode: &mut expected.bomber_mode,
        bomb_drop_counter: &mut expected.bomb_drop_counter,
        difficulty: &mut expected.difficulty,
        heli_mode_counter: &mut expected.heli_mode_counter,
        para_drop_threshold: &mut expected.para_drop_threshold,
        flier_create_threshold: &mut expected.flier_create_threshold,
        wave_counter: &mut expected.wave_counter,
    });

    let mut m = SemanticMachine::new();
    seed_machine(&mut m, board);
    m.cpu.pc = MAIN;
    m.cpu.sp = 0xfd;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    let end = m.run_frame(4_000_000);
    assert_eq!(
        end, MAIN,
        "{name}: the frame did not return to the boundary (pc=${end:04X})"
    );

    assert_eq!(
        m.peek(DELAY_COUNTER),
        expected.delay_counter,
        "{name}: delay"
    );
    assert_eq!(m.peek(BOMBER_MODE), expected.bomber_mode, "{name}: bomber");
    assert_eq!(
        m.peek(BOMB_DROP_COUNTER),
        expected.bomb_drop_counter,
        "{name}: bomb drop"
    );
    assert_eq!(
        m.peek(DIFFICULTY),
        expected.difficulty,
        "{name}: difficulty"
    );
    assert_eq!(
        m.peek(HELI_MODE_LO) as u16 | (m.peek(HELI_MODE_HI) as u16) << 8,
        expected.heli_mode_counter,
        "{name}: mode counters"
    );
    assert_eq!(
        m.peek(PARA_DROP_THRESHOLD),
        expected.para_drop_threshold,
        "{name}: para threshold"
    );
    assert_eq!(
        m.peek(FLIER_CREATE_THRESHOLD),
        expected.flier_create_threshold,
        "{name}: flier threshold"
    );
    assert_eq!(m.peek(WAVE_COUNTER), expected.wave_counter, "{name}: wave");
}

fn seed_machine(m: &mut SemanticMachine, board: &FrameHeadBoard) {
    // Zero the flier footprint first — the boot image leaks ROM bytes into
    // `$4345`, and `update_fliers` moves the records every frame.
    for addr in FLIER_BASE..FLIER_BASE + FLIER_FOOTPRINT {
        m.poke(addr, 0);
    }
    // The inert body seed: every frame the head runs the body, and the
    // body must stay clear of the compared bytes.
    m.poke(SET_TO_ONE, 0);
    m.poke(FLIER_CREATE_COUNTER, 2);
    m.poke(GUN_TIMER, 5);
    m.poke(PADDLE_SEL_FLAG, 0);
    m.poke(CP_CHECK_CTR, 0);
    // The frame-head bytes.
    m.poke(DELAY_COUNTER, board.delay_counter);
    m.poke(BOMBER_MODE, board.bomber_mode);
    m.poke(BOMB_DROP_COUNTER, board.bomb_drop_counter);
    m.poke(DIFFICULTY, board.difficulty);
    m.poke(HELI_MODE_LO, (board.heli_mode_counter & 0xff) as u8);
    m.poke(HELI_MODE_HI, (board.heli_mode_counter >> 8) as u8);
    m.poke(PARA_DROP_THRESHOLD, board.para_drop_threshold);
    m.poke(FLIER_CREATE_THRESHOLD, board.flier_create_threshold);
    m.poke(WAVE_COUNTER, board.wave_counter);
    // `$440D`/`$4413` keep their boot values — the late-entry cases pin
    // them against the domain constants.
}

#[test]
fn the_delay_gate_decrements_and_skips_the_rest_of_the_head() {
    let mut board = FrameHeadBoard::default();
    board.delay_counter = 5;
    diff_case("delay gate", &board);
}

#[test]
fn a_bomber_wave_with_budget_skips_everything() {
    let mut board = FrameHeadBoard::default();
    board.bomber_mode = 1;
    board.bomb_drop_counter = 4;
    board.difficulty = 2;
    diff_case("bomber budget", &board);
}

#[test]
fn the_bomber_reset_at_maximum_difficulty_stops_at_the_reset() {
    let mut board = FrameHeadBoard::default();
    board.bomber_mode = 1;
    board.difficulty = 5;
    board.wave_counter = 3;
    board.para_drop_threshold = 0x11;
    board.flier_create_threshold = 0x22;
    diff_case("reset at difficulty 5", &board);
}

#[test]
fn the_bomber_reset_increments_difficulty_and_loads_the_thresholds() {
    let mut board = FrameHeadBoard::default();
    board.bomber_mode = 1;
    board.difficulty = 2;
    board.wave_counter = 3;
    diff_case("reset loads thresholds", &board);
}

#[test]
fn the_mode_counter_wrap_below_three_stops_at_the_sub_count() {
    let mut board = FrameHeadBoard::default();
    board.heli_mode_counter = 0x00ff;
    board.wave_counter = 1;
    diff_case("sub-count below three", &board);
}

#[test]
fn the_mode_counter_wrap_at_three_loads_delay_and_advances_the_wave() {
    let mut board = FrameHeadBoard::default();
    board.heli_mode_counter = 0x02ff;
    board.wave_counter = 1;
    diff_case("wrap at three", &board);
}

#[test]
fn the_high_mode_byte_wraps_independently() {
    let mut board = FrameHeadBoard::default();
    board.heli_mode_counter = 0xffff;
    diff_case("high byte wrap", &board);
}

#[test]
fn the_wave_flip_rearms_the_bomber_wave_without_touching_difficulty() {
    let mut board = FrameHeadBoard::default();
    board.heli_mode_counter = 0x02ff;
    board.wave_counter = 5;
    board.difficulty = 3;
    diff_case("wave flip", &board);
}

#[test]
fn a_reset_and_a_mode_wrap_can_land_in_the_same_frame() {
    let mut board = FrameHeadBoard::default();
    board.bomber_mode = 1;
    board.difficulty = 0;
    board.heli_mode_counter = 0x02ff;
    board.wave_counter = 5;
    diff_case("reset + wrap", &board);
}
