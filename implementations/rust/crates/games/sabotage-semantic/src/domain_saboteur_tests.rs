//! D4 differential: the `$58F8` saboteur slice against `check_sabotage`.
//!
//! The slice covers the detection (single-column checks plus the two
//! 15-byte sums that skip their boundary column), the busy-scan deferral,
//! the arming frame that runs a full column cycle, the explode-at-boundary
//! branch, the column setup (neighbour INC, dig DEC, the four y-move modes —
//! including the DEC-flag BEQ that makes mode 1 reachable) and the walk step
//! (y-move tables indexed by the countdown's old value minus one, the side-1
//! carry at x_lo=7, the side-2 borrow at x_lo=0, and the two-rows-per-frame
//! MoveDown phase).
//!
//! Machine facts the cases pin down: the routine runs one phase per call and
//! the two `draw_walking_para` JSRs only touch HIRES and the `$5B58` frame
//! buffer, so the board (side, walk block, ground, gun timer) diffs cleanly;
//! `$5B28` is written by detection **before** the busy scan, so a deferred
//! walk leaves a nonzero side behind; the sums add columns 22..=36 and
//! 1..=15 (skipping 21 and 0); and the scan's stop condition is
//! "nonzero and not strictly lower than the neighbour column towards the
//! gun". The out-of-table scan wrap stays out — the domain panics on it and
//! the routine_equiv tests never reach it.

use crate::SemanticMachine;
use sabotage_domain::{
    check_sabotage, Para, SaboteurWalk, GROUND_COLUMNS, PARA_SLOTS, PARA_YMOVE_0, PARA_YMOVE_1,
    PARA_YMOVE_2, PARA_YMOVE_3,
};

const SENTINEL: u16 = 0x02ff;
const GUN_COUNTER: u16 = 0x42e8;
const WALK_BASE: u16 = 0x5b26;
const SIDE: u16 = 0x5b28;
const PARA_BASE: u16 = 0x436d;
const PARA_STRIDE: u16 = 5;
const GROUND_BASE: u16 = 0x43e5;
const BOMBER_COUNT: u16 = 0x42d5;
const HELI_COUNT: u16 = 0x6429;
const YMOVE_0: u16 = 0x5b2e;
const YMOVE_1: u16 = 0x5b35;
const YMOVE_3: u16 = 0x5b3c;
const YMOVE_2: u16 = 0x5b43;

/// The diffed board: everything `$58F8` reads or writes outside the draw.
#[derive(Clone, Debug, PartialEq, Eq)]
struct SaboBoard {
    side: u8,
    walk: SaboteurWalk,
    ground: [u8; GROUND_COLUMNS],
    paras: [Para; PARA_SLOTS],
    bomber_count: u8,
    helicopter_count: u8,
    gun_counter: u8,
}

impl Default for SaboBoard {
    fn default() -> Self {
        Self {
            side: 0,
            walk: SaboteurWalk::default(),
            ground: [0; GROUND_COLUMNS],
            paras: std::array::from_fn(|_| Para::default()),
            bomber_count: 0,
            helicopter_count: 0,
            gun_counter: 0,
        }
    }
}

fn run_routine(m: &mut SemanticMachine) {
    m.cpu.sp = 0xfd;
    m.bus.ram[0x01fe] = (SENTINEL & 0xff) as u8;
    m.bus.ram[0x01ff] = (SENTINEL >> 8) as u8;
    m.cpu.pc = 0x58f8;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    let mut steps = 0u64;
    while m.cpu.pc != SENTINEL + 1 {
        m.step();
        steps += 1;
        assert!(steps < 2_000_000, "routine stuck at ${:04X}", m.cpu.pc);
    }
}

/// Seeds the machine from `board`, runs the routine, then applies the pure
/// function to a copy of the board and compares the full state.
fn diff_case(name: &str, board: &SaboBoard) -> SaboBoard {
    let mut expected = board.clone();

    let mut m = SemanticMachine::new();
    seed_machine(&mut m, board);
    run_routine(&mut m);

    check_sabotage(
        &mut expected.side,
        &mut expected.walk,
        &mut expected.ground,
        &expected.paras,
        expected.bomber_count,
        expected.helicopter_count,
        &mut expected.gun_counter,
    );

    assert_eq!(read_board(&m), expected, "{name}: saboteur board");
    expected
}

