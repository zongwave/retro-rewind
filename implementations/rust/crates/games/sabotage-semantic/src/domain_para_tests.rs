//! D4 differential: the pure para motion update in `sabotage-domain` against
//! the verified `$4ABE` compatibility routine.
//!
//! Each case seeds the eight para records (`$436D`, stride 5), runs the
//! routine to its sentinel return, and compares the entity state with the
//! pure function. The HIRES XOR draws stay outside the domain contract; the
//! `check_fall_hit` draw-leg scan is wired into the pure function (P57) and
//! the landing branch is covered in `domain_para_landing_tests.rs`; the
//! motion cases here keep every seed above the stop row (ground 0 ⇒ `$B4` =
//! 180) for the whole run, so the landing branch stays inert and the shared
//! world state (ground, score, RNG, shrapnel, cursor) must come back
//! untouched.
//!
//! Seeds use distinct columns: the draw leg's scan would otherwise mark a
//! same-column neighbour inside the row window `$FF` and tail into
//! `explode_para` — and the machine's probe is gated on the screen buffer,
//! whose state these standalone runs do not control, while the domain
//! models the window without a screen. Distinct columns keep the scan inert
//! on both sides; the updating record excludes itself anyway. The
//! frame-level lockstep (screen state and all) is pinned in
//! `domain_tick_frame_tests.rs`.

use crate::SemanticMachine;
use sabotage_domain::{
    update_paras, Bcd16, Para, ParaWorld, Shrapnel, GROUND_COLUMNS, PARA_SLOTS, SHRAPNEL_SLOTS,
};

const SENTINEL: u16 = 0x02ff;
const PARA_BASE: u16 = 0x436d;
const PARA_STRIDE: u16 = 5;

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

/// An active para with a distinguishable pre-motion mirror. With
/// `old_status == 0` the routine skips the erase draw entirely, so the stale
/// mirror bytes are never used for addressing; the mirror assertion still
/// proves they get overwritten. `y` stays far below the 180 stop row of the
/// untouched (zero) ground table.
fn para(status: u8, column: u8, y: u8) -> Para {
    Para {
        status,
        old_status: 0,
        x: column,
        y,
        old_y: 0xa5,
    }
}

fn seed_paras(m: &mut SemanticMachine, slots: &[Para; PARA_SLOTS]) {
    for (slot, p) in slots.iter().enumerate() {
        let base = PARA_BASE + slot as u16 * PARA_STRIDE;
        for field in 0..PARA_STRIDE {
            m.poke(base + field, 0);
        }
        let bytes = [p.status, p.old_status, p.x, p.y, p.old_y];
        for (field, &value) in bytes.iter().enumerate() {
            m.poke(base + field as u16, value);
        }
    }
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

/// The shared landing state, seeded with distinct values on both sides so
/// any accidental write shows up. The motion cases never reach the stop
/// row, so the world must come back exactly as it went in.
struct MotionWorld {
    ground: [u8; GROUND_COLUMNS],
    shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
    score: Bcd16,
    rng: u16,
    cursor: u8,
    /// `$6CD5`/`$6CD6`. Seeded with a value no writer in the game produces
    /// (`SOUND_SEED`) so the post-run comparison reports a *store* rather
    /// than agreeing by accident: motion-only cases must leave it alone.
    sound: [u8; 2],
}

/// A pair value no writer in the game can produce.
const SOUND_SEED: [u8; 2] = [0x5a, 0x5a];
const SOUND_NUM: u16 = 0x6cd5;
const SOUND_CTR: u16 = 0x6cd6;

impl MotionWorld {
    fn new() -> Self {
        Self {
            ground: [0; GROUND_COLUMNS],
            shrapnel: [Shrapnel::default(); SHRAPNEL_SLOTS],
            score: Bcd16::new(0x34, 0x12),
            rng: 0x1234,
            cursor: 0,
            sound: SOUND_SEED,
        }
    }

    fn para_world(&mut self) -> ParaWorld<'_> {
        ParaWorld {
            ground: &mut self.ground,
            shrapnel: &mut self.shrapnel,
            score: &mut self.score,
            rng: &mut self.rng,
            shrapnel_cursor: &mut self.cursor,
            sound: &mut self.sound,
        }
    }

    fn seed_machine(&self, m: &mut SemanticMachine) {
        m.poke(SOUND_NUM, SOUND_SEED[0]);
        m.poke(SOUND_CTR, SOUND_SEED[1]);
        for addr in 0x43e5..0x43e5 + GROUND_COLUMNS as u16 {
            m.poke(addr, self.ground[addr as usize - 0x43e5]);
        }
        m.poke(0x42eb, self.score.lo);
        m.poke(0x42ec, self.score.hi);
        m.poke(0x42e4, self.rng as u8);
        m.poke(0x42e5, (self.rng >> 8) as u8);
        m.poke(0x52e5, self.cursor);
    }

    fn assert_untouched(&self, m: &SemanticMachine, name: &str) {
        let rng = m.peek(0x42e4) as u16 | (m.peek(0x42e5) as u16) << 8;
        assert_eq!(rng, self.rng, "{name}: rng untouched");
        assert_eq!(
            (m.peek(0x42eb), m.peek(0x42ec)),
            (self.score.lo, self.score.hi),
            "{name}: score untouched"
        );
        assert_eq!(m.peek(0x52e5), self.cursor, "{name}: cursor untouched");
    }
}

