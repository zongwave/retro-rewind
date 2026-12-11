//! D4 differential: the `$619A` flier-create gate against `update_flier_create`.
//!
//! The slice covers the guard (sabotage side / delay counter), the `$43`
//! RNG step with its carry into the high byte, the threshold back-off,
//! the slot-order scan for the first free record, the wave-seeded lane
//! hash, the direction bit, the same-row type check with its wrapping
//! band, the next-lane retry with the wave wrap and the zero-wave budget
//! quirk, and the spawn tail (row, direction, comm flag, stale old_*).
//!
//! Machine facts the cases pin down: the routine reads the flier records
//! (`$4345`, stride 10), the RNG (`$42E4`/`$42E5`), the guard bytes
//! (`$5B28`, `$42D9`), `$42DA`, `$42EE`, `$42EF`, the row table `$6277`
//! and the type table `$6281` (both boot RAM), and writes only the flier
//! records and the RNG; `$42D7` (the frame counter the main loop owns)
//! is read-only here. The zero-page scratch (`$74`..`$79`) is filled
//! before it is read, so the boot image there never leaks into the diff.

use crate::SemanticMachine;
use sabotage_domain::{update_flier_create, Flier, FLIER_ROWS, FLIER_SLOTS, FLIER_TYPE_TABLE};

const SENTINEL: u16 = 0x02ff;
const FLIER_BASE: u16 = 0x4345;
const FLIER_STRIDE: u16 = 10;
const FLIER_FOOTPRINT: u16 = 4 * 10;
const SABOTAGE_SIDE: u16 = 0x5b28;
const DELAY_COUNTER: u16 = 0x42d9;
const BOMBER_MODE: u16 = 0x42da;
const FLIER_CREATE_COUNTER: u16 = 0x42d7;
const FLIER_CREATE_THRESHOLD: u16 = 0x42ee;
const WAVE_COUNTER: u16 = 0x42ef;
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
const FLIER_ROWS_TABLE: u16 = 0x6277;
const FLIER_TYPE_TABLE_ADDR: u16 = 0x6281;

/// The diffed board: everything `$619A` reads or writes outside scratch.
#[derive(Clone, Debug, PartialEq, Eq)]
struct FlierCreateBoard {
    fliers: [Flier; FLIER_SLOTS],
    rng: u16,
    sabotage_side: u8,
    delay_counter: u8,
    bomber_mode: u8,
    wave_counter: u8,
    flier_create_threshold: u8,
    flier_create_counter: u8,
}

impl Default for FlierCreateBoard {
    fn default() -> Self {
        Self {
            fliers: [Flier::default(); FLIER_SLOTS],
            rng: 0,
            // A quiet gate: the spawn-path tests only override what they
            // need; `$42EE` at `$FF` lets every draw through.
            sabotage_side: 0,
            delay_counter: 0,
            bomber_mode: 0,
            wave_counter: 0,
            flier_create_threshold: 0xff,
            flier_create_counter: 4,
        }
    }
}

