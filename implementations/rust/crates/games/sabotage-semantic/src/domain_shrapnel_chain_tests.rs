//! D4 differential: the `$52EE` probe-hit chain at frame level against
//! `update_shrapnel_with_collisions`.
//!
//! The motion slice diffs on zeroed boot RAM, where the `$5460` screen
//! gate never opens (`domain_shrapnel_update_tests`). This file opens the
//! gate leg: P13-style direct pokes light HIRES bytes through the
//! machine's own `hires_addr` row tables, para/flier records are placed
//! inside the parity windows, and the full `UpdateShrapnel` routine runs
//! over all fourteen slots to its sentinel. The domain side receives the
//! same records plus the record-determined fragment bitmaps (`GetShrapnel
//! Bitmap` `$5402`: `shrapnel_addrs` `$5658` × `shrapnel_offsets`
//! `$5651`), the resolved flier sprite windows (`$5552`: `flier_addrs`
//! `$641F` × `flier_bmp_off` `$6418`), and a caller-resolved probe
//! closure over the pre-run screen snapshot — the `$5460` formula, an OR
//! over the ten block bytes of `(bitmap[k] & $7F)` AND the HIRES byte at
//! (`y + k / 2`, `col + k % 2`); the gate indexes the row bytes directly,
//! no pixel mask and no column table.
//!
//! Hit tails stay machine-side witnesses, per the registered adjudication:
//! the burst (`AddShrapnel` `$510E`) writes pool slots and consumes the
//! RNG, so in the hit scenarios the pool slots the domain predicts empty
//! tolerate burst landings, the slots it predicts non-empty diff exactly,
//! and the RNG is not diffed; the para/flier boards, the score and the
//! sound pair diff exactly. The shrapnel family plays **no sound event**
//! on a hit (unlike the shell family's `$6CD5`/`$6CD6` writes) — the
//! `$AA`/`$BB` sentinel survives every scenario as a strong witness.
//!
//! The erase trick: every slot seeds `old_status = 0`, so pass 1's XOR
//! erase reads the all-zero blank set (`shrapnel_addrs[0]` = `$5666`) and
//! is a no-op — the screen snapshot the probe resolves equals what the
//! routine sees. The fizzle analysis keeps the hit fragment diffable:
//! with the `$0000` seed slot 0 steps to lo `$CC` (`& $1F` = `$0C`, no
//! fizzle), and the burst's own steps (`$CC + N × $7B`) land on `$3D`
//! (chute, 3 pieces), `$AE` (body, 6) and `$15` (flier, 11) — none of
//! them zero mod `$1F`, so slot 0 never fizzles in either chain.
//!
//! Scenario geometry: the fragment sits at column `$0A`, row `$40`,
//! status 3, `x_pixel_x8` 0 (the sub-image the sprite-constants test
//! pins), zero velocities; the lit byte lights (row `$41`, column `$0A`)
//! — the gate's k=2 position, mask `$08` against the pinned sub-image.
//! Rows stay under `$BB` so the gate's five rows stay inside the 192-entry
//! row table. The free-fall contrast runs at dy `$FD`: the chute
//! para-below window hits the status-3 sub-image at byte 6 (`$98 & $1C`),
//! while at dy `$FC` byte 8 (`$80`) masks to zero and both windows miss.
//! Burst-cascade shields: the para in the flier-fall-through scenario sits
//! at column `$14` (the type-2 burst scatters columns `$0A`-`$0C` at most),
//! and the second flier of the scan-stop scenario gets a zeroed window
//! (`cold_flier_slots`) so a re-tested burst fragment cannot retire it.

use crate::SemanticMachine;
use sabotage_domain::{
    update_shrapnel_with_collisions, Flier, Para, Shrapnel, ShrapnelCollisionWorld,
    FLIER_BMP_WINDOW, FLIER_SLOTS, PARA_SLOTS, SHRAPNEL_SLOTS,
};

