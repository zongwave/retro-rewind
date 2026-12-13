//! D4 differential: the `$5EAC` probe-hit chain at frame level against
//! `update_shells_with_collisions`.
//!
//! The motion slice diffs on zeroed boot RAM, where the `$5F70` screen
//! probe always misses (`domain_shell_tests`). This file opens the probe
//! leg: P13-style direct pokes light single HIRES pixels through the
//! machine's own `hires_addr`/`xc_to_byte`/`xc_to_pixel` tables, and
//! para/bomb/flier records are placed inside the parity windows, so the
//! full `UpdateShells` routine runs over eight slots to its sentinel.
//! The domain side receives the same records plus a caller-resolved
//! probe closure over the pre-run screen snapshot, and must predict the
//! whole frame: the retirement boundaries, the ordered parity tests, the
//! target status writes and the shell write-back skip.
//!
//! Hit tails stay machine-side witnesses, as in the routine-level parity
//! tests: the score add (`$5BB8`) and the sound pair (`$6CD5`/`$6CD6`)
//! are asserted per scenario; the shrapnel pool and the RNG the tails
//! consume are seeded to zero so bursts land cleanly. The screen erase
//! and draw stay outside the domain — one scenario asserts the final
//! HIRES board as a machine witness.
//!
//! Scenario geometry: the rising shell in slot 0 flies (0x10, 0x30) with
//! the stored vector dx=0 / dy=$0100 — step k ends at x_hi 16, y_hi
//! 0x30 - k, HIRES column 3 (`xc_to_byte[16]`), mask bit 4
//! (`xc_to_pixel[16]`). Target records use the same column unit as the
//! machine's subtractions work in: the para `x`, the bomb `old_x_hi`
//! and the flier `old_x_column` are HIRES byte columns.

use crate::SemanticMachine;
use sabotage_domain::{
    rules, update_shells_with_collisions, update_shells_with_screen, Bomb, Fixed8x8, Flier, Para,
    Shell, ShellCollisionWorld, FLIER_SLOTS, FLIER_SUB_IMAGE, PARA_SLOTS, SHELL_SLOTS,
};

const SENTINEL: u16 = 0x02ff;
const SHELL_BASE: u16 = 0x42f5;
const SHELL_STRIDE: u16 = 9;
const IS_STEERABLE: u16 = 0x60ad;
const GUN_ANGLE: u16 = 0x42ea;
const PARA_BASE: u16 = 0x436d;
const BOMB_BASE: u16 = 0x6b49;
const FLIER_BASE: u16 = 0x4345;
const SCORE_LO: u16 = 0x42eb;
const SCORE_HI: u16 = 0x42ec;
const RNG_HI: u16 = 0x42e4;
const RNG_LO: u16 = 0x42e5;
const SOUND_NUM: u16 = 0x6cd5;
const SOUND_CTR: u16 = 0x6cd6;
const SHRAP_STATUS: u16 = 0x5896;
const SHRAP_CURSOR: u16 = 0x52e5;
const HIRES_ROW_HI: u16 = 0x4d5e;
const HIRES_ROW_LO: u16 = 0x4e1e;
const XC_TO_BYTE: u16 = 0x4ede;
const XC_TO_PIXEL: u16 = 0x4ff6;
const FLIER_ADDRS: u16 = 0x641f;
const FLIER_BMP_OFF: u16 = 0x6418;
const SCREEN_BASE: u16 = 0x2000;
const SCREEN_LEN: u16 = 0x2000;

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

fn seed_shells(m: &mut SemanticMachine, slots: &[Shell; SHELL_SLOTS]) {
    for (slot, s) in slots.iter().enumerate() {
        let base = SHELL_BASE + slot as u16 * SHELL_STRIDE;
        for field in 0..SHELL_STRIDE {
            m.poke(base + field, 0);
        }
        let bytes = [
            s.active, s.x.hi, s.x.lo, s.y.hi, s.y.lo, s.dx.hi, s.dx.lo, s.dy.hi, s.dy.lo,
        ];
        for (field, &value) in bytes.iter().enumerate() {
            m.poke(base + field as u16, value);
        }
    }
}