fn run_update(m: &mut SemanticMachine) {
    m.cpu.sp = 0xfd;
    m.bus.ram[0x01fe] = (SENTINEL & 0xff) as u8;
    m.bus.ram[0x01ff] = (SENTINEL >> 8) as u8;
    m.cpu.pc = 0x619a;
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
fn diff_case(name: &str, board: &FlierCreateBoard) -> FlierCreateBoard {
    let mut expected = board.clone();
    update_flier_create(
        &mut expected.fliers,
        &mut expected.rng,
        expected.sabotage_side,
        expected.delay_counter,
        expected.bomber_mode,
        expected.wave_counter,
        expected.flier_create_threshold,
    );

    let mut m = SemanticMachine::new();
    seed_machine(&mut m, board);
    run_update(&mut m);

    assert_eq!(read_fliers(&m), expected.fliers, "{name}: flier records");
    assert_eq!(read_rng(&m), expected.rng, "{name}: rng");
    assert_eq!(
        m.peek(FLIER_CREATE_COUNTER),
        board.flier_create_counter,
        "{name}: the frame counter is read-only"
    );
    assert_eq!(m.peek(SABOTAGE_SIDE), board.sabotage_side, "{name}: side");
    assert_eq!(m.peek(DELAY_COUNTER), board.delay_counter, "{name}: delay");
    assert_eq!(m.peek(BOMBER_MODE), board.bomber_mode, "{name}: bomber");
    assert_eq!(
        m.peek(FLIER_CREATE_THRESHOLD),
        board.flier_create_threshold,
        "{name}: threshold"
    );
    assert_eq!(m.peek(WAVE_COUNTER), board.wave_counter, "{name}: wave");
    expected
}

fn seed_machine(m: &mut SemanticMachine, board: &FlierCreateBoard) {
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
    m.poke(RNG_LO, board.rng as u8);
    m.poke(RNG_HI, (board.rng >> 8) as u8);
    m.poke(SABOTAGE_SIDE, board.sabotage_side);
    m.poke(DELAY_COUNTER, board.delay_counter);
    m.poke(BOMBER_MODE, board.bomber_mode);
    m.poke(FLIER_CREATE_THRESHOLD, board.flier_create_threshold);
    m.poke(WAVE_COUNTER, board.wave_counter);
    m.poke(FLIER_CREATE_COUNTER, board.flier_create_counter);
    // `$6277`/`$6281` keep their boot values (the pin test checks them),
    // and the zero-page scratch (`$74`..`$79`) is filled before it is
    // read — neither needs a seed.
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

fn read_rng(m: &SemanticMachine) -> u16 {
    m.peek(RNG_LO) as u16 | (m.peek(RNG_HI) as u16) << 8
}

/// A live flier record — the fields the lane scan reads.
fn live_flier(status: u8, y: u8) -> Flier {
    Flier {
        old_status: status,
        status,
        y,
        ..Flier::default()
    }
}

#[test]
fn the_create_tables_match_boot_ram() {
    let m = SemanticMachine::new();
    let rows: [u8; 8] = std::array::from_fn(|i| m.peek(FLIER_ROWS_TABLE + i as u16));
    assert_eq!(FLIER_ROWS, rows, "row table at $6277");
    let types: [u8; 9] = std::array::from_fn(|i| m.peek(FLIER_TYPE_TABLE_ADDR + i as u16));
    assert_eq!(FLIER_TYPE_TABLE, types, "type table at $6281");
}

#[test]
fn an_active_sabotage_side_stops_the_gate() {
    let board = FlierCreateBoard {
        sabotage_side: 1,
        ..FlierCreateBoard::default()
    };
    let after = diff_case("side guard", &board);
    assert_eq!(after.fliers, board.fliers);
    assert_eq!(after.rng, board.rng);
}

#[test]
fn a_pending_delay_stops_the_gate() {
    let board = FlierCreateBoard {
        delay_counter: 1,
        ..FlierCreateBoard::default()
    };
    let after = diff_case("delay guard", &board);
    assert_eq!(after.fliers, board.fliers);
    assert_eq!(after.rng, board.rng);
}

#[test]
fn an_above_threshold_draw_backs_off_but_still_spends_the_rng() {
    // lo $10 + $43 = $53 ≥ $20 — the gate backs off, but the step stays.
    let board = FlierCreateBoard {
        rng: 0x0010,
        flier_create_threshold: 0x20,
        ..FlierCreateBoard::default()
    };
    let after = diff_case("threshold back-off", &board);
    assert_eq!(after.rng, 0x0053);
    assert_eq!(after.fliers, board.fliers);
}

#[test]
fn a_low_byte_carry_increments_the_high_byte() {
    // lo $F0 + $43 wraps to $33 and carries into hi $10 → $11; the draw
    // spawns a leftward helicopter on row 0.
    let board = FlierCreateBoard {
        rng: 0x10f0,
        ..FlierCreateBoard::default()
    };
    let after = diff_case("rng carry", &board);
    assert_eq!(after.rng, 0x1133);
    assert_eq!(
        after.fliers[0],
        Flier {
            y: FLIER_ROWS[0],
            x_column: 0x26,
            x_velocity: 0xfd,
            status: 4,
            ..Flier::default()
        }
    );
}

#[test]
fn a_full_table_ends_the_gate() {
    let fliers = [
        live_flier(2, 0x04),
        live_flier(2, 0x12),
        live_flier(2, 0x20),
        live_flier(2, 0x2e),
    ];
    let board = FlierCreateBoard {
        fliers,
        ..FlierCreateBoard::default()
    };
    let after = diff_case("full table", &board);
    assert_eq!(after.fliers, board.fliers);
    assert_eq!(after.rng, 0x0043);
}

#[test]
fn the_first_free_slot_wins_in_slot_order() {
    // Slots 0 and 1 are occupied — unlike the bomb gate, the spawn takes
    // the first free record in slot order: slot 2. Both sit off the spawn
    // row, so the lane scan ignores them.
    let board = FlierCreateBoard {
        fliers: [
            live_flier(2, 0x12),
            live_flier(4, 0x20),
            Flier::default(),
            Flier::default(),
        ],
        ..FlierCreateBoard::default()
    };
    let after = diff_case("slot order", &board);
    assert_eq!(after.fliers[0], board.fliers[0]);
    assert_eq!(after.fliers[1], board.fliers[1]);
    assert_eq!(
        after.fliers[2],
        Flier {
            y: FLIER_ROWS[0],
            x_column: 0x26,
            x_velocity: 0xfd,
            status: 4,
            ..Flier::default()
        }
    );
    assert_eq!(after.fliers[3], Flier::default());
}

#[test]
fn a_rightward_draw_spawns_a_rightward_helicopter() {
    // lo $01 + $43 = $44 — bit 0 clear flies right.
    let board = FlierCreateBoard {
        rng: 0x0001,
        ..FlierCreateBoard::default()
    };
    let after = diff_case("fly right", &board);
    assert_eq!(after.rng, 0x0044);
    assert_eq!(
        after.fliers[0],
        Flier {
            y: FLIER_ROWS[0],
            x_column: 0xfe,
            x_velocity: 3,
            status: 2,
            ..Flier::default()
        }
    );
}

#[test]
fn a_leftward_draw_spawns_a_leftward_helicopter() {
    // lo $00 + $43 = $43 — bit 0 set flies left.
    let after = diff_case("fly left", &FlierCreateBoard::default());
    assert_eq!(
        after.fliers[0],
        Flier {
            y: FLIER_ROWS[0],
            x_column: 0x26,
            x_velocity: 0xfd,
            status: 4,
            ..Flier::default()
        }
    );
}

#[test]
fn the_comm_flag_upgrades_the_spawn_to_a_bomber() {
    let right = diff_case(
        "comm right",
        &FlierCreateBoard {
            rng: 0x0001,
            bomber_mode: 1,
            ..FlierCreateBoard::default()
        },
    );
    assert_eq!(right.fliers[0].status, 6);
    let left = diff_case(
        "comm left",
        &FlierCreateBoard {
            bomber_mode: 1,
            ..FlierCreateBoard::default()
        },
    );
    assert_eq!(left.fliers[0].status, 8);
}

#[test]
fn the_spawn_leaves_the_old_records_stale() {
    // A free record (old_status | status == 0) can still carry stale
    // mirror bytes — the spawn never writes them.
    let board = FlierCreateBoard {
        fliers: [
            Flier {
                old_y: 0x66,
                old_x_column: 0x55,
                old_x_pixel: 0x44,
                ..Flier::default()
            },
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        ..FlierCreateBoard::default()
    };
    let after = diff_case("stale mirror", &board);
    assert_eq!(after.fliers[0].old_y, 0x66);
    assert_eq!(after.fliers[0].old_x_column, 0x55);
    assert_eq!(after.fliers[0].old_x_pixel, 0x44);
    assert_eq!(after.fliers[0].status, 4);
}

#[test]
fn a_matching_type_neighbour_never_blocks() {
    // The rightward draw (dir 0) meets a helicopter (type 0) on the spawn
    // row — a matching type never blocks; the spawn takes slot 1.
    let board = FlierCreateBoard {
        fliers: [
            live_flier(2, FLIER_ROWS[0]),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        rng: 0x0001,
        ..FlierCreateBoard::default()
    };
    let after = diff_case("matching type", &board);
    assert_eq!(after.fliers[0], board.fliers[0]);
    assert_eq!(after.fliers[1].status, 2);
    assert_eq!(after.fliers[1].y, FLIER_ROWS[0]);
}

#[test]
fn an_opposite_type_neighbour_moves_the_spawn_to_the_next_lane() {
    // wave 2, hi $00 → lane 0; the plane (type 1) on row 0 rejects the
    // rightward draw (dir 0) — the spawn retries lane 1 and rows[1].
    let board = FlierCreateBoard {
        fliers: [
            live_flier(4, FLIER_ROWS[0]),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        rng: 0x0001,
        wave_counter: 2,
        ..FlierCreateBoard::default()
    };
    let after = diff_case("next lane", &board);
    assert_eq!(after.fliers[1].status, 2);
    assert_eq!(after.fliers[1].y, FLIER_ROWS[1]);
}

#[test]
fn a_dead_record_never_blocks_the_lane() {
    // A retired record (status 0, stale mirror) on the spawn row is
    // skipped by the lane scan; the free slot 1 still spawns.
    let board = FlierCreateBoard {
        fliers: [
            Flier {
                old_status: 2,
                y: FLIER_ROWS[0],
                ..Flier::default()
            },
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        ..FlierCreateBoard::default()
    };
    let after = diff_case("dead record", &board);
    assert_eq!(after.fliers[0].old_status, 2);
    assert_eq!(after.fliers[1].status, 4);
    assert_eq!(after.fliers[1].y, FLIER_ROWS[0]);
}

#[test]
fn the_same_row_band_covers_both_wrapping_boundaries() {
    // d = rows[0] − y: the same-row band is `[0, $0B)` ∪ `[$F5, $100)`.
    // With wave 1 the one retry exhausts the budget, so a blocked lane
    // gives up while a clear lane spawns on row 0.
    for (y, blocks) in [(0xfa, true), (0xf9, false), (0x10, false), (0x0f, true)] {
        let board = FlierCreateBoard {
            fliers: [
                live_flier(4, y),
                Flier::default(),
                Flier::default(),
                Flier::default(),
            ],
            rng: 0x0001,
            wave_counter: 1,
            ..FlierCreateBoard::default()
        };
        let after = diff_case(&format!("same-row band {y:#04X}"), &board);
        if blocks {
            assert_eq!(
                after.fliers[1],
                Flier::default(),
                "y={y:#04X} must block the lane"
            );
        } else {
            assert_eq!(after.fliers[1].y, FLIER_ROWS[0], "y={y:#04X} must clear");
        }
    }
}

#[test]
fn an_exhausted_retry_budget_gives_up() {
    // wave 1, hi $10 → lane 0; the plane on row 0 rejects the rightward
    // draw — the one retry moves to lane 1, the budget hits zero and the
    // gate gives up without spawning.
    let board = FlierCreateBoard {
        fliers: [
            live_flier(4, FLIER_ROWS[0]),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        rng: 0x1001,
        wave_counter: 1,
        ..FlierCreateBoard::default()
    };
    let after = diff_case("budget exhausted", &board);
    assert_eq!(after.rng, 0x1044);
    assert_eq!(after.fliers, board.fliers);
}

#[test]
fn a_zero_wave_survives_the_wrapped_retry_budget() {
    // The machine's quirk: wave 0 loads budget $00, so the first DEC wraps
    // to $FF — the lane-0 block retries 255 times before the wrapped
    // budget hits zero and the gate gives up. (Output-identical to an
    // immediate give-up, but the loop must terminate.)
    let board = FlierCreateBoard {
        fliers: [
            live_flier(4, FLIER_ROWS[0]),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        rng: 0x0001,
        ..FlierCreateBoard::default()
    };
    let after = diff_case("zero wave budget", &board);
    assert_eq!(after.fliers, board.fliers);
}

#[test]
fn the_next_lane_wrap_restarts_at_lane_zero() {
    // wave 2, hi $29 → lane 2; the plane on row 2 rejects the draw — lane
    // 3 wraps to 0, and the clear lane 0 spawns there.
    let board = FlierCreateBoard {
        fliers: [
            live_flier(4, FLIER_ROWS[2]),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        rng: 0x2901,
        wave_counter: 2,
        ..FlierCreateBoard::default()
    };
    let after = diff_case("lane wrap", &board);
    assert_eq!(after.fliers[0], board.fliers[0]);
    assert_eq!(after.fliers[1].status, 2);
    assert_eq!(after.fliers[1].y, FLIER_ROWS[0]);
}
