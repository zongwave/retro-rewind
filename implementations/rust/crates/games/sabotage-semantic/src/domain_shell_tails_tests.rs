//! D4 differential: the `$5EAC` hit **tails** (P68) at frame level against
//! `update_shells_with_tails`.
//!
//! [`domain_shell_chain_tests`](crate::domain_shell_chain_tests) diffs the
//! shell frame with the tails kept as machine-side witnesses: score and sound
//! asserted per scenario, the shrapnel pool and the RNG zero-seeded so a
//! burst lands cleanly. This file removes those two concessions. The RNG, the
//! `$52E5` scan cursor, the score pair and the `$6CD5`/`$6CD6` sound pair
//! arrive non-zero, the pool starts with live fragments, and the domain side
//! must reproduce **everything the three tails write** — the fourteen-slot
//! pool, the RNG word, the cursor, the packed-BCD score pair, the sound pair —
//! plus the tail *sequence*, because the tails share all of that state.
//!
//! Why the sequence is a first-class witness rather than a nicety:
//! `IncreaseScore` (`$5BB8`) XORs its delta into `rng_lo` (`$5BBE`) *before*
//! the decimal add, and `AddShrapnel` reads its fragment count from the RNG it
//! is handed (`$5153`). So a tail that scored one step early would hand the
//! next burst a different RNG and place a different number of fragments. Each
//! scenario seeds `rng_lo` where that XOR flips the count nibble and asserts
//! it (`order_sensitivity`), so a wrong tail order cannot pass silently.
//!
//! The three tails run three different orders, none of them the shrapnel
//! family's (`$5504`/`$5612` write status and score *before* the burst):
//!
//! | tail | machine order |
//! |---|---|
//! | para chute (`$6059`, `dy < 4`) | `3/0` sound → burst kind 1 at `x`/`old_y`, `y_bias=$02` → `status <- $FF` → no score |
//! | para body (`$6059`, `dy >= 4`) | `4/0` sound → burst kind 0 (same geometry) → `status <- 0` → `+$19`-style `+2` |
//! | bomb (`$6010` → `$6B1D`) | `status <- 0` → burst kind 3 at the **live** `x_lo+$03`/`x_hi`/`y` → `6/0` sound → `+$19` |
//! | flier (`$68E6` → `$68F8`) | `status <- 0` → burst kind 2 at the **`old_*`** mirror with the velocity bytes as biases → `8/0` sound → `+5` |
//!
//! Out of both sides, as registered elsewhere: the shell pixel's XOR
//! erase/draw, and the `$5C12` score-digit redraws `IncreaseScore` performs
//! into the text pages — those belong to the screen-feed model
//! ([`domain_screenfeed_tests`](crate::domain_screenfeed_tests)), so the
//! probe closure here reads the pre-run snapshot, and every scenario asserts
//! the cells it probed were not rewritten mid-run.