fn seed_machine(m: &mut SemanticMachine, board: &SaboBoard) {
    m.poke(GUN_COUNTER, board.gun_counter);
    // Zero the whole walk block first, then write the seeded state — the
    // boot image must not leak into the diff.
    for offset in 0..8u16 {
        m.poke(WALK_BASE + offset, 0);
    }
    m.poke(WALK_BASE, board.walk.horizontal_mvmt);
    m.poke(WALK_BASE + 1, board.walk.walk_in_progress);
    m.poke(SIDE, board.side);
    m.poke(WALK_BASE + 3, board.walk.walk_x_hi);
    m.poke(WALK_BASE + 4, board.walk.walk_x_lo);
    m.poke(WALK_BASE + 5, board.walk.walk_y);
    m.poke(WALK_BASE + 6, board.walk.anim_mode);
    m.poke(WALK_BASE + 7, board.walk.extra_drop);

    for (column, &height) in board.ground.iter().enumerate() {
        m.poke(GROUND_BASE + column as u16, height);
    }
    for (slot, para) in board.paras.iter().enumerate() {
        let base = PARA_BASE + slot as u16 * PARA_STRIDE;
        m.poke(base, para.status);
        m.poke(base + 1, para.old_status);
    }
    m.poke(BOMBER_COUNT, board.bomber_count);
    m.poke(HELI_COUNT, board.helicopter_count);
}

fn read_board(m: &SemanticMachine) -> SaboBoard {
    SaboBoard {
        side: m.peek(SIDE),
        walk: SaboteurWalk {
            horizontal_mvmt: m.peek(WALK_BASE),
            walk_in_progress: m.peek(WALK_BASE + 1),
            walk_x_hi: m.peek(WALK_BASE + 3),
            walk_x_lo: m.peek(WALK_BASE + 4),
            walk_y: m.peek(WALK_BASE + 5),
            anim_mode: m.peek(WALK_BASE + 6),
            extra_drop: m.peek(WALK_BASE + 7),
        },
        ground: std::array::from_fn(|column| m.peek(GROUND_BASE + column as u16)),
        paras: std::array::from_fn(|slot| {
            let base = PARA_BASE + slot as u16 * PARA_STRIDE;
            Para {
                status: m.peek(base),
                old_status: m.peek(base + 1),
                ..Para::default()
            }
        }),
        bomber_count: m.peek(BOMBER_COUNT),
        helicopter_count: m.peek(HELI_COUNT),
        gun_counter: m.peek(GUN_COUNTER),
    }
}

fn walking(side: u8) -> SaboBoard {
    SaboBoard {
        side,
        walk: SaboteurWalk {
            walk_in_progress: 1,
            ..SaboteurWalk::default()
        },
        ..SaboBoard::default()
    }
}

#[test]
fn the_ymove_tables_match_boot_ram() {
    let m = SemanticMachine::new();
    for (base, table) in [
        (YMOVE_0, PARA_YMOVE_0),
        (YMOVE_1, PARA_YMOVE_1),
        (YMOVE_3, PARA_YMOVE_3),
        (YMOVE_2, PARA_YMOVE_2),
    ] {
        let ram: [i8; 7] = std::array::from_fn(|i| m.peek(base + i as u16) as i8);
        assert_eq!(table, ram, "table at ${base:04X}");
    }
}

#[test]
fn the_gun_timer_guard_freezes_the_walk() {
    let mut board = walking(1);
    board.gun_counter = 1;
    board.walk.horizontal_mvmt = 3;
    board.walk.walk_x_hi = 10;
    board.walk.walk_x_lo = 2;
    board.walk.walk_y = 0x40;
    board.walk.anim_mode = 2;
    board.walk.extra_drop = 4;
    // A breach on the ground must not arm or step while the gun explodes.
    board.ground[16] = 4;
    let after = diff_case("gun timer guard", &board);
    assert_eq!(after, board);
}

