//! D4 differential: the `$6928` bomb-drop gate against `update_bomb_drop`.
//!
//! The slice covers the guard (bomber mode / delay counter / drop counter),
//! the bomb-slot scan (slot 1 first), the flier lane scan (direction, the
//! column window), the drop-point pre-write into `x_hi` and the top-row lane
//! check with its row skip, the stale-mirror quirk and the commit tail
//! (the `$42DB` decrement, at most one bomb per gate).
//!
//! Machine facts the cases pin down: the routine reads the flier records
//! (`$4345`, stride 10) and the top-row byte `$6277` (boot RAM:
//! `flier_rows[0]`), and writes only the bomb records (`$6B49`, field stride
//! 2, slot +1) and `$42DB`; the flier records, `$42D9` and `$42DA` are
//! read-only. The zero-page scratch (`$74`, `$76`..`$78`) is filled before
//! it is read, so the boot image there never leaks into the diff.

use crate::SemanticMachine;
use sabotage_domain::{update_bomb_drop, Bomb, Flier, BOMB_SLOTS, FLIER_ROWS, FLIER_SLOTS};

const SENTINEL: u16 = 0x02ff;
const FLIER_BASE: u16 = 0x4345;
const FLIER_STRIDE: u16 = 10;
const FLIER_FOOTPRINT: u16 = 4 * 10;
const BOMB_BASE: u16 = 0x6b49;
const BOMB_FIELD_STRIDE: u16 = 2;
const BOMB_FOOTPRINT: u16 = 9 * 2;
const DELAY_COUNTER: u16 = 0x42d9;
const BOMBER_MODE: u16 = 0x42da;
const BOMB_DROP_COUNTER: u16 = 0x42db;
const FLIER_ROWS_TABLE: u16 = 0x6277;

/// The diffed board: everything `$6928` reads or writes outside scratch.
#[derive(Clone, Debug, PartialEq, Eq)]
struct BombBoard {
    fliers: [Flier; FLIER_SLOTS],
    bombs: [Bomb; BOMB_SLOTS],
    bomber_mode: u8,
    delay_counter: u8,
    bomb_drop_counter: u8,
}

impl Default for BombBoard {
    fn default() -> Self {
        Self {
            fliers: [Flier::default(); FLIER_SLOTS],
            bombs: [Bomb::default(); BOMB_SLOTS],
            // A live gate: the drop-path tests only override the fliers.
            bomber_mode: 1,
            delay_counter: 0,
            bomb_drop_counter: 4,
        }
    }
}

fn run_update(m: &mut SemanticMachine) {
    m.cpu.sp = 0xfd;
    m.bus.ram[0x01fe] = (SENTINEL & 0xff) as u8;
    m.bus.ram[0x01ff] = (SENTINEL >> 8) as u8;
    m.cpu.pc = 0x6928;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    let mut steps = 0u64;
    while m.cpu.pc != SENTINEL + 1 {
        m.step();
        steps += 1;
        assert!(steps < 4_000_000, "routine stuck at ${:04X}", m.cpu.pc);
    }
}

/// Seeds the machine from `board`, runs the routine, then applies the pure
/// function to a copy of the board and compares the full state.
fn diff_case(name: &str, board: &BombBoard) -> BombBoard {
    let mut expected = board.clone();
    update_bomb_drop(
        &expected.fliers,
        expected.bomber_mode,
        expected.delay_counter,
        &mut expected.bombs,
        &mut expected.bomb_drop_counter,
    );

    let mut m = SemanticMachine::new();
    seed_machine(&mut m, board);
    run_update(&mut m);

    assert_eq!(read_bombs(&m), expected.bombs, "{name}: bomb records");
    assert_eq!(
        m.peek(BOMB_DROP_COUNTER),
        expected.bomb_drop_counter,
        "{name}: drop counter"
    );
    assert_eq!(
        read_fliers(&m),
        board.fliers,
        "{name}: fliers are read-only"
    );
    assert_eq!(m.peek(DELAY_COUNTER), board.delay_counter, "{name}: delay");
    assert_eq!(m.peek(BOMBER_MODE), board.bomber_mode, "{name}: bomber");
    expected
}

