//! D4 differential: the pure flier update in `sabotage-domain` against the
//! verified `$628A` compatibility routine.
//!
//! Each case seeds the four flier records, runs the routine to its sentinel
//! return, and compares the entity state and the two recomputed counters with
//! the pure function. Rendering side effects (HIRES XOR draws, the rotor
//! speaker loop) are outside the domain contract and are not compared.
//!
//! Seeds stay inside the ranges real frames produce (rows 0..=191, sprite
//! statuses 0/2/4/6/8, pixels 0..=6) so the routine's address-table lookups
//! keep hitting the documented HIRES tables.

use crate::SemanticMachine;
use sabotage_domain::{update_fliers, Flier, FLIER_SLOTS};

const SENTINEL: u16 = 0x02ff;
const FLIER_BASE: u16 = 0x4345;
const FLIER_STRIDE: u16 = 10;
/// `$6429` ends the frame scaled by 4: the routine's last act is
/// `LDA $6429; ASL; ASL; STA $6429` (the rotor-sound delay), so the RAM
/// invariant is `helicopter_count * 4`.
const HELI_COUNT_SCALED: u16 = 0x6429;
const BOMBER_COUNT: u16 = 0x42d5;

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

/// One flier with a distinguishable pre-motion mirror and sane seed ranges.
///
/// `old_*` differ from the current fields where the seed ranges allow, so a
/// missing mirror in the pure function shows up as a field mismatch.
fn fly(status: u8, y: u8, column: u8, pixel: u8, vx: i8, vy: i8) -> Flier {
    Flier {
        // A zero old_status skips the routine's erase draw entirely; the
        // mirror assertion still proves the field gets overwritten.
        old_status: 0,
        old_y: if y == 0 { 0 } else { y - 1 },
        old_x_column: if column == 0 { 0 } else { column - 1 },
        old_x_pixel: if pixel == 0 { 0 } else { pixel - 1 },
        status,
        y,
        x_column: column,
        x_pixel: pixel,
        x_velocity: vx as u8,
        y_velocity: vy as u8,
    }
}

fn seed_fliers(m: &mut SemanticMachine, slots: &[Flier; FLIER_SLOTS]) {
    for (slot, f) in slots.iter().enumerate() {
        let base = FLIER_BASE + slot as u16 * FLIER_STRIDE;
        for field in 0..FLIER_STRIDE {
            m.poke(base + field, 0);
        }
        let bytes = [
            f.old_status,
            f.old_y,
            f.old_x_column,
            f.old_x_pixel,
            f.status,
            f.y,
            f.x_column,
            f.x_pixel,
            f.x_velocity,
            f.y_velocity,
        ];
        for (field, &value) in bytes.iter().enumerate() {
            m.poke(base + field as u16, value);
        }
    }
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

fn diff_case(name: &str, slots: &[Flier; FLIER_SLOTS]) {
    let mut expected = *slots;
    let frame = update_fliers(&mut expected);

    let mut m = SemanticMachine::new();
    seed_fliers(&mut m, slots);
    run_routine(&mut m, 0x628a);

    assert_eq!(read_fliers(&m), expected, "{name}: flier records");
    assert_eq!(
        m.peek(BOMBER_COUNT),
        frame.bomber_count,
        "{name}: bomber count"
    );
    assert_eq!(
        m.peek(HELI_COUNT_SCALED),
        frame.helicopter_count.wrapping_mul(4),
        "{name}: helicopter count"
    );
}

fn inactive() -> Flier {
    Flier::default()
}

#[test]
fn flier_update_matches_the_routine() {
    let cases: [(&str, [Flier; FLIER_SLOTS]); 9] = [
        (
            "all inactive",
            [inactive(), inactive(), inactive(), inactive()],
        ),
        (
            "heli right wraps one tile",
            [fly(2, 40, 10, 6, 1, 0), inactive(), inactive(), inactive()],
        ),
        (
            "heli left wraps one tile",
            [fly(4, 40, 10, 0, -1, 0), inactive(), inactive(), inactive()],
        ),
        (
            "left move without borrow keeps the column",
            [fly(4, 40, 10, 5, -3, 0), inactive(), inactive(), inactive()],
        ),
        (
            "bombers retire at the right edge but still count",
            [
                fly(6, 40, 42, 6, 1, 0),
                fly(8, 60, 42, 5, 1, 0),
                fly(2, 80, 10, 1, 1, 0),
                fly(5, 90, 10, 1, 1, 0),
            ],
        ),
        (
            "retirement window lower edges",
            [
                fly(2, 40, 42, 0, 0, 0),
                fly(2, 40, 43, 0, 0, 0),
                inactive(),
                inactive(),
            ],
        ),
        (
            "retirement window upper edges",
            [
                fly(2, 40, 252, 0, 0, 0),
                fly(2, 40, 253, 0, 0, 0),
                fly(2, 40, 255, 0, 0, 0),
                fly(2, 40, 0, 0, 0, 0),
            ],
        ),
        (
            "unclamped velocities reproduce the original wrap",
            [
                fly(2, 40, 10, 6, 8, 0),
                fly(4, 40, 10, 0, -128, 0),
                inactive(),
                inactive(),
            ],
        ),
        (
            "mixed formation with vertical motion",
            [
                fly(2, 100, 5, 3, 1, -1),
                fly(6, 120, 30, 1, -2, 1),
                fly(8, 140, 20, 6, 2, 0),
                fly(4, 160, 15, 0, -1, 2),
            ],
        ),
    ];
    for (name, slots) in cases {
        diff_case(name, &slots);
    }
}

#[test]
fn flier_update_matches_over_five_frames() {
    let mut slots = [
        fly(2, 100, 20, 5, 1, -1),
        fly(6, 120, 41, 6, 1, 0),
        fly(8, 140, 0, 0, -1, 1),
        inactive(),
    ];
    let mut m = SemanticMachine::new();
    seed_fliers(&mut m, &slots);
    for frame in 0..5u32 {
        run_routine(&mut m, 0x628a);
        let got = update_fliers(&mut slots);
        assert_eq!(read_fliers(&m), slots, "frame {frame}: flier records");
        assert_eq!(
            m.peek(BOMBER_COUNT),
            got.bomber_count,
            "frame {frame}: bomber count"
        );
        assert_eq!(
            m.peek(HELI_COUNT_SCALED),
            got.helicopter_count.wrapping_mul(4),
            "frame {frame}: helicopter count"
        );
    }
}

#[test]
fn leftward_lap_retires_like_the_routine() {
    let mut slots = [fly(4, 100, 0, 0, -1, 0), inactive(), inactive(), inactive()];
    let mut m = SemanticMachine::new();
    seed_fliers(&mut m, &slots);
    let mut retired = false;
    for frame in 0..40u32 {
        run_routine(&mut m, 0x628a);
        let got = update_fliers(&mut slots);
        assert_eq!(read_fliers(&m), slots, "frame {frame}: flier records");
        assert_eq!(
            m.peek(HELI_COUNT_SCALED),
            got.helicopter_count.wrapping_mul(4),
            "frame {frame}: helicopter count"
        );
        retired |= slots[0].status == 0;
    }
    assert!(retired, "the flier should retire within one lap");
}