#[test]
fn no_breach_resets_the_side_and_returns() {
    // A stale side from a previous episode; flat ground must clear it.
    let board = SaboBoard {
        side: 2,
        ..SaboBoard::default()
    };
    let after = diff_case("no breach", &board);
    assert_eq!(after.side, 0);
    assert_eq!(after.walk, SaboteurWalk::default());
    assert_eq!(after.gun_counter, 0);
}

#[test]
fn the_left_single_check_arms_and_the_arming_frame_walks() {
    // Column 15 at 5 clears the 3-high single check; the scan then skips the
    // flat column 16, stops at 15, raises column 16, digs 15 (diff 5 →
    // extra_drop 15, mode 2) and steps once: mvmt 7→6, y −2, x_lo 0→1.
    let mut board = SaboBoard::default();
    board.ground[15] = 5;
    let after = diff_case("left single check arms", &board);
    assert_eq!(after.side, 1);
    assert_eq!(after.walk.walk_in_progress, 1);
    assert_eq!(after.walk.walk_x_hi, 15);
    assert_eq!(after.walk.walk_x_lo, 1);
    assert_eq!(after.walk.horizontal_mvmt, 6);
    assert_eq!(after.walk.anim_mode, 2);
    assert_eq!(after.walk.extra_drop, 15);
    // stop_row[4] = $A0, +4 = $A4, minus the first mode-2 step ($-1).
    assert_eq!(after.walk.walk_y, 0xa3);
    assert_eq!(after.ground[15], 4);
    assert_eq!(after.ground[16], 1);
    assert_eq!(after.gun_counter, 0);
}

#[test]
fn the_left_sum_arms_when_no_single_column_qualifies() {
    // Two two-high stacks at 13/14: no single column reaches its threshold,
    // but the 15-byte left sum is 4 → side 1. The scan stops at 14 (diff 2 →
    // extra_drop 0, mode 2), so the next frame restarts the cycle right
    // after the horizontal phase.
    let mut board = SaboBoard::default();
    board.ground[13] = 2;
    board.ground[14] = 2;
    let after = diff_case("left sum arms", &board);
    assert_eq!(after.side, 1);
    assert_eq!(after.walk.walk_x_hi, 14);
    assert_eq!(after.walk.walk_x_lo, 1);
    assert_eq!(after.walk.horizontal_mvmt, 6);
    assert_eq!(after.walk.anim_mode, 2);
    assert_eq!(after.walk.extra_drop, 0);
    // stop_row[1] = $AF, +4 = $B3, minus the first mode-2 step ($-1).
    assert_eq!(after.walk.walk_y, 0xb2);
    assert_eq!(after.ground[14], 1);
    assert_eq!(after.ground[15], 1);
    assert_eq!(after.ground[13], 2);
}

#[test]
fn explode_when_the_scan_stops_at_the_left_boundary() {
    // Column 16 at 5: the scan stops at the boundary column immediately —
    // the gun explodes and the walk stays armed but frozen (the machine
    // never clears `$5B27` on the explode path).
    let mut board = SaboBoard::default();
    board.ground[16] = 5;
    let after = diff_case("explode left", &board);
    assert_eq!(after.side, 1);
    assert_eq!(after.walk.walk_in_progress, 1);
    assert_eq!(after.walk.horizontal_mvmt, 0);
    assert_eq!(after.walk.extra_drop, 0);
    assert_eq!(after.gun_counter, 0xff);
    assert_eq!(after.ground[16], 5);
}

#[test]
fn the_right_sum_arms_and_the_mirror_cycle_runs() {
    // Column 30 at 4 (every single check silent, right sum 4 ≥ 4): the scan
    // skips the flat columns 21..=29, stops at 30, raises 29, digs 30 (diff
    // 4 → extra_drop 10) and steps with the side-2 x_lo borrow
    // (0 → $FF → x_hi−1, x_lo←6).
    let mut board = SaboBoard::default();
    board.ground[30] = 4;
    let after = diff_case("right sum arms", &board);
    assert_eq!(after.side, 2);
    assert_eq!(after.walk.walk_x_hi, 29);
    assert_eq!(after.walk.walk_x_lo, 6);
    assert_eq!(after.walk.horizontal_mvmt, 6);
    assert_eq!(after.walk.anim_mode, 2);
    assert_eq!(after.walk.extra_drop, 10);
    // stop_row[3] = $A5, +4 = $A9, minus the first mode-2 step ($-1).
    assert_eq!(after.walk.walk_y, 0xa8);
    assert_eq!(after.ground[29], 1);
    assert_eq!(after.ground[30], 3);
}

