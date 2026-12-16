//! D4 differential: the pure bomb motion update in `sabotage-domain` against
//! the verified `$69D6` compatibility routine.
//!
//! Each case seeds the two bomb records (nine parallel arrays, `$6B49..$6B5A`,
//! stride 1 between slots and 2 bytes between fields), runs the routine to its
//! sentinel return, and compares the entity state and the recomputed
//! `$6CD7` count with the pure function. The `$81` video-contact flag is
//! detected by the routine's HIRES XOR draw against the screen, so the
//! detonation fixtures either poke a lit pixel at the bomb's pre-motion draw
//! position or keep the page dark; the motion cases keep the records below
//! the `$AC` (172) floor for the whole run, and the detonation tail
//! (`bomb_detonation_step`) is diffed by the dedicated cases at the bottom of
//! this file.
//!
//! Seeds stay inside the ranges real frames produce (rows 0..=191, screen
//! columns 0..=39, pixels 0..=6, velocity indices inside the 54-entry
//! tables) so the routine's address-table lookups keep hitting the documented
//! HIRES tables and the velocity tables stay in range.

use crate::SemanticMachine;
use sabotage_domain::{
    bomb_detonation_step, update_bombs, Bomb, BombDetonationWorld, Shrapnel, BOMB_DX, BOMB_DY,
    BOMB_SLOTS, SHRAPNEL_SLOTS,
};

const SENTINEL: u16 = 0x02ff;
/// Parallel-array base: `old_status`, then one byte per field per slot.
const BOMB_BASE: u16 = 0x6b49;
/// Field stride of the parallel arrays (slots are adjacent bytes).
const BOMB_FIELD_STRIDE: u16 = 2;
/// Total footprint: 2 slots x 9 fields at stride 2.
const BOMB_FOOTPRINT: u16 = 18;
/// `$6CD7`: active-bomb counter, zeroed and recounted at frame start.
const BOMB_ACTIVE_COUNT: u16 = 0x6cd7;

fn run_routine(m: &mut SemanticMachine, entry: u16) {
    m.cpu.sp = 0xfd;
    m.bus.ram[0x01fe] = (SENTINEL & 0xff) as u8;
    m.bus.ram[0x01ff] = (SENTINEL >> 8) as u8;
    m.cpu.pc = entry;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    let mut steps = 0u64;
    while m.cpu.pc != SENTINEL + 1 {
        m.step();
        steps += 1;
        assert!(
            steps < 2_000_000,
            "routine ${entry:04X} stuck at ${:04X}",
            m.cpu.pc
        );
    }
}

/// An active bomb with a distinguishable pre-motion mirror and a low `y` so
/// the detonation branch stays out of the frame. With `old_status == 0` the
/// routine skips the erase draw entirely, so the stale mirror bytes are never
/// used for addressing; the mirror assertion still proves they get
/// overwritten.
fn bomb(status: u8, y: u8, column: u8, pixel: u8, vel_idx: u8) -> Bomb {
    Bomb {
        old_status: 0,
        old_x_lo: 0xa5,
        old_x_hi: 0xa5,
        old_y: 0xa5,
        status,
        x_lo: pixel,
        x_hi: column,
        y,
        velocity_index: vel_idx,
    }
}

fn inactive() -> Bomb {
    Bomb::default()
}

fn seed_bombs(m: &mut SemanticMachine, slots: &[Bomb; BOMB_SLOTS]) {
    for addr in BOMB_BASE..BOMB_BASE + BOMB_FOOTPRINT {
        m.poke(addr, 0);
    }
    for (slot, b) in slots.iter().enumerate() {
        let s = slot as u16;
        let fields = [
            b.old_status,
            b.old_x_lo,
            b.old_x_hi,
            b.old_y,
            b.status,
            b.x_lo,
            b.x_hi,
            b.y,
            b.velocity_index,
        ];
        for (field, &value) in fields.iter().enumerate() {
            m.poke(BOMB_BASE + field as u16 * BOMB_FIELD_STRIDE + s, value);
        }
    }
}

