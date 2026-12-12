//! D3 differential: pure `sabotage-domain` rules against the verified
//! compatibility routines.
//!
//! Each test seeds a routine entry state, runs the semantic routine to its
//! sentinel return, and compares the observable result with the pure rule.
//! This keeps the domain model honest without adding any Apple II dependency
//! to it.

use crate::SemanticMachine;
use sabotage_domain::{
    rules, Bcd16, Bomb, DomainSnapshot, Flier, Para, Shrapnel, FLIER_SLOTS, PARA_SLOTS,
};

const SENTINEL: u16 = 0x02ff;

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

fn clear_paras(m: &mut SemanticMachine) {
    for slot in 0..8u16 {
        for field in 0..5u16 {
            m.poke(0x436d + slot * 5 + field, 0);
        }
    }
}

fn clear_bombs(m: &mut SemanticMachine) {
    for field in 0..9u16 {
        m.poke(0x6b49 + field * 2, 0);
        m.poke(0x6b4a + field * 2, 0);
    }
}

/// Entry state for `$5491`: the fragment record at shrapnel slot 0 (slots
/// 1..13 emptied so the hit path's `AddShrapnel` burst allocates away from
/// the tested fragment), the ten-byte `$76` bitmap window, the para
/// records, and the score/RNG baselines. Returns the machine's observable
/// outcome: (`AddShrapnel` ran, para statuses after, score after, the
/// fragment record after).
fn run_shrp_para(
    shrp: &Shrapnel,
    paras: &[Para; PARA_SLOTS],
    bitmap: &[u8; 10],
    color: u8,
) -> (bool, [u8; PARA_SLOTS], u16, Shrapnel) {
    let mut m = SemanticMachine::new();
    clear_paras(&mut m);
    for (slot, para) in paras.iter().enumerate() {
        let base = 0x436d + slot as u16 * 5;
        m.poke(base, para.status);
        m.poke(base + 1, para.old_status);
        m.poke(base + 2, para.x);
        m.poke(base + 3, para.y);
        m.poke(base + 4, para.old_y);
    }
    m.poke(0x5850, shrp.x_pixel_x8);
    m.poke(0x585e, shrp.x_column);
    m.poke(0x587a, shrp.y);
    m.poke(0x5896, shrp.status);
    m.poke(0x58a4, color);
    for slot in 1..14u16 {
        m.poke(0x5896 + slot, 0);
    }
    for (i, byte) in bitmap.iter().enumerate() {
        m.poke(0x76 + i as u16, *byte);
    }
    m.poke(0x85, 0);
    m.poke(0x52e3, 0xaa);
    m.poke(0x42e4, 0);
    m.poke(0x42e5, 0);
    m.poke(0x42eb, 0);
    m.poke(0x42ec, 0);
    run_routine(&mut m, 0x5491);
    let called = m.peek(0x52e3) != 0xaa;
    let mut statuses = [0u8; PARA_SLOTS];
    for (slot, status) in statuses.iter_mut().enumerate() {
        *status = m.peek(0x436d + slot as u16 * 5);
    }
    let score = u16::from(m.peek(0x42ec)) << 8 | u16::from(m.peek(0x42eb));
    let after = Shrapnel {
        x_pixel_x8: m.peek(0x5850),
        x_column: m.peek(0x585e),
        y: m.peek(0x587a),
        status: m.peek(0x5896),
        color: m.peek(0x58a4),
        ..Shrapnel::default()
    };
    (called, statuses, score, after)
}

/// Compares one `$5491` outcome with the rule: the clashing slot's status
/// (`$FF` on a chute pop, `0` on a body shot), every other slot untouched,
/// `AddShrapnel` ran exactly on a hit, and the score moved only on a body
/// shot.
fn assert_shrp_para_outcome(
    expected: Option<rules::ShrapnelParaHit>,
    called: bool,
    before: &[Para; PARA_SLOTS],
    statuses: &[u8; PARA_SLOTS],
    score: u16,
    ctx: &str,
) {
    let hit_slot = expected.map(|hit| match hit {
        rules::ShrapnelParaHit::ChutePop { slot } | rules::ShrapnelParaHit::BodyShot { slot } => {
            slot as usize
        }
    });
    for slot in 0..PARA_SLOTS {
        let want = match hit_slot {
            Some(hit) if hit == slot => match expected {
                Some(rules::ShrapnelParaHit::ChutePop { .. }) => 0xff,
                _ => 0,
            },
            _ => before[slot].status,
        };
        assert_eq!(statuses[slot], want, "{ctx}: para slot {slot} status");
    }
    match expected {
        None => {
            assert!(!called, "{ctx}: AddShrapnel ran on a rule miss");
            assert_eq!(score, 0, "{ctx}: score moved on a rule miss");
        }
        Some(rules::ShrapnelParaHit::ChutePop { .. }) => {
            assert!(called, "{ctx}: AddShrapnel skipped on a chute pop");
            assert_eq!(score, 0, "{ctx}: chute pop scored");
        }
        Some(rules::ShrapnelParaHit::BodyShot { .. }) => {
            assert!(called, "{ctx}: AddShrapnel skipped on a body shot");
            assert_eq!(score, 2, "{ctx}: body shot score");
        }
    }
}

/// The observable outcome of one `$5552` run plus the sprite windows the
/// machine resolved, so the rule consumes exactly what the machine read.
struct ShrpFlierOutcome {
    called: bool,
    statuses: [u8; FLIER_SLOTS],
    score: u16,
    after: Shrapnel,
    bitmaps: [[u8; rules::FLIER_BMP_WINDOW]; FLIER_SLOTS],
}

