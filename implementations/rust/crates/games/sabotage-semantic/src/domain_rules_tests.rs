//! D3 differential: pure `sabotage-domain` rules against the verified
//! compatibility routines.
//!
//! Each test seeds a routine entry state, runs the semantic routine to its
//! sentinel return, and compares the observable result with the pure rule.
//! This keeps the domain model honest without adding any Apple II dependency
//! to it.

use crate::SemanticMachine;
use sabotage_domain::{rules, Bcd16, Bomb, DomainSnapshot, Para, Shrapnel, PARA_SLOTS};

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