fn read_bombs(m: &SemanticMachine) -> [Bomb; BOMB_SLOTS] {
    std::array::from_fn(|slot| {
        let s = slot as u16;
        Bomb {
            old_status: m.peek(BOMB_BASE + s),
            old_x_lo: m.peek(BOMB_BASE + BOMB_FIELD_STRIDE + s),
            old_x_hi: m.peek(BOMB_BASE + 2 * BOMB_FIELD_STRIDE + s),
            old_y: m.peek(BOMB_BASE + 3 * BOMB_FIELD_STRIDE + s),
            status: m.peek(BOMB_BASE + 4 * BOMB_FIELD_STRIDE + s),
            x_lo: m.peek(BOMB_BASE + 5 * BOMB_FIELD_STRIDE + s),
            x_hi: m.peek(BOMB_BASE + 6 * BOMB_FIELD_STRIDE + s),
            y: m.peek(BOMB_BASE + 7 * BOMB_FIELD_STRIDE + s),
            velocity_index: m.peek(BOMB_BASE + 8 * BOMB_FIELD_STRIDE + s),
        }
    })
}

fn diff_case(name: &str, slots: &[Bomb; BOMB_SLOTS]) {
    let mut expected = *slots;
    let frame = update_bombs(&mut expected);

    let mut m = SemanticMachine::new();
    seed_bombs(&mut m, slots);
    run_routine(&mut m, 0x69d6);

    assert_eq!(read_bombs(&m), expected, "{name}: bomb records");
    assert_eq!(
        m.peek(BOMB_ACTIVE_COUNT),
        frame.active_count,
        "{name}: active count"
    );
}

#[test]
fn bomb_update_matches_the_routine() {
    // An erase-path case: `old_status != 0` makes the routine draw at the
    // stale position first (rendering only); the domain result must equal the
    // plain active-bomb frame.
    let erase_path = Bomb {
        old_status: 2,
        old_x_lo: 1,
        old_x_hi: 10,
        old_y: 99,
        ..bomb(1, 100, 10, 6, 0)
    };
    let cases: [(&str, [Bomb; BOMB_SLOTS]); 11] = [
        ("both inactive", [inactive(), inactive()]),
        (
            "inactive record keeps its stale mirror",
            [
                Bomb {
                    old_status: 5,
                    old_x_lo: 1,
                    old_x_hi: 2,
                    old_y: 3,
                    status: 0,
                    x_lo: 4,
                    x_hi: 5,
                    y: 6,
                    velocity_index: 7,
                },
                inactive(),
            ],
        ),
        (
            "rightward wrap at the tile edge",
            [bomb(1, 100, 10, 6, 0), inactive()],
        ),
        (
            "leftward borrow wraps into the previous tile",
            [bomb(0xff, 100, 10, 0, 0), inactive()],
        ),
        (
            "leftward move without borrow keeps the column",
            [bomb(0xff, 100, 10, 5, 0), inactive()],
        ),
        (
            "leftward move with pixel equal to the speed",
            [bomb(0xff, 100, 10, 3, 0), inactive()],
        ),
        (
            "rightward move landing exactly on the tile edge",
            [bomb(1, 100, 10, 4, 0), inactive()],
        ),
        (
            "zero drag entry keeps the column",
            [bomb(1, 100, 10, 3, 33), inactive()],
        ),
        (
            "status $80 flies left",
            [bomb(0x80, 100, 10, 0, 0), inactive()],
        ),
        (
            "erase draw does not change the domain result",
            [erase_path, inactive()],
        ),
        (
            "unclamped pixel wraps only once",
            [bomb(1, 100, 10, 200, 0), inactive()],
        ),
    ];
    for (name, slots) in cases {
        diff_case(name, &slots);
    }
}

#[test]
fn bomb_active_count_matches_the_routine() {
    let mut slots = [inactive(), inactive()];
    diff_case("no active bombs", &slots);

    slots[0] = bomb(1, 100, 10, 0, 0);
    diff_case("one active bomb", &slots);

    slots[1] = bomb(0xff, 120, 20, 3, 2);
    diff_case("both active", &slots);
}