const SENTINEL: u16 = 0x02ff;
/// The twelve parallel arrays at `$5850`: slot stride 1, fourteen slots.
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
pub(crate) const RNG_LO: u16 = 0x42e4;
pub(crate) const RNG_HI: u16 = 0x42e5;
pub(crate) const GUN_TIMER: u16 = 0x42e8;
pub(crate) const SCORE_LO: u16 = 0x42eb;
pub(crate) const SCORE_HI: u16 = 0x42ec;
const SOUND_NUM: u16 = 0x6cd5;
const SOUND_CTR: u16 = 0x6cd6;
const PARA_BASE: u16 = 0x436d;
const FLIER_BASE: u16 = 0x4345;
pub(crate) const PREV_SLOT: u16 = 0x52e5;
const SHRAP_ADDRS: u16 = 0x5658;
const SHRAP_OFFSETS: u16 = 0x5651;
pub(crate) const FLIER_ADDRS: u16 = 0x641f;
pub(crate) const FLIER_BMP_OFF: u16 = 0x6418;
pub(crate) const HIRES_ROW_HI: u16 = 0x4d5e;
pub(crate) const HIRES_ROW_LO: u16 = 0x4e1e;
pub(crate) const SCREEN_BASE: u16 = 0x2000;
pub(crate) const SCREEN_LEN: u16 = 0x2000;

pub(crate) fn run_routine(m: &mut SemanticMachine, entry: u16) {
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
            steps < 4_000_000,
            "routine ${entry:04X} stuck at ${:04X}",
            m.cpu.pc
        );
    }
}

/// Seeds the fourteen fragment records. The five `old_*` mirrors stay
/// zero: pass 1's erase then reads the blank set and touches nothing, so
/// the pre-run screen snapshot is faithful.
fn seed_shrapnel(m: &mut SemanticMachine, slots: &[Shrapnel; SHRAPNEL_SLOTS]) {
    for addr in SHR_XPIX8..SHR_XPIX8 + SHR_FOOTPRINT {
        m.poke(addr, 0);
    }
    for (slot, s) in slots.iter().enumerate() {
        let i = slot as u16;
        m.poke(SHR_XPIX8 + i, s.x_pixel_x8);
        m.poke(SHR_XCOL + i, s.x_column);
        m.poke(SHR_XVEL + i, s.x_velocity);
        m.poke(SHR_Y + i, s.y);
        m.poke(SHR_YVEL + i, s.y_velocity);
        m.poke(SHR_STATUS + i, s.status);
        m.poke(SHR_COLOR + i, s.color);
    }
}

