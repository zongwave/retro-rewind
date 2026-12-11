//! D3 differential: pure `sabotage-domain` rules against the verified
//! compatibility routines.
//!
//! Each test seeds a routine entry state, runs the semantic routine to its
//! sentinel return, and compares the observable result with the pure rule.
//! This keeps the domain model honest without adding any Apple II dependency
//! to it.

use crate::SemanticMachine;
use sabotage_domain::{rules, Bcd16, Bomb, DomainSnapshot, Para};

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