#[test]
fn explode_when_the_scan_stops_at_the_right_boundary() {
    // Mirror of the left explode: column 21 at 4 arms side 2 and the scan
    // stops at the boundary column immediately.
    let mut board = SaboBoard::default();
    board.ground[21] = 4;
    let after = diff_case("explode right", &board);
    assert_eq!(after.side, 2);
    assert_eq!(after.walk.walk_in_progress, 1);
    assert_eq!(after.walk.horizontal_mvmt, 0);
    assert_eq!(after.walk.extra_drop, 0);
    assert_eq!(after.gun_counter, 0xff);
    assert_eq!(after.ground[21], 4);
}

#[test]
fn the_left_sum_skips_column_zero() {
    // The X=15..1 loop adds columns 1..=15 only: a four-high stack on
    // column 0 alone breaches nothing.
    let mut board = SaboBoard::default();
    board.ground[0] = 4;
    let after = diff_case("left sum skips column 0", &board);
    assert_eq!(after.side, 0);
    assert_eq!(after.walk.walk_in_progress, 0);
}

#[test]
fn the_right_sum_skips_column_21() {
    // Mirror quirk: the right sum adds columns 22..=36, so a two-high stack
    // on column 21 (below the 4-high single check) breaches nothing.
    let mut board = SaboBoard::default();
    board.ground[21] = 2;
    let after = diff_case("right sum skips column 21", &board);
    assert_eq!(after.side, 0);
    assert_eq!(after.walk.walk_in_progress, 0);
}

#[test]
fn a_live_para_defers_the_walk_but_keeps_the_side() {
    // Detection writes `$5B28` before the busy scan: the side survives the
    // deferral while the walk never arms.
    let mut board = SaboBoard::default();
    board.ground[16] = 4;
    board.paras[3].status = 1;
    let after = diff_case("para defers", &board);
    assert_eq!(after.side, 1);
    assert_eq!(after.walk.walk_in_progress, 0);
    assert_eq!(after.gun_counter, 0);
    assert_eq!(after.ground[16], 4);
}

#[test]
fn a_bomber_count_defers_the_walk() {
    let mut board = SaboBoard::default();
    board.ground[15] = 3;
    board.bomber_count = 1;
    let after = diff_case("bomber defers", &board);
    assert_eq!(after.side, 1);
    assert_eq!(after.walk.walk_in_progress, 0);
}

#[test]
fn a_helicopter_count_defers_the_walk() {
    let mut board = SaboBoard::default();
    board.ground[15] = 3;
    board.helicopter_count = 1;
    let after = diff_case("helicopter defers", &board);
    assert_eq!(after.side, 1);
    assert_eq!(after.walk.walk_in_progress, 0);
}

#[test]
fn mode_three_latches_for_a_one_high_cliff() {
    // ground[13..=17] = 1,1,2,1,2: the left sum (1+1+2) arms side 1; the
    // scan passes column 16 (1 < 2) and stops at 15 (2 ≥ 1) — diff 1 on a
    // column above one latches mode 3 (extra_drop untouched at 0).
    let mut board = SaboBoard::default();
    board.ground[13] = 1;
    board.ground[14] = 1;
    board.ground[15] = 2;
    board.ground[16] = 1;
    board.ground[17] = 2;
    let after = diff_case("mode three", &board);
    assert_eq!(after.side, 1);
    assert_eq!(after.walk.anim_mode, 3);
    assert_eq!(after.walk.extra_drop, 0);
    // stop_row[1] = $AF, +4 = $B3, minus YMOVE_3[6] ($-2).
    assert_eq!(after.walk.walk_y, 0xb1);
    assert_eq!(after.walk.horizontal_mvmt, 6);
    assert_eq!(after.walk.walk_x_hi, 15);
    assert_eq!(after.ground[15], 1);
    assert_eq!(after.ground[16], 2);
    assert_eq!(after.ground[17], 2);
}