pub(crate) fn read_slots(m: &SemanticMachine) -> [Shrapnel; SHRAPNEL_SLOTS] {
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

pub(crate) fn read_rng(m: &SemanticMachine) -> u16 {
    (u16::from(m.peek(RNG_HI)) << 8) | u16::from(m.peek(RNG_LO))
}

pub(crate) fn write_paras(m: &mut SemanticMachine, paras: &[Para; PARA_SLOTS]) {
    for slot in 0..PARA_SLOTS as u16 {
        for field in 0..5u16 {
            m.poke(PARA_BASE + slot * 5 + field, 0);
        }
    }
    for (slot, para) in paras.iter().enumerate() {
        let base = PARA_BASE + slot as u16 * 5;
        m.poke(base, para.status);
        m.poke(base + 1, para.old_status);
        m.poke(base + 2, para.x);
        m.poke(base + 3, para.y);
        m.poke(base + 4, para.old_y);
    }
}

pub(crate) fn read_paras(m: &SemanticMachine) -> [Para; PARA_SLOTS] {
    std::array::from_fn(|slot| {
        let base = PARA_BASE + slot as u16 * 5;
        Para {
            status: m.peek(base),
            old_status: m.peek(base + 1),
            x: m.peek(base + 2),
            y: m.peek(base + 3),
            old_y: m.peek(base + 4),
        }
    })
}

pub(crate) fn write_fliers(m: &mut SemanticMachine, fliers: &[Flier; FLIER_SLOTS]) {
    for slot in 0..FLIER_SLOTS as u16 {
        for field in 0..10u16 {
            m.poke(FLIER_BASE + slot * 10 + field, 0);
        }
    }
    for (slot, flier) in fliers.iter().enumerate() {
        let base = FLIER_BASE + slot as u16 * 10;
        m.poke(base, flier.old_status);
        m.poke(base + 1, flier.old_y);
        m.poke(base + 2, flier.old_x_column);
        m.poke(base + 3, flier.old_x_pixel);
        m.poke(base + 4, flier.status);
        m.poke(base + 5, flier.y);
        m.poke(base + 6, flier.x_column);
        m.poke(base + 7, flier.x_pixel);
        m.poke(base + 8, flier.x_velocity);
        m.poke(base + 9, flier.y_velocity);
    }
}

pub(crate) fn read_fliers(m: &SemanticMachine) -> [Flier; FLIER_SLOTS] {
    std::array::from_fn(|slot| {
        let base = FLIER_BASE + slot as u16 * 10;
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

/// The resting fragment: column `$0A`-family positions, `x_pixel_x8` 0
/// (sub-image 0 — the sprite-constants test pins the bytes the geometry
/// depends on), zero velocities.
pub(crate) fn frag(status: u8, xcol: u8, y: u8) -> Shrapnel {
    Shrapnel {
        x_pixel_x8: 0x00,
        x_column: xcol,
        x_velocity: 0,
        y,
        y_velocity: 0,
        status,
        color: 0x07,
        ..Shrapnel::default()
    }
}

pub(crate) fn para(old_status: u8, x: u8, old_y: u8) -> Para {
    Para {
        status: old_status,
        old_status,
        x,
        y: old_y,
        old_y,
    }
}

pub(crate) fn flier(old_status: u8, old_y: u8, old_x_column: u8, status: u8) -> Flier {
    Flier {
        old_status,
        old_y,
        old_x_column,
        old_x_pixel: old_x_column % 7,
        status,
        ..Flier::default()
    }
}

pub(crate) fn slots_with(index: usize, slot: Shrapnel) -> [Shrapnel; SHRAPNEL_SLOTS] {
    let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
    slots[index] = slot;
    slots
}

/// Resolves one slot's fragment window exactly as `GetShrapnelBitmap`
/// (`$5402`) does: the image set by status through `$5658`, the sub-image
/// by `x_pixel_x8 >> 3` through `$5651`, copied back-reversed.
pub(crate) fn resolve_frag_bitmap(m: &SemanticMachine, status: u8, xpix: u8) -> [u8; 10] {
    let index = u16::from(status) * 2;
    let ptr =
        u16::from(m.peek(SHRAP_ADDRS + index)) | (u16::from(m.peek(SHRAP_ADDRS + index + 1)) << 8);
    let offset = m.peek(SHRAP_OFFSETS + u16::from(xpix >> 3));
    std::array::from_fn(|i| {
        m.peek(
            ptr.wrapping_add(u16::from(offset))
                .wrapping_add(i as u16)
                .wrapping_sub(9),
        )
    })
}

/// One frame-level chain scenario: the fourteen fragment records, the two
/// target families, the gun timer, the lit HIRES bytes, the flier
/// sprite-window pokes (the P13 clash trick), the slots whose windows are
/// zeroed (burst-cascade shields) and the diff strictness.
struct ChainScenario<'a> {
    slots: [Shrapnel; SHRAPNEL_SLOTS],
    paras: [Para; PARA_SLOTS],
    fliers: [Flier; FLIER_SLOTS],
    gun_timer: u8,
    /// `(column, row)` HIRES bytes to light — the `$5460` gate reads the
    /// row bytes directly, so the coordinates are byte addresses.
    lit_pixels: &'a [(u8, u8)],
    /// `(flier slot, window offset, value)` pokes, applied before the
    /// window read-back exactly as the P13 trick does.
    flier_pokes: &'a [(usize, u16, u8)],
    /// Flier slots whose whole 95-byte window is zeroed — a shield against
    /// the type-2 burst re-testing a target the fragment scan already passed.
    cold_flier_slots: &'a [usize],
    /// True: the full board and the RNG diff exactly (no-hit scenarios).
    /// False: pool slots the domain predicts empty tolerate burst landings
    /// (alive or dead in the same frame) and the RNG is not diffed
    /// (hit scenarios).
    strict: bool,
}

/// The machine-observable outcome of one full `$52EE` run.
struct ChainOutcome {
    slots: [Shrapnel; SHRAPNEL_SLOTS],
    paras: [Para; PARA_SLOTS],
    fliers: [Flier; FLIER_SLOTS],
    score: u16,
    sound_num: u8,
    sound_ctr: u8,
}

/// Seeds the machine, runs the full `UpdateShrapnel` routine to its
/// sentinel, applies the domain composition with the same records, the
/// resolved bitmaps/windows and a caller-resolved probe over the pre-run
/// screen snapshot, and diffs the boards per the scenario's strictness.
/// Returns the machine outcome for the scenario's intent assertions.
fn diff_shrapnel_chain(name: &str, scenario: &ChainScenario) -> ChainOutcome {
    let mut m = SemanticMachine::new();
    seed_shrapnel(&mut m, &scenario.slots);
    write_paras(&mut m, &scenario.paras);
    write_fliers(&mut m, &scenario.fliers);
    m.poke(RNG_LO, 0);
    m.poke(RNG_HI, 0);
    m.poke(GUN_TIMER, scenario.gun_timer);
    m.poke(SCORE_LO, 0);
    m.poke(SCORE_HI, 0);
    m.poke(SOUND_NUM, 0xaa);
    m.poke(SOUND_CTR, 0xbb);
    m.poke(PREV_SLOT, 0);

    // The row tables and the lit pixels — the same `hires_addr` constants
    // the `$5460` gate reads at `$5466-$5470`.
    let mut row_base = [0u16; 192];
    for y in 0..192u16 {
        row_base[y as usize] =
            (u16::from(m.peek(HIRES_ROW_HI + y)) << 8) | u16::from(m.peek(HIRES_ROW_LO + y));
    }
    for &(col, row) in scenario.lit_pixels {
        let addr = row_base[row as usize] + u16::from(col);
        m.poke(addr, m.peek(addr) | 0x7f);
    }

    // The record-determined fragment windows, resolved before the run.
    let frag_bitmaps: [[u8; 10]; SHRAPNEL_SLOTS] = std::array::from_fn(|slot| {
        resolve_frag_bitmap(
            &m,
            m.peek(SHR_STATUS + slot as u16),
            m.peek(SHR_XPIX8 + slot as u16),
        )
    });

    // The flier sprite windows: resolve, shield (zero), poke, read back —
    // exactly as `$55B2-$55CF` does for the `$5552` sweep.
    let mut flier_windows = [[0u8; FLIER_BMP_WINDOW]; FLIER_SLOTS];
    for (slot, flier_rec) in scenario.fliers.iter().enumerate() {
        if flier_rec.old_status == 0 || flier_rec.status == 0 {
            continue;
        }
        let ptr = (u16::from(m.peek(FLIER_ADDRS + u16::from(flier_rec.old_status)))
            | (u16::from(m.peek(FLIER_ADDRS + 1 + u16::from(flier_rec.old_status))) << 8))
            .wrapping_add(u16::from(
                m.peek(FLIER_BMP_OFF + u16::from(flier_rec.old_x_pixel)),
            ));
        if scenario.cold_flier_slots.contains(&slot) {
            for i in 0..FLIER_BMP_WINDOW as u16 {
                m.poke(ptr.wrapping_add(i), 0);
            }
        }
        for &(poke_slot, offset, value) in scenario.flier_pokes {
            if poke_slot == slot {
                m.poke(ptr.wrapping_add(offset), value);
            }
        }
        for (i, byte) in flier_windows[slot].iter_mut().enumerate() {
            *byte = m.peek(ptr.wrapping_add(i as u16));
        }
    }

    let screen_before: Vec<u8> = (SCREEN_BASE..SCREEN_BASE + SCREEN_LEN)
        .map(|addr| m.peek(addr))
        .collect();

    run_routine(&mut m, 0x52ee);

    let mut expected = scenario.slots;
    let mut expected_rng = 0u16;
    let mut exp_paras = scenario.paras;
    let mut exp_fliers = scenario.fliers;
    update_shrapnel_with_collisions(
        &mut expected,
        &mut expected_rng,
        scenario.gun_timer,
        &mut ShrapnelCollisionWorld {
            paras: &mut exp_paras,
            fliers: &mut exp_fliers,
            frag_bitmaps: &frag_bitmaps,
            flier_bitmaps: &flier_windows,
        },
        |bitmap: &[u8; 10], y: u8, col: u8| -> bool {
            (0..10).any(|k| {
                let row = u16::from(y) + (k / 2) as u16;
                assert!(
                    row < 192,
                    "{name}: gate row {row} outside the 192-entry row table"
                );
                let addr = row_base[row as usize] + u16::from(col) + (k % 2) as u16;
                (bitmap[k] & 0x7f) & screen_before[(addr - SCREEN_BASE) as usize] != 0
            })
        },
    );

    let got_slots = read_slots(&m);
    for (slot, (got, want)) in got_slots.iter().zip(expected.iter()).enumerate() {
        if !scenario.strict && want.status == 0 && got != want {
            // A burst fragment landed in a slot the domain keeps empty —
            // out-of-domain machine state, tolerated per the adjudication.
            // It may even die in the same frame (the 1-in-32 spontaneous-end
            // check runs right after the x move), leaving only old_* and
            // velocity residue behind.
            continue;
        }
        assert_eq!(*got, *want, "{name}: shrapnel slot {slot}");
    }
    assert_eq!(read_paras(&m), exp_paras, "{name}: para records");
    assert_eq!(read_fliers(&m), exp_fliers, "{name}: flier records");
    assert_eq!(
        m.peek(GUN_TIMER),
        scenario.gun_timer,
        "{name}: gun timer is read-only"
    );
    if scenario.strict {
        assert_eq!(read_rng(&m), expected_rng, "{name}: rng (no burst ran)");
    }

    ChainOutcome {
        slots: got_slots,
        paras: read_paras(&m),
        fliers: read_fliers(&m),
        score: (u16::from(m.peek(SCORE_HI)) << 8) | u16::from(m.peek(SCORE_LO)),
        sound_num: m.peek(SOUND_NUM),
        sound_ctr: m.peek(SOUND_CTR),
    }
}

#[test]
fn a_dark_gate_walks_past_every_target() {
    // Two armed fragments fly past a chute para and a hot flier placed
    // inside slot 0's window: the dark gate keeps the parity leg closed
    // and the full frame diffs exactly — slots, targets, RNG included.
    // Slot 1 sits far from slot 0's draw block so its gate cannot see the
    // erase/draw bytes either.
    let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
    slots[0] = frag(3, 0x0a, 0x40);
    slots[1] = frag(4, 0x14, 0x60);
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(1, 0x0a, 0x40);
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = flier(2, 0x40, 0x0a, 2);
    let scenario = ChainScenario {
        slots,
        paras,
        fliers,
        gun_timer: 0,
        lit_pixels: &[],
        flier_pokes: &[(0, 8, 0x7f)],
        cold_flier_slots: &[],
        strict: true,
    };
    let outcome = diff_shrapnel_chain("dark gate", &scenario);
    assert_eq!(outcome.slots[0].status, 3);
    assert_eq!(outcome.slots[0].x_column, 0x0a);
    assert_eq!(outcome.slots[0].y, 0x40);
    assert_eq!(outcome.slots[0].y_velocity, 2);
    assert_eq!(outcome.slots[0].old_status, 3);
    assert_eq!(outcome.slots[1].status, 4);
    assert_eq!(outcome.slots[1].x_column, 0x14);
    assert_eq!(outcome.slots[1].y, 0x60);
    assert_eq!(outcome.slots[1].y_velocity, 2);
    assert_eq!(outcome.paras, scenario.paras);
    assert_eq!(outcome.fliers, scenario.fliers);
    assert_eq!(outcome.score, 0);
    assert_eq!(outcome.sound_num, 0xaa);
    assert_eq!(outcome.sound_ctr, 0xbb);
}

#[test]
fn an_open_gate_without_targets_passes_through() {
    // The lit byte opens slot 0's gate; both target boards are empty, the
    // rules run and miss, and the frame diffs exactly (no burst ran).
    let scenario = ChainScenario {
        slots: slots_with(0, frag(3, 0x0a, 0x40)),
        paras: [Para::default(); PARA_SLOTS],
        fliers: [Flier::default(); FLIER_SLOTS],
        gun_timer: 0,
        lit_pixels: &[(0x0a, 0x41)],
        flier_pokes: &[],
        cold_flier_slots: &[],
        strict: true,
    };
    let outcome = diff_shrapnel_chain("open gate, no targets", &scenario);
    assert_eq!(outcome.slots[0].status, 3);
    assert_eq!(outcome.slots[0].x_column, 0x0a);
    assert_eq!(outcome.slots[0].y, 0x40);
    assert_eq!(outcome.slots[0].y_velocity, 2);
    assert_eq!(outcome.slots[0].old_status, 3);
    assert!(outcome.paras.iter().all(|p| *p == Para::default()));
    assert!(outcome.fliers.iter().all(|f| *f == Flier::default()));
    assert_eq!(outcome.score, 0);
    assert_eq!(outcome.sound_num, 0xaa);
    assert_eq!(outcome.sound_ctr, 0xbb);
}

#[test]
fn an_open_gate_with_a_para_in_the_window_retires_the_para_first() {
    // The chute para at (column $0A, row $40) clashes first (dx 0, dy 0 —
    // the sweep passes byte 0 masked to zero and hits byte 2 against mask
    // row 1): `$5504` strips the chute ($FF, type-1 burst, no score) and
    // the `$535B` exit skips the flier test — the armed flier stays.
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(1, 0x0a, 0x40);
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = flier(2, 0x40, 0x0a, 2);
    let scenario = ChainScenario {
        slots: slots_with(0, frag(3, 0x0a, 0x40)),
        paras,
        fliers,
        gun_timer: 0,
        lit_pixels: &[(0x0a, 0x41)],
        flier_pokes: &[(0, 8, 0x7f)],
        cold_flier_slots: &[],
        strict: false,
    };
    let outcome = diff_shrapnel_chain("para first", &scenario);
    assert_eq!(outcome.paras[0].status, 0xff);
    assert_eq!(outcome.paras[0].old_status, 1);
    assert_eq!(outcome.fliers[0].status, 2);
    // The hit does not retire the fragment — it takes the motion.
    assert_eq!(outcome.slots[0].status, 3);
    assert_eq!(outcome.slots[0].old_status, 3);
    assert_eq!(outcome.score, 0);
    assert_eq!(outcome.sound_num, 0xaa);
    assert_eq!(outcome.sound_ctr, 0xbb);
}

#[test]
fn the_para_body_row_kills_and_scores_two() {
    // The para five rows above the fragment (dy 5): the sweep walks to
    // para row 6 (body) and `$5514` kills the record — +2 score, type-0
    // burst, no sound.
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(1, 0x0a, 0x3b);
    let scenario = ChainScenario {
        slots: slots_with(0, frag(3, 0x0a, 0x40)),
        paras,
        fliers: [Flier::default(); FLIER_SLOTS],
        gun_timer: 0,
        lit_pixels: &[(0x0a, 0x41)],
        flier_pokes: &[],
        cold_flier_slots: &[],
        strict: false,
    };
    let outcome = diff_shrapnel_chain("body row", &scenario);
    assert_eq!(outcome.paras[0].status, 0);
    assert_eq!(outcome.paras[0].old_status, 1);
    assert_eq!(outcome.slots[0].status, 3);
    assert_eq!(outcome.score, 2);
    assert_eq!(outcome.sound_num, 0xaa);
    assert_eq!(outcome.sound_ctr, 0xbb);
}

#[test]
fn the_para_column_gate_miss_falls_through_to_the_flier() {
    // The para sits at column $14, ten columns from the fragment: the
    // `$54AB` dx gate misses and the `$5552` flier test runs — the poked
    // window byte 8 clashes with sub-image byte 4 (mask $3C), the flier
    // retires (+5, type-2 burst, no sound). The para stays far outside
    // the burst's scatter (columns $0A-$0C) so it cannot be re-hit.
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(1, 0x14, 0x40);
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = flier(2, 0x40, 0x0a, 2);
    let scenario = ChainScenario {
        slots: slots_with(0, frag(3, 0x0a, 0x40)),
        paras,
        fliers,
        gun_timer: 0,
        lit_pixels: &[(0x0a, 0x41)],
        flier_pokes: &[(0, 8, 0x7f)],
        cold_flier_slots: &[],
        strict: false,
    };
    let outcome = diff_shrapnel_chain("para gate to flier", &scenario);
    assert_eq!(outcome.paras[0].status, 1);
    assert_eq!(outcome.fliers[0].status, 0);
    assert_eq!(outcome.fliers[0].old_status, 2);
    assert_eq!(outcome.slots[0].status, 3);
    assert_eq!(outcome.score, 5);
    assert_eq!(outcome.sound_num, 0xaa);
    assert_eq!(outcome.sound_ctr, 0xbb);
}

#[test]
fn the_small_fragment_gate_skips_the_parity_rules() {
    // Status 2 opens the `$5460` gate (sub-image byte 2, mask $08) but the
    // `$5354` compare skips both rules: the armed para and flier stay and
    // the frame diffs exactly — no burst ran.
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(1, 0x0a, 0x40);
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = flier(2, 0x40, 0x0a, 2);
    let scenario = ChainScenario {
        slots: slots_with(0, frag(2, 0x0a, 0x40)),
        paras,
        fliers,
        gun_timer: 0,
        lit_pixels: &[(0x0a, 0x41)],
        flier_pokes: &[(0, 8, 0x7f)],
        cold_flier_slots: &[],
        strict: true,
    };
    let outcome = diff_shrapnel_chain("small fragment gate", &scenario);
    assert_eq!(outcome.paras[0].status, 1);
    assert_eq!(outcome.fliers[0].status, 2);
    assert_eq!(outcome.slots[0].status, 2);
    assert_eq!(outcome.slots[0].y_velocity, 2);
    assert_eq!(outcome.slots[0].old_status, 2);
    assert_eq!(outcome.score, 0);
    assert_eq!(outcome.sound_num, 0xaa);
    assert_eq!(outcome.sound_ctr, 0xbb);
}

#[test]
fn the_flier_scan_stops_at_the_first_hit_slot() {
    // Two armed fliers sit inside the same window: the `$5552` scan stops
    // at slot 0 (+5, type-2 burst) and slot 1 is never tested. Slot 1's
    // window is zeroed — a shield so a re-tested burst fragment cannot
    // retire it through the same window the fragment just used.
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = flier(2, 0x40, 0x0a, 2);
    fliers[1] = flier(4, 0x40, 0x0a, 4);
    let scenario = ChainScenario {
        slots: slots_with(0, frag(3, 0x0a, 0x40)),
        paras: [Para::default(); PARA_SLOTS],
        fliers,
        gun_timer: 0,
        lit_pixels: &[(0x0a, 0x41)],
        flier_pokes: &[(0, 8, 0x7f)],
        cold_flier_slots: &[1],
        strict: false,
    };
    let outcome = diff_shrapnel_chain("flier first slot", &scenario);
    assert_eq!(outcome.fliers[0].status, 0);
    assert_eq!(outcome.fliers[0].old_status, 2);
    assert_eq!(outcome.fliers[1].status, 4);
    assert_eq!(outcome.fliers[1].old_status, 4);
    assert_eq!(outcome.slots[0].status, 3);
    assert_eq!(outcome.score, 5);
    assert_eq!(outcome.sound_num, 0xaa);
    assert_eq!(outcome.sound_ctr, 0xbb);
}

#[test]
fn a_free_falling_para_below_is_not_hit_on_the_chute_rows() {
    // dy $FD — the fragment four rows below a para below it... actually a
    // para three rows BELOW the fragment (dy wraps to $FD). The free-fall
    // record's window is only [0, 9]: the unsigned compare skips it, the
    // empty flier board misses too, and the frame diffs exactly.
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(0xff, 0x0a, 0x43);
    let scenario = ChainScenario {
        slots: slots_with(0, frag(3, 0x0a, 0x40)),
        paras,
        fliers: [Flier::default(); FLIER_SLOTS],
        gun_timer: 0,
        lit_pixels: &[(0x0a, 0x41)],
        flier_pokes: &[],
        cold_flier_slots: &[],
        strict: true,
    };
    let outcome = diff_shrapnel_chain("free fall miss", &scenario);
    assert_eq!(outcome.paras[0].status, 0xff);
    assert_eq!(outcome.paras[0].old_status, 0xff);
    assert_eq!(outcome.slots[0].status, 3);
    assert_eq!(outcome.score, 0);
    assert_eq!(outcome.sound_num, 0xaa);
    assert_eq!(outcome.sound_ctr, 0xbb);

    // The contrast: the same geometry with a chute record (old_status $01,
    // bit 7 clear) — the extra [$FC, $FF] window resolves to fragment row
    // 3 against para row 0, and sub-image byte 6 ($98 & $1C) clashes: the
    // chute pops (+no score, type-1 burst).
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(1, 0x0a, 0x43);
    let scenario = ChainScenario {
        slots: slots_with(0, frag(3, 0x0a, 0x40)),
        paras,
        fliers: [Flier::default(); FLIER_SLOTS],
        gun_timer: 0,
        lit_pixels: &[(0x0a, 0x41)],
        flier_pokes: &[],
        cold_flier_slots: &[],
        strict: false,
    };
    let outcome = diff_shrapnel_chain("chute contrast", &scenario);
    assert_eq!(outcome.paras[0].status, 0xff);
    assert_eq!(outcome.paras[0].old_status, 1);
    assert_eq!(outcome.slots[0].status, 3);
    assert_eq!(outcome.score, 0);
    assert_eq!(outcome.sound_num, 0xaa);
    assert_eq!(outcome.sound_ctr, 0xbb);
}

#[test]
fn the_chain_sprite_constants_match_the_boot_ram() {
    // The scenarios rely on the default sprite bytes: the blank set, the
    // seven image-set pointers, the sub-image offsets, the three sub-images
    // the geometry depends on, and the flier table pair must be exactly
    // these constants (only the screen and the flier windows are poked).
    let m = SemanticMachine::new();
    let blank = u16::from(m.peek(SHRAP_ADDRS)) | (u16::from(m.peek(SHRAP_ADDRS + 1)) << 8);
    assert_eq!(blank, 0x5666, "shrapnel_addrs[0]");
    for i in 0..10usize {
        assert_eq!(m.peek(0x5666 + i as u16), 0, "blank set byte {i}");
    }
    let addrs = [0x56acu16, 0x56f2, 0x5738, 0x577e, 0x57c4, 0x580a];
    for (index, &ptr) in addrs.iter().enumerate() {
        let entry = (index as u16 + 1) * 2;
        let got = u16::from(m.peek(SHRAP_ADDRS + entry))
            | (u16::from(m.peek(SHRAP_ADDRS + entry + 1)) << 8);
        assert_eq!(got, ptr, "shrapnel_addrs[{}]", index + 1);
    }
    for k in 0..7u16 {
        assert_eq!(
            m.peek(SHRAP_OFFSETS + k),
            9 + 10 * k as u8,
            "shrapnel_offsets[{k}]"
        );
    }
    assert_eq!(
        resolve_frag_bitmap(&m, 3, 0),
        [0x80, 0x80, 0x88, 0x80, 0xbc, 0x80, 0x98, 0x80, 0x80, 0x80],
        "status 3 sub-image 0"
    );
    assert_eq!(
        resolve_frag_bitmap(&m, 2, 0),
        [0x80, 0x80, 0x88, 0x80, 0x8c, 0x80, 0x80, 0x80, 0x80, 0x80],
        "status 2 sub-image 0"
    );
    assert_eq!(
        resolve_frag_bitmap(&m, 4, 0),
        [0x88, 0x80, 0x88, 0x80, 0x9c, 0x80, 0x9c, 0x80, 0x80, 0x80],
        "status 4 sub-image 0"
    );
    let flier_ptrs = [(2u16, 0x642au16), (4, 0x6542), (6, 0x665a), (8, 0x6772)];
    for &(status, ptr) in &flier_ptrs {
        let got = u16::from(m.peek(FLIER_ADDRS + status))
            | (u16::from(m.peek(FLIER_ADDRS + 1 + status)) << 8);
        assert_eq!(got, ptr, "flier_addrs[{status}]");
    }
    for k in 0..7u16 {
        assert_eq!(
            m.peek(FLIER_BMP_OFF + k),
            40 * k as u8,
            "flier_bmp_off[{k}]"
        );
    }
}