fn diff_case(name: &str, slots: &[Para; PARA_SLOTS]) {
    let mut expected = *slots;
    let mut world = MotionWorld::new();
    update_paras(&mut expected, &mut world.para_world());

    let mut m = SemanticMachine::new();
    seed_paras(&mut m, slots);
    world.seed_machine(&mut m);
    run_routine(&mut m, 0x4abe);

    assert_eq!(read_paras(&m), expected, "{name}: para records");
    world.assert_untouched(&m, name);
    assert_eq!(
        [m.peek(SOUND_NUM), m.peek(SOUND_CTR)],
        world.sound,
        "{name}: sound pair — a motion-only frame must leave it at the seed"
    );
}

#[test]
fn para_update_matches_the_routine() {
    // The erase-path case: `old_status != 0` makes the routine draw at the
    // stale position first (rendering only); the domain result must equal the
    // plain frame. Distinct columns keep the probe inert.
    let erase_path = Para {
        status: 5,
        old_status: 7,
        x: 12,
        y: 100,
        old_y: 99,
    };
    let cases: [(&str, [Para; PARA_SLOTS]); 7] = [
        ("all inactive", [Para::default(); PARA_SLOTS]),
        (
            "inactive record still mirrors",
            [
                Para {
                    status: 0,
                    old_status: 3,
                    x: 5,
                    y: 60,
                    old_y: 50,
                },
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
            ],
        ),
        (
            "chute descends one row",
            [
                para(3, 10, 100),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
            ],
        ),
        (
            "chute with erase path",
            [
                erase_path,
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
            ],
        ),
        (
            "free fall drops three without decay",
            [
                para(0xff, 20, 50),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
            ],
        ),
        (
            "countdown decays and drops three",
            [
                para(0xfe, 30, 50),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
            ],
        ),
        (
            "countdown floor flips to chute",
            [
                para(0x80, 5, 50),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
                Para::default(),
            ],
        ),
    ];
    for (name, slots) in cases {
        diff_case(name, &slots);
    }
}

#[test]
fn countdown_flip_then_chute_over_three_frames() {
    // `$80` decays to `$7F` (an open chute from the machine's sign-bit view);
    // the following frames descend one row each.
    let mut slots = [
        para(0x80, 8, 60),
        Para::default(),
        Para::default(),
        Para::default(),
        Para::default(),
        Para::default(),
        Para::default(),
        Para::default(),
    ];
    let mut m = SemanticMachine::new();
    seed_paras(&mut m, &slots);
    let mut world = MotionWorld::new();
    world.seed_machine(&mut m);
    for frame in 0..3u32 {
        run_routine(&mut m, 0x4abe);
        update_paras(&mut slots, &mut world.para_world());
        assert_eq!(read_paras(&m), slots, "frame {frame}: para records");
    }
    world.assert_untouched(&m, "three-frame flip");
    assert_eq!(slots[0].status, 0x7f);
    assert_eq!(slots[0].y, 65);
}