fn seed_machine(m: &mut SemanticMachine, board: &BombBoard) {
    // Zero the footprints first, then write the seeded state — the boot
    // image must not leak into the diff.
    for addr in FLIER_BASE..FLIER_BASE + FLIER_FOOTPRINT {
        m.poke(addr, 0);
    }
    for (slot, flier) in board.fliers.iter().enumerate() {
        let base = FLIER_BASE + slot as u16 * FLIER_STRIDE;
        let bytes = [
            flier.old_status,
            flier.old_y,
            flier.old_x_column,
            flier.old_x_pixel,
            flier.status,
            flier.y,
            flier.x_column,
            flier.x_pixel,
            flier.x_velocity,
            flier.y_velocity,
        ];
        for (field, &value) in bytes.iter().enumerate() {
            m.poke(base + field as u16, value);
        }
    }
    for addr in BOMB_BASE..BOMB_BASE + BOMB_FOOTPRINT {
        m.poke(addr, 0);
    }
    for (slot, bomb) in board.bombs.iter().enumerate() {
        let base = BOMB_BASE + slot as u16;
        let bytes = [
            bomb.old_status,
            bomb.old_x_lo,
            bomb.old_x_hi,
            bomb.old_y,
            bomb.status,
            bomb.x_lo,
            bomb.x_hi,
            bomb.y,
            bomb.velocity_index,
        ];
        for (field, &value) in bytes.iter().enumerate() {
            m.poke(base + field as u16 * BOMB_FIELD_STRIDE, value);
        }
    }
    m.poke(DELAY_COUNTER, board.delay_counter);
    m.poke(BOMBER_MODE, board.bomber_mode);
    m.poke(BOMB_DROP_COUNTER, board.bomb_drop_counter);
    // `$6277` keeps its boot value (`flier_rows[0]`), and the zero-page
    // scratch (`$74`, `$76`..`$78`) is filled before it is read — neither
    // needs a seed.
}

fn read_bombs(m: &SemanticMachine) -> [Bomb; BOMB_SLOTS] {
    std::array::from_fn(|slot| {
        let base = BOMB_BASE + slot as u16;
        Bomb {
            old_status: m.peek(base),
            old_x_lo: m.peek(base + BOMB_FIELD_STRIDE),
            old_x_hi: m.peek(base + 2 * BOMB_FIELD_STRIDE),
            old_y: m.peek(base + 3 * BOMB_FIELD_STRIDE),
            status: m.peek(base + 4 * BOMB_FIELD_STRIDE),
            x_lo: m.peek(base + 5 * BOMB_FIELD_STRIDE),
            x_hi: m.peek(base + 6 * BOMB_FIELD_STRIDE),
            y: m.peek(base + 7 * BOMB_FIELD_STRIDE),
            velocity_index: m.peek(base + 8 * BOMB_FIELD_STRIDE),
        }
    })
}

fn read_fliers(m: &SemanticMachine) -> [Flier; FLIER_SLOTS] {
    std::array::from_fn(|slot| {
        let base = FLIER_BASE + slot as u16 * FLIER_STRIDE;
        Flier {
            old_status: m.peek(base),
            old_y: m.peek(base + 1),
            old_x_column: m.peek(base + 2),
            old_x_pixel: m.peek(base + 3),
            status: m.peek(base + 4),
            y: m.peek(base + 5),
            x_column: m.peek(base + 6),
            x_pixel: m.peek(base + 7),
            x_velocity: m.peek(base + 8),
            y_velocity: m.peek(base + 9),
        }
    })
}

/// A flier with the five fields the drop scan reads.
fn bomb_flier(
    old_status: u8,
    old_y: u8,
    old_x_column: u8,
    old_x_pixel: u8,
    x_velocity: u8,
) -> Flier {
    Flier {
        old_status,
        old_y,
        old_x_column,
        old_x_pixel,
        x_velocity,
        ..Flier::default()
    }
}

#[test]
fn the_top_row_byte_matches_boot_ram() {
    let m = SemanticMachine::new();
    assert_eq!(m.peek(FLIER_ROWS_TABLE), FLIER_ROWS[0]);
}