#[test]
fn velocity_tables_match_the_post_boot_ram() {
    // Machine adjudication of the domain constants: the routine reads these
    // exact bytes through `$6B5B,Y` / `$6B91,Y`.
    let m = SemanticMachine::new();
    for (i, &value) in BOMB_DX.iter().enumerate() {
        assert_eq!(
            m.peek(0x6b5b + i as u16),
            value,
            "bomb_dx entry {i} ($6B5B+{i})"
        );
    }
    for (i, &value) in BOMB_DY.iter().enumerate() {
        assert_eq!(
            m.peek(0x6b91 + i as u16),
            value,
            "bomb_dy entry {i} ($6B91+{i})"
        );
    }
}

#[test]
fn bomb_update_over_many_frames_sweeps_the_tables() {
    // Two bombs stepping adjacent velocity indices for 52 frames: the union
    // of the lookups covers table entries 0..=52 from both directions, and
    // neither record reaches the 172 detonation floor (y ends at 166 and
    // 170). Entry 53 is only ever read on the detonation frame, which the
    // motion slice does not model.
    let mut slots = [bomb(1, 0, 10, 0, 0), bomb(0xff, 0, 20, 3, 1)];
    let mut m = SemanticMachine::new();
    seed_bombs(&mut m, &slots);
    for frame in 0..52u32 {
        run_routine(&mut m, 0x69d6);
        let got = update_bombs(&mut slots);
        assert_eq!(read_bombs(&m), slots, "frame {frame}: bomb records");
        assert_eq!(got.active_count, 2, "frame {frame}: active count");
        assert_eq!(m.peek(BOMB_ACTIVE_COUNT), 2, "frame {frame}: $6CD7");
    }
    assert_eq!(slots[0].velocity_index, 52);
    assert_eq!(slots[1].velocity_index, 53);
    assert_eq!(slots[0].y, 166);
    assert_eq!(slots[1].y, 170);
}

// --- detonation tail fixtures ---------------------------------------------

/// Shrapnel board bases (twelve parallel fields, fourteen slots each at
/// stride 1 — `$5850..$58F7`), the RNG pair, the scan cursor and the
/// gun-destroy timer: the shared state the detonation tail writes. Local
/// mirrors, same convention as the shrapnel/gun-timer fixtures.
const SHR_XPIX8: u16 = 0x5850;
const SHR_XCOL: u16 = 0x585e;
const SHR_XVEL: u16 = 0x586c;
const SHR_Y: u16 = 0x587a;
const SHR_YVEL: u16 = 0x5888;
const SHR_STATUS: u16 = 0x5896;
const SHR_COLOR: u16 = 0x58a4;
const SHR_OLD_XPIX8: u16 = 0x58b2;
const SHR_OLD_XCOL: u16 = 0x58c0;
const SHR_OLD_Y: u16 = 0x58ce;
const SHR_OLD_STATUS: u16 = 0x58dc;
const SHR_OLD_COLOR: u16 = 0x58ea;
const SHR_FOOTPRINT: u16 = 14 * 12;
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
const PREV_SLOT: u16 = 0x52e5;
const GUN_TIMER: u16 = 0x42e8;
/// `$42F5`: the eight shell-status bytes (stride 5). Zeroed for the
/// detonation cases: the routine's shell-collision scan would otherwise be
/// able to fire `bomb_shot_fx` (shrapnel + sound + score), which stays
/// outside the domain contract.
const SHELL_STATUS_BASE: u16 = 0x42f5;
const SHELL_STRIDE: u16 = 5;
const SHELL_COUNT: u16 = 8;

fn seed_detonation_world(m: &mut SemanticMachine, rng: u16, prev_slot: u8, gun_timer: u8) {
    for addr in SHR_XPIX8..SHR_XPIX8 + SHR_FOOTPRINT {
        m.poke(addr, 0);
    }
    m.poke(RNG_LO, rng as u8);
    m.poke(RNG_HI, (rng >> 8) as u8);
    m.poke(PREV_SLOT, prev_slot);
    m.poke(GUN_TIMER, gun_timer);
    for slot in 0..SHELL_COUNT {
        m.poke(SHELL_STATUS_BASE + slot * SHELL_STRIDE, 0);
    }
}

