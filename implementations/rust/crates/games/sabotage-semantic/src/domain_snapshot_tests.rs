//! D1/D2: the domain snapshot must be a faithful, side-effect-free projection
//! of the compatibility machine, and the read-only mirror must agree with the
//! raw RAM it came from.

use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::{Bcd16, Fixed8x8, GameState};

#[test]
fn snapshot_maps_documented_ram_layout() {
    let mut m = SemanticMachine::new();

    m.poke(0x42eb, 0x34);
    m.poke(0x42ec, 0x12);
    m.poke(0x42e6, 0x78);
    m.poke(0x42e7, 0x56);
    m.poke(0x42e0, 0x05);
    m.poke(0x42e1, 0x34);
    m.poke(0x42ea, 0x30);
    m.poke(0x42e9, 0x2c);
    m.poke(0x42e8, 0xff);
    m.poke(0x60ad, 0x01);
    m.poke(0x42d5, 0x02);
    m.poke(0x42d6, 0x11);
    m.poke(0x42d7, 0x16);
    m.poke(0x42d8, 0x07);
    m.poke(0x42d9, 0x09);
    m.poke(0x42da, 0x01);
    m.poke(0x42db, 0x0c);
    m.poke(0x42dc, 0x11);
    m.poke(0x42dd, 0x22);
    m.poke(0x42de, 0x01);
    m.poke(0x42df, 0x01);
    m.poke(0x5b28, 0x01);
    m.poke(0x5b26, 0x07);
    m.poke(0x5b27, 0x01);
    m.poke(0x5b29, 0x11);
    m.poke(0x5b2a, 0x03);
    m.poke(0x5b2b, 0xa4);
    m.poke(0x5b2c, 0x02);
    m.poke(0x5b2d, 0x0f);
    m.poke(0x6429, 0x02);
    m.poke(0x6cd7, 0x03);
    m.poke(0x6cd5, 0x07);
    m.poke(0x6cd6, 0x05);
    m.poke(0x42e2, 0x34);
    m.poke(0x42e3, 0x12);
    m.poke(0x42e4, 0xcd);
    m.poke(0x42e5, 0xab);
    m.poke(0x42ed, 0x21);
    m.poke(0x42ee, 0x43);
    m.poke(0x42ef, 0x04);

    m.poke(0x42f5, 1);
    m.poke(0x42f6, 0x12);
    m.poke(0x42f7, 0x80);
    m.poke(0x42f8, 0x34);
    m.poke(0x42f9, 0x40);
    m.poke(0x42fa, 0xfe);
    m.poke(0x42fb, 0x00);
    m.poke(0x42fc, 0x02);
    m.poke(0x42fd, 0x00);

    m.poke(0x4345, 0x02);
    m.poke(0x4346, 0x40);
    m.poke(0x4347, 0x10);
    m.poke(0x4348, 0x20);
    m.poke(0x4349, 0x06);
    m.poke(0x434a, 0x50);
    m.poke(0x434b, 0x11);
    m.poke(0x434c, 0x22);
    m.poke(0x434d, 0x03);
    m.poke(0x434e, 0x00);

    m.poke(0x436d, 0xff);
    m.poke(0x436e, 0x02);
    m.poke(0x436f, 0x13);
    m.poke(0x4370, 0x64);
    m.poke(0x4371, 0x60);

    m.poke(0x43e5 + 5, 0x04);

    // Bomb slots are nine parallel arrays at $6B49..$6B5A.
    m.poke(0x6b49, 0x01);
    m.poke(0x6b4b, 0x02);
    m.poke(0x6b4d, 0x03);
    m.poke(0x6b4f, 0x04);
    m.poke(0x6b51, 0x05);
    m.poke(0x6b53, 0x06);
    m.poke(0x6b55, 0x07);
    m.poke(0x6b57, 0x08);
    m.poke(0x6b59, 0x09);
    m.poke(0x6b4a, 0x11);
    m.poke(0x6b4c, 0x12);
    m.poke(0x6b4e, 0x13);
    m.poke(0x6b50, 0x14);
    m.poke(0x6b52, 0x15);
    m.poke(0x6b54, 0x16);
    m.poke(0x6b56, 0x17);
    m.poke(0x6b58, 0x18);
    m.poke(0x6b5a, 0x19);

    for slot in 0..14u16 {
        m.poke(0x5850 + slot, 0x10 + slot as u8);
        m.poke(0x585e + slot, 0x20 + slot as u8);
        m.poke(0x586c + slot, 0x30 + slot as u8);
        m.poke(0x587a + slot, 0x40 + slot as u8);
        m.poke(0x5888 + slot, 0x50 + slot as u8);
        m.poke(0x5896 + slot, 0x60 + slot as u8);
        m.poke(0x58a4 + slot, 0x70 + slot as u8);
        m.poke(0x58b2 + slot, 0x80 + slot as u8);
        m.poke(0x58c0 + slot, 0x90 + slot as u8);
        m.poke(0x58ce + slot, 0xa0 + slot as u8);
        m.poke(0x58dc + slot, 0xb0 + slot as u8);
        m.poke(0x58ea + slot, 0xc0 + slot as u8);
    }

    let s = m.domain_snapshot();
    assert_eq!(s.score, Bcd16::new(0x34, 0x12));
    assert_eq!(s.score_value(), 1234);
    assert_eq!(s.high_score, Bcd16::new(0x78, 0x56));
    assert_eq!(s.high_score_value(), 5678);
    assert_eq!(s.difficulty, 5);
    assert_eq!(s.desired_gun_angle, 0x34);
    assert_eq!(s.current_gun_angle, 0x30);
    assert_eq!(s.old_gun_angle, 0x2c);
    assert_eq!(s.exploding_gun_counter, 0xff);
    assert!(s.gun_exploding());
    assert_eq!(s.is_steerable, 1);
    assert_eq!(s.active_bomber_count, 2);
    assert_eq!(s.drop_event_counter, 0x11);
    assert_eq!(s.flier_create_counter, 0x16);
    assert_eq!(s.button_fire_counter, 7);
    assert_eq!(s.delay_counter, 9);
    assert!(s.is_bomber_mode());
    assert_eq!(s.bomb_drop_counter, 0x0c);
    assert_eq!(s.paddle_prev, [0x11, 0x22]);
    assert_eq!(s.paddle_num, 1);
    assert_eq!(s.paddle_sel_flag, 1);
    assert_eq!(s.sabotage_side, 1);
    assert!(s.sabotage_active());
    assert_eq!(s.saboteur.horizontal_mvmt, 7);
    assert_eq!(s.saboteur.walk_in_progress, 1);
    assert_eq!(s.saboteur.walk_x_hi, 0x11);
    assert_eq!(s.saboteur.walk_x_lo, 3);
    assert_eq!(s.saboteur.walk_y, 0xa4);
    assert_eq!(s.saboteur.anim_mode, 2);
    assert_eq!(s.saboteur.extra_drop, 0x0f);
    assert_eq!(s.helicopter_count, 2);
    assert_eq!(s.active_bomb_count, 3);
    assert_eq!(s.sound_pair, [0x07, 0x05]);
    assert_eq!(s.heli_mode_counter, 0x1234);
    assert_eq!(s.rng_state, 0xabcd);
    assert_eq!(s.para_drop_threshold, 0x21);
    assert_eq!(s.flier_create_threshold, 0x43);
    assert_eq!(s.wave_counter, 4);

    let shell = s.shells[0];
    assert!(shell.is_active());
    assert_eq!(shell.x, Fixed8x8::new(0x12, 0x80));
    assert_eq!(shell.y, Fixed8x8::new(0x34, 0x40));
    assert_eq!(shell.dx, Fixed8x8::new(0xfe, 0x00));
    assert_eq!(shell.dy, Fixed8x8::new(0x02, 0x00));

    let flier = s.fliers[0];
    assert_eq!(flier.old_status, 2);
    assert_eq!(flier.old_y, 0x40);
    assert_eq!(flier.old_x_column, 0x10);
    assert_eq!(flier.old_x_pixel, 0x20);
    assert_eq!(flier.status, 6);
    assert!(flier.is_bomber());
    assert_eq!(flier.y, 0x50);
    assert_eq!(flier.x_column, 0x11);
    assert_eq!(flier.x_pixel, 0x22);
    assert_eq!(flier.x_velocity, 3);
    assert_eq!(flier.y_velocity, 0);

    let para = s.paras[0];
    assert!(para.is_active());
    assert!(para.is_freefall());
    assert_eq!(para.old_status, 2);
    assert_eq!(para.x, 0x13);
    assert_eq!(para.y, 0x64);
    assert_eq!(para.old_y, 0x60);

    assert_eq!(s.ground[5], 4);

    let bomb = s.bombs[0];
    assert!(bomb.is_active());
    assert_eq!(bomb.old_status, 1);
    assert_eq!(bomb.old_x_lo, 2);
    assert_eq!(bomb.old_x_hi, 3);
    assert_eq!(bomb.old_y, 4);
    assert_eq!(bomb.status, 5);
    assert_eq!(bomb.x_lo, 6);
    assert_eq!(bomb.x_hi, 7);
    assert_eq!(bomb.y, 8);
    assert_eq!(bomb.velocity_index, 9);

    let bomb1 = s.bombs[1];
    assert_eq!(bomb1.old_status, 0x11);
    assert_eq!(bomb1.old_x_lo, 0x12);
    assert_eq!(bomb1.old_x_hi, 0x13);
    assert_eq!(bomb1.old_y, 0x14);
    assert_eq!(bomb1.status, 0x15);
    assert_eq!(bomb1.x_lo, 0x16);
    assert_eq!(bomb1.x_hi, 0x17);
    assert_eq!(bomb1.y, 0x18);
    assert_eq!(bomb1.velocity_index, 0x19);

    let frag = s.shrapnel[3];
    assert_eq!(frag.x_pixel_x8, 0x13);
    assert_eq!(frag.x_column, 0x23);
    assert_eq!(frag.x_velocity, 0x33);
    assert_eq!(frag.y, 0x43);
    assert_eq!(frag.y_velocity, 0x53);
    assert_eq!(frag.status, 0x63);
    assert_eq!(frag.color, 0x73);
    assert_eq!(frag.old_x_pixel_x8, 0x83);
    assert_eq!(frag.old_x_column, 0x93);
    assert_eq!(frag.old_y, 0xa3);
    assert_eq!(frag.old_status, 0xb3);
    assert_eq!(frag.old_color, 0xc3);
}