#[test]
fn mode_one_latches_when_the_dug_column_would_vanish() {
    // ground[14..=16] = 3,1,0: the left sum arms side 1; the scan stops at
    // 15 (1 ≥ 0) — diff 1, but the DEC leaves the column at zero, and the
    // BEQ after the DEC tests that zero, not the diff: mode stays 1 (the
    // all-zero table), extra_drop stays 0.
    let mut board = SaboBoard::default();
    board.ground[14] = 3;
    board.ground[15] = 1;
    let after = diff_case("mode one", &board);
    assert_eq!(after.side, 1);
    assert_eq!(after.walk.anim_mode, 1);
    assert_eq!(after.walk.extra_drop, 0);
    // stop_row[0] = $B4, +4 = $B8; YMOVE_1 never moves the row.
    assert_eq!(after.walk.walk_y, 0xb8);
    assert_eq!(after.walk.horizontal_mvmt, 6);
    assert_eq!(after.ground[15], 0);
    assert_eq!(after.ground[16], 1);
    assert_eq!(after.ground[14], 3);
}

#[test]
fn move_down_drops_two_rows_per_frame() {
    // Mid-walk with the countdown exhausted: MoveDown drops two rows and
    // consumes two extra_drop, with no horizontal motion.
    let mut board = walking(1);
    board.walk.horizontal_mvmt = 0;
    board.walk.extra_drop = 5;
    board.walk.walk_x_hi = 10;
    board.walk.walk_x_lo = 3;
    board.walk.walk_y = 0x40;
    board.walk.anim_mode = 2;
    let after = diff_case("move down two", &board);
    assert_eq!(after.walk.walk_y, 0x42);
    assert_eq!(after.walk.extra_drop, 3);
    assert_eq!(after.walk.horizontal_mvmt, 0);
    assert_eq!(after.walk.walk_x_hi, 10);
    assert_eq!(after.walk.walk_x_lo, 3);
}

#[test]
fn move_down_drops_one_row_at_the_last_drop() {
    let mut board = walking(2);
    board.walk.horizontal_mvmt = 0;
    board.walk.extra_drop = 1;
    board.walk.walk_y = 0x40;
    let after = diff_case("move down one", &board);
    assert_eq!(after.walk.walk_y, 0x41);
    assert_eq!(after.walk.extra_drop, 0);
}

#[test]
fn side_one_carries_x_lo_at_seven() {
    // The last horizontal step of a column: YMOVE_0[0] = +1, and x_lo 6→7
    // carries into x_hi (x_lo←0, mvmt←0).
    let mut board = walking(1);
    board.walk.horizontal_mvmt = 1;
    board.walk.walk_x_hi = 10;
    board.walk.walk_x_lo = 6;
    board.walk.walk_y = 0x40;
    board.walk.anim_mode = 0;
    let after = diff_case("x_lo carry", &board);
    assert_eq!(after.walk.walk_x_hi, 11);
    assert_eq!(after.walk.walk_x_lo, 0);
    assert_eq!(after.walk.horizontal_mvmt, 0);
    assert_eq!(after.walk.walk_y, 0x41);
}

#[test]
fn side_two_borrows_x_lo_at_zero() {
    // Mirror: x_lo 0 → $FF borrows into x_hi (x_lo←6), YMOVE_3[0] = +2.
    let mut board = walking(2);
    board.walk.horizontal_mvmt = 1;
    board.walk.walk_x_hi = 10;
    board.walk.walk_x_lo = 0;
    board.walk.walk_y = 0x40;
    board.walk.anim_mode = 3;
    let after = diff_case("x_lo borrow", &board);
    assert_eq!(after.walk.walk_x_hi, 9);
    assert_eq!(after.walk.walk_x_lo, 6);
    assert_eq!(after.walk.horizontal_mvmt, 0);
    assert_eq!(after.walk.walk_y, 0x42);
}