fn read_shrapnel(m: &SemanticMachine) -> [Shrapnel; SHRAPNEL_SLOTS] {
    std::array::from_fn(|slot| {
        let i = slot as u16;
        Shrapnel {
            x_pixel_x8: m.peek(SHR_XPIX8 + i),
            x_column: m.peek(SHR_XCOL + i),
            x_velocity: m.peek(SHR_XVEL + i),
            y: m.peek(SHR_Y + i),
            y_velocity: m.peek(SHR_YVEL + i),
            status: m.peek(SHR_STATUS + i),
            color: m.peek(SHR_COLOR + i),
            old_x_pixel_x8: m.peek(SHR_OLD_XPIX8 + i),
            old_x_column: m.peek(SHR_OLD_XCOL + i),
            old_y: m.peek(SHR_OLD_Y + i),
            old_status: m.peek(SHR_OLD_STATUS + i),
            old_color: m.peek(SHR_OLD_COLOR + i),
        }
    })
}

/// The HIRES row-address tables (`$4D5E` hi / `$4E1E` lo): the draw reads
/// the sprite's screen bytes through `((hi << 8) | lo) + column` at row `y`
/// (and `y + 1..=3` for the four scan lines). Row 159's base is `$3DD0`, so
/// column 25 lands on `$3DE9` — HIRES-page RAM, safely away from the seeded
/// records.
const HIRES_ROW_HI: u16 = 0x4d5e;
const HIRES_ROW_LO: u16 = 0x4e1e;

/// The screen address the active draw touches at row `y + k`, column `col`.
fn sprite_row_addr(m: &SemanticMachine, y: u8, k: u8, col: u8) -> u16 {
    let row = y.wrapping_add(k) as u16;
    let hi = m.peek(HIRES_ROW_HI + row) as u16;
    let lo = m.peek(HIRES_ROW_LO + row) as u16;
    ((hi << 8) | lo) + col as u16
}

/// Runs the `$69D6` routine over the seeded board and diffs everything the
/// detonation tail can touch: the bomb records, the `$6CD7` count, the
/// shrapnel board, the RNG word, the scan cursor and the gun-destroy timer.
/// Returns the expected side for the caller's intent assertions.
fn diff_detonation_case(
    name: &str,
    slots: &[Bomb; BOMB_SLOTS],
    rng: u16,
    prev_slot: u8,
    gun_timer: u8,
    video_contact: [bool; BOMB_SLOTS],
    prepare: impl FnOnce(&mut SemanticMachine),
) -> ([Bomb; BOMB_SLOTS], [Shrapnel; SHRAPNEL_SLOTS], u16, u8, u8) {
    let mut expected = *slots;
    let frame = update_bombs(&mut expected);
    let mut exp_board = [Shrapnel::default(); SHRAPNEL_SLOTS];
    let mut exp_rng = rng;
    let mut exp_cursor = prev_slot;
    let mut exp_timer = gun_timer;
    bomb_detonation_step(
        &mut expected,
        &mut BombDetonationWorld {
            shrapnel: &mut exp_board,
            rng: &mut exp_rng,
            shrapnel_cursor: &mut exp_cursor,
            exploding_gun_counter: &mut exp_timer,
        },
        video_contact,
        // 【P199c】No page on this side: a board diff has no write axis, which is
        // exactly the case the chain stays unplaced for.
        None,
    );

    let mut m = SemanticMachine::new();
    seed_bombs(&mut m, slots);
    seed_detonation_world(&mut m, rng, prev_slot, gun_timer);
    prepare(&mut m);
    run_routine(&mut m, 0x69d6);

    assert_eq!(read_bombs(&m), expected, "{name}: bomb records");
    assert_eq!(
        m.peek(BOMB_ACTIVE_COUNT),
        frame.active_count,
        "{name}: active count"
    );
    assert_eq!(read_shrapnel(&m), exp_board, "{name}: shrapnel board");
    let machine_rng = ((m.peek(RNG_HI) as u16) << 8) | m.peek(RNG_LO) as u16;
    assert_eq!(machine_rng, exp_rng, "{name}: rng");
    assert_eq!(m.peek(PREV_SLOT), exp_cursor, "{name}: scan cursor");
    assert_eq!(m.peek(GUN_TIMER), exp_timer, "{name}: gun timer");
    (expected, exp_board, exp_rng, exp_cursor, exp_timer)
}

