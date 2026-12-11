//! D4 differential: the `$441C` paratrooper drop gate against
//! `update_para_drop`.
//!
//! The slice covers the guard (sabotage side / delay counter / bomber mode),
//! the lane census over the live para records, the per-flier drop plan
//! (direction bit, the clamped span, the row index over the 14-pixel grid,
//! the drop column), the RNG slot selection with its four high-byte rotates,
//! the window and blocking checks, and the allocation tail (XOR threshold,
//! free slot, ground cap, census cap, the `+10` pixel hang).
//!
//! Machine facts the cases pin down: the routine reads the flier records
//! (`$4345`, stride 10) and the para records (`$436D`, stride 5) and writes
//! only the para records and the RNG (`$42E4`/`$42E5`), so the board diffs
//! cleanly; the lane census and the drop records (`$45A1`, `$45C9`..`$45D9`)
//! are scratch the routine fills before reading, so the boot image there
//! never leaks into the diff; the guard bytes, the threshold, the wave
//! counter and the ground array are read-only. The `$44D1` rotate pair is
//! `LDA/PHA/ROL/PLA/ROL/STA` — the PLA restores the original high byte, so
//! the pair degenerates to a single rotate whose carry-in is the high byte's
//! own bit 7; the selection carry never enters the rotate. The odd-row-gap
//! canary stays out — the machine spins forever on it and the domain panics
//! instead (the `should_panic` test in the domain crate covers the contract).

use crate::SemanticMachine;
use sabotage_domain::{
    update_para_drop, Flier, Para, ParaDropWorld, FLIER_ROWS, FLIER_SLOTS, GROUND_COLUMNS,
    LANE_WINDOW_HI, LANE_WINDOW_LO, PARA_FALL_DIST, PARA_SLOTS,
};

const SENTINEL: u16 = 0x02ff;
const FLIER_BASE: u16 = 0x4345;
const FLIER_STRIDE: u16 = 10;
const FLIER_FOOTPRINT: u16 = 4 * 10;
const PARA_BASE: u16 = 0x436d;
const PARA_STRIDE: u16 = 5;
const PARA_FOOTPRINT: u16 = 8 * 5;
const GROUND_BASE: u16 = 0x43e5;
const DELAY_COUNTER: u16 = 0x42d9;
const BOMBER_MODE: u16 = 0x42da;
const SABOTAGE_SIDE: u16 = 0x5b28;
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
const PARA_DROP_THRESHOLD: u16 = 0x42ed;
const WAVE_COUNTER: u16 = 0x42ef;
const FLIER_ROWS_TABLE: u16 = 0x6277;
const LANE_WINDOW_LO_TABLE: u16 = 0x4614;
const LANE_WINDOW_HI_TABLE: u16 = 0x461c;
const PARA_FALL_DIST_TABLE: u16 = 0x460c;

/// The diffed board: everything `$441C` reads or writes outside scratch.
#[derive(Clone, Debug, PartialEq, Eq)]
struct DropBoard {
    fliers: [Flier; FLIER_SLOTS],
    paras: [Para; PARA_SLOTS],
    rng: u16,
    ground: [u8; GROUND_COLUMNS],
    wave_counter: u8,
    para_drop_threshold: u8,
    sabotage_side: u8,
    delay_counter: u8,
    bomber_mode: u8,
}

impl Default for DropBoard {
    fn default() -> Self {
        Self {
            fliers: [Flier::default(); FLIER_SLOTS],
            paras: [Para::default(); PARA_SLOTS],
            rng: 0,
            ground: [0; GROUND_COLUMNS],
            wave_counter: 0,
            para_drop_threshold: 0xff,
            sabotage_side: 0,
            delay_counter: 0,
            bomber_mode: 0,
        }
    }
}