fn read_shells(m: &SemanticMachine) -> [Shell; SHELL_SLOTS] {
    std::array::from_fn(|slot| {
        let base = SHELL_BASE + slot as u16 * SHELL_STRIDE;
        Shell {
            active: m.peek(base),
            x: Fixed8x8::new(m.peek(base + 1), m.peek(base + 2)),
            y: Fixed8x8::new(m.peek(base + 3), m.peek(base + 4)),
            dx: Fixed8x8::new(m.peek(base + 5), m.peek(base + 6)),
            dy: Fixed8x8::new(m.peek(base + 7), m.peek(base + 8)),
        }
    })
}

fn write_paras(m: &mut SemanticMachine, paras: &[Para; PARA_SLOTS]) {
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

fn read_paras(m: &SemanticMachine) -> [Para; PARA_SLOTS] {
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

/// The nine parallel arrays at `$6B49..$6B5A`: slot stride 1, field
/// stride 2.
fn write_bombs(m: &mut SemanticMachine, bombs: &[Bomb; sabotage_domain::BOMB_SLOTS]) {
    for slot in 0..sabotage_domain::BOMB_SLOTS as u16 {
        for field in 0..9u16 {
            m.poke(BOMB_BASE + field * 2 + slot, 0);
            m.poke(BOMB_BASE + field * 2 + slot + 1, 0);
        }
    }
    for (slot, bomb) in bombs.iter().enumerate() {
        let base = BOMB_BASE + slot as u16;
        m.poke(base, bomb.old_status);
        m.poke(base + 2, bomb.old_x_lo);
        m.poke(base + 4, bomb.old_x_hi);
        m.poke(base + 6, bomb.old_y);
        m.poke(base + 8, bomb.status);
        m.poke(base + 10, bomb.x_lo);
        m.poke(base + 12, bomb.x_hi);
        m.poke(base + 14, bomb.y);
        m.poke(base + 16, bomb.velocity_index);
    }
}

fn read_bombs(m: &SemanticMachine) -> [Bomb; sabotage_domain::BOMB_SLOTS] {
    std::array::from_fn(|slot| {
        let base = BOMB_BASE + slot as u16;
        Bomb {
            old_status: m.peek(base),
            old_x_lo: m.peek(base + 2),
            old_x_hi: m.peek(base + 4),
            old_y: m.peek(base + 6),
            status: m.peek(base + 8),
            x_lo: m.peek(base + 10),
            x_hi: m.peek(base + 12),
            y: m.peek(base + 14),
            velocity_index: m.peek(base + 16),
        }
    })
}

fn write_fliers(m: &mut SemanticMachine, fliers: &[Flier; FLIER_SLOTS]) {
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

fn read_fliers(m: &SemanticMachine) -> [Flier; FLIER_SLOTS] {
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

fn shell(active: u8, x: (u8, u8), y: (u8, u8), dx: (u8, u8), dy: (u8, u8)) -> Shell {
    Shell {
        active,
        x: Fixed8x8::new(x.0, x.1),
        y: Fixed8x8::new(y.0, y.1),
        dx: Fixed8x8::new(dx.0, dx.1),
        dy: Fixed8x8::new(dy.0, dy.1),
    }
}

fn slot0(sh: Shell) -> [Shell; SHELL_SLOTS] {
    let mut shells = [Shell::default(); SHELL_SLOTS];
    shells[0] = sh;
    shells
}

/// The rising shell: (0x10, 0x30), stored vector dx=0 / dy=$0100 — step
/// k ends at x_hi 16, y_hi 0x30 - k (column 3, mask bit 4).
fn rising_shell() -> Shell {
    shell(1, (0x10, 0x00), (0x30, 0x00), (0x00, 0x00), (0x01, 0x00))
}

fn para(old_status: u8, x: u8, old_y: u8) -> Para {
    Para {
        status: old_status,
        old_status,
        x,
        y: old_y,
        old_y,
    }
}

fn bomb(old_status: u8, old_x_lo: u8, old_x_hi: u8, old_y: u8) -> Bomb {
    Bomb {
        old_status,
        old_x_lo,
        old_x_hi,
        old_y,
        status: old_status,
        x_lo: old_x_lo,
        x_hi: old_x_hi,
        y: old_y,
        ..Bomb::default()
    }
}

fn flier(old_status: u8, old_y: u8, old_x_column: u8, status: u8) -> Flier {
    Flier {
        old_status,
        old_y,
        old_x_column,
        old_x_pixel: old_x_column % 7,
        status,
        ..Flier::default()
    }
}

/// The para/bomb/flier trio that all clash at step 4 (y $2c): the para
/// at column 3, old_y $2a (dy 2 — chute row), the bomb at column 3,
/// old_y $2b (dy 1 — sprite row 2 clashes with mask bit 4), the flier
/// at column 3 (xdiff 0), old_y $2a (dy 2 — window offset 8).
fn trio_at_step_four() -> (
    [Para; PARA_SLOTS],
    [Bomb; sabotage_domain::BOMB_SLOTS],
    [Flier; FLIER_SLOTS],
) {
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(1, 3, 0x2a);
    let mut bombs = [Bomb::default(); sabotage_domain::BOMB_SLOTS];
    bombs[0] = bomb(1, 0, 3, 0x2b);
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = flier(4, 0x2a, 3, 4);
    (paras, bombs, fliers)
}

/// One frame-level chain scenario: the eight shell records, the three
/// target families, the motion mode, the lit HIRES pixels and the flier
/// sprite-window pokes (the P13 clash trick, applied per active slot).
struct ChainScenario<'a> {
    shells: [Shell; SHELL_SLOTS],
    paras: [Para; PARA_SLOTS],
    bombs: [Bomb; sabotage_domain::BOMB_SLOTS],
    fliers: [Flier; FLIER_SLOTS],
    steerable: u8,
    gun_angle: u8,
    lit_pixels: &'a [(u8, u8)],
    flier_pokes: &'a [(usize, u16, u8)],
}

/// The machine-observable outcome of one full `$5EAC` run.
struct ChainOutcome {
    shells: [Shell; SHELL_SLOTS],
    paras: [Para; PARA_SLOTS],
    bombs: [Bomb; sabotage_domain::BOMB_SLOTS],
    fliers: [Flier; FLIER_SLOTS],
    score: u16,
    sound_num: u8,
    sound_ctr: u8,
    row_base: [u16; 192],
    screen_before: Vec<u8>,
    screen: Vec<u8>,
}

/// Seeds the machine, runs the full `UpdateShells` routine to its
/// sentinel, applies the domain composition with the same records and a
/// caller-resolved probe over the pre-run screen snapshot, and diffs the
/// four record boards. Returns the machine outcome for the scenario's
/// intent assertions.
fn diff_chain(name: &str, scenario: &ChainScenario) -> ChainOutcome {
    let mut m = SemanticMachine::new();
    seed_shells(&mut m, &scenario.shells);
    write_paras(&mut m, &scenario.paras);
    write_bombs(&mut m, &scenario.bombs);
    write_fliers(&mut m, &scenario.fliers);
    m.poke(IS_STEERABLE, scenario.steerable);
    m.poke(GUN_ANGLE, scenario.gun_angle);
    m.poke(SCORE_LO, 0);
    m.poke(SCORE_HI, 0);
    m.poke(RNG_HI, 0);
    m.poke(RNG_LO, 0);
    m.poke(SOUND_NUM, 0xaa);
    m.poke(SOUND_CTR, 0xbb);
    m.poke(SHRAP_CURSOR, 0);
    for slot in 0..14u16 {
        m.poke(SHRAP_STATUS + slot, 0);
    }

    // The P13-style direct pokes: light the designed pixels through the
    // machine's own row/column tables — the same constants the probe
    // reads at `$5F5D-$5F6D`.
    let mut row_base = [0u16; 192];
    for y in 0..192u16 {
        row_base[y as usize] =
            (u16::from(m.peek(HIRES_ROW_HI + y)) << 8) | u16::from(m.peek(HIRES_ROW_LO + y));
    }
    for &(x, y) in scenario.lit_pixels {
        let addr = row_base[y as usize] + u16::from(m.peek(XC_TO_BYTE + u16::from(x)));
        let mask = m.peek(XC_TO_PIXEL + u16::from(x));
        m.poke(addr, m.peek(addr) | mask);
    }

    // Flier sprite-window pokes: resolve each active slot's window from
    // the machine's flier_addrs × flier_bmp_off tables exactly as
    // `$68C2-$68D8` does, poke, then read the windows back for the
    // domain's caller-resolved bitmap input.
    let mut flier_windows = [[0u8; FLIER_SUB_IMAGE]; FLIER_SLOTS];
    for (slot, flier) in scenario.fliers.iter().enumerate() {
        if flier.old_status == 0 || flier.status == 0 {
            continue;
        }
        let status = u16::from(flier.old_status);
        let ptr = (u16::from(m.peek(FLIER_ADDRS + status))
            | (u16::from(m.peek(FLIER_ADDRS + 1 + status)) << 8))
            .wrapping_add(u16::from(
                m.peek(FLIER_BMP_OFF + u16::from(flier.old_x_pixel)),
            ));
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
    let mut xc_byte = [0u8; 256];
    let mut xc_pixel = [0u8; 256];
    for x in 0..256u16 {
        xc_byte[x as usize] = m.peek(XC_TO_BYTE + x);
        xc_pixel[x as usize] = m.peek(XC_TO_PIXEL + x);
    }

    run_routine(&mut m, 0x5eac);

    let mut expected = scenario.shells;
    let mut exp_paras = scenario.paras;
    let mut exp_bombs = scenario.bombs;
    let mut exp_fliers = scenario.fliers;
    update_shells_with_collisions(
        &mut expected,
        scenario.steerable,
        scenario.gun_angle,
        &mut ShellCollisionWorld {
            paras: &mut exp_paras,
            bombs: &mut exp_bombs,
            fliers: &mut exp_fliers,
            flier_bitmaps: &flier_windows,
        },
        |x: u8, y: u8| -> bool {
            let base = row_base[y as usize] + xc_byte[x as usize] as u16;
            (screen_before[(base - SCREEN_BASE) as usize] & xc_pixel[x as usize]) != 0
        },
    );

    // P72b: the same frame through the **page** entry. The closure above is
    // handed a pre-resolved answer; `update_shells_with_screen` is handed only
    // the page and has to work out the byte, the mask and the lit answer itself.
    // Requiring the same records out of both is what makes the page entry a
    // wiring proof and not just another caller: this function is the fixture
    // every case in this file runs through, so each of them now pins the page
    // entry against the real 6502 run above.
    let screen =
        sabotage_domain::Screen::from_page(&screen_before).expect("the machine's page is a page");
    let mut page_shells = scenario.shells;
    let (mut page_paras, mut page_bombs, mut page_fliers) =
        (scenario.paras, scenario.bombs, scenario.fliers);
    update_shells_with_screen(
        &mut page_shells,
        scenario.steerable,
        scenario.gun_angle,
        &mut ShellCollisionWorld {
            paras: &mut page_paras,
            bombs: &mut page_bombs,
            fliers: &mut page_fliers,
            flier_bitmaps: &flier_windows,
        },
        &screen,
    );
    assert_eq!(page_shells, expected, "{name}: page entry shell records");
    assert_eq!(page_paras, exp_paras, "{name}: page entry para records");
    assert_eq!(page_bombs, exp_bombs, "{name}: page entry bomb records");
    assert_eq!(page_fliers, exp_fliers, "{name}: page entry flier records");

    let outcome = ChainOutcome {
        shells: read_shells(&m),
        paras: read_paras(&m),
        bombs: read_bombs(&m),
        fliers: read_fliers(&m),
        score: (u16::from(m.peek(SCORE_HI)) << 8) | u16::from(m.peek(SCORE_LO)),
        sound_num: m.peek(SOUND_NUM),
        sound_ctr: m.peek(SOUND_CTR),
        row_base,
        screen_before,
        screen: (SCREEN_BASE..SCREEN_BASE + SCREEN_LEN)
            .map(|addr| m.peek(addr))
            .collect(),
    };
    assert_eq!(outcome.shells, expected, "{name}: shell records");
    assert_eq!(outcome.paras, exp_paras, "{name}: para records");
    assert_eq!(outcome.bombs, exp_bombs, "{name}: bomb records");
    assert_eq!(outcome.fliers, exp_fliers, "{name}: flier records");
    outcome
}

#[test]
fn a_dark_probe_walks_past_every_target() {
    // The screen stays dark: the parity leg never runs, even with all
    // three targets armed inside the windows, and the shell flies the
    // full budget.
    let (paras, bombs, fliers) = trio_at_step_four();
    let scenario = ChainScenario {
        shells: slot0(rising_shell()),
        paras,
        bombs,
        fliers,
        steerable: 0,
        gun_angle: 0,
        lit_pixels: &[],
        flier_pokes: &[(0, 8, 4)],
    };
    let outcome = diff_chain("dark probe", &scenario);
    assert_eq!(outcome.shells[0].active, 1);
    assert_eq!(outcome.shells[0].x, Fixed8x8::new(0x10, 0x00));
    assert_eq!(outcome.shells[0].y, Fixed8x8::new(0x24, 0x00));
    assert_eq!(outcome.paras, scenario.paras);
    assert_eq!(outcome.bombs, scenario.bombs);
    assert_eq!(outcome.fliers, scenario.fliers);
    assert_eq!(outcome.score, 0);
    assert_eq!(outcome.sound_num, 0xaa);
    assert_eq!(outcome.sound_ctr, 0xbb);
}

#[test]
fn a_lit_probe_with_all_three_targets_retires_the_para_first() {
    // Step 4 (y $2c): the para (dy 2, chute row), the bomb (dy 1) and
    // the flier (dy 2, xdiff 0) all clash; the routine order
    // paratrooper -> bomb -> flier retires the para, and the `$5F7D`
    // BCC skips the rest. The chute tail adds no score and plays sound 3.
    let (paras, bombs, fliers) = trio_at_step_four();
    let scenario = ChainScenario {
        shells: slot0(rising_shell()),
        paras,
        bombs,
        fliers,
        steerable: 0,
        gun_angle: 0,
        lit_pixels: &[(16, 0x2c)],
        flier_pokes: &[(0, 8, 4)],
    };
    let outcome = diff_chain("para first", &scenario);
    assert_eq!(outcome.shells[0].active, 0);
    assert_eq!(outcome.shells[0].x, Fixed8x8::new(0x10, 0x00));
    assert_eq!(outcome.shells[0].y, Fixed8x8::new(0x30, 0x00));
    assert_eq!(outcome.paras[0].status, 0xff);
    assert_eq!(outcome.paras[0].old_status, 1);
    assert_eq!(outcome.bombs[0].status, 1);
    assert_eq!(outcome.fliers[0].status, 4);
    assert_eq!(outcome.score, 0);
    assert_eq!(outcome.sound_num, 3);
    assert_eq!(outcome.sound_ctr, 0);
}

#[test]
fn the_para_column_gate_miss_falls_through_to_the_bomb() {
    // The para sits in column 5, the shell flies column 3: the `$6026`
    // column gate misses, the bomb (dy 1) clashes, and the `$5F82` BCC
    // skips the flier. The bomb tail plays sound 6 and adds 25.
    let (mut paras, bombs, fliers) = trio_at_step_four();
    paras[0].x = 5;
    let scenario = ChainScenario {
        shells: slot0(rising_shell()),
        paras,
        bombs,
        fliers,
        steerable: 0,
        gun_angle: 0,
        lit_pixels: &[(16, 0x2c)],
        flier_pokes: &[(0, 8, 4)],
    };
    let outcome = diff_chain("para gate to bomb", &scenario);
    assert_eq!(outcome.shells[0].active, 0);
    assert_eq!(outcome.shells[0].x, Fixed8x8::new(0x10, 0x00));
    assert_eq!(outcome.paras[0].status, 1);
    assert_eq!(outcome.bombs[0].status, 0);
    assert_eq!(outcome.fliers[0].status, 4);
    assert_eq!(outcome.score, 25);
    assert_eq!(outcome.sound_num, 6);
    assert_eq!(outcome.sound_ctr, 0);
}

#[test]
fn the_bomb_window_gate_miss_falls_through_to_the_flier() {
    // The bomb sits 12 rows below the shell at step 4 (dy 12 — outside
    // the 4-row window); the para board stays empty so the ordered leg
    // reaches the bomb, misses its gate, and the flier (dy 2, xdiff 0)
    // clashes. The flier tail plays sound 8 and adds 5.
    let mut bombs = [Bomb::default(); sabotage_domain::BOMB_SLOTS];
    bombs[0] = bomb(1, 0, 3, 0x20);
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = flier(4, 0x2a, 3, 4);
    let scenario = ChainScenario {
        shells: slot0(rising_shell()),
        paras: [Para::default(); PARA_SLOTS],
        bombs,
        fliers,
        steerable: 0,
        gun_angle: 0,
        lit_pixels: &[(16, 0x2c)],
        flier_pokes: &[(0, 8, 4)],
    };
    let outcome = diff_chain("bomb gate to flier", &scenario);
    assert_eq!(outcome.shells[0].active, 0);
    assert_eq!(outcome.shells[0].x, Fixed8x8::new(0x10, 0x00));
    assert_eq!(outcome.shells[0].y, Fixed8x8::new(0x30, 0x00));
    assert!(outcome.paras.iter().all(|p| *p == Para::default()));
    assert_eq!(outcome.bombs[0].status, 1);
    assert_eq!(outcome.fliers[0].status, 0);
    assert_eq!(outcome.score, 5);
    assert_eq!(outcome.sound_num, 8);
    assert_eq!(outcome.sound_ctr, 0);
}

#[test]
fn a_lit_probe_without_targets_passes_through() {
    // Two lit rows (steps 4 and 5), empty target boards: the parity leg
    // runs twice and misses; the shell writes back the final position.
    let scenario = ChainScenario {
        shells: slot0(rising_shell()),
        paras: [Para::default(); PARA_SLOTS],
        bombs: [Bomb::default(); sabotage_domain::BOMB_SLOTS],
        fliers: [Flier::default(); FLIER_SLOTS],
        steerable: 0,
        gun_angle: 0,
        lit_pixels: &[(16, 0x2c), (16, 0x28)],
        flier_pokes: &[],
    };
    let outcome = diff_chain("lit without targets", &scenario);
    assert_eq!(outcome.shells[0].active, 1);
    assert_eq!(outcome.shells[0].x, Fixed8x8::new(0x10, 0x00));
    assert_eq!(outcome.shells[0].y, Fixed8x8::new(0x24, 0x00));
    assert_eq!(outcome.score, 0);
    assert_eq!(outcome.sound_num, 0xaa);
    assert_eq!(outcome.sound_ctr, 0xbb);
}

#[test]
fn the_chute_row_strips_the_chute_and_the_body_row_kills() {
    // Chute row (dy 2): the `$6094` tail writes $FF — free fall, no
    // chute — with sound 3 and no score add.
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(1, 3, 0x2a);
    let scenario = ChainScenario {
        shells: slot0(rising_shell()),
        paras,
        bombs: [Bomb::default(); sabotage_domain::BOMB_SLOTS],
        fliers: [Flier::default(); FLIER_SLOTS],
        steerable: 0,
        gun_angle: 0,
        lit_pixels: &[(16, 0x2c)],
        flier_pokes: &[],
    };
    let outcome = diff_chain("chute row", &scenario);
    assert_eq!(outcome.shells[0].active, 0);
    assert_eq!(outcome.paras[0].status, 0xff);
    assert_eq!(outcome.sound_num, 3);
    assert_eq!(outcome.sound_ctr, 0);
    assert_eq!(outcome.score, 0);

    // Body row (dy 5, $3e & bit 4): the `$609B` tail kills the record
    // with sound 4 and the +2 score add.
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(1, 3, 0x27);
    let scenario = ChainScenario {
        shells: slot0(rising_shell()),
        paras,
        bombs: [Bomb::default(); sabotage_domain::BOMB_SLOTS],
        fliers: [Flier::default(); FLIER_SLOTS],
        steerable: 0,
        gun_angle: 0,
        lit_pixels: &[(16, 0x2c)],
        flier_pokes: &[],
    };
    let outcome = diff_chain("body row", &scenario);
    assert_eq!(outcome.shells[0].active, 0);
    assert_eq!(outcome.paras[0].status, 0);
    assert_eq!(outcome.sound_num, 4);
    assert_eq!(outcome.sound_ctr, 0);
    assert_eq!(outcome.score, 2);
}

#[test]
fn the_eight_step_budget_never_reaches_a_late_probe() {
    // Steered angle 28 flies straight up at $0100/step: eight steps end
    // at y $28, one row short of the lit pixel at $27 (step 9's row).
    // The para behind it stays untouched and the shell writes back.
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(1, 3, 0x25);
    let scenario = ChainScenario {
        shells: slot0(shell(
            1,
            (0x10, 0x00),
            (0x30, 0x00),
            (0x00, 0x00),
            (0x00, 0x00),
        )),
        paras,
        bombs: [Bomb::default(); sabotage_domain::BOMB_SLOTS],
        fliers: [Flier::default(); FLIER_SLOTS],
        steerable: 1,
        gun_angle: 28,
        lit_pixels: &[(16, 0x27)],
        flier_pokes: &[],
    };
    let outcome = diff_chain("steered budget", &scenario);
    assert_eq!(outcome.shells[0].active, 1);
    assert_eq!(outcome.shells[0].y, Fixed8x8::new(0x28, 0x00));
    assert_eq!(outcome.paras[0].status, 1);

    // The stored budget (12 steps) reaches row $27: the para (dy 2) is
    // stripped and the shell retires at step 9.
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(1, 3, 0x25);
    let scenario = ChainScenario {
        shells: slot0(rising_shell()),
        paras,
        bombs: [Bomb::default(); sabotage_domain::BOMB_SLOTS],
        fliers: [Flier::default(); FLIER_SLOTS],
        steerable: 0,
        gun_angle: 0,
        lit_pixels: &[(16, 0x27)],
        flier_pokes: &[],
    };
    let outcome = diff_chain("stored budget", &scenario);
    assert_eq!(outcome.shells[0].active, 0);
    assert_eq!(outcome.shells[0].x, Fixed8x8::new(0x10, 0x00));
    assert_eq!(outcome.shells[0].y, Fixed8x8::new(0x30, 0x00));
    assert_eq!(outcome.paras[0].status, 0xff);
    assert_eq!(outcome.sound_num, 3);
}

#[test]
fn the_hit_slot_draws_nothing_and_the_survivor_draws() {
    // Slot 0 rises and hits the para at step 2 (y $2e, dy 2); slot 7
    // flies column 5 from (0x20, 0x40) with a dark probe and survives.
    // The screen witness: only the survivor's final draw touches HIRES —
    // the retired slot erases its old pixel but never draws, and both
    // erases land on dark bytes.
    let mut shells = [Shell::default(); SHELL_SLOTS];
    shells[0] = rising_shell();
    shells[7] = shell(1, (0x20, 0x00), (0x40, 0x00), (0x00, 0x00), (0x01, 0x00));
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(1, 3, 0x2c);
    let scenario = ChainScenario {
        shells,
        paras,
        bombs: [Bomb::default(); sabotage_domain::BOMB_SLOTS],
        fliers: [Flier::default(); FLIER_SLOTS],
        steerable: 0,
        gun_angle: 0,
        lit_pixels: &[(16, 0x2e)],
        flier_pokes: &[],
    };
    let outcome = diff_chain("two shells", &scenario);
    assert_eq!(outcome.shells[0].active, 0);
    assert_eq!(outcome.shells[0].x, Fixed8x8::new(0x10, 0x00));
    assert_eq!(outcome.shells[0].y, Fixed8x8::new(0x30, 0x00));
    assert_eq!(outcome.shells[7].active, 1);
    assert_eq!(outcome.shells[7].x, Fixed8x8::new(0x20, 0x00));
    assert_eq!(outcome.shells[7].y, Fixed8x8::new(0x34, 0x00));
    assert_eq!(outcome.paras[0].status, 0xff);
    assert_eq!(outcome.sound_num, 3);
    let mut changed = Vec::new();
    for (i, (before, after)) in outcome
        .screen_before
        .iter()
        .zip(outcome.screen.iter())
        .enumerate()
    {
        if before != after {
            changed.push(i);
        }
    }
    // Exactly three screen flips: each active slot XOR-erases its start
    // pixel, and only the surviving slot draws its end pixel. The fixture
    // never paints pixels, so the old bytes are dark and an erase lights
    // the old pixel (0x00 ^ mask = mask).
    let erase0 = (outcome.row_base[0x30] + 3 - SCREEN_BASE) as usize;
    let erase7 = (outcome.row_base[0x40] + 5 - SCREEN_BASE) as usize;
    let draw7 = (outcome.row_base[0x34] + 5 - SCREEN_BASE) as usize;
    changed.sort_unstable();
    let mut expected = vec![erase0, erase7, draw7];
    expected.sort_unstable();
    assert_eq!(changed, expected, "screen bytes changed");
    assert_eq!(outcome.screen[erase0], outcome.screen_before[erase0] ^ 0x04);
    assert_eq!(outcome.screen[erase7], outcome.screen_before[erase7] ^ 0x10);
    assert_eq!(outcome.screen[draw7], outcome.screen_before[draw7] ^ 0x10);
    // The retired slot never draws: its hypothetical end pixel (12 steps
    // from row $30, column 3) stays dark.
    let nodef = (outcome.row_base[0x24] + 3 - SCREEN_BASE) as usize;
    assert_eq!(outcome.screen[nodef], outcome.screen_before[nodef]);
}

#[test]
fn the_flier_scan_stops_at_the_first_hit_slot() {
    // Two armed fliers clash at step 4 (both dy 2, xdiff 0): the `$688A`
    // scan stops at slot 0 — slot 1 keeps its status.
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = flier(4, 0x2a, 3, 4);
    fliers[1] = flier(4, 0x2a, 3, 4);
    let scenario = ChainScenario {
        shells: slot0(rising_shell()),
        paras: [Para::default(); PARA_SLOTS],
        bombs: [Bomb::default(); sabotage_domain::BOMB_SLOTS],
        fliers,
        steerable: 0,
        gun_angle: 0,
        lit_pixels: &[(16, 0x2c)],
        flier_pokes: &[(0, 8, 4), (1, 8, 4)],
    };
    let outcome = diff_chain("flier first slot", &scenario);
    assert_eq!(outcome.shells[0].active, 0);
    assert_eq!(outcome.fliers[0].status, 0);
    assert_eq!(outcome.fliers[1].status, 4);
    assert_eq!(outcome.score, 5);
    assert_eq!(outcome.sound_num, 8);
    assert_eq!(outcome.sound_ctr, 0);
}

#[test]
fn the_chain_sprite_constants_match_the_boot_ram() {
    // The chain scenarios rely on the default sprite bytes: the para
    // image, the bomb row offsets and the bomb images must be exactly
    // the constants the domain rules use (only the screen and the flier
    // windows are poked).
    let m = SemanticMachine::new();
    for (i, &byte) in rules::PARA_BODY_MASK.iter().enumerate() {
        assert_eq!(m.peek(0x60ae + i as u16), byte, "para_img[{i}]");
    }
    for (i, &off) in rules::BOMB_ROW_OFFSETS.iter().enumerate() {
        assert_eq!(m.peek(0x6bc7 + i as u16), off, "bomb_offsets[{i}]");
    }
    for (row, bits) in rules::BOMB_IMAGES.iter().enumerate() {
        for (col, &byte) in bits.iter().enumerate() {
            assert_eq!(
                m.peek(0x6bce + row as u16 * 8 + col as u16),
                byte,
                "bomb_images[{row}][{col}]"
            );
        }
    }
}