#[test]
fn bomb_detonation_at_the_gun_floor_matches_the_routine() {
    // Post-motion y = $AB + 1 = $AC: the `$6A69 CMP` leg detonates with or
    // without the `$81` video-contact flag, so the case is screen-
    // independent. The distinguishable mirrors (0xa5) and the `+3` column
    // bias pin the parameter record the tail pushes.
    let slots = [bomb(1, 0xab, 25, 4, 0), inactive()];
    let (expected, board, _, _, timer) = diff_detonation_case(
        "detonation at the floor",
        &slots,
        0x1234,
        0,
        0,
        [false; BOMB_SLOTS],
        |_| {},
    );
    assert_eq!(expected[0].status, 0);
    assert_eq!(expected[0].y, 0xac);
    assert_eq!(timer, 0xff);
    assert!(board.iter().any(|fragment| fragment.status != 0));
}

#[test]
fn a_bomb_below_the_contact_floor_matches_the_routine() {
    // Post-motion y = $99 + 1 = $9A < $9B: the machine skips the check
    // entirely, and the sentinel world bytes (timer `$5A`, RNG/cursor) must
    // survive untouched.
    let slots = [bomb(1, 0x99, 10, 3, 0), inactive()];
    let (expected, board, rng, cursor, timer) = diff_detonation_case(
        "below the contact floor",
        &slots,
        0xabcd,
        7,
        0x5a,
        [false; BOMB_SLOTS],
        |_| {},
    );
    assert_eq!(expected[0].status, 1);
    assert_eq!(expected[0].y, 0x9a);
    assert_eq!(timer, 0x5a);
    assert_eq!(rng, 0xabcd);
    assert_eq!(cursor, 7);
    assert!(board
        .iter()
        .all(|fragment| *fragment == Shrapnel::default()));
}

#[test]
fn both_bombs_at_the_floor_detonate_in_slot_order() {
    // Both records cross the floor in one frame; the slot order is
    // observable through the shared RNG chain the two bursts spend.
    let slots = [bomb(1, 0xab, 10, 2, 0), bomb(0xff, 0xac, 30, 5, 3)];
    let (expected, _, _, _, timer) = diff_detonation_case(
        "both bombs at the floor",
        &slots,
        0x4321,
        3,
        0,
        [false; BOMB_SLOTS],
        |_| {},
    );
    assert_eq!(expected[0].status, 0);
    assert_eq!(expected[1].status, 0);
    assert_eq!(timer, 0xff);
}

#[test]
fn video_contact_in_the_band_detonates_via_the_draw() {
    // The active draw XORs the sprite into the HIRES page at the bomb's
    // pre-motion position; a lit pixel there sets `$81`, and the contact
    // band (`$9B..=$AB`) detonates. The poke lands on the first draw byte:
    // row $9F's base ($3DD0) plus column 25 = $3DE9.
    let slots = [bomb(1, 0x9f, 25, 4, 0), inactive()];
    let (expected, _, _, _, timer) = diff_detonation_case(
        "video contact in the band",
        &slots,
        0x1234,
        0,
        0,
        [true, false],
        |m| {
            let addr = sprite_row_addr(m, 0x9f, 0, 25);
            assert_eq!(addr, 0x3de9);
            m.poke(addr, 0xff);
        },
    );
    assert_eq!(expected[0].status, 0);
    assert_eq!(expected[0].y, 0xa0);
    assert_eq!(timer, 0xff);
}

#[test]
fn a_dark_band_stays_active_on_both_sides() {
    // Same seed, dark page: the active draw XORs into `$00` bytes, the
    // collision check never fires, `$81` stays clear, and the contact band
    // stays active — the positional leg has not reached `$AC` yet.
    let slots = [bomb(1, 0x9f, 25, 4, 0), inactive()];
    let (expected, board, rng, cursor, timer) =
        diff_detonation_case("dark band", &slots, 0xabcd, 7, 0x5a, [false, false], |_| {});
    assert_eq!(expected[0].status, 1);
    assert_eq!(expected[0].y, 0xa0);
    assert_eq!(timer, 0x5a);
    assert_eq!(rng, 0xabcd);
    assert_eq!(cursor, 7);
    assert!(board
        .iter()
        .all(|fragment| *fragment == Shrapnel::default()));
}