fn run_update(m: &mut SemanticMachine) {
    m.cpu.sp = 0xfd;
    m.bus.ram[0x01fe] = (SENTINEL & 0xff) as u8;
    m.bus.ram[0x01ff] = (SENTINEL >> 8) as u8;
    m.cpu.pc = 0x441c;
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
fn diff_case(name: &str, board: &DropBoard) -> DropBoard {
    let mut expected = board.clone();
    update_para_drop(
        &expected.fliers,
        expected.sabotage_side,
        expected.delay_counter,
        expected.bomber_mode,
        &mut ParaDropWorld {
            paras: &mut expected.paras,
            rng: &mut expected.rng,
            ground: &expected.ground,
            wave_counter: expected.wave_counter,
            para_drop_threshold: expected.para_drop_threshold,
        },
    );

    let mut m = SemanticMachine::new();
    seed_machine(&mut m, board);
    run_update(&mut m);

    assert_eq!(read_paras(&m), expected.paras, "{name}: para records");
    assert_eq!(read_rng(&m), expected.rng, "{name}: rng");
    assert_eq!(
        read_fliers(&m),
        board.fliers,
        "{name}: fliers are read-only"
    );
    assert_eq!(
        std::array::from_fn(|column| m.peek(GROUND_BASE + column as u16)),
        board.ground,
        "{name}: ground is read-only"
    );
    assert_eq!(m.peek(SABOTAGE_SIDE), board.sabotage_side, "{name}: side");
    assert_eq!(m.peek(DELAY_COUNTER), board.delay_counter, "{name}: delay");
    assert_eq!(m.peek(BOMBER_MODE), board.bomber_mode, "{name}: bomber");
    assert_eq!(
        m.peek(PARA_DROP_THRESHOLD),
        board.para_drop_threshold,
        "{name}: threshold"
    );
    assert_eq!(m.peek(WAVE_COUNTER), board.wave_counter, "{name}: wave");
    expected
}

fn seed_machine(m: &mut SemanticMachine, board: &DropBoard) {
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
    for addr in PARA_BASE..PARA_BASE + PARA_FOOTPRINT {
        m.poke(addr, 0);
    }
    for (slot, para) in board.paras.iter().enumerate() {
        let base = PARA_BASE + slot as u16 * PARA_STRIDE;
        let bytes = [para.status, para.old_status, para.x, para.y, para.old_y];
        for (field, &value) in bytes.iter().enumerate() {
            m.poke(base + field as u16, value);
        }
    }
    for (column, &height) in board.ground.iter().enumerate() {
        m.poke(GROUND_BASE + column as u16, height);
    }
    m.poke(DELAY_COUNTER, board.delay_counter);
    m.poke(BOMBER_MODE, board.bomber_mode);
    m.poke(SABOTAGE_SIDE, board.sabotage_side);
    m.poke(RNG_LO, board.rng as u8);
    m.poke(RNG_HI, (board.rng >> 8) as u8);
    m.poke(PARA_DROP_THRESHOLD, board.para_drop_threshold);
    m.poke(WAVE_COUNTER, board.wave_counter);
    // The scratch the routine fills before reading — the `$45A1` lane
    // census, the `$45C9`..`$45D9` drop records, the `$74`..`$7E` zero page
    // — needs no seed.
}

fn read_paras(m: &SemanticMachine) -> [Para; PARA_SLOTS] {
    std::array::from_fn(|slot| {
        let base = PARA_BASE + slot as u16 * PARA_STRIDE;
        Para {
            status: m.peek(base),
            old_status: m.peek(base + 1),
            x: m.peek(base + 2),
            y: m.peek(base + 3),
            old_y: m.peek(base + 4),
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

fn read_rng(m: &SemanticMachine) -> u16 {
    (m.peek(RNG_HI) as u16) << 8 | m.peek(RNG_LO) as u16
}

/// A live flier with the three fields the drop plan reads.
fn drop_flier(old_status: u8, old_y: u8, old_x_column: u8) -> Flier {
    Flier {
        old_status,
        old_y,
        old_x_column,
        ..Flier::default()
    }
}
#[test]
fn the_drop_tables_match_boot_ram() {
    let m = SemanticMachine::new();
    for (base, table) in [
        (FLIER_ROWS_TABLE, FLIER_ROWS),
        (LANE_WINDOW_LO_TABLE, LANE_WINDOW_LO),
        (LANE_WINDOW_HI_TABLE, LANE_WINDOW_HI),
        (PARA_FALL_DIST_TABLE, PARA_FALL_DIST),
    ] {
        let ram: [u8; 8] = std::array::from_fn(|i| m.peek(base + i as u16));
        assert_eq!(table, ram, "table at ${base:04X}");
    }
}

#[test]
fn a_rightward_row_zero_flier_drops_under_itself() {
    let board = DropBoard {
        fliers: [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        ..DropBoard::default()
    };
    let after = diff_case("basic drop", &board);
    assert_eq!(after.paras[0].x, 11);
    assert_eq!(after.paras[0].status, 0x85);
    assert_eq!(after.paras[0].y, 0x0e);
    assert_eq!(after.rng, 0x0058);
    assert_eq!(after.paras[1], Para::default());
}

#[test]
fn the_live_scan_carry_steps_the_rng_low_byte() {
    // Slot 2 (selected, row 0) is scanned last against slot 0, which sits
    // one row higher: the gap underflows, so the scan leaves C clear and the
    // allocation steps the RNG by `$57` alone. Slot 0's own col 35 sits
    // outside row 1's window, so only the row-0 flier drops.
    let board = DropBoard {
        wave_counter: 1,
        fliers: [
            drop_flier(2, 0x04, 34),
            Flier::default(),
            drop_flier(2, 0x12, 10),
            Flier::default(),
        ],
        rng: 0x0002,
        ..DropBoard::default()
    };
    let after = diff_case("scan carry", &board);
    assert_eq!(after.paras[0].x, 11);
    assert_eq!(after.paras[0].status, 0x85);
    assert_eq!(after.paras[0].y, 0x1c);
    assert_eq!(after.rng, 0x0059);
}

#[test]
fn an_active_saboteur_stops_the_gate() {
    let board = DropBoard {
        fliers: [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        rng: 0x1234,
        sabotage_side: 1,
        ..DropBoard::default()
    };
    let after = diff_case("saboteur guard", &board);
    assert_eq!(after.paras, board.paras);
    assert_eq!(after.rng, 0x1234);
}

#[test]
fn a_pending_delay_stops_the_gate() {
    let board = DropBoard {
        fliers: [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        rng: 0x1234,
        delay_counter: 1,
        ..DropBoard::default()
    };
    let after = diff_case("delay guard", &board);
    assert_eq!(after.paras, board.paras);
    assert_eq!(after.rng, 0x1234);
}

#[test]
fn the_bomber_mode_stops_the_gate() {
    let board = DropBoard {
        fliers: [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        rng: 0x1234,
        bomber_mode: 1,
        ..DropBoard::default()
    };
    let after = diff_case("bomber guard", &board);
    assert_eq!(after.paras, board.paras);
    assert_eq!(after.rng, 0x1234);
}

#[test]
fn a_column_outside_the_window_never_drops() {
    // Col 4 sits left of row 0's window (`$4614[0]` = 5): the selection loop
    // still runs its four rotates, but nothing allocates.
    let board = DropBoard {
        fliers: [
            drop_flier(2, 0x04, 3),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        rng: 0x1234,
        ..DropBoard::default()
    };
    let after = diff_case("window guard", &board);
    assert_eq!(after.paras, board.paras);
    assert_eq!(after.rng, 0x2134);
}

#[test]
fn a_leftward_flier_shifts_its_column_by_two() {
    let board = DropBoard {
        fliers: [
            drop_flier(4, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        ..DropBoard::default()
    };
    let after = diff_case("leftward column", &board);
    assert_eq!(after.paras[0].x, 12);
    assert_eq!(after.paras[0].status, 0x85);
    assert_eq!(after.paras[0].y, 0x0e);
    assert_eq!(after.rng, 0x0058);
}

#[test]
fn a_rightward_span_blocks_the_row_below() {
    // The blocker (row 0, span [8, 13]) shifts right by the doubled row gap
    // (2) to [10, 15], covering the row-1 candidate's col 10 — the candidate
    // is skipped, the blocker drops.
    let board = DropBoard {
        wave_counter: 1,
        fliers: [
            drop_flier(2, 0x12, 10),
            drop_flier(2, 0x04, 9),
            Flier::default(),
            Flier::default(),
        ],
        ..DropBoard::default()
    };
    let after = diff_case("right block", &board);
    assert_eq!(after.paras[0].x, 11);
    assert_eq!(after.paras[0].y, 0x1c);
    assert_eq!(after.paras[1], Para::default());
    assert_eq!(after.rng, 0x0058);
}

#[test]
fn a_leftward_span_blocks_the_row_below() {
    // The blocker flies left: its span [12, 17] shifts LEFT by the doubled
    // row gap to [10, 15], covering the row-1 candidate's col 10.
    let board = DropBoard {
        wave_counter: 1,
        fliers: [
            drop_flier(4, 0x12, 12),
            drop_flier(4, 0x04, 8),
            Flier::default(),
            Flier::default(),
        ],
        ..DropBoard::default()
    };
    let after = diff_case("left block", &board);
    assert_eq!(after.paras[0].x, 14);
    assert_eq!(after.paras[0].y, 0x1c);
    assert_eq!(after.paras[1], Para::default());
    assert_eq!(after.rng, 0x0058);
}

#[test]
fn the_xor_threshold_can_veto_the_drop() {
    let board = DropBoard {
        fliers: [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        para_drop_threshold: 0,
        ..DropBoard::default()
    };
    let after = diff_case("threshold veto", &board);
    assert_eq!(after.paras, board.paras);
    assert_eq!(after.rng, 0x0058);
}

#[test]
fn a_full_para_pool_vetoes_the_allocation() {
    let board = DropBoard {
        fliers: [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        paras: [Para {
            status: 1,
            ..Para::default()
        }; PARA_SLOTS],
        ..DropBoard::default()
    };
    let after = diff_case("full pool", &board);
    assert!(after.paras.iter().all(|para| para.status == 1));
    assert_eq!(after.rng, 0x0058);
}

#[test]
fn the_ground_cap_vetoes_the_allocation() {
    let mut board = DropBoard {
        fliers: [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        ..DropBoard::default()
    };
    board.ground[11] = 4;
    let after = diff_case("ground cap", &board);
    assert_eq!(after.paras, board.paras);
    assert_eq!(after.rng, 0x0058);
}

#[test]
fn the_lane_census_counts_live_paras_toward_the_cap() {
    let mut board = DropBoard {
        fliers: [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        ..DropBoard::default()
    };
    board.ground[11] = 3;
    board.paras[0] = Para {
        status: 1,
        x: 11,
        ..Para::default()
    };
    let after = diff_case("census cap", &board);
    assert_eq!(after.paras[0], board.paras[0]);
    assert_eq!(after.paras[1], Para::default());
    assert_eq!(after.rng, 0x0058);
}

#[test]
fn one_gate_frame_can_drop_several_paras() {
    // Two rightward fliers on the same row: the same-row gap skips the
    // blocking scan, so both slots drop in one frame.
    let board = DropBoard {
        fliers: [
            drop_flier(2, 0x04, 10),
            drop_flier(2, 0x04, 20),
            Flier::default(),
            Flier::default(),
        ],
        ..DropBoard::default()
    };
    let after = diff_case("multi drop", &board);
    assert_eq!(after.paras[0].x, 11);
    assert_eq!(after.paras[0].y, 0x0e);
    assert_eq!(after.paras[1].x, 21);
    assert_eq!(after.paras[1].y, 0x0e);
    assert_eq!(after.rng, 0x00b0);
}

#[test]
fn the_selection_rotates_the_rng_high_byte_four_times() {
    // No live flier: the selection loop still runs, rotating the high byte
    // once per slot — `$12 → $24 → $48 → $90 → $21`.
    let board = DropBoard {
        rng: 0x1234,
        ..DropBoard::default()
    };
    let after = diff_case("rotate chain", &board);
    assert_eq!(after.paras, board.paras);
    assert_eq!(after.rng, 0x2134);
}

#[test]
fn the_wave_counter_picks_the_row_table() {
    // Wave 1 moves the flier to row 1: the fall distance is `$89`, the
    // column and hang pixel unchanged.
    let board = DropBoard {
        wave_counter: 1,
        fliers: [
            drop_flier(2, 0x04, 10),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ],
        ..DropBoard::default()
    };
    let after = diff_case("wave row table", &board);
    assert_eq!(after.paras[0].x, 11);
    assert_eq!(after.paras[0].status, 0x89);
    assert_eq!(after.paras[0].y, 0x0e);
    assert_eq!(after.rng, 0x0058);
}