#[test]
fn a_quiet_bomber_mode_stops_the_gate() {
    let board = BombBoard {
        fliers: [
            bomb_flier(2, 0x12, 5, 0x20, 3),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        bomber_mode: 0,
        ..BombBoard::default()
    };
    let after = diff_case("bomber guard", &board);
    assert_eq!(after.bombs, board.bombs);
    assert_eq!(after.bomb_drop_counter, board.bomb_drop_counter);
}

#[test]
fn a_pending_delay_stops_the_gate() {
    let board = BombBoard {
        fliers: [
            bomb_flier(2, 0x12, 5, 0x20, 3),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        delay_counter: 1,
        ..BombBoard::default()
    };
    let after = diff_case("delay guard", &board);
    assert_eq!(after.bombs, board.bombs);
    assert_eq!(after.bomb_drop_counter, board.bomb_drop_counter);
}

#[test]
fn a_zero_drop_counter_stops_the_gate() {
    let board = BombBoard {
        fliers: [
            bomb_flier(2, 0x12, 5, 0x20, 3),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        bomb_drop_counter: 0,
        ..BombBoard::default()
    };
    let after = diff_case("counter guard", &board);
    assert_eq!(after.bombs, board.bombs);
    assert_eq!(after.bomb_drop_counter, 0);
}

#[test]
fn two_occupied_bomb_records_stop_the_scan() {
    let board = BombBoard {
        fliers: [
            bomb_flier(2, 0x12, 5, 0x20, 3),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        bombs: [
            Bomb {
                status: 1,
                ..Bomb::default()
            },
            Bomb {
                old_status: 2,
                ..Bomb::default()
            },
        ],
        ..BombBoard::default()
    };
    let after = diff_case("full table", &board);
    assert_eq!(after.bombs, board.bombs);
    assert_eq!(after.bomb_drop_counter, board.bomb_drop_counter);
}

#[test]
fn the_slot_zero_fallback_takes_the_last_record() {
    let board = BombBoard {
        fliers: [
            bomb_flier(2, 0x12, 5, 0x20, 3),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        bombs: [
            Bomb::default(),
            Bomb {
                status: 1,
                ..Bomb::default()
            },
        ],
        ..BombBoard::default()
    };
    let after = diff_case("slot zero", &board);
    assert_eq!(after.bombs[0].status, 3);
    assert_eq!(after.bombs[0].x_hi, 8);
    assert_eq!(after.bombs[0].y, 0x1D);
    assert_eq!(after.bombs[1], board.bombs[1]);
    assert_eq!(after.bomb_drop_counter, 3);
}

#[test]
fn a_rightward_flier_drops_a_bomb() {
    let board = BombBoard {
        fliers: [
            bomb_flier(2, 0x12, 5, 0x20, 3),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        ..BombBoard::default()
    };
    let after = diff_case("basic drop", &board);
    assert_eq!(
        after.bombs[1],
        Bomb {
            status: 3,
            x_lo: 0x20,
            x_hi: 8,
            y: 0x1D,
            velocity_index: 0,
            ..Bomb::default()
        }
    );
    assert_eq!(after.bombs[0], Bomb::default());
    assert_eq!(after.bomb_drop_counter, 3);
}

#[test]
fn a_leftward_flier_drops_one_column_west() {
    let board = BombBoard {
        fliers: [
            bomb_flier(8, 0x12, 0x1D, 0x20, 0x83),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        ..BombBoard::default()
    };
    let after = diff_case("left drop", &board);
    assert_eq!(after.bombs[1].status, 0x83);
    assert_eq!(after.bombs[1].x_hi, 0x1C);
    assert_eq!(after.bombs[1].y, 0x1D);
    assert_eq!(after.bomb_drop_counter, 3);
}

#[test]
fn a_top_row_neighbour_never_blocks_the_lane() {
    let board = BombBoard {
        fliers: [
            bomb_flier(2, 0x04, 4, 0, 3),
            bomb_flier(2, 0x04, 10, 0, 0),
            Flier::default(),
            Flier::default(),
        ],
        ..BombBoard::default()
    };
    let after = diff_case("row skip", &board);
    // The second flier shares the top row and sits inside the `[2, 15)`
    // window, but the machine's `BEQ` skips it — the first flier drops.
    assert_eq!(after.bombs[1].status, 3);
    assert_eq!(after.bombs[1].x_hi, 7);
    assert_eq!(after.bombs[1].y, 0x0F);
    assert_eq!(after.bomb_drop_counter, 3);
}

#[test]
fn a_collision_hands_the_lane_to_the_next_flier() {
    let board = BombBoard {
        fliers: [
            bomb_flier(2, 0x04, 4, 0, 3),
            bomb_flier(2, 0x12, 7, 0, 4),
            Flier::default(),
            Flier::default(),
        ],
        ..BombBoard::default()
    };
    let after = diff_case("hand-off", &board);
    // Slot 0 (top row, point 7) is blocked by slot 1's column; slot 1 sits
    // below the top row, skips the lane check and commits with point 10.
    assert_eq!(after.bombs[1].status, 4);
    assert_eq!(after.bombs[1].x_hi, 10);
    assert_eq!(after.bombs[1].y, 0x1D);
    assert_eq!(after.bomb_drop_counter, 3);
}

#[test]
fn a_rejected_candidate_leaves_its_point_behind() {
    let board = BombBoard {
        fliers: [
            bomb_flier(2, 0x04, 4, 0, 3),
            bomb_flier(2, 0x04, 5, 0, 3),
            bomb_flier(2, 0x12, 10, 0, 0),
            Flier::default(),
        ],
        ..BombBoard::default()
    };
    let after = diff_case("stale point", &board);
    // The lower flier's column 10 blocks both top-row windows, and its own
    // column sits outside the right window — nothing drops, but the last
    // pre-write (point 8) stays behind in the bomb record.
    assert_eq!(
        after.bombs,
        [
            Bomb::default(),
            Bomb {
                x_hi: 8,
                ..Bomb::default()
            },
        ]
    );
    assert_eq!(after.bomb_drop_counter, 4);
}

#[test]
fn a_retired_fliers_stale_mirror_still_blocks() {
    let board = BombBoard {
        fliers: [
            bomb_flier(2, 0x04, 4, 0, 3),
            bomb_flier(0, 0x12, 10, 0, 0),
            Flier::default(),
            Flier::default(),
        ],
        ..BombBoard::default()
    };
    let after = diff_case("stale mirror", &board);
    // The lane check never consults `old_status`: the retired flier's
    // mirror still sits inside the `[2, 15)` window.
    assert_eq!(
        after.bombs,
        [
            Bomb::default(),
            Bomb {
                x_hi: 7,
                ..Bomb::default()
            },
        ]
    );
    assert_eq!(after.bomb_drop_counter, 4);
}

#[test]
fn the_window_is_half_open_at_both_ends() {
    for (other_x, drops) in [(1, true), (2, false), (14, false), (15, true)] {
        let board = BombBoard {
            fliers: [
                bomb_flier(2, 0x04, 4, 0, 3),
                bomb_flier(2, 0x12, other_x, 0, 0),
                Flier::default(),
                Flier::default(),
            ],
            ..BombBoard::default()
        };
        let after = diff_case(&format!("window {other_x}"), &board);
        if drops {
            assert_eq!(after.bombs[1].status, 3, "other column {other_x}");
            assert_eq!(after.bomb_drop_counter, 3, "other column {other_x}");
        } else {
            assert_eq!(
                after.bombs,
                [
                    Bomb::default(),
                    Bomb {
                        x_hi: 7,
                        ..Bomb::default()
                    },
                ],
                "other column {other_x}"
            );
            assert_eq!(after.bomb_drop_counter, 4, "other column {other_x}");
        }
    }
}

#[test]
fn a_lower_row_candidate_drops_without_the_lane_check() {
    let board = BombBoard {
        fliers: [
            bomb_flier(2, 0x12, 5, 0x20, 3),
            bomb_flier(2, 0x12, 10, 0, 0),
            Flier::default(),
            Flier::default(),
        ],
        ..BombBoard::default()
    };
    let after = diff_case("lower row", &board);
    // Neither flier is on the top row, so the lane check never runs and the
    // first flier drops straight through.
    assert_eq!(after.bombs[1].status, 3);
    assert_eq!(after.bombs[1].x_hi, 8);
    assert_eq!(after.bomb_drop_counter, 3);
}