#[test]
fn snapshot_is_side_effect_free() {
    let mut m = SemanticMachine::new();
    m.boot_to_title(None);
    let before = m.snapshot();
    let _ = m.domain_snapshot();
    let after = m.snapshot();
    assert_eq!(before, after);
}

#[test]
fn domain_state_mirrors_semantic_machine_for_1200_frames() {
    let mut m = SemanticMachine::new();
    assert_eq!(m.boot_to_title(Some(4321)), KEYLOOP);
    assert_eq!(m.high_score(), 4321);

    m.key_down(b'Y');
    assert_eq!(m.run_frame(400_000), MAIN);
    m.key_up();
    m.set_paddle(0, 0.35);

    let mut observed = [false; 5];
    for frame in 0..1200u32 {
        if frame % 97 == 0 {
            m.set_fire(true);
        } else if frame % 97 == 5 {
            m.set_fire(false);
        }
        if frame % 211 == 0 {
            m.key_down(b'D');
        } else if frame % 211 == 3 {
            m.key_up();
        }

        let pc = m.run_frame(400_000);
        if pc == KEYLOOP {
            break;
        }
        assert_eq!(pc, MAIN, "frame {frame} left the game loop");

        let snapshot = m.domain_snapshot();
        let state = GameState::from_snapshot(snapshot.clone());

        assert_eq!(state.score(), m.current_score() as u16);
        assert_eq!(state.high_score(), m.high_score() as u16);
        assert!(
            snapshot.score.is_valid(),
            "frame {frame}: {:?}",
            snapshot.score
        );
        assert!(
            snapshot.high_score.is_valid(),
            "frame {frame}: {:?}",
            snapshot.high_score
        );
        assert!(snapshot.difficulty <= 5, "frame {frame}");
        assert!(snapshot.wave_counter <= 5, "frame {frame}");

        for column in 0..40usize {
            assert_eq!(
                state.ground_height(column),
                Some(m.peek(0x43e5 + column as u16)),
                "frame {frame} column {column}"
            );
        }

        for (slot, shell) in snapshot.shells.iter().enumerate() {
            assert_eq!(shell.active, m.peek(0x42f5 + (slot * 9) as u16));
            observed[0] |= shell.is_active();
        }
        for (slot, flier) in snapshot.fliers.iter().enumerate() {
            assert_eq!(flier.status, m.peek(0x4345 + (slot * 10 + 4) as u16));
            assert!(matches!(flier.status, 0 | 2 | 4 | 6 | 8));
            observed[1] |= flier.is_active();
        }
        for (slot, para) in snapshot.paras.iter().enumerate() {
            assert_eq!(para.status, m.peek(0x436d + (slot * 5) as u16));
            observed[2] |= para.is_active();
        }
        for (slot, bomb) in snapshot.bombs.iter().enumerate() {
            assert_eq!(bomb.status, m.peek(0x6b51 + slot as u16));
            observed[3] |= bomb.is_active();
        }
        for (slot, frag) in snapshot.shrapnel.iter().enumerate() {
            assert_eq!(frag.status, m.peek(0x5896 + slot as u16));
            observed[4] |= frag.is_active();
        }
    }

    assert!(
        observed.iter().any(|seen| *seen),
        "1200 frames should exercise at least one entity family: {observed:?}"
    );
}