#[test]
fn mixed_formation_over_twenty_frames() {
    // Chute, free fall and a long countdown sharing distinct columns: the
    // countdown crosses the `$80` floor at frame 17 and finishes as a chute.
    let mut slots = [
        para(3, 10, 100),
        para(0xff, 20, 60),
        para(0x90, 30, 70),
        Para::default(),
        Para::default(),
        Para::default(),
        Para::default(),
        Para::default(),
    ];
    let mut m = SemanticMachine::new();
    seed_paras(&mut m, &slots);
    let mut world = MotionWorld::new();
    world.seed_machine(&mut m);
    for frame in 0..20u32 {
        run_routine(&mut m, 0x4abe);
        update_paras(&mut slots, &mut world.para_world());
        assert_eq!(read_paras(&m), slots, "frame {frame}: para records");
    }
    world.assert_untouched(&m, "twenty-frame formation");
    assert_eq!((slots[0].status, slots[0].y), (3, 120));
    assert_eq!((slots[1].status, slots[1].y), (0xff, 120));
    assert_eq!((slots[2].status, slots[2].y), (0x7f, 124));
}

/// 【P220a】witness for the para row pair `$4370`/`$4371`. Two lenses:
/// 1. **Law** — the constants equal the listing literals, sit at `Para`'s field
///    order (`status, old_status, x, y, old_y`), and **close the record**:
///    `PARA_BASE + PARA_STRIDE == PARA_OLD_Y + 1`, i.e. five bytes, no spare.
/// 2. **Machine content** — run the motion entry once on one chuted para and
///    read the two named bytes back: `old_y` holds the **pre-motion** row (the
///    y→old_y mirror), `y` holds the row the domain expects, and the full
///    record still equals the domain's — the pair is not special-cased.
#[test]
fn the_para_y_pair_ages_the_previous_row_into_old_y() {
    // Lens 1.
    assert_eq!(crate::ram_map::PARA_Y, 0x4370, "live row vs listing");
    assert_eq!(crate::ram_map::PARA_OLD_Y, 0x4371, "shown row vs listing");
    assert_eq!(
        crate::ram_map::PARA_Y,
        crate::ram_map::PARA_BASE + 3,
        "Para field order: status, old_status, x, y, old_y"
    );
    assert_eq!(
        crate::ram_map::PARA_BASE + crate::domain_export::PARA_STRIDE as u16,
        crate::ram_map::PARA_OLD_Y + 1,
        "a para record is exactly status..old_y — no spare byte before the next slot"
    );
    // Lens 2.
    let mut slots = [Para::default(); PARA_SLOTS];
    slots[2] = Para {
        status: 1,
        old_status: 1,
        x: 0x0a,
        y: 0x50,
        old_y: 0x3c,
    };
    let mut expected = slots;
    let mut world = MotionWorld::new();
    update_paras(&mut expected, &mut world.para_world());
    let mut m = SemanticMachine::new();
    seed_paras(&mut m, &slots);
    world.seed_machine(&mut m);
    run_routine(&mut m, 0x4abe);
    let off = (2 * crate::domain_export::PARA_STRIDE) as u16;
    assert_eq!(
        m.peek(crate::ram_map::PARA_OLD_Y + off),
        slots[2].y,
        "old_y ages the pre-motion row, not the stale one"
    );
    assert_eq!(
        m.peek(crate::ram_map::PARA_Y + off),
        expected[2].y,
        "y moves through the named cell"
    );
    assert_eq!(read_paras(&m), expected, "whole record matches the domain");
    world.assert_untouched(&m, "y pair witness");
}
