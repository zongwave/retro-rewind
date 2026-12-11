//! D4 differential: the pure bomb motion update in `sabotage-domain` against
//! the verified `$69D6` compatibility routine.
//!
//! Each case seeds the two bomb records (nine parallel arrays, `$6B49..$6B5A`,
//! stride 1 between slots and 2 bytes between fields), runs the routine to its
//! sentinel return, and compares the entity state and the recomputed
//! `$6CD7` count with the pure function. Rendering side effects (the HIRES
//! XOR draws and the `$81` video-contact flag) are outside the domain
//! contract; the detonation branch is not migrated yet, so every seed keeps
//! the records below the `$AC` (172) floor for the whole run.
//!
//! Seeds stay inside the ranges real frames produce (rows 0..=191, screen
//! columns 0..=39, pixels 0..=6, velocity indices inside the 54-entry
//! tables) so the routine's address-table lookups keep hitting the documented
//! HIRES tables and the velocity tables stay in range.

use crate::SemanticMachine;
use sabotage_domain::{update_bombs, Bomb, BOMB_DX, BOMB_DY, BOMB_SLOTS};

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