/// Entry state for `$5552`: the fragment record at shrapnel slot 0 (slots
/// 1..13 emptied so the hit path's `AddShrapnel` burst allocates away from
/// the tested fragment), the ten-byte `$76` bitmap window, the flier
/// records, and the score/RNG baselines. `sprite_pokes` forces bytes of
/// the resolved flier sprite through window-relative offsets (the P13
/// clash trick). The sprite windows are resolved from the machine's own
/// constant tables — `flier_addrs` (`$641F`, indexed by `old_status`) plus
/// `flier_bmp_off` (`$6418`, indexed by `old_x_pixel`) — exactly as the
/// routine does, before the run.
fn run_shrp_flier(
    shrp: &Shrapnel,
    fliers: &[Flier; FLIER_SLOTS],
    bitmap: &[u8; 10],
    sprite_pokes: &[(usize, u8)],
) -> ShrpFlierOutcome {
    let mut m = SemanticMachine::new();
    for slot in 0..FLIER_SLOTS as u16 {
        for field in 0..10u16 {
            m.poke(0x4345 + slot * 10 + field, 0);
        }
    }
    for (slot, flier) in fliers.iter().enumerate() {
        let base = 0x4345 + slot as u16 * 10;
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
    m.poke(0x5850, shrp.x_pixel_x8);
    m.poke(0x585e, shrp.x_column);
    m.poke(0x587a, shrp.y);
    m.poke(0x5896, shrp.status);
    m.poke(0x58a4, shrp.color);
    for slot in 1..14u16 {
        m.poke(0x5896 + slot, 0);
    }
    for (i, byte) in bitmap.iter().enumerate() {
        m.poke(0x76 + i as u16, *byte);
    }
    m.poke(0x85, 0);
    m.poke(0x52e3, 0xaa);
    m.poke(0x42e4, 0);
    m.poke(0x42e5, 0);
    m.poke(0x42eb, 0);
    m.poke(0x42ec, 0);
    let mut bitmaps = [[0u8; rules::FLIER_BMP_WINDOW]; FLIER_SLOTS];
    for (slot, flier) in fliers.iter().enumerate() {
        if flier.old_status == 0 || flier.status == 0 {
            continue;
        }
        let ptr = u16::from(m.peek(0x641f + u16::from(flier.old_status)))
            | (u16::from(m.peek(0x6420 + u16::from(flier.old_status))) << 8);
        let base = ptr.wrapping_add(u16::from(m.peek(0x6418 + u16::from(flier.old_x_pixel))));
        for (offset, value) in sprite_pokes {
            m.poke(base.wrapping_add(*offset as u16), *value);
        }
        for (i, byte) in bitmaps[slot].iter_mut().enumerate() {
            *byte = m.peek(base.wrapping_add(i as u16));
        }
    }
    run_routine(&mut m, 0x5552);
    let called = m.peek(0x52e3) != 0xaa;
    let mut statuses = [0u8; FLIER_SLOTS];
    for (slot, status) in statuses.iter_mut().enumerate() {
        *status = m.peek(0x4349 + slot as u16 * 10);
    }
    let score = u16::from(m.peek(0x42ec)) << 8 | u16::from(m.peek(0x42eb));
    let after = Shrapnel {
        x_pixel_x8: m.peek(0x5850),
        x_column: m.peek(0x585e),
        y: m.peek(0x587a),
        status: m.peek(0x5896),
        color: m.peek(0x58a4),
        ..Shrapnel::default()
    };
    ShrpFlierOutcome {
        called,
        statuses,
        score,
        after,
        bitmaps,
    }
}

/// Compares one `$5552` outcome with the rule: the clashing flier's status
/// goes to 0 (retired), every other flier keeps its status, `AddShrapnel`
/// ran exactly on a hit, and the score moved by +5 only on a hit.
fn assert_shrp_flier_outcome(
    expected: Option<u8>,
    outcome: &ShrpFlierOutcome,
    before: &[Flier; FLIER_SLOTS],
    ctx: &str,
) {
    for slot in 0..FLIER_SLOTS {
        let want = match expected {
            Some(hit) if hit == slot as u8 => 0,
            _ => before[slot].status,
        };
        assert_eq!(
            outcome.statuses[slot], want,
            "{ctx}: flier slot {slot} status"
        );
    }
    match expected {
        None => {
            assert!(!outcome.called, "{ctx}: AddShrapnel ran on a rule miss");
            assert_eq!(outcome.score, 0, "{ctx}: score moved on a rule miss");
        }
        Some(_) => {
            assert!(outcome.called, "{ctx}: AddShrapnel skipped on a hit");
            assert_eq!(outcome.score, 5, "{ctx}: hit score");
        }
    }
}

fn flier_rec(old_status: u8, old_y: u8, old_x_column: u8, old_x_pixel: u8, status: u8) -> Flier {
    Flier {
        old_status,
        old_y,
        old_x_column,
        old_x_pixel,
        status,
        x_velocity: 1,
        ..Flier::default()
    }
}

/// Flier record with explicit velocities for the `$688A` burst witnesses —
/// the hit tail takes the flier's own `x_velocity`/`y_velocity` into the
/// type-2 burst (the `$5552` tail zeroes the vertical velocity instead).
fn shell_flier(
    old_status: u8,
    old_y: u8,
    old_x_column: u8,
    old_x_pixel: u8,
    status: u8,
    x_velocity: u8,
    y_velocity: u8,
) -> Flier {
    Flier {
        old_status,
        old_y,
        old_x_column,
        old_x_pixel,
        status,
        x_velocity,
        y_velocity,
        ..Flier::default()
    }
}

/// The observable outcome of one `$688A` run plus the resolved sprite
/// windows.
struct ShellFlierOutcome {
    /// Carry at the sentinel return: clear means the routine hit a flier
    /// (the `$5F91` BCC retires the shell on a hit).
    hit: bool,
    /// `$52E3` (`shrp_save_x`): `AddShrapnel` saves X there on entry — the
    /// clashing slot's stride offset (slot × 10) on a hit, the entry
    /// sentinel when no burst ran.
    save_x: u8,
    statuses: [u8; FLIER_SLOTS],
    score: u16,
    /// `$6CD5`/`$6CD6`: the sound-event pair the hit tail writes (8 / 0),
    /// the witness the `$5552` tail lacks; the entry sentinels on a miss.
    sound_num: u8,
    sound_ctr: u8,
    /// The `AddShrapnel` burst template `$52E2`..`$52EC`: type, type × 16,
    /// col_lo, col_hi, row, xvel × 8, yvel × 8.
    burst_type: u8,
    burst_type_x16: u8,
    burst_col_lo: u8,
    burst_col_hi: u8,
    burst_row: u8,
    burst_xvel_x8: u8,
    burst_yvel_x8: u8,
    bitmaps: [[u8; rules::FLIER_SUB_IMAGE]; FLIER_SLOTS],
}

/// Entry state for `$688A`: the flier records, the shrapnel parallel table
/// emptied (so the hit path's `AddShrapnel` burst allocates fresh slots),
/// the `AddShrapnel`/sound sentinels, and the score/RNG baselines.
/// `sprite_pokes` forces bytes of the resolved flier sprite through
/// window-relative offsets (the P13 clash trick), applied to every active
/// slot's window. The sprite windows are resolved from the machine's own
/// constant tables — `flier_addrs` (`$641F`, indexed by `old_status`) plus
/// `flier_bmp_off` (`$6418`, indexed by `old_x_pixel`) — exactly as the
/// routine does, before the run. The entry registers mirror the `$5EAC`
/// caller (`$5F84`-`$5F8E`): A from `xc_to_pixel`, X from `xc_to_byte`,
/// Y the shell row.
fn run_flier_shot(
    shell_x_pixel: u16,
    shell_y: u8,
    fliers: &[Flier; FLIER_SLOTS],
    sprite_pokes: &[(usize, u8)],
) -> ShellFlierOutcome {
    let mut m = SemanticMachine::new();
    for slot in 0..FLIER_SLOTS as u16 {
        for field in 0..10u16 {
            m.poke(0x4345 + slot * 10 + field, 0);
        }
    }
    for (slot, flier) in fliers.iter().enumerate() {
        let base = 0x4345 + slot as u16 * 10;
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
    for slot in 0..14u16 {
        m.poke(0x5896 + slot, 0);
    }
    m.poke(0x52e5, 0);
    m.poke(0x52e3, 0xaa);
    m.poke(0x6cd5, 0xaa);
    m.poke(0x6cd6, 0xbb);
    m.poke(0x42e4, 0);
    m.poke(0x42e5, 0);
    m.poke(0x42eb, 0);
    m.poke(0x42ec, 0);
    let mut bitmaps = [[0u8; rules::FLIER_SUB_IMAGE]; FLIER_SLOTS];
    for (slot, flier) in fliers.iter().enumerate() {
        if flier.old_status == 0 || flier.status == 0 {
            continue;
        }
        let ptr = u16::from(m.peek(0x641f + u16::from(flier.old_status)))
            | (u16::from(m.peek(0x6420 + u16::from(flier.old_status))) << 8);
        let base = ptr.wrapping_add(u16::from(m.peek(0x6418 + u16::from(flier.old_x_pixel))));
        for (offset, value) in sprite_pokes {
            m.poke(base.wrapping_add(*offset as u16), *value);
        }
        for (i, byte) in bitmaps[slot].iter_mut().enumerate() {
            *byte = m.peek(base.wrapping_add(i as u16));
        }
    }
    m.cpu.a = m.peek(0x4ff6 + shell_x_pixel);
    m.cpu.x = m.peek(0x4ede + shell_x_pixel);
    m.cpu.y = shell_y;
    run_routine(&mut m, 0x688a);
    let mut statuses = [0u8; FLIER_SLOTS];
    for (slot, status) in statuses.iter_mut().enumerate() {
        *status = m.peek(0x4349 + slot as u16 * 10);
    }
    ShellFlierOutcome {
        hit: !m.cpu.c,
        save_x: m.peek(0x52e3),
        statuses,
        score: u16::from(m.peek(0x42ec)) << 8 | u16::from(m.peek(0x42eb)),
        sound_num: m.peek(0x6cd5),
        sound_ctr: m.peek(0x6cd6),
        burst_type: m.peek(0x52e2),
        burst_type_x16: m.peek(0x52e7),
        burst_col_lo: m.peek(0x52e8),
        burst_col_hi: m.peek(0x52e9),
        burst_row: m.peek(0x52ea),
        burst_xvel_x8: m.peek(0x52eb),
        burst_yvel_x8: m.peek(0x52ec),
        bitmaps,
    }
}

/// Compares one `$688A` outcome with the rule: the carry return (clear on
/// a hit), the clashing flier's status (0, retired) with every other flier
/// untouched, `AddShrapnel` ran exactly on a hit — the `$52E3` sentinel
/// moves to the clashing slot's stride offset — the score moved by +5 only
/// on a hit, the sound-event pair written only on a hit, and the burst
/// template: type 2 at the flier's drawn position with the flier's own
/// velocities (the `$5552` tail zeroes the vertical velocity instead).
fn assert_flier_shot_outcome(
    expected: Option<u8>,
    outcome: &ShellFlierOutcome,
    before: &[Flier; FLIER_SLOTS],
    ctx: &str,
) {
    assert_eq!(outcome.hit, expected.is_some(), "{ctx}: carry return");
    for slot in 0..FLIER_SLOTS {
        let want = match expected {
            Some(hit) if hit == slot as u8 => 0,
            _ => before[slot].status,
        };
        assert_eq!(
            outcome.statuses[slot], want,
            "{ctx}: flier slot {slot} status"
        );
    }
    match expected {
        None => {
            assert_eq!(
                outcome.save_x, 0xaa,
                "{ctx}: AddShrapnel ran on a rule miss"
            );
            assert_eq!(outcome.score, 0, "{ctx}: score moved on a rule miss");
            assert_eq!(outcome.sound_num, 0xaa, "{ctx}: sound event on a rule miss");
            assert_eq!(
                outcome.sound_ctr, 0xbb,
                "{ctx}: sound counter on a rule miss"
            );
        }
        Some(hit) => {
            assert_eq!(
                outcome.save_x,
                hit.wrapping_mul(10),
                "{ctx}: AddShrapnel saved slot offset"
            );
            assert_eq!(outcome.score, 5, "{ctx}: hit score");
            assert_eq!(outcome.sound_num, 8, "{ctx}: sound event number");
            assert_eq!(outcome.sound_ctr, 0, "{ctx}: sound event counter");
            let flier = &before[hit as usize];
            assert_eq!(outcome.burst_type, 2, "{ctx}: burst type");
            assert_eq!(outcome.burst_type_x16, 32, "{ctx}: burst type x16");
            assert_eq!(
                outcome.burst_col_lo, flier.old_x_pixel,
                "{ctx}: burst col_lo"
            );
            assert_eq!(
                outcome.burst_col_hi, flier.old_x_column,
                "{ctx}: burst col_hi"
            );
            assert_eq!(outcome.burst_row, flier.old_y, "{ctx}: burst row");
            assert_eq!(
                outcome.burst_xvel_x8,
                flier.x_velocity.wrapping_mul(8),
                "{ctx}: burst xvel x8"
            );
            assert_eq!(
                outcome.burst_yvel_x8,
                flier.y_velocity.wrapping_mul(8),
                "{ctx}: burst yvel x8"
            );
        }
    }
}

#[test]
fn score_add_matches_increase_score() {
    let values = [0u16, 1, 9, 10, 56, 99, 100, 999, 1234, 5678, 9999];
    for &current in &values {
        for &delta in &values {
            let current_bcd = Bcd16::from_value(current);
            let delta_bcd = Bcd16::from_value(delta);
            let mut m = SemanticMachine::new();
            m.poke(0x42eb, current_bcd.lo);
            m.poke(0x42ec, current_bcd.hi);
            m.cpu.a = delta_bcd.lo;
            m.cpu.x = delta_bcd.hi;
            run_routine(&mut m, 0x5bb8);
            let got = Bcd16::new(m.peek(0x42eb), m.peek(0x42ec));
            assert_eq!(
                got,
                rules::add_score(current_bcd, delta_bcd),
                "{current} + {delta}"
            );
        }
    }
}

#[test]
fn score_subtract_matches_reduce_score() {
    let values = [0u16, 1, 5, 10, 56, 99, 100, 999, 1234, 5678, 9999];
    for &current in &values {
        for &delta in &values {
            let current_bcd = Bcd16::from_value(current);
            let delta_bcd = Bcd16::from_value(delta);
            let mut m = SemanticMachine::new();
            m.poke(0x42eb, current_bcd.lo);
            m.poke(0x42ec, current_bcd.hi);
            m.cpu.a = delta_bcd.lo;
            m.cpu.x = delta_bcd.hi;
            run_routine(&mut m, 0x5be6);
            let got = Bcd16::new(m.peek(0x42eb), m.peek(0x42ec));
            assert_eq!(
                got,
                rules::subtract_score_clamped(current_bcd, delta_bcd),
                "{current} - {delta}"
            );
        }
    }
}

#[test]
fn para_drop_gate_matches_try_drop_para() {
    for side in [0u8, 1, 0x80] {
        for delay in [0u8, 1, 6] {
            for mode in [0u8, 1] {
                let mut m = SemanticMachine::new();
                m.poke(0x5b28, side);
                m.poke(0x42d9, delay);
                m.poke(0x42da, mode);
                m.poke(0x45a1, 0xaa);
                run_routine(&mut m, 0x441c);
                let cleared = m.peek(0x45a1) == 0;
                let snapshot = DomainSnapshot {
                    sabotage_side: side,
                    delay_counter: delay,
                    bomber_mode: mode,
                    ..DomainSnapshot::default()
                };
                assert_eq!(
                    cleared,
                    rules::para_drop_gate_open(&snapshot),
                    "side={side} delay={delay} mode={mode}"
                );
            }
        }
    }
}

#[test]
fn flier_create_gate_matches_try_create_flier() {
    for side in [0u8, 1] {
        for delay in [0u8, 1] {
            let mut m = SemanticMachine::new();
            m.poke(0x5b28, side);
            m.poke(0x42d9, delay);
            let before = m.peek(0x42e4);
            run_routine(&mut m, 0x619a);
            let advanced = m.peek(0x42e4) != before;
            let snapshot = DomainSnapshot {
                sabotage_side: side,
                delay_counter: delay,
                ..DomainSnapshot::default()
            };
            assert_eq!(
                advanced,
                rules::flier_create_gate_open(&snapshot),
                "side={side} delay={delay}"
            );
        }
    }
}

#[test]
fn para_pair_rule_matches_check_fall_hit() {
    let drawn = Para {
        status: 1,
        old_status: 1,
        x: 10,
        y: 100,
        old_y: 100,
    };
    for other_y in [90u8, 95, 96, 99, 100, 104, 109, 110, 111] {
        for other_x in [10u8, 11] {
            for other_status in [0u8, 1, 0xff] {
                let mut m = SemanticMachine::new();
                clear_paras(&mut m);
                m.poke(0x436d, drawn.status);
                m.poke(0x436e, drawn.old_status);
                m.poke(0x436f, drawn.x);
                m.poke(0x4370, drawn.y);
                m.poke(0x4371, drawn.old_y);
                m.poke(0x436d + 5, other_status);
                m.poke(0x436e + 5, other_status);
                m.poke(0x436f + 5, other_x);
                m.poke(0x4370 + 5, other_y);
                m.poke(0x4371 + 5, other_y);
                m.poke(0x78, 0);
                m.poke(0x7b, drawn.x);
                m.poke(0x7d, drawn.y);
                // `$436D,X` is set to `$FF` on explode, but the input status
                // may already be `$FF`; observe `AddShrapnel` instead, which
                // always stores X into `$52E3` before allocating fragments.
                m.poke(0x52e3, 0xaa);
                run_routine(&mut m, 0x4ce6);
                let exploded = m.peek(0x52e3) != 0xaa;
                let other = Para {
                    status: other_status,
                    old_status: other_status,
                    x: other_x,
                    y: other_y,
                    old_y: other_y,
                };
                assert_eq!(
                    exploded,
                    rules::para_pair_collision(&drawn, 0, &other, 5),
                    "y={other_y} x={other_x} status={other_status:#04x}"
                );
            }
        }
    }
}

#[test]
fn shell_para_rule_matches_test_para_shot() {
    for x_pixel in [7u16, 8, 9, 10, 11, 12, 13, 14] {
        for shell_y in [50u8, 54, 59, 60] {
            for old_status in [0u8, 1, 0x80, 0xff] {
                let mut m = SemanticMachine::new();
                clear_paras(&mut m);
                m.poke(0x436d, old_status);
                m.poke(0x436e, old_status);
                m.poke(0x436f, 2);
                m.poke(0x4370, 50);
                m.poke(0x4371, 50);
                m.poke(0x78, 0);
                m.poke(0x7d, x_pixel as u8);
                m.poke(0x7f, shell_y);
                run_routine(&mut m, 0x6018);
                let hit = m.peek(0x436d) != old_status;
                let para = Para {
                    status: old_status,
                    old_status,
                    x: 2,
                    y: 50,
                    old_y: 50,
                };
                assert_eq!(
                    hit,
                    rules::shell_hits_para(x_pixel, shell_y, &para),
                    "x={x_pixel} y={shell_y} status={old_status:#04x}"
                );
            }
        }
    }
}

#[test]
fn shell_bomb_rule_matches_test_bomb_shot() {
    for x_pixel in [7u16, 8, 9, 10, 11, 12, 13, 14, 17, 21] {
        for shell_y in [50u8, 51, 53, 54] {
            for old_x_lo in [0u8, 1, 6] {
                let mut m = SemanticMachine::new();
                clear_bombs(&mut m);
                m.poke(0x6b49, 1);
                m.poke(0x6b4b, old_x_lo);
                m.poke(0x6b4d, 2);
                m.poke(0x6b4f, 50);
                m.poke(0x6b51, 1);
                m.poke(0x7d, x_pixel as u8);
                m.poke(0x7f, shell_y);
                run_routine(&mut m, 0x5fcf);
                let hit = m.peek(0x6b51) == 0;
                let bomb = Bomb {
                    old_status: 1,
                    old_x_lo,
                    old_x_hi: 2,
                    old_y: 50,
                    status: 1,
                    ..Bomb::default()
                };
                assert_eq!(
                    hit,
                    rules::shell_hits_bomb(x_pixel, shell_y, &bomb),
                    "x={x_pixel} y={shell_y} xlo={old_x_lo}"
                );
            }
        }
    }
}

#[test]
fn shrapnel_para_rule_matches_test_shrp_hit_para() {
    // The fragment lives at shrapnel slot 0, column 10; the para candidate
    // starts at old row 50. Status 3 is the `$5354` large-fragment gate
    // and a valid image-set index for the hit path's tail reload.
    let x_column = 10u8;
    let para_old_y = 50u8;
    let zero = [0u8; 10];
    let mut row0 = [0u8; 10];
    row0[0] = 0x1c;
    let mut row0_odd = [0u8; 10];
    row0_odd[1] = 0x1c;
    let mut row3 = [0u8; 10];
    row3[6] = 0x41;
    let mut row4 = [0u8; 10];
    row4[8] = 0x2a;
    let mut row4_odd = [0u8; 10];
    row4_odd[9] = 0x2a;
    let mut two_rows = [0u8; 10];
    two_rows[4] = 0x7f;
    two_rows[8] = 0x2a;
    let patterns = [zero, row0, row0_odd, row3, row4, row4_odd, two_rows];

    // Window sweep: every dy boundary of both branches against every
    // bitmap pattern; old_status bit 7 picks chute vs free fall.
    for dy in [0xfbu8, 0xfc, 0xfd, 0xfe, 0xff, 0, 1, 3, 4, 9, 0x0a, 0x80] {
        for old_status in [1u8, 0x7f, 0x80, 0xff] {
            for (pattern_index, pattern) in patterns.iter().enumerate() {
                let shrp = Shrapnel {
                    x_column,
                    y: para_old_y.wrapping_add(dy),
                    status: 3,
                    ..Shrapnel::default()
                };
                let mut paras = [Para::default(); PARA_SLOTS];
                paras[0] = Para {
                    status: 1,
                    old_status,
                    x: x_column,
                    y: para_old_y,
                    old_y: para_old_y,
                };
                let (called, statuses, score, after) = run_shrp_para(&shrp, &paras, pattern, 3);
                let expected = rules::shrapnel_hits_para(&shrp, &paras, pattern);
                let ctx =
                    format!("dy={dy:#04x} old_status={old_status:#04x} pattern={pattern_index}");
                assert_shrp_para_outcome(expected, called, &paras, &statuses, score, &ctx);
                assert_eq!(after.x_column, x_column, "{ctx}: fragment column moved");
                assert_eq!(after.y, shrp.y, "{ctx}: fragment row moved");
                assert_eq!(after.status, 3, "{ctx}: fragment retired");
            }
        }
    }

    // dx gate: 0 and 1 pass, 2 and the wrap of -1 skip. The odd-column
    // patterns double as a column-selection cross-check.
    for (dx, para_x) in [(0u8, 10u8), (1, 11), (2, 12), (0xff, 9)] {
        for (pattern_name, pattern) in [("row0", &row0), ("row0_odd", &row0_odd)] {
            let shrp = Shrapnel {
                x_column,
                y: para_old_y,
                status: 3,
                ..Shrapnel::default()
            };
            let mut paras = [Para::default(); PARA_SLOTS];
            paras[0] = Para {
                status: 1,
                old_status: 1,
                x: para_x,
                y: para_old_y,
                old_y: para_old_y,
            };
            let (called, statuses, score, _) = run_shrp_para(&shrp, &paras, pattern, 3);
            let expected = rules::shrapnel_hits_para(&shrp, &paras, pattern);
            let ctx = format!("dx={dx} pattern={pattern_name}");
            assert_shrp_para_outcome(expected, called, &paras, &statuses, score, &ctx);
        }
    }

    // Slot gates: status 0 or old_status 0 skip the slot even when the
    // window and bitmap would clash.
    for status in [0u8, 0xff] {
        for old_status in [1u8, 0xff] {
            let shrp = Shrapnel {
                x_column,
                y: para_old_y,
                status: 3,
                ..Shrapnel::default()
            };
            let mut paras = [Para::default(); PARA_SLOTS];
            paras[0] = Para {
                status,
                old_status,
                x: x_column,
                y: para_old_y,
                old_y: para_old_y,
            };
            let (called, statuses, score, _) = run_shrp_para(&shrp, &paras, &row0, 3);
            let expected = rules::shrapnel_hits_para(&shrp, &paras, &row0);
            let ctx = format!("status={status:#04x} old_status={old_status:#04x}");
            assert_shrp_para_outcome(expected, called, &paras, &statuses, score, &ctx);
        }
    }

    // Scan order: the first clashing slot wins and the scan stops — a
    // later candidate keeps its status, an earlier one out of the window
    // lets the scan reach the later slot.
    let shrp = Shrapnel {
        x_column,
        y: para_old_y,
        status: 3,
        ..Shrapnel::default()
    };
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = Para {
        status: 1,
        old_status: 1,
        x: x_column + 2,
        y: para_old_y,
        old_y: para_old_y,
    };
    paras[1] = Para {
        status: 1,
        old_status: 1,
        x: x_column,
        y: para_old_y,
        old_y: para_old_y,
    };
    let (called, statuses, score, _) = run_shrp_para(&shrp, &paras, &row0, 3);
    let expected = rules::shrapnel_hits_para(&shrp, &paras, &row0);
    assert_shrp_para_outcome(
        expected,
        called,
        &paras,
        &statuses,
        score,
        "slot order: gap first",
    );
    paras[0].x = x_column;
    let (called, statuses, score, _) = run_shrp_para(&shrp, &paras, &row0, 3);
    let expected = rules::shrapnel_hits_para(&shrp, &paras, &row0);
    assert_shrp_para_outcome(
        expected,
        called,
        &paras,
        &statuses,
        score,
        "slot order: both live",
    );

    // The color never feeds the test — the same hit for two color sets.
    for color in [3u8, 8] {
        let shrp = Shrapnel {
            x_column,
            y: para_old_y,
            status: 3,
            color,
            ..Shrapnel::default()
        };
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = Para {
            status: 1,
            old_status: 1,
            x: x_column,
            y: para_old_y,
            old_y: para_old_y,
        };
        let (called, statuses, score, _) = run_shrp_para(&shrp, &paras, &row0, color);
        let expected = rules::shrapnel_hits_para(&shrp, &paras, &row0);
        let ctx = format!("color={color}");
        assert_shrp_para_outcome(expected, called, &paras, &statuses, score, &ctx);
    }
}

#[test]
fn shrapnel_bitmap_load_is_record_determined() {
    // `$5402` fills the `$76` window from two constant tables: the image
    // set pointer (`$5658`, indexed by the fragment status) and the
    // sub-image offset (`$5651`, indexed by `x_pixel_x8 >> 3`). The hit
    // rule takes the loaded window as an input; this pins the derivation
    // the rule's contract documents — the bitmap is record-determined, so
    // only the `$5460` screen gate keeps `$5491` out of the tick.
    for status in 0..=6u8 {
        for xlo8 in 0..=6u8 {
            let mut m = SemanticMachine::new();
            for i in 0..10usize {
                m.poke(0x76 + i as u16, 0xa5);
            }
            m.poke(0x83, xlo8);
            m.poke(0x86, status);
            run_routine(&mut m, 0x5402);
            // The offsets table indexes the sub-images: offset = 10*k + 9
            // (the last byte of each 10-byte image, per the copy loop).
            assert_eq!(
                m.peek(0x5651 + u16::from(xlo8)),
                9 + 10 * xlo8,
                "status={status} xlo8={xlo8}: offsets table"
            );
            let ptr = u16::from(m.peek(0x5658 + u16::from(status) * 2))
                | (u16::from(m.peek(0x5659 + u16::from(status) * 2)) << 8);
            let offset = m.peek(0x5651 + u16::from(xlo8));
            for i in 0..10usize {
                let index = ptr
                    .wrapping_add(u16::from(offset))
                    .wrapping_add(i as u16)
                    .wrapping_sub(9);
                assert_eq!(
                    m.peek(0x76 + i as u16),
                    m.peek(index),
                    "status={status} xlo8={xlo8} byte={i}"
                );
            }
        }
    }
}

#[test]
fn flier_rule_matches_test_shrp_hit_flier() {
    // The fragment lives at shrapnel slot 0, column 10; the flier candidate
    // starts at old row 50. Status 3 is the `$5354` large-fragment gate and
    // a valid image-set index for the hit path's tail reload.
    let x_column = 10u8;
    let flier_old_y = 50u8;
    let zero = [0u8; 10];
    let mut row0 = [0u8; 10];
    row0[0] = 0x1c;
    let mut row0_odd = [0u8; 10];
    row0_odd[1] = 0x1c;
    let mut row3 = [0u8; 10];
    row3[6] = 0x41;
    let mut row4 = [0u8; 10];
    row4[8] = 0x2a;
    let mut row4_odd = [0u8; 10];
    row4_odd[9] = 0x2a;
    let mut two_rows = [0u8; 10];
    two_rows[4] = 0x7f;
    two_rows[8] = 0x2a;
    let patterns = [zero, row0, row0_odd, row3, row4, row4_odd, two_rows];

    // Window sweep: every dy boundary against every bitmap pattern and
    // every flier type. dy 4..=9 drives the ×10 stride past the 40-byte
    // sub-image with the real sprite bytes; the negative window pins the
    // FlierBelow setup.
    for dy in [0xfbu8, 0xfc, 0xfd, 0xfe, 0xff, 0, 1, 4, 5, 9, 0x0a, 0x80] {
        for old_status in [2u8, 4, 6, 8] {
            for (pattern_index, pattern) in patterns.iter().enumerate() {
                let shrp = Shrapnel {
                    x_column,
                    y: flier_old_y.wrapping_add(dy),
                    status: 3,
                    ..Shrapnel::default()
                };
                let fliers = [
                    flier_rec(old_status, flier_old_y, x_column, 0, 1),
                    Flier::default(),
                    Flier::default(),
                    Flier::default(),
                ];
                let outcome = run_shrp_flier(&shrp, &fliers, pattern, &[]);
                let expected =
                    rules::shrapnel_hits_flier(&shrp, &fliers, pattern, &outcome.bitmaps);
                let ctx =
                    format!("dy={dy:#04x} old_status={old_status:#04x} pattern={pattern_index}");
                assert_shrp_flier_outcome(expected, &outcome, &fliers, &ctx);
                assert_eq!(
                    outcome.after.x_column, x_column,
                    "{ctx}: fragment column moved"
                );
                assert_eq!(outcome.after.y, shrp.y, "{ctx}: fragment row moved");
                assert_eq!(outcome.after.status, 3, "{ctx}: fragment retired");
            }
        }
    }

    // xdiff gate: -1 and 0..=3 pass, 4 and the far wrap skip. The
    // odd-column patterns double as a column-selection cross-check.
    for (dx, shrp_col) in [
        (0xffu8, 9u8),
        (0, 10),
        (1, 11),
        (2, 12),
        (3, 13),
        (4, 14),
        (0x20, 0x2a),
    ] {
        for (pattern_name, pattern) in [("row0", &row0), ("row0_odd", &row0_odd)] {
            let shrp = Shrapnel {
                x_column: shrp_col,
                y: flier_old_y,
                status: 3,
                ..Shrapnel::default()
            };
            let fliers = [
                flier_rec(2, flier_old_y, x_column, 0, 1),
                Flier::default(),
                Flier::default(),
                Flier::default(),
            ];
            let outcome = run_shrp_flier(&shrp, &fliers, pattern, &[]);
            let expected = rules::shrapnel_hits_flier(&shrp, &fliers, pattern, &outcome.bitmaps);
            let ctx = format!("dx={dx} pattern={pattern_name}");
            assert_shrp_flier_outcome(expected, &outcome, &fliers, &ctx);
        }
    }

    // Sub-image selection: every old_x_pixel offset into the set (the
    // 40-byte stride), plus the overshoot corner — dy=9 with dx=3 reads
    // past the selected sub-image into the following ones.
    for old_x_pixel in 0..=6u8 {
        for (pattern_name, pattern) in [("row0", &row0), ("row0_odd", &row0_odd)] {
            let shrp = Shrapnel {
                x_column,
                y: flier_old_y,
                status: 3,
                ..Shrapnel::default()
            };
            let fliers = [
                flier_rec(2, flier_old_y, x_column, old_x_pixel, 1),
                Flier::default(),
                Flier::default(),
                Flier::default(),
            ];
            let outcome = run_shrp_flier(&shrp, &fliers, pattern, &[]);
            let expected = rules::shrapnel_hits_flier(&shrp, &fliers, pattern, &outcome.bitmaps);
            let ctx = format!("old_x_pixel={old_x_pixel} pattern={pattern_name}");
            assert_shrp_flier_outcome(expected, &outcome, &fliers, &ctx);
        }
    }
    for (pattern_name, pattern) in [("row0", &row0), ("row4", &row4)] {
        let shrp = Shrapnel {
            x_column: 13,
            y: flier_old_y.wrapping_add(9),
            status: 3,
            ..Shrapnel::default()
        };
        let fliers = [
            flier_rec(2, flier_old_y, x_column, 6, 1),
            Flier::default(),
            Flier::default(),
            Flier::default(),
        ];
        let outcome = run_shrp_flier(&shrp, &fliers, pattern, &[]);
        let expected = rules::shrapnel_hits_flier(&shrp, &fliers, pattern, &outcome.bitmaps);
        let ctx = format!("overshoot pattern={pattern_name}");
        assert_shrp_flier_outcome(expected, &outcome, &fliers, &ctx);
    }

    // Slot gates: old_status 0 or status 0 skip the slot; the odd statuses
    // resolve through the misaligned table entries — the harness extracts
    // exactly what the machine reads, so the comparison stays honest.
    for status in [0u8, 0xff] {
        for old_status in [0u8, 1, 2, 0xff] {
            let shrp = Shrapnel {
                x_column,
                y: flier_old_y,
                status: 3,
                ..Shrapnel::default()
            };
            let fliers = [
                flier_rec(old_status, flier_old_y, x_column, 0, status),
                Flier::default(),
                Flier::default(),
                Flier::default(),
            ];
            let outcome = run_shrp_flier(&shrp, &fliers, &row0, &[]);
            let expected = rules::shrapnel_hits_flier(&shrp, &fliers, &row0, &outcome.bitmaps);
            let ctx = format!("status={status:#04x} old_status={old_status:#04x}");
            assert_shrp_flier_outcome(expected, &outcome, &fliers, &ctx);
        }
    }

    // Scan order: the first clashing flier wins and the scan stops — an
    // earlier out-of-window flier lets the scan reach the later slot, and
    // a later clashing flier stays untouched when the earlier one wins.
    let shrp = Shrapnel {
        x_column,
        y: flier_old_y,
        status: 3,
        ..Shrapnel::default()
    };
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    fliers[0] = flier_rec(2, flier_old_y, 12, 0, 1); // xdiff = -2: skip
    fliers[1] = flier_rec(4, flier_old_y, x_column, 0, 1); // heli_left row 0: $7f
    let outcome = run_shrp_flier(&shrp, &fliers, &row0, &[]);
    let expected = rules::shrapnel_hits_flier(&shrp, &fliers, &row0, &outcome.bitmaps);
    assert_shrp_flier_outcome(expected, &outcome, &fliers, "slot order: gap first");
    // Both live: the heli_right flier clashes through the second test
    // ($60 window byte), the heli_left flier would clash through the first
    // test ($7f) — the scan stops at slot 0, so slot 1 keeps its status.
    let mut clash = [0u8; 10];
    clash[0] = 0x60;
    clash[1] = 0x60;
    fliers[0] = flier_rec(2, flier_old_y, x_column, 0, 1);
    fliers[1] = flier_rec(4, flier_old_y, x_column, 0, 1);
    let outcome = run_shrp_flier(&shrp, &fliers, &clash, &[]);
    let expected = rules::shrapnel_hits_flier(&shrp, &fliers, &clash, &outcome.bitmaps);
    assert_eq!(expected, Some(0), "slot order: first flier wins");
    assert_shrp_flier_outcome(expected, &outcome, &fliers, "slot order: both live");

    // Forced-clash family — the P13 trick (force sprite bytes to $FF)
    // pins the structures the real bytes alone would not separate.
    // dy=0, dx=0 → offset 0: forcing window byte 0 hits through the first
    // test with a clean second column.
    let mut bitmap = [0u8; 10];
    bitmap[0] = 0x7f;
    let fliers = [
        flier_rec(2, flier_old_y, x_column, 0, 1),
        Flier::default(),
        Flier::default(),
        Flier::default(),
    ];
    let outcome = run_shrp_flier(&shrp, &fliers, &bitmap, &[(0, 0xff)]);
    let expected = rules::shrapnel_hits_flier(&shrp, &fliers, &bitmap, &outcome.bitmaps);
    assert_eq!(expected, Some(0), "forced: first test column");
    assert_shrp_flier_outcome(expected, &outcome, &fliers, "forced: first test column");
    // Second test only: forcing window byte 1 hits through the second test
    // with a clean first column.
    bitmap[0] = 0;
    bitmap[1] = 0x7f;
    let outcome = run_shrp_flier(&shrp, &fliers, &bitmap, &[(1, 0xff)]);
    let expected = rules::shrapnel_hits_flier(&shrp, &fliers, &bitmap, &outcome.bitmaps);
    assert_eq!(expected, Some(0), "forced: second test column");
    assert_shrp_flier_outcome(expected, &outcome, &fliers, "forced: second test column");
    // Offset 3 ("right edge"): the second test never runs — forcing its
    // byte (4) misses; forcing the first test's byte (3) hits.
    let shifted = Shrapnel {
        x_column: 13,
        y: flier_old_y,
        status: 3,
        ..Shrapnel::default()
    };
    bitmap[0] = 0;
    bitmap[1] = 0x7f;
    let outcome = run_shrp_flier(&shifted, &fliers, &bitmap, &[(4, 0xff)]);
    let expected = rules::shrapnel_hits_flier(&shifted, &fliers, &bitmap, &outcome.bitmaps);
    assert_eq!(expected, None, "forced: right edge skips the second test");
    assert_shrp_flier_outcome(
        expected,
        &outcome,
        &fliers,
        "forced: right edge skips the second test",
    );
    bitmap[0] = 0x7f;
    let outcome = run_shrp_flier(&shifted, &fliers, &bitmap, &[(3, 0xff)]);
    let expected = rules::shrapnel_hits_flier(&shifted, &fliers, &bitmap, &outcome.bitmaps);
    assert_eq!(expected, Some(0), "forced: right edge first test hits");
    assert_shrp_flier_outcome(
        expected,
        &outcome,
        &fliers,
        "forced: right edge first test hits",
    );
    // Flier below (dy = $FF): fragment row 1 meets flier row 0. With
    // dx = -1 the initial offset is -1: the first test is skipped and the
    // second test walks window byte 0 against fragment byte 3.
    let below = Shrapnel {
        x_column: 9,
        y: 49,
        status: 3,
        ..Shrapnel::default()
    };
    bitmap[2] = 0;
    bitmap[3] = 0x7f;
    let outcome = run_shrp_flier(&below, &fliers, &bitmap, &[(0, 0xff)]);
    let expected = rules::shrapnel_hits_flier(&below, &fliers, &bitmap, &outcome.bitmaps);
    assert_eq!(expected, Some(0), "forced: negative offset second test");
    assert_shrp_flier_outcome(
        expected,
        &outcome,
        &fliers,
        "forced: negative offset second test",
    );
    // Overshoot region: dy=9, dx=3 → offset 93, one step only. Forcing
    // window bytes 93/94 hits past the 40-byte sub-image.
    let overshoot = Shrapnel {
        x_column: 13,
        y: 59,
        status: 3,
        ..Shrapnel::default()
    };
    bitmap[0] = 0x7f;
    bitmap[1] = 0;
    let outcome = run_shrp_flier(&overshoot, &fliers, &bitmap, &[(93, 0xff)]);
    let expected = rules::shrapnel_hits_flier(&overshoot, &fliers, &bitmap, &outcome.bitmaps);
    assert_eq!(expected, Some(0), "forced: overshoot first test");
    assert_shrp_flier_outcome(expected, &outcome, &fliers, "forced: overshoot first test");
    bitmap[0] = 0;
    bitmap[1] = 0x7f;
    let outcome = run_shrp_flier(&overshoot, &fliers, &bitmap, &[(94, 0xff)]);
    let expected = rules::shrapnel_hits_flier(&overshoot, &fliers, &bitmap, &outcome.bitmaps);
    assert_eq!(expected, Some(0), "forced: overshoot second test");
    assert_shrp_flier_outcome(expected, &outcome, &fliers, "forced: overshoot second test");
    // Early termination: dy=4 → offset 40, one step only — forcing the
    // second step's window byte (44) against a fragment bit in the second
    // step's column must miss.
    let early = Shrapnel {
        x_column,
        y: 54,
        status: 3,
        ..Shrapnel::default()
    };
    bitmap[0] = 0;
    bitmap[1] = 0;
    bitmap[2] = 0x7f;
    let outcome = run_shrp_flier(&early, &fliers, &bitmap, &[(44, 0xff)]);
    let expected = rules::shrapnel_hits_flier(&early, &fliers, &bitmap, &outcome.bitmaps);
    assert_eq!(expected, None, "forced: early termination");
    assert_shrp_flier_outcome(expected, &outcome, &fliers, "forced: early termination");
    bitmap[2] = 0;
    bitmap[0] = 0x7f;
    let outcome = run_shrp_flier(&early, &fliers, &bitmap, &[(40, 0xff)]);
    let expected = rules::shrapnel_hits_flier(&early, &fliers, &bitmap, &outcome.bitmaps);
    assert_eq!(
        expected,
        Some(0),
        "forced: early termination first step hits"
    );
    assert_shrp_flier_outcome(
        expected,
        &outcome,
        &fliers,
        "forced: early termination first step hits",
    );
}

#[test]
fn flier_shot_rule_matches_test_flier_shot() {
    // The flier candidate sits at column 2, old row 50; the shell enters at
    // pixel 7 (column 2, mask $01). Every run compares the rule with the
    // machine, and the stimulus pins the intent: the target-byte zero and
    // the mask miss must miss, the target-offset hit must hit, and the
    // neighbour probe (target+1 forced, target zeroed) must miss — a
    // diagonal-reading model would hit there instead. Gate-rejecting
    // combinations never read the window at all.
    let old_y = 50u8;
    let shell_x = 7u16;
    let mut runs = 0u32;
    for dy in [0u8, 1, 9, 10, 0x80, 0xff] {
        for xdiff in [0u8, 3, 4, 0xff] {
            let in_window = dy < 10 && xdiff < 4;
            let shell_y = old_y.wrapping_add(dy);
            let target = (usize::from(dy) * 4 + usize::from(xdiff)) % rules::FLIER_SUB_IMAGE;
            for old_status in [2u8, 4, 6, 8] {
                for pattern in ["zero", "hit", "neighbour", "mask-miss"] {
                    let fliers = [
                        shell_flier(old_status, old_y, 2u8.wrapping_sub(xdiff), 0, 1, 3, 5),
                        Flier::default(),
                        Flier::default(),
                        Flier::default(),
                    ];
                    let pokes: Vec<(usize, u8)> = if !in_window {
                        Vec::new()
                    } else {
                        let mut pokes = vec![(
                            target,
                            match pattern {
                                "hit" => 0xff,
                                "mask-miss" => 0x02,
                                _ => 0x00,
                            },
                        )];
                        if pattern == "neighbour" {
                            pokes.push(((target + 1) % rules::FLIER_SUB_IMAGE, 0xff));
                        }
                        pokes
                    };
                    let outcome = run_flier_shot(shell_x, shell_y, &fliers, &pokes);
                    let expected =
                        rules::shell_hits_flier(shell_x, shell_y, &fliers, &outcome.bitmaps);
                    let want = match (in_window, pattern) {
                        (true, "hit") => Some(0u8),
                        _ => None,
                    };
                    let ctx = format!(
                        "dy={dy:#04x} xdiff={xdiff:#04x} old_status={old_status:#04x} pattern={pattern}"
                    );
                    assert_eq!(expected, want, "{ctx}: rule vs stimulus intent");
                    assert_flier_shot_outcome(expected, &outcome, &fliers, &ctx);
                    runs += 1;
                }
            }
        }
    }

    // Sub-image selection: every old_x_pixel offset into the set (the
    // 40-byte stride of `flier_bmp_off`), hit and zero at the target.
    for old_x_pixel in 0..=6u8 {
        for (pattern, value) in [("hit", 0xffu8), ("zero", 0x00)] {
            let fliers = [
                shell_flier(2, old_y, 2, old_x_pixel, 1, 3, 5),
                Flier::default(),
                Flier::default(),
                Flier::default(),
            ];
            let outcome = run_flier_shot(shell_x, old_y, &fliers, &[(0, value)]);
            let expected = rules::shell_hits_flier(shell_x, old_y, &fliers, &outcome.bitmaps);
            let want = if pattern == "hit" { Some(0u8) } else { None };
            let ctx = format!("old_x_pixel={old_x_pixel} pattern={pattern}");
            assert_eq!(expected, want, "{ctx}: rule vs stimulus intent");
            assert_flier_shot_outcome(expected, &outcome, &fliers, &ctx);
            runs += 1;
        }
    }

    // Overshoot trap: the corner dy=9, xdiff=3 reads offset 39 — the last
    // byte of the sub-image (shell pixel 28, column 5, against column 2).
    // Forcing it hits; zeroing it while forcing the byte past the
    // sub-image (offset 40 — the next set's head for old_x_pixel 6) must
    // miss: the shell test never over-reads, unlike the $5552 sweep.
    let corner = [
        shell_flier(2, old_y, 2, 6, 1, 3, 5),
        Flier::default(),
        Flier::default(),
        Flier::default(),
    ];
    let corner_x = 28u16;
    let outcome = run_flier_shot(corner_x, old_y + 9, &corner, &[(39, 0xff)]);
    let expected = rules::shell_hits_flier(corner_x, old_y + 9, &corner, &outcome.bitmaps);
    assert_eq!(expected, Some(0), "forced: corner offset 39 hits");
    assert_flier_shot_outcome(expected, &outcome, &corner, "forced: corner offset 39 hits");
    runs += 1;
    let outcome = run_flier_shot(corner_x, old_y + 9, &corner, &[(39, 0x00), (40, 0xff)]);
    let expected = rules::shell_hits_flier(corner_x, old_y + 9, &corner, &outcome.bitmaps);
    assert_eq!(expected, None, "forced: no over-read past the sub-image");
    assert_flier_shot_outcome(
        expected,
        &outcome,
        &corner,
        "forced: no over-read past the sub-image",
    );
    runs += 1;

    // Mask sweep: every pixel phase of the shell column (mask $01..$40),
    // hit with the shell's own bit, miss with its complement.
    for phase in 0..7u16 {
        let x = 7 + phase;
        for (pattern, value) in [("hit", 1u8 << phase), ("mask-miss", 0x7f ^ (1u8 << phase))] {
            let fliers = [
                shell_flier(2, old_y, 2, 0, 1, 3, 5),
                Flier::default(),
                Flier::default(),
                Flier::default(),
            ];
            let outcome = run_flier_shot(x, old_y, &fliers, &[(0, value)]);
            let expected = rules::shell_hits_flier(x, old_y, &fliers, &outcome.bitmaps);
            let want = if pattern == "hit" { Some(0u8) } else { None };
            let ctx = format!("phase={phase} pattern={pattern}");
            assert_eq!(expected, want, "{ctx}: rule vs stimulus intent");
            assert_flier_shot_outcome(expected, &outcome, &fliers, &ctx);
            runs += 1;
        }
    }

    // Multi-slot families: first hit wins (both slots clash, the later one
    // keeps its status); the scan continues past a real-byte miss (heli
    // right's first byte is $00, heli left's is $7f — no pokes); the slot
    // gates skip an inactive slot even when the later one hits.
    let clash = [
        shell_flier(2, old_y, 2, 0, 1, 3, 5),
        shell_flier(2, old_y, 2, 0, 1, 3, 5),
        Flier::default(),
        Flier::default(),
    ];
    let outcome = run_flier_shot(shell_x, old_y, &clash, &[(0, 0xff)]);
    let expected = rules::shell_hits_flier(shell_x, old_y, &clash, &outcome.bitmaps);
    assert_eq!(expected, Some(0), "forced: first hit wins");
    assert_flier_shot_outcome(expected, &outcome, &clash, "forced: first hit wins");
    runs += 1;

    let real_bytes = [
        shell_flier(2, old_y, 2, 0, 1, 3, 5),
        shell_flier(4, old_y, 2, 0, 1, 3, 5),
        Flier::default(),
        Flier::default(),
    ];
    let outcome = run_flier_shot(shell_x, old_y, &real_bytes, &[]);
    let expected = rules::shell_hits_flier(shell_x, old_y, &real_bytes, &outcome.bitmaps);
    assert_eq!(
        expected,
        Some(1),
        "forced: real-byte miss continues to slot 1"
    );
    assert_flier_shot_outcome(
        expected,
        &outcome,
        &real_bytes,
        "forced: real-byte miss continues",
    );
    runs += 1;

    for gated in [
        shell_flier(0, old_y, 2, 0, 1, 3, 5),
        shell_flier(2, old_y, 2, 0, 0, 3, 5),
    ] {
        let fliers = [
            gated,
            shell_flier(4, old_y, 2, 0, 1, 3, 5),
            Flier::default(),
            Flier::default(),
        ];
        let outcome = run_flier_shot(shell_x, old_y, &fliers, &[]);
        let expected = rules::shell_hits_flier(shell_x, old_y, &fliers, &outcome.bitmaps);
        assert_eq!(
            expected,
            Some(1),
            "forced: slot gate skips the inactive slot"
        );
        assert_flier_shot_outcome(expected, &outcome, &fliers, "forced: slot gate skips");
        runs += 1;
    }

    assert_eq!(runs, 418, "run count");
}

#[test]
fn shell_x_tables_match_the_formulas() {
    // The `$5EAC` caller converts the shell's pixel x through `xc_to_byte`
    // (`$4EDE`, column = x/7+1) and `xc_to_pixel` (`$4FF6`, mask =
    // 1 << (x % 7)) before entering `$688A`; the rule computes both by
    // formula. This pins the two agree over the whole `xposn_hi` domain
    // the entry sees.
    let m = SemanticMachine::new();
    for x in 0..256u16 {
        assert_eq!(
            m.peek(0x4ede + x),
            rules::x_pixel_to_column(x),
            "xc_to_byte[{x}]"
        );
        assert_eq!(
            m.peek(0x4ff6 + x),
            rules::x_pixel_mask(x),
            "xc_to_pixel[{x}]"
        );
    }
}

#[test]
fn flier_bitmap_tables_are_constant() {
    // The `$5552` sweep resolves the flier sprite through two constant
    // tables: `flier_bmp_off` (`$6418`, the seven sub-images at stride 40)
    // and `flier_addrs` (`$641F`, indexed by the old status byte — 2 heli
    // right, 4 heli left, 6 bomber right, 8 bomber left). This pins the
    // derivation the rule's window contract documents.
    let m = SemanticMachine::new();
    let offsets = [0x00u8, 0x28, 0x50, 0x78, 0xa0, 0xc8, 0xf0];
    for (i, want) in offsets.iter().enumerate() {
        assert_eq!(m.peek(0x6418 + i as u16), *want, "flier_bmp_off[{i}]");
    }
    let sets = [(2u16, 0x642au16), (4, 0x6542), (6, 0x665a), (8, 0x6772)];
    for (status, base) in sets {
        let lo = m.peek(0x641f + status);
        let hi = m.peek(0x6420 + status);
        assert_eq!(
            u16::from(lo) | (u16::from(hi) << 8),
            base,
            "flier_addrs[{status}]"
        );
    }
    // The sets sit back to back, 280 bytes each (7 sub-images × 4 bytes ×
    // 10 rows); the sprite heads pin the image content.
    assert_eq!(0x6542u16 - 0x642a, 280);
    assert_eq!(0x665a - 0x6542, 280);
    assert_eq!(0x6772 - 0x665a, 280);
    assert_eq!(m.peek(0x642a), 0x00);
    assert_eq!(m.peek(0x642b), 0x60);
    assert_eq!(m.peek(0x642c), 0x7f);
    assert_eq!(m.peek(0x642d), 0x00);
    assert_eq!(m.peek(0x6542), 0x7f);
    assert_eq!(m.peek(0x6543), 0x03);
}