use crate::SemanticMachine;
use sabotage_domain::{
    update_shells_with_tails, Bomb, Fixed8x8, Flier, Para, Shell, ShellCollisionWorld,
    ShellTailKind, ShellTailReport, Shrapnel, BOMB_SLOTS, FLIER_SLOTS, FLIER_SUB_IMAGE, PARA_SLOTS,
    SHELL_SLOTS, SHRAPNEL_SLOTS,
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
/// `$42E5:$42E4` — high byte in the high half, the same encoding the domain
/// uses for its RNG word.
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
const SOUND_NUM: u16 = 0x6cd5;
const SOUND_CTR: u16 = 0x6cd6;
const SHRAP_CURSOR: u16 = 0x52e5;
/// The twelve parallel `$5850` arrays, stride `$0E` between slots.
const SHR_ARRAYS: [u16; 12] = [
    0x5850, 0x585e, 0x586c, 0x587a, 0x5888, 0x5896, 0x58a4, 0x58b2, 0x58c0, 0x58ce, 0x58dc, 0x58ea,
];
const HIRES_ROW_HI: u16 = 0x4d5e;
const HIRES_ROW_LO: u16 = 0x4e1e;
const XC_TO_BYTE: u16 = 0x4ede;
const XC_TO_PIXEL: u16 = 0x4ff6;
const FLIER_ADDRS: u16 = 0x641f;
const FLIER_BMP_OFF: u16 = 0x6418;
const SCREEN_BASE: u16 = 0x2000;
const SCREEN_LEN: u16 = 0x2000;

/// The seeded frame state every scenario shares: non-zero RNG, cursor, score
/// and pool, plus the `0xAA`/`0xBB` sound sentinel a quiet frame must not
/// disturb.
const RNG_SEED: u16 = 0x1234;
const CURSOR_SEED: u8 = 0x09;
const SCORE_SEED: u16 = 0x0099;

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
        assert!(steps < 2_000_000, "routine ${entry:04X} stuck");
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

fn write_bombs(m: &mut SemanticMachine, bombs: &[Bomb; BOMB_SLOTS]) {
    for slot in 0..BOMB_SLOTS as u16 {
        for field in 0..18u16 {
            m.poke(BOMB_BASE + field, 0);
        }
        let _ = slot;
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

fn read_bombs(m: &SemanticMachine) -> [Bomb; BOMB_SLOTS] {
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

/// Write the twelve `$5850` arrays. `old_*` fields come from the same record,
/// so a tail that wrongly touched a mirror is visible.
fn write_pool(m: &mut SemanticMachine, pool: &[Shrapnel; SHRAPNEL_SLOTS]) {
    for &array in &SHR_ARRAYS {
        for slot in 0..SHRAPNEL_SLOTS as u16 {
            m.poke(array + slot, 0);
        }
    }
    for (slot, frag) in pool.iter().enumerate() {
        let fields = [
            frag.x_pixel_x8,
            frag.x_column,
            frag.x_velocity,
            frag.y,
            frag.y_velocity,
            frag.status,
            frag.color,
            frag.old_x_pixel_x8,
            frag.old_x_column,
            frag.old_y,
            frag.old_status,
            frag.old_color,
        ];
        for (array, value) in SHR_ARRAYS.iter().zip(fields) {
            m.poke(array + slot as u16, value);
        }
    }
}

fn read_pool(m: &SemanticMachine) -> [Shrapnel; SHRAPNEL_SLOTS] {
    std::array::from_fn(|slot| Shrapnel {
        x_pixel_x8: m.peek(SHR_ARRAYS[0] + slot as u16),
        x_column: m.peek(SHR_ARRAYS[1] + slot as u16),
        x_velocity: m.peek(SHR_ARRAYS[2] + slot as u16),
        y: m.peek(SHR_ARRAYS[3] + slot as u16),
        y_velocity: m.peek(SHR_ARRAYS[4] + slot as u16),
        status: m.peek(SHR_ARRAYS[5] + slot as u16),
        color: m.peek(SHR_ARRAYS[6] + slot as u16),
        old_x_pixel_x8: m.peek(SHR_ARRAYS[7] + slot as u16),
        old_x_column: m.peek(SHR_ARRAYS[8] + slot as u16),
        old_y: m.peek(SHR_ARRAYS[9] + slot as u16),
        old_status: m.peek(SHR_ARRAYS[10] + slot as u16),
        old_color: m.peek(SHR_ARRAYS[11] + slot as u16),
    })
}

/// A pool with `armed` live large fragments (`status >= 3`, so `AddShrapnel`'s
/// 15-probe scan has to walk past them — and can overwrite one).
fn armed_pool(armed: usize) -> [Shrapnel; SHRAPNEL_SLOTS] {
    let mut pool = [Shrapnel::default(); SHRAPNEL_SLOTS];
    for frag in pool.iter_mut().take(armed.min(SHRAPNEL_SLOTS)) {
        *frag = Shrapnel {
            x_pixel_x8: 0x40,
            x_column: 0x04,
            x_velocity: 0x03,
            y: 0x40,
            y_velocity: 0x05,
            status: 4,
            color: 0x02,
            // Mirrors deliberately non-zero: the tails must leave them alone.
            old_x_pixel_x8: 0x30,
            old_x_column: 0x03,
            old_y: 0x38,
            old_status: 4,
            old_color: 0x01,
        };
    }
    pool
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

/// One live shell in slot 0, the rest of the eight records idle.
fn one_shell(sh: Shell) -> [Shell; SHELL_SLOTS] {
    let mut shells = [Shell::default(); SHELL_SLOTS];
    shells[0] = sh;
    shells
}

fn two_shells(first: Shell, second: Shell) -> [Shell; SHELL_SLOTS] {
    let mut shells = [Shell::default(); SHELL_SLOTS];
    shells[0] = first;
    shells[1] = second;
    shells
}

/// The rising shell of `domain_shell_chain_tests`: (0x10, 0x30), dy = $0100 —
/// step k ends at x_hi 16, y_hi `0x30 - k` (column 3, mask bit 4).
fn rising_shell() -> Shell {
    shell(1, (0x10, 0x00), (0x30, 0x00), (0x00, 0x00), (0x01, 0x00))
}

/// A second rising shell one third across the field: x_hi 64 for every step,
/// so its probe cell is `xc_to_byte[64]`/`xc_to_pixel[64]` (column 10, bit
/// `$02`) and it cannot clash with a record parked at column 3.
fn rising_shell_two() -> Shell {
    shell(1, (0x40, 0x00), (0x30, 0x00), (0x00, 0x00), (0x01, 0x00))
}

fn para(status: u8, x: u8, old_y: u8) -> Para {
    Para {
        status,
        old_status: status,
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
        old_x_pixel: (old_x_column % 7),
        status,
        ..Flier::default()
    }
}

struct TailsScenario<'a> {
    shells: [Shell; SHELL_SLOTS],
    paras: [Para; PARA_SLOTS],
    bombs: [Bomb; BOMB_SLOTS],
    fliers: [Flier; FLIER_SLOTS],
    steerable: u8,
    gun_angle: u8,
    lit_pixels: &'a [(u8, u8)],
    /// `(flier slot, byte offset inside its resolved window, value)`.
    flier_pokes: &'a [(usize, u16, u8)],
    /// How many pool slots start out holding a live large fragment.
    armed: usize,
    /// Score pair seed (packed BCD, `hi:lo`) — a non-zero seed makes the BCD
    /// carry through `+$19` observable.
    score: u16,
    cursor: u8,
}

impl<'a> TailsScenario<'a> {
    fn new(shells: [Shell; SHELL_SLOTS]) -> Self {
        Self {
            shells,
            paras: [Para::default(); PARA_SLOTS],
            bombs: [Bomb::default(); BOMB_SLOTS],
            fliers: [Flier::default(); FLIER_SLOTS],
            steerable: 0,
            gun_angle: 0,
            lit_pixels: &[],
            flier_pokes: &[],
            armed: 0,
            score: SCORE_SEED,
            cursor: CURSOR_SEED,
        }
    }
}

/// Everything one `$5EAC` frame wrote that the tails reach.
struct TailsOutcome {
    shells: [Shell; SHELL_SLOTS],
    paras: [Para; PARA_SLOTS],
    bombs: [Bomb; BOMB_SLOTS],
    fliers: [Flier; FLIER_SLOTS],
    pool: [Shrapnel; SHRAPNEL_SLOTS],
    rng: u16,
    cursor: u8,
    score: u16,
    sound: [u8; 2],
    report: ShellTailReport,
    /// Pool slots the **machine** changed, counted from the spawn fields only.
    machine_frags: u16,
    /// ... of which held a live fragment beforehand.
    machine_frags_overwritten: u16,
    probes: usize,
}

fn tails_of(report: &ShellTailReport) -> Vec<(u8, ShellTailKind, u8)> {
    report.events[..report.event_count]
        .iter()
        .map(|event| {
            let event = event.expect("event_count past an empty slot");
            (event.shell_slot, event.kind, event.target_slot)
        })
        .collect()
}

/// Assert the scenario is order-sensitive: seeding `rng_lo` so that a tail's
/// score XOR flips the `$5153` count nibble means a tail that scored on the
/// wrong side of its burst would place a different number of fragments, and
/// the pool diff below would go red.
fn order_sensitivity(delta: u8) {
    let lo = RNG_SEED as u8;
    assert_ne!(
        lo & 3,
        lo ^ delta & 3,
        "this RNG seed cannot see the score/burst order"
    );
}

/// Seed the machine, run one real `UpdateShells` frame, run the domain frame
/// with [`ShellTails`], and diff every byte the tails can reach.
fn diff_tails(name: &str, scenario: &TailsScenario) -> TailsOutcome {
    let mut m = SemanticMachine::new();
    let pool_seed = armed_pool(scenario.armed);
    seed_shells(&mut m, &scenario.shells);
    write_paras(&mut m, &scenario.paras);
    write_bombs(&mut m, &scenario.bombs);
    write_fliers(&mut m, &scenario.fliers);
    write_pool(&mut m, &pool_seed);
    m.poke(IS_STEERABLE, scenario.steerable);
    m.poke(GUN_ANGLE, scenario.gun_angle);
    m.poke(SCORE_LO, scenario.score as u8);
    m.poke(SCORE_HI, (scenario.score >> 8) as u8);
    m.poke(RNG_LO, RNG_SEED as u8);
    m.poke(RNG_HI, (RNG_SEED >> 8) as u8);
    m.poke(SOUND_NUM, 0xaa);
    m.poke(SOUND_CTR, 0xbb);
    m.poke(SHRAP_CURSOR, scenario.cursor);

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

    let mut flier_windows = [[0u8; FLIER_SUB_IMAGE]; FLIER_SLOTS];
    for (slot, record) in scenario.fliers.iter().enumerate() {
        if record.old_status == 0 || record.status == 0 {
            continue;
        }
        let status = u16::from(record.old_status);
        let ptr = (u16::from(m.peek(FLIER_ADDRS + status))
            | (u16::from(m.peek(FLIER_ADDRS + 1 + status)) << 8))
            .wrapping_add(u16::from(
                m.peek(FLIER_BMP_OFF + u16::from(record.old_x_pixel)),
            ));
        for &(poke_slot, offset, value) in scenario.flier_pokes {
            if poke_slot == slot {
                m.poke(ptr.wrapping_add(offset), value);
            }
        }
        for (index, byte) in flier_windows[slot].iter_mut().enumerate() {
            *byte = m.peek(ptr.wrapping_add(index as u16));
        }
    }

    let screen_before: Vec<u8> = (SCREEN_BASE..SCREEN_BASE + SCREEN_LEN)
        .map(|addr| m.peek(addr))
        .collect();
    let pool_before = read_pool(&m);
    let mut xc_byte = [0u8; 256];
    let mut xc_pixel = [0u8; 256];
    for x in 0..256u16 {
        xc_byte[x as usize] = m.peek(XC_TO_BYTE + x);
        xc_pixel[x as usize] = m.peek(XC_TO_PIXEL + x);
    }

    run_routine(&mut m, 0x5eac);

    let outcome_shells = read_shells(&m);
    let outcome_paras = read_paras(&m);
    let outcome_bombs = read_bombs(&m);
    let outcome_fliers = read_fliers(&m);
    let outcome_pool = read_pool(&m);
    let outcome_rng = (u16::from(m.peek(RNG_HI)) << 8) | u16::from(m.peek(RNG_LO));
    let outcome_cursor = m.peek(SHRAP_CURSOR);
    let outcome_score = (u16::from(m.peek(SCORE_HI)) << 8) | u16::from(m.peek(SCORE_LO));
    let outcome_sound = [m.peek(SOUND_NUM), m.peek(SOUND_CTR)];
    let screen_after: Vec<u8> = (SCREEN_BASE..SCREEN_BASE + SCREEN_LEN)
        .map(|addr| m.peek(addr))
        .collect();

    // Machine-side witness for the report counters: which pool slots moved,
    // counted on the seven fields AddShrapnel owns (mirrors excluded), and
    // which of them were live beforehand.
    let mut machine_frags = 0u16;
    let mut machine_overwritten = 0u16;
    for slot in 0..SHRAPNEL_SLOTS {
        let before = &pool_before[slot];
        let after = &outcome_pool[slot];
        let moved = before.x_pixel_x8 != after.x_pixel_x8
            || before.x_column != after.x_column
            || before.x_velocity != after.x_velocity
            || before.y != after.y
            || before.y_velocity != after.y_velocity
            || before.status != after.status
            || before.color != after.color;
        if moved {
            machine_frags += 1;
            if before.status != 0 {
                machine_overwritten += 1;
            }
        }
        assert_eq!(
            (
                before.old_x_pixel_x8,
                before.old_x_column,
                before.old_y,
                before.old_status,
                before.old_color
            ),
            (
                after.old_x_pixel_x8,
                after.old_x_column,
                after.old_y,
                after.old_status,
                after.old_color
            ),
            "{name}: slot {slot} old_* mirrors moved (machine side)"
        );
    }

    // The domain side: same records, same board, caller-resolved probe over
    // the pre-run snapshot.
    let mut shells = scenario.shells;
    let mut paras = scenario.paras;
    let mut bombs = scenario.bombs;
    let mut fliers = scenario.fliers;
    let mut pool = pool_seed;
    let mut rng = RNG_SEED;
    let mut score = sabotage_domain::Bcd16::new(scenario.score as u8, (scenario.score >> 8) as u8);
    let mut sound = [0xaa, 0xbb];
    let mut cursor = scenario.cursor;
    // Cells the frame paints itself, derived through the machine's own
    // row/column tables: the erase at each active shell's entry pixel and the
    // draw at each surviving shell's exit pixel.
    let paint_cell =
        |x_hi: u8, y_hi: u8| -> u16 { row_base[y_hi as usize] + u16::from(xc_byte[x_hi as usize]) };
    let erase_cells: Vec<u16> = scenario
        .shells
        .iter()
        .filter(|shell| shell.is_active())
        .map(|shell| paint_cell(shell.x.hi, shell.y.hi))
        .collect();
    let draw_cells: Vec<u16> = outcome_shells
        .iter()
        .filter(|shell| shell.is_active())
        .map(|shell| paint_cell(shell.x.hi, shell.y.hi))
        .collect();
    let mut probed: Vec<u16> = Vec::new();
    {
        let mut tails = sabotage_domain::ShellTails {
            shrapnel: &mut pool,
            rng: &mut rng,
            score: &mut score,
            sound: &mut sound,
            shrapnel_cursor: &mut cursor,
            report: ShellTailReport::default(),
        };
        update_shells_with_tails(
            &mut shells,
            scenario.steerable,
            scenario.gun_angle,
            &mut ShellCollisionWorld {
                paras: &mut paras,
                bombs: &mut bombs,
                fliers: &mut fliers,
                flier_bitmaps: &flier_windows,
            },
            &mut tails,
            |x: u8, y: u8| -> bool {
                let base = row_base[y as usize] + xc_byte[x as usize] as u16;
                probed.push(base);
                (screen_before[(base - SCREEN_BASE) as usize] & xc_pixel[x as usize]) != 0
            },
        );
        // Copy the report out so the tails' borrows on pool/rng/score/sound/
        // cursor end before the assertions read those locals.
        let report = tails.report;
        // The pre-run snapshot is only the right input if nothing rewrote a
        // probed cell *before* it was read. The frame does paint the screen
        // itself, but on both sides of the probe loop in program order: the
        // entry-pixel erase ($5ECA) runs before the loop and the exit-pixel
        // draw ($5F9B) after it, while IncreaseScore's $5C12 digits go to the
        // text pages. So (a) no probe may sit on an erase cell, otherwise the
        // snapshot is stale from the start, and (b) a probed cell may only
        // differ afterwards if it is that shell's own draw cell, which by
        // construction lands after its last probe. Anything else (a score
        // digit in the path, a sprite redraw) goes red here.
        for &addr in &erase_cells {
            assert!(
                !probed.contains(&addr),
                "{name}: the routine erased ${addr:04X} before probing it, so the
                 pre-run snapshot is not the routine's input"
            );
        }
        for &addr in &probed {
            if screen_before[(addr - SCREEN_BASE) as usize]
                != screen_after[(addr - SCREEN_BASE) as usize]
            {
                assert!(
                    draw_cells.contains(&addr),
                    "{name}: the probed cell ${addr:04X} was rewritten mid-frame,
                     not by the shell's own exit draw"
                );
            }
        }

        assert_eq!(shells, outcome_shells, "{name}: shell records");
        assert_eq!(paras, outcome_paras, "{name}: para records");
        assert_eq!(bombs, outcome_bombs, "{name}: bomb records");
        assert_eq!(fliers, outcome_fliers, "{name}: flier records");
        assert_eq!(
            pool, outcome_pool,
            "{name}: shrapnel pool (all twelve arrays)"
        );
        assert_eq!(rng, outcome_rng, "{name}: RNG word $42E5:$42E4");
        assert_eq!(cursor, outcome_cursor, "{name}: $52E5 scan cursor");
        assert_eq!(
            (score.lo, score.hi),
            (outcome_score as u8, (outcome_score >> 8) as u8),
            "{name}: packed-BCD score pair $42EB/$42EC"
        );
        assert_eq!(sound, outcome_sound, "{name}: sound pair $6CD5/$6CD6");
        // Always reconcilable against the board: how many slots moved.
        assert_eq!(
            report.frags_distinct(),
            machine_frags,
            "{name}: report.frags_distinct vs the machine's own pool diff"
        );
        if report.hit_tails <= 1 {
            // One burst claims a slot at most once, so the write count and the
            // overwrite count are visible in an entry-vs-exit diff too.
            assert_eq!(
                report.frags, machine_frags,
                "{name}: a single burst's write count vs the pool diff"
            );
            assert_eq!(
                report.frags_overwritten, machine_overwritten,
                "{name}: report.frags_overwritten vs the machine's own pool diff"
            );
        } else {
            assert!(
                report.frags >= machine_frags,
                "{name}: write counts cannot be below distinct slots"
            );
        }
        TailsOutcome {
            shells: outcome_shells,
            paras: outcome_paras,
            bombs: outcome_bombs,
            fliers: outcome_fliers,
            pool: outcome_pool,
            rng: outcome_rng,
            cursor: outcome_cursor,
            score: outcome_score,
            sound: outcome_sound,
            report,
            machine_frags,
            machine_frags_overwritten: machine_overwritten,
            probes: probed.len(),
        }
    }
}

#[test]
fn the_chute_tail_strips_the_chute_burns_rng_and_scores_nothing() {
    // Step 4 (y $2c): para at column 3, old_y $2a -> dy 2, a chute row. The
    // bomb and flier sit in their windows too and must not be tested.
    let mut scenario = TailsScenario::new(one_shell(rising_shell()));
    scenario.paras[0] = para(1, 3, 0x2a);
    scenario.bombs[0] = bomb(1, 0, 3, 0x2b);
    scenario.fliers[0] = flier(4, 0x2a, 3, 4);
    scenario.lit_pixels = &[(16, 0x2c)];
    scenario.flier_pokes = &[(0, 8, 4)];
    scenario.armed = 3;
    let outcome = diff_tails("chute tail", &scenario);

    assert_eq!(outcome.sound, [3, 0], "chute tail plays 3/0");
    assert_eq!(outcome.score, SCORE_SEED, "the chute strip scores nothing");
    assert_eq!(
        outcome.paras[0].status, 0xff,
        "the chute is stripped, the para survives as free fall"
    );
    assert_eq!(outcome.bombs, scenario.bombs, "the bomb is never tested");
    assert_eq!(outcome.fliers, scenario.fliers, "the flier is never tested");
    assert_eq!(outcome.shells[0].active, 0, "the shell retires");
    assert_eq!(
        tails_of(&outcome.report),
        vec![(0, ShellTailKind::ParaChute, 0)],
        "one tail, on shell 0, para slot 0"
    );
    assert_eq!(outcome.report.para_chute, 1);
    assert!(outcome.report.frag_attempts > 0);
    assert!(outcome.report.frags > 0, "a type-1 burst places fragments");
    // The attempt count is *not* recoverable from the RNG excess: the $5164
    // carry chain makes each step $CF7B or $CF7C depending on the previous
    // fragment, so the excess is not a multiple of one constant. The
    // schedule's machine witness is the RNG-word and pool equalities inside
    // diff_tails -- a wrong count shifts both.
    assert!(
        outcome.report.frag_attempts >= outcome.report.frags,
        "scheduled steps can never be below landed fragments"
    );
    assert!(outcome.probes > 0, "the probe gate must have opened");
}

#[test]
fn the_body_tail_scores_after_its_burst() {
    // Same column, old_y $26: dy 6 is a body row -> kind 0, sound 4/0, +2,
    // and status written unconditionally (the para here is already 1).
    order_sensitivity(2);
    let mut scenario = TailsScenario::new(one_shell(rising_shell()));
    scenario.paras[0] = para(1, 3, 0x26);
    scenario.lit_pixels = &[(16, 0x2c)];
    let outcome = diff_tails("body tail", &scenario);

    assert_eq!(outcome.sound, [4, 0]);
    assert_eq!(
        outcome.score, 0x0101,
        "$0099 + $02 in packed BCD carries to $0101"
    );
    assert_eq!(outcome.paras[0].status, 0);
    assert_eq!(
        tails_of(&outcome.report),
        vec![(0, ShellTailKind::ParaBody, 0)]
    );
    assert_eq!(outcome.report.para_body, 1);
    assert_eq!(outcome.report.para_chute, 0);
}

#[test]
fn the_bomb_tail_bursts_at_the_live_position_and_adds_19_bcd() {
    // The para's column gate misses (column 5), so the bomb is tested: dy 1,
    // dcol 0, sprite row clash. The tail's burst takes the **live** x_lo+3 /
    // x_hi / y, which this fixture deliberately points somewhere else than
    // the old_* mirror the hit test used.
    order_sensitivity(0x19);
    let mut scenario = TailsScenario::new(one_shell(rising_shell()));
    scenario.paras[0] = para(1, 5, 0x2a);
    scenario.bombs[0] = Bomb {
        old_status: 1,
        old_x_lo: 0,
        old_x_hi: 3,
        old_y: 0x2b,
        status: 1,
        x_lo: 0xf9,
        x_hi: 0x05,
        y: 0x33,
        velocity_index: 0,
    };
    scenario.lit_pixels = &[(16, 0x2c)];
    scenario.armed = 2;
    let outcome = diff_tails("bomb tail", &scenario);

    assert_eq!(outcome.sound, [6, 0]);
    assert_eq!(
        outcome.score, 0x0118,
        "$0099 + $19 in packed BCD is $0118, not a binary add"
    );
    assert_eq!(outcome.bombs[0].status, 0);
    assert_eq!(
        outcome.bombs[0].old_status, 1,
        "the mirror stays, so the slot is testable again next frame"
    );
    assert_eq!(tails_of(&outcome.report), vec![(0, ShellTailKind::Bomb, 0)]);
    assert_eq!(outcome.report.bomb, 1);
    // The burst rode the live coordinates: a kind-3 burst starting at column
    // $05 is a different board than one starting at the mirror's $03, and the
    // pool equality inside diff_tails is the witness.
    assert_eq!(outcome.report.frags, outcome.machine_frags);
    assert!(outcome.report.frags > 0);
}

#[test]
fn the_flier_tail_uses_the_old_mirror_and_its_velocities_as_biases() {
    // x_hi 64 (column 10, bit $02): the para gate misses, the bomb gate
    // misses, the flier window byte at dy*4+dcol = 8 carries the shot bit.
    // The flier carries live velocity bytes, which the burst takes raw.
    order_sensitivity(5);
    let mut scenario = TailsScenario::new(one_shell(rising_shell_two()));
    scenario.fliers[0] = Flier {
        x_velocity: 0x18,
        y_velocity: 0xe8,
        ..flier(4, 0x2a, 10, 4)
    };
    scenario.lit_pixels = &[(64, 0x2c)];
    scenario.flier_pokes = &[(0, 8, 0x02)];
    scenario.armed = 5;
    let outcome = diff_tails("flier tail", &scenario);

    assert_eq!(outcome.sound, [8, 0]);
    assert_eq!(outcome.score, 0x0104, "$0099 + $05 = $0104 BCD");
    assert_eq!(outcome.fliers[0].status, 0);
    assert_eq!(outcome.fliers[0].old_status, 4, "the mirror stays");
    assert_eq!(
        tails_of(&outcome.report),
        vec![(0, ShellTailKind::Flier, 0)]
    );
    assert_eq!(outcome.report.flier, 1);
    // With free slots left the 15-probe scan never gives up, so nothing is
    // overwritten -- and the machine agrees (diff_tails reconciles the tally).
    // Forcing an overwrite is the crowded-pool scenario's job.
    assert_eq!(outcome.report.frags_overwritten, 0);
}

#[test]
fn two_shells_in_one_frame_chain_the_rng_and_the_last_sound_wins() {
    // Shell 0 kills the para's body (+2 after its burst), shell 1 kills the
    // flier (+5 after its burst). The second burst therefore sees the RNG the
    // first tail's score already XORed, the score pair accumulates both, and
    // the sound pair ends on the *later* tail's 8/0.
    order_sensitivity(2);
    let mut scenario = TailsScenario::new(two_shells(rising_shell(), rising_shell_two()));
    scenario.paras[0] = para(1, 3, 0x26);
    scenario.fliers[1] = Flier {
        x_velocity: 0x08,
        y_velocity: 0x10,
        ..flier(4, 0x2a, 10, 4)
    };
    scenario.lit_pixels = &[(16, 0x2c), (64, 0x2c)];
    scenario.flier_pokes = &[(1, 8, 0x02)];
    scenario.armed = 4;
    let outcome = diff_tails("two tails", &scenario);

    assert_eq!(
        tails_of(&outcome.report),
        vec![
            (0, ShellTailKind::ParaBody, 0),
            (1, ShellTailKind::Flier, 1)
        ],
        "shell slots ascend, one tail each"
    );
    assert_eq!(outcome.report.hit_tails, 2);
    assert_eq!(
        outcome.sound,
        [8, 0],
        "the later tail overwrites the sound pair"
    );
    assert_eq!(outcome.score, 0x0106, "$0099 + $02 + $05 in BCD");
    assert_eq!(outcome.shells[0].active, 0);
    assert_eq!(outcome.shells[1].active, 0);
    assert_eq!(outcome.paras[0].status, 0);
    assert_eq!(outcome.fliers[1].status, 0);
}

#[test]
fn a_frame_without_a_tail_moves_nothing_the_tails_own() {
    // The dark-probe control: with the same live pool, the same non-zero RNG,
    // cursor, score and sound sentinel, no tail means none of them moves —
    // the negative witness for every positive assertion above.
    let mut scenario = TailsScenario::new(one_shell(rising_shell()));
    scenario.paras[0] = para(1, 3, 0x2a);
    scenario.bombs[0] = bomb(1, 0, 3, 0x2b);
    scenario.fliers[0] = flier(4, 0x2a, 3, 4);
    scenario.armed = 6;
    let outcome = diff_tails("quiet frame", &scenario);

    assert_eq!(outcome.sound, [0xaa, 0xbb]);
    assert_eq!(outcome.score, SCORE_SEED);
    assert_eq!(
        outcome.rng, RNG_SEED,
        "no burst, no score: the RNG is untouched"
    );
    assert_eq!(outcome.cursor, CURSOR_SEED);
    assert_eq!(outcome.pool, armed_pool(6), "the pool is untouched");
    assert_eq!(outcome.report, ShellTailReport::default());
    assert_eq!(outcome.machine_frags, 0);
    assert_eq!(
        outcome.shells[0].active, 1,
        "the shell flew its full budget"
    );
}

#[test]
fn a_full_pool_forces_the_scan_to_give_up_and_overwrite() {
    // Every slot holds a large fragment, so the 15-probe scan runs out for the
    // small fragment types and only frag_type >= 3 lands: the tail's burst
    // shrinks without the RNG stopping, and every landing overwrites a live
    // record. The cursor still ends where the scan stopped.
    order_sensitivity(5);
    let mut scenario = TailsScenario::new(one_shell(rising_shell_two()));
    scenario.fliers[0] = Flier {
        x_velocity: 0x20,
        y_velocity: 0x08,
        ..flier(4, 0x2a, 10, 4)
    };
    scenario.lit_pixels = &[(64, 0x2c)];
    scenario.flier_pokes = &[(0, 8, 0x02)];
    scenario.armed = SHRAPNEL_SLOTS;
    scenario.cursor = 0x0d;
    let outcome = diff_tails("crowded pool", &scenario);

    assert_eq!(outcome.sound, [8, 0]);
    assert!(
        outcome.report.frag_attempts > outcome.report.frags,
        "scheduled steps exceed landed fragments when the scan gives up"
    );
    assert_eq!(
        outcome.report.frags_overwritten, outcome.report.frags,
        "with a full pool every landing is an overwrite"
    );
    assert_eq!(
        outcome.report.frags_overwritten, outcome.machine_frags_overwritten,
        "the overwrite tally must match the machine's own pool diff"
    );
    assert_eq!(outcome.report.frags_distinct(), outcome.machine_frags);
}

#[test]
fn the_tail_events_record_which_target_slot_each_tail_killed() {
    // Two paras in the same column: the scan stops at the first clashing slot,
    // so the event's target slot is 0 and para 1 keeps its status.
    let mut scenario = TailsScenario::new(one_shell(rising_shell()));
    scenario.paras[0] = para(1, 3, 0x2a);
    scenario.paras[1] = para(1, 3, 0x2a);
    scenario.lit_pixels = &[(16, 0x2c)];
    let outcome = diff_tails("first slot wins", &scenario);

    assert_eq!(
        tails_of(&outcome.report),
        vec![(0, ShellTailKind::ParaChute, 0)]
    );
    assert_eq!(outcome.paras[0].status, 0xff);
    assert_eq!(
        outcome.paras[1].status, 1,
        "the second para is never tested"
    );
}
