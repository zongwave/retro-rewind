//! Routine-level semantic implementations.
//!
//! Where `generated.rs` carries one match arm per 6502 instruction, this layer
//! reimplements a whole routine as one Rust function. It is not a higher-level
//! game rewrite: like the JavaScript idiom layer, it reproduces the original
//! bus accesses, flags and cycle count exactly, using loops and expressions
//! instead of an instruction-by-instruction stream. The frame-boundary golden
//! is unchanged.
//!
//! First family: the input routines at `$4207-$4260`, which run every frame
//! and have small, well-bounded spans.

use crate::cpu_ext::{edge, fetch_const, read_const};
use crate::generated;
use crate::ram_map::{
    ACTIVE_BOMBER_COUNT, ACTIVE_BOMB_COUNT, ADD_BOMB_SHRAPNEL_ENTRY, ADD_SHRAPNEL_ENTRY,
    BOMBER_MODE, BOMB_DROP_COUNTER, BOMB_DX_TABLE, BOMB_DY_TABLE, BOMB_OLD_STATUS, BOMB_OLD_X_HI,
    BOMB_OLD_X_LO, BOMB_OLD_Y, BOMB_SHOT_FX_ENTRY, BOMB_STATUS, BOMB_VELOCITY_INDEX, BOMB_X_HI,
    BOMB_X_LO, BOMB_Y, BUTTON_FIRE_COUNTER, CHECK_BUTTON_ENTRY, CHECK_FALL_HIT_ENTRY,
    CHECK_SABOTAGE_ANIM_WALK_RETURN, CHECK_SABOTAGE_DRAW_WALK_RETURN, CHECK_SABOTAGE_ENTRY,
    COLD_INIT_ENTRY, CP_CHECK_COUNTER, CURRENT_GUN_ANGLE, DELAY_168_ENTRY, DELAY_41K_ENTRY,
    DELAY_COUNTER, DESIRED_GUN_ANGLE, DIFFICULTY, DO_DRAW_SCORE_ENTRY, DO_UPDATES_ENTRY,
    DRAW_BOMB_BOMB_FX_RETURN, DRAW_BOMB_CHECK_COLL1, DRAW_BOMB_CHECK_COLL2, DRAW_BOMB_CHECK_COMM,
    DRAW_BOMB_ENTRY, DRAW_GUN_BASE_ENTRY, DRAW_PARA_BODY_ENTRY, DRAW_PARA_CHUTE_ENTRY,
    DRAW_PARA_NO_CHUTE_ENTRY, DRAW_SCORE_TRAMPOLINE, DRAW_SHRAP_FRAG_ENTRY,
    DRAW_WALKING_PARA_ENTRY, DROP_EVENT_COUNTER, DROP_PARA_ENTRY, ERASE_AND_START_ENTRY,
    ERASE_DRAW_FLIER_ENTRY, EXPLODE_GUN_BASE_RETURN, EXPLODE_GUN_ENTRY, EXPLODE_GUN_REDRAW_RETURN,
    EXPLODE_GUN_SHRAPNEL_RETURN, EXPLODE_PARA_ENTRY, FIRE_SHELL_ENTRY, FIRE_SHELL_SCORE_RETURN,
    FLIER_BASE, FLIER_CREATE_COUNTER, FLIER_CREATE_RAMP, FLIER_CREATE_THRESHOLD,
    FLIER_OLD_X_COLUMN, FLIER_OLD_X_PIXEL, FLIER_OLD_Y, FLIER_ROWS_TABLE, FLIER_STATUS,
    FLIER_X_COLUMN, FLIER_X_PIXEL, FLIER_X_VELOCITY, FLIER_Y, FLIER_Y_VELOCITY,
    GET_SHRAPNEL_BITMAP_ENTRY, GROUND_BASE, GROUND_CENTREWARD_LEFT_BASE,
    GROUND_CENTREWARD_RIGHT_BASE, GROUND_CENTRE_LEFT_COLUMN, GROUND_CENTRE_RIGHT_COLUMN,
    GROUND_CREST_BASE, GROUND_CREST_COLUMNS, GROUND_INIT_LAST_COLUMN, GROUND_TWIN_BASE,
    GUN_BASE_ONCE_FLAG, GUN_DESTROY_TIMER, HELI_COUNT, HELI_MODE_COUNTER, HELI_MODE_WRAP_COUNT,
    HIGH_BYTE_MASK, HIGH_SCORE_HI, HIGH_SCORE_LO, HIRES_ROW_HIGH_TABLE, HIRES_ROW_LOW_TABLE,
    INCREASE_SCORE_ENTRY, INIT_GAME_ENTRY, KBDSTRB_CLEAR, KBD_READ, LATE_CHECK_BUTTON_AGAIN_RETURN,
    LATE_CHECK_BUTTON_RETURN, LATE_CHECK_SABOTAGE_RETURN, LATE_DO_UPDATES_RETURN,
    LATE_DROP_PARA_RETURN, LATE_ENTRY, LATE_EXPLODE_GUN_RETURN, LATE_MAKE_SOUNDS_RETURN,
    LATE_NO_KEY_HIT, LATE_READ_KEYBOARD, LATE_READ_PADDLE_RETURN, LATE_SKIP_DRAW, LATE_SKIP_MOST,
    LATE_UPDATE_BOMBS_RETURN, LATE_UPDATE_GAME, LATE_UPDATE_PARAS_RETURN,
    LATE_UPDATE_SHELLS_RETURN, LOW_BYTE_MASK, MAIN_LOOP_ENTRY, MAKE_SOUNDS_ENTRY, OLD_GUN_ANGLE,
    OUTPUT_CHAR_ENTRY, PADDLE_BUTTON_READ_BASE, PADDLE_NUM, PADDLE_PREV_BASE, PADDLE_SEL_FLAG,
    PADDLE_TIMER_READ_BASE, PARA_BASE, PARA_COLLATERAL_SCORE_RETURN, PARA_DRAW_BODY_RETURN,
    PARA_DRAW_CHUTE_RETURN, PARA_DRAW_PASS, PARA_DROP_RAMP, PARA_DROP_THRESHOLD,
    PARA_ERASE_BODY_RETURN, PARA_ERASE_CHUTE_RETURN, PARA_ERASE_PASS, PARA_EXPLOSION_ARM,
    PARA_EXPLOSION_RECORD_RETURN, PARA_EXPLOSION_SCORE_RETURN, PARA_EXTRA_DROP, PARA_HORIZ_MVMT,
    PARA_NEXT_RECORD, PARA_OLD_STATUS, PARA_OLD_Y, PARA_ROW_STORE_JOIN, PARA_ROW_TABLE,
    PARA_SPRAY_RETURN, PARA_X, PARA_Y, PARWALK_X_HI, PARWALK_X_LO, PARWALK_Y, PRINT_DEC16_ENTRY,
    PRINT_DEC16_PRINT_MAYBE, PRINT_STRING_ENTRY, PRINT_TITLE_ENTRY, PTRIG_READ, READ_PADDLE_ENTRY,
    REDRAW_GUN_ENTRY, REDUCE_SCORE_ENTRY, RNG_WORD_HI, RNG_WORD_LO, SABOTAGE_SIDE, SABO_ANIM_MODE,
    SCORE_DELTA_HI, SCORE_DELTA_LO, SCORE_HI, SCORE_LO, SCORE_SHIFT_HI, SCORE_SHIFT_LO,
    SCORE_SIGNIFICANT, SELF_DESTRUCT_ENTRY, SET_TEXT_PTR_ENTRY, SET_TO_ONE, SHELL_ACTIVE,
    SHELL_DX_HI, SHELL_DX_LO, SHELL_DY_HI, SHELL_DY_LO, SHELL_PRE_BYTE, SHELL_X_HI, SHELL_X_LO,
    SHELL_Y_HI, SHELL_Y_LO, SHRAPNEL_COLOR, SHRAPNEL_OLD_COLOR, SHRAPNEL_OLD_STATUS,
    SHRAPNEL_OLD_X_COLUMN, SHRAPNEL_OLD_X_PIXEL_X8, SHRAPNEL_OLD_Y, SHRAPNEL_SPAWN_COLOR,
    SHRAPNEL_SPAWN_COLOR_REROLLS, SHRAPNEL_SPAWN_COLOR_SET, SHRAPNEL_SPAWN_COLOR_TABLE_OFFSET,
    SHRAPNEL_SPAWN_COL_HI, SHRAPNEL_SPAWN_COL_LO, SHRAPNEL_SPAWN_COUNT_TABLE,
    SHRAPNEL_SPAWN_ENTRY_X, SHRAPNEL_SPAWN_ENTRY_Y, SHRAPNEL_SPAWN_FRAGMENTS_LEFT,
    SHRAPNEL_SPAWN_FRAGMENT_TABLE, SHRAPNEL_SPAWN_KIND, SHRAPNEL_SPAWN_ROW,
    SHRAPNEL_SPAWN_SCAN_CURSOR, SHRAPNEL_SPAWN_VELOCITY_MASK, SHRAPNEL_SPAWN_XPOS_HALF,
    SHRAPNEL_SPAWN_XPOS_MASK, SHRAPNEL_SPAWN_X_VELOCITY_BIAS, SHRAPNEL_SPAWN_YPOS_HALF,
    SHRAPNEL_SPAWN_YPOS_MASK, SHRAPNEL_SPAWN_Y_VELOCITY_BIAS, SHRAPNEL_STATUS, SHRAPNEL_X_COLUMN,
    SHRAPNEL_X_PIXEL_X8, SHRAPNEL_X_VELOCITY, SHRAPNEL_Y, SHRAPNEL_Y_VELOCITY,
    SHRAP_FRAG_GATE_ENTRY, SIDE_PICK_INNER_LEFT, SIDE_PICK_INNER_RIGHT, SIDE_PICK_OUTER_LEFT,
    SIDE_PICK_OUTER_RIGHT, SIDE_PICK_WINDOW_ADDS, SOUND_EFFECT, SOUND_STEP, SPKR_TOGGLE,
    STACK_PAGE, TEST_BOMB_SHOT_ENTRY, TEST_FLIER_SHOT_C_IDX, TEST_FLIER_SHOT_C_OFF,
    TEST_FLIER_SHOT_C_PIXEL, TEST_FLIER_SHOT_C_X_HI, TEST_FLIER_SHOT_C_Y, TEST_FLIER_SHOT_ENTRY,
    TEST_FLIER_SHOT_SCORE_RETURN, TEST_FLIER_SHOT_SHRAPNEL_RETURN, TEST_PARA_SHOT_ENTRY,
    TEST_PARA_SHOT_SCORE_RETURN, TEST_PARA_SHOT_SHRAPNEL_RETURN, TEST_SHRP_HIT_FLIER_BITMAP_RETURN,
    TEST_SHRP_HIT_FLIER_ENTRY, TEST_SHRP_HIT_FLIER_SCORE_RETURN,
    TEST_SHRP_HIT_FLIER_SHRAPNEL_RETURN, TEST_SHRP_HIT_PARA_BITMAP_RETURN,
    TEST_SHRP_HIT_PARA_ENTRY, TEST_SHRP_HIT_PARA_SCORE_RETURN, TEST_SHRP_HIT_PARA_SHRAPNEL_RETURN,
    TRY_CREATE_FLIER_ENTRY, TRY_DROP_BOMB_ENTRY, TRY_DROP_PARA_ENTRY, TXTPAGE1_READ, TXTSET_READ,
    UPDATES_BUTTON_RETURN, UPDATES_FLIERS_RETURN, UPDATES_SHRAPNEL_RETURN, UPDATES_SOUND_RETURN,
    UPDATE_BOMBS_DRAW_RETURN, UPDATE_BOMBS_ENTRY, UPDATE_BOMBS_ERASE_RETURN, UPDATE_BOMBS_LOOP,
    UPDATE_BOMBS_NO_OVFL, UPDATE_BOMBS_SHRAPNEL_RETURN, UPDATE_FLIERS_ENTRY,
    UPDATE_FLIERS_ERASE_DRAW_RETURN, UPDATE_PARAS_ENTRY, UPDATE_SHELLS_ENTRY,
    UPDATE_SHELLS_TEST_BOMB_RETURN, UPDATE_SHELLS_TEST_FLIER_RETURN,
    UPDATE_SHELLS_TEST_PARA_RETURN, UPDATE_SHRAPNEL_DRAW_BITMAP_RETURN, UPDATE_SHRAPNEL_ENTRY,
    UPDATE_SHRAPNEL_ERASE_BITMAP_RETURN, UPDATE_SHRAPNEL_ERASE_FRAG_RETURN,
    UPDATE_SHRAPNEL_GATE_RETURN, UPDATE_SHRAPNEL_NO_COLL_FRAG_RETURN,
    UPDATE_SHRAPNEL_TEST_FLIER_RETURN, UPDATE_SHRAPNEL_TEST_PARA_RETURN, WALK_IN_PROGRESS,
    WARM_INIT_ENTRY, WARM_TITLE_RETURN, WAVE_COUNTER, XC_TO_BYTE_TABLE, XC_TO_PIXEL_TABLE,
};
use apple2_machine::bus::Bus;
use apple2_machine::cpu::Cpu;

/// Dispatch a routine-level implementation by entry address.
///
/// Returns `true` when the routine was executed. The routine leaves `pc` at
/// the same continuation the original instruction stream would reach, so the
/// next `step()` resumes through the normal dispatcher.
pub fn dispatch<B: Bus>(c: &mut Cpu, bus: &mut B) -> bool {
    match c.pc {
        COLD_INIT_ENTRY => cold_init(c, bus),
        WARM_INIT_ENTRY => warm_init(c, bus),
        ERASE_AND_START_ENTRY => erase_and_start(c, bus),
        DELAY_41K_ENTRY => delay_41k(c, bus),
        READ_PADDLE_ENTRY => read_paddle(c, bus),
        CHECK_BUTTON_ENTRY => check_button(c, bus),
        INCREASE_SCORE_ENTRY => increase_score(c, bus),
        REDUCE_SCORE_ENTRY => reduce_score(c, bus),
        DO_DRAW_SCORE_ENTRY => do_draw_score(c, bus),
        REDRAW_GUN_ENTRY => redraw_gun(c, bus),
        SET_TEXT_PTR_ENTRY => set_text_ptr(c, bus),
        OUTPUT_CHAR_ENTRY => output_char(c, bus),
        PRINT_DEC16_ENTRY => print_dec16(c, bus),
        PRINT_STRING_ENTRY => print_string(c, bus),
        PRINT_TITLE_ENTRY => print_title(c, bus),
        EXPLODE_GUN_ENTRY => explode_gun(c, bus),
        MAKE_SOUNDS_ENTRY => make_sounds(c, bus),
        DRAW_GUN_BASE_ENTRY => draw_gun_base(c, bus),
        INIT_GAME_ENTRY => init_game(c, bus),
        DO_UPDATES_ENTRY => do_updates(c, bus),
        MAIN_LOOP_ENTRY => main_loop(c, bus),
        TRY_DROP_PARA_ENTRY => try_drop_para(c, bus),
        TRY_DROP_BOMB_ENTRY => try_drop_bomb(c, bus),
        TRY_CREATE_FLIER_ENTRY => try_create_flier(c, bus),
        UPDATE_PARAS_ENTRY => update_paras(c, bus),
        DELAY_168_ENTRY => delay_168(c, bus),
        UPDATE_BOMBS_ENTRY => update_bombs(c, bus),
        UPDATE_FLIERS_ENTRY => update_fliers(c, bus),
        CHECK_SABOTAGE_ENTRY => check_sabotage(c, bus),
        DROP_PARA_ENTRY => drop_para(c, bus),
        EXPLODE_PARA_ENTRY => explode_para(c, bus),
        DRAW_PARA_NO_CHUTE_ENTRY => draw_para_no_chute(c, bus),
        DRAW_PARA_BODY_ENTRY => draw_para_body(c, bus),
        DRAW_BOMB_ENTRY => draw_bomb(c, bus),
        ERASE_DRAW_FLIER_ENTRY => erase_draw_flier(c, bus),
        CHECK_FALL_HIT_ENTRY => check_fall_hit(c, bus),
        ADD_SHRAPNEL_ENTRY => add_shrapnel(c, bus),
        UPDATE_SHRAPNEL_ENTRY => update_shrapnel(c, bus),
        DRAW_SHRAP_FRAG_ENTRY => draw_shrap_frag(c, bus),
        TEST_SHRP_HIT_PARA_ENTRY => test_shrp_hit_para(c, bus),
        TEST_SHRP_HIT_FLIER_ENTRY => test_shrp_hit_flier(c, bus),
        DRAW_WALKING_PARA_ENTRY => draw_walking_para(c, bus),
        BOMB_SHOT_FX_ENTRY => bomb_shot_fx(c, bus),
        ADD_BOMB_SHRAPNEL_ENTRY => add_bomb_shrapnel(c, bus),
        LATE_ENTRY => late_entry(c, bus),
        FIRE_SHELL_ENTRY => fire_shell(c, bus),
        UPDATE_SHELLS_ENTRY => update_shells(c, bus),
        TEST_BOMB_SHOT_ENTRY => test_bomb_shot(c, bus),
        TEST_PARA_SHOT_ENTRY => test_para_shot(c, bus),
        TEST_FLIER_SHOT_ENTRY => test_flier_shot(c, bus),
        _ => return false,
    }
    true
}

#[inline]
fn abs_read<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) -> u8 {
    let elo = fetch_const(c, bus, (base & 0xff) as u8);
    let ehi = fetch_const(c, bus, (base >> 8) as u8);
    bus.read(((ehi as u16) << 8) | elo as u16)
}

#[inline]
fn abs_write<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16, v: u8) {
    let elo = fetch_const(c, bus, (base & 0xff) as u8);
    let ehi = fetch_const(c, bus, (base >> 8) as u8);
    bus.write(((ehi as u16) << 8) | elo as u16, v);
}

#[inline]
fn abs_x_read<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) -> u8 {
    let elo = fetch_const(c, bus, (base & 0xff) as u8);
    let ehi = fetch_const(c, bus, (base >> 8) as u8);
    let eb = ((ehi as u16) << 8) | elo as u16;
    let ea = eb.wrapping_add(c.x as u16);
    if (ea & HIGH_BYTE_MASK) != (eb & HIGH_BYTE_MASK) {
        let _ = bus.read((eb & HIGH_BYTE_MASK) | (ea & LOW_BYTE_MASK));
    }
    bus.read(ea)
}

/// Taken-branch tail: opcode and operand have already been fetched, `pc`
/// points at the next instruction, and `off` is the unsigned 16-bit operand.
#[inline]
fn branch_taken<B: Bus>(c: &mut Cpu, bus: &mut B, off: u16, dummy: u8) {
    bus.taken_branch();
    let _ = read_const(bus, c.pc, dummy);
    let t = c.pc.wrapping_add(off);
    if (t & HIGH_BYTE_MASK) != (c.pc & HIGH_BYTE_MASK) {
        let _ = bus.read((c.pc & HIGH_BYTE_MASK) | (t & LOW_BYTE_MASK));
    }
    c.pc = t;
}

#[inline]
fn do_rts<B: Bus>(c: &mut Cpu, bus: &mut B, opcode: u8, dummy: u8) {
    let _ = fetch_const(c, bus, opcode);
    let _ = read_const(bus, c.pc, dummy);
    let _ = bus.read(STACK_PAGE | c.sp as u16);
    let lo = c.pull(bus);
    let hi = c.pull(bus);
    c.pc = ((hi as u16) << 8) | lo as u16;
    let _ = bus.read(c.pc);
    c.pc = c.pc.wrapping_add(1);
    edge(c);
}

/// `$4000-$400E`: clear current score and high score, then fall through into
/// `warm_init` at `$400E` (the dispatcher picks it up on the next step).
fn cold_init<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_imm(c, bus, 0x00);
    sta_abs(c, bus, SCORE_LO);
    sta_abs(c, bus, SCORE_HI);
    sta_abs(c, bus, HIGH_SCORE_LO);
    sta_abs(c, bus, HIGH_SCORE_HI);
}

/// `$400E-$4044`: promote the current score to the high score when it wins,
/// redraw the title page, latch text mode and prime the key-wait delay.  The
/// `$4039` DEX/BNE pause loop stays in the generated stream.
fn warm_init<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_abs(c, bus, SCORE_HI);
    cmp_abs(c, bus, HIGH_SCORE_HI);
    let mut new_high = false;
    if !branch_rel(c, bus, 0x90, 0x16, !c.c, 0xD0) {
        if !branch_rel(c, bus, 0xD0, 0x08, !c.z, 0xAD) {
            lda_abs(c, bus, SCORE_LO);
            cmp_abs(c, bus, HIGH_SCORE_LO);
            if !branch_rel(c, bus, 0x90, 0x0C, !c.c, 0xAD) {
                new_high = true;
            }
        } else {
            new_high = true;
        }
    }
    if new_high {
        lda_abs(c, bus, SCORE_HI);
        sta_abs(c, bus, HIGH_SCORE_HI);
        lda_abs(c, bus, SCORE_LO);
        sta_abs(c, bus, HIGH_SCORE_LO);
    }
    jsr_abs(c, bus, PRINT_TITLE_ENTRY);
    print_title(c, bus);
    if c.pc != WARM_TITLE_RETURN {
        return;
    }
    lda_abs(c, bus, TXTSET_READ);
    lda_abs(c, bus, TXTPAGE1_READ);
    ldy_imm(c, bus, 0x00);
    ldx_imm(c, bus, 0x00);
}

/// `$42BC-$42D5`: wipe four pages starting at `$1D00` through the `($74),Y`
/// pointer, then jump into `cold_init`.
fn erase_and_start<B: Bus>(c: &mut Cpu, bus: &mut B) {
    ldx_imm(c, bus, 0x03);
    lda_imm(c, bus, 0x1D);
    sta_zp(c, bus, 0x75);
    lda_imm(c, bus, 0x00);
    sta_zp(c, bus, 0x74);
    ldy_imm(c, bus, 0x00);
    loop {
        loop {
            sta_ind_y(c, bus, 0x74);
            iny(c, bus, 0xD0);
            if !branch_rel(c, bus, 0xD0, 0xFB, !c.z, 0xE6) {
                break;
            }
        }
        inc_zp(c, bus, 0x75);
        dex(c, bus, 0xD0);
        if !branch_rel(c, bus, 0xD0, 0xF6, !c.z, 0x4C) {
            break;
        }
    }
    jmp_abs(c, bus, COLD_INIT_ENTRY);
}

/// `$4207-$4211`: 32x256 nested busy-wait.
fn delay_41k<B: Bus>(c: &mut Cpu, bus: &mut B) {
    let _ = fetch_const(c, bus, 0xA0);
    let v = fetch_const(c, bus, 0x20);
    c.y = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0xA2);
    let v = fetch_const(c, bus, 0x00);
    c.x = v;
    c.nz(v);
    edge(c);

    loop {
        loop {
            let _ = fetch_const(c, bus, 0xCA);
            let _ = read_const(bus, c.pc, 0xD0);
            c.x = c.x.wrapping_sub(1);
            c.nz(c.x);
            edge(c);
            let _ = fetch_const(c, bus, 0xD0);
            let _ = fetch_const(c, bus, 0xFD);
            let taken = !c.z;
            if taken {
                branch_taken(c, bus, 0xFFFD, 0x88);
            }
            edge(c);
            if !taken {
                break;
            }
        }

        let _ = fetch_const(c, bus, 0x88);
        let _ = read_const(bus, c.pc, 0xD0);
        c.y = c.y.wrapping_sub(1);
        c.nz(c.y);
        edge(c);
        let _ = fetch_const(c, bus, 0xD0);
        let _ = fetch_const(c, bus, 0xFA);
        let taken = !c.z;
        if taken {
            branch_taken(c, bus, 0xFFFA, 0x60);
        }
        edge(c);
        if !taken {
            break;
        }
    }

    do_rts(c, bus, 0x60, 0xAE);
}

/// `$4212-$423E`: trigger the selected paddle, count until bit 7 clears, then
/// normalize the count into a gun angle.
fn read_paddle<B: Bus>(c: &mut Cpu, bus: &mut B) {
    let _ = fetch_const(c, bus, 0xAE);
    let v = abs_read(c, bus, PADDLE_NUM);
    c.x = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0xAD);
    let v = abs_read(c, bus, PTRIG_READ);
    c.a = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0xA0);
    let v = fetch_const(c, bus, 0x00);
    c.y = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0xEA);
    let _ = read_const(bus, c.pc, 0xEA);
    edge(c);
    let _ = fetch_const(c, bus, 0xEA);
    let _ = read_const(bus, c.pc, 0xBD);
    edge(c);

    let mut y_overflow = false;
    loop {
        let _ = fetch_const(c, bus, 0xBD);
        let v = abs_x_read(c, bus, PADDLE_TIMER_READ_BASE);
        c.a = v;
        c.nz(v);
        edge(c);

        let _ = fetch_const(c, bus, 0x10);
        let _ = fetch_const(c, bus, 0x04);
        let done = !c.n;
        if done {
            branch_taken(c, bus, 0x0004, 0xC8);
        }
        edge(c);
        if done {
            break;
        }

        let _ = fetch_const(c, bus, 0xC8);
        let _ = read_const(bus, c.pc, 0xD0);
        c.y = c.y.wrapping_add(1);
        c.nz(c.y);
        edge(c);

        let _ = fetch_const(c, bus, 0xD0);
        let _ = fetch_const(c, bus, 0xF8);
        let looping = !c.z;
        if looping {
            branch_taken(c, bus, 0xFFF8, 0x88);
        }
        edge(c);
        if !looping {
            y_overflow = true;
            break;
        }
    }

    if y_overflow {
        let _ = fetch_const(c, bus, 0x88);
        let _ = read_const(bus, c.pc, 0x98);
        c.y = c.y.wrapping_sub(1);
        c.nz(c.y);
        edge(c);
    }

    let _ = fetch_const(c, bus, 0x98);
    let _ = read_const(bus, c.pc, 0x4A);
    c.a = c.y;
    c.nz(c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0x4A);
    let _ = read_const(bus, c.pc, 0x4A);
    c.a = c.lsr(c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0x4A);
    let _ = read_const(bus, c.pc, 0x38);
    c.a = c.lsr(c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0x38);
    let _ = read_const(bus, c.pc, 0xE9);
    c.c = true;
    edge(c);

    let _ = fetch_const(c, bus, 0xE9);
    let v = fetch_const(c, bus, 0x08);
    c.sbc(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x10);
    let _ = fetch_const(c, bus, 0x02);
    let non_neg = !c.n;
    if non_neg {
        branch_taken(c, bus, 0x0002, 0xA9);
    }
    edge(c);
    if !non_neg {
        let _ = fetch_const(c, bus, 0xA9);
        let v = fetch_const(c, bus, 0x00);
        c.a = v;
        c.nz(v);
        edge(c);
    }

    let _ = fetch_const(c, bus, 0xC9);
    let v = fetch_const(c, bus, 0x31);
    c.cmp(c.a, v);
    edge(c);

    let _ = fetch_const(c, bus, 0x90);
    let _ = fetch_const(c, bus, 0x02);
    let not_big = !c.c;
    if not_big {
        branch_taken(c, bus, 0x0002, 0xA9);
    }
    edge(c);
    if !not_big {
        let _ = fetch_const(c, bus, 0xA9);
        let v = fetch_const(c, bus, 0x30);
        c.a = v;
        c.nz(v);
        edge(c);
    }

    let _ = fetch_const(c, bus, 0x85);
    let ea = fetch_const(c, bus, 0x74);
    bus.write(ea as u16, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0xA9);
    let v = fetch_const(c, bus, 0x30);
    c.a = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x38);
    let _ = read_const(bus, c.pc, 0xE5);
    c.c = true;
    edge(c);

    let _ = fetch_const(c, bus, 0xE5);
    let ea = fetch_const(c, bus, 0x74);
    let v = bus.read(ea as u16);
    c.sbc(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x69);
    let v = fetch_const(c, bus, 0x03);
    c.adc(v);
    edge(c);

    do_rts(c, bus, 0x60, 0xAD);
}

/// `$423F-$4260`: debounce the fire button and call `fire_shell` on a new
/// press. The JSR tail leaves `pc=$5DEA`; the continuation at `$425B` runs
/// after the callee returns, exactly as in the original stream.
fn check_button<B: Bus>(c: &mut Cpu, bus: &mut B) {
    let _ = fetch_const(c, bus, 0xAD);
    let v = abs_read(c, bus, PADDLE_SEL_FLAG);
    c.a = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0xF0);
    let _ = fetch_const(c, bus, 0x1C);
    let ret = c.z;
    if ret {
        branch_taken(c, bus, 0x001C, 0xAE);
    }
    edge(c);
    if ret {
        do_rts(c, bus, 0x60, 0x00);
        return;
    }

    let _ = fetch_const(c, bus, 0xAE);
    let v = abs_read(c, bus, BUTTON_FIRE_COUNTER);
    c.x = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0xF0);
    let _ = fetch_const(c, bus, 0x07);
    let read_button = c.z;
    if read_button {
        branch_taken(c, bus, 0x0007, 0xCA);
    }
    edge(c);
    if !read_button {
        let _ = fetch_const(c, bus, 0xCA);
        let _ = read_const(bus, c.pc, 0x8E);
        c.x = c.x.wrapping_sub(1);
        c.nz(c.x);
        edge(c);

        let _ = fetch_const(c, bus, 0x8E);
        abs_write(c, bus, BUTTON_FIRE_COUNTER, c.x);
        edge(c);

        let _ = fetch_const(c, bus, 0x4C);
        let _ = fetch_const(c, bus, 0x60);
        let _ = fetch_const(c, bus, 0x42);
        c.pc = 0x4260;
        edge(c);
        do_rts(c, bus, 0x60, 0x00);
        return;
    }

    let _ = fetch_const(c, bus, 0xAE);
    let v = abs_read(c, bus, PADDLE_NUM);
    c.x = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0xBD);
    let v = abs_x_read(c, bus, PADDLE_BUTTON_READ_BASE);
    c.a = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x10);
    let _ = fetch_const(c, bus, 0x08);
    let ret = !c.n;
    if ret {
        branch_taken(c, bus, 0x0008, 0x20);
    }
    edge(c);
    if ret {
        do_rts(c, bus, 0x60, 0x00);
        return;
    }

    // jsr fire_shell, including the NMOS stack dummy read — 【P279a】 lifted this hand-inlined
    // sequence into the same named call the machine's own `$4258 JSR` row asks for.
    jsr_abs(c, bus, FIRE_SHELL_ENTRY);
}

#[inline]
fn abs_y_read<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) -> u8 {
    let elo = fetch_const(c, bus, (base & 0xff) as u8);
    let ehi = fetch_const(c, bus, (base >> 8) as u8);
    let eb = ((ehi as u16) << 8) | elo as u16;
    let ea = eb.wrapping_add(c.y as u16);
    if (ea & HIGH_BYTE_MASK) != (eb & HIGH_BYTE_MASK) {
        let _ = bus.read((eb & HIGH_BYTE_MASK) | (ea & LOW_BYTE_MASK));
    }
    bus.read(ea)
}

/// `STA abs,Y` always performs the 6502 dummy read before the store.
#[inline]
fn abs_y_write<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16, v: u8) {
    let elo = fetch_const(c, bus, (base & 0xff) as u8);
    let ehi = fetch_const(c, bus, (base >> 8) as u8);
    let eb = ((ehi as u16) << 8) | elo as u16;
    let ea = eb.wrapping_add(c.y as u16);
    let _ = bus.read((eb & HIGH_BYTE_MASK) | (ea & LOW_BYTE_MASK));
    bus.write(ea, v);
}

/// Read-modify-write `ROL abs`: the original performs a dummy write of the old
/// value before writing the rotated result.
#[inline]
fn rol_abs<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u16) {
    let elo = fetch_const(c, bus, (addr & 0xff) as u8);
    let ehi = fetch_const(c, bus, (addr >> 8) as u8);
    let ea = ((ehi as u16) << 8) | elo as u16;
    let v0 = bus.read(ea);
    bus.write(ea, v0);
    let v = c.rol(v0);
    bus.write(ea, v);
}

/// `ASL abs`: dummy write of the old value, then the shifted result.
#[inline]
fn asl_abs<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u16) {
    let _ = fetch_const(c, bus, 0x0E);
    let elo = fetch_const(c, bus, (addr & 0xff) as u8);
    let ehi = fetch_const(c, bus, (addr >> 8) as u8);
    let ea = ((ehi as u16) << 8) | elo as u16;
    let v0 = bus.read(ea);
    bus.write(ea, v0);
    let v = c.asl(v0);
    bus.write(ea, v);
    edge(c);
}

/// `ADC abs`.
#[inline]
fn adc_abs<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0x6D);
    let v = abs_read(c, bus, base);
    c.adc(v);
    edge(c);
}

/// Emulate the six bus cycles of a `JSR abs` whose callee is inlined below, ★or named
/// through [`jsr_abs`] 【P238a】 when the crate already has a name for it.
#[inline]
fn jsr_push<B: Bus>(c: &mut Cpu, bus: &mut B, lo: u8, hi: u8) {
    let _ = fetch_const(c, bus, 0x20);
    let slo = fetch_const(c, bus, lo);
    let _ = bus.read(STACK_PAGE | c.sp as u16);
    let sr = c.pc;
    c.push(bus, (sr >> 8) as u8);
    c.push(bus, (sr & 0xff) as u8);
    let shi = read_const(bus, c.pc, hi);
    c.pc = ((shi as u16) << 8) | slo as u16;
    edge(c);
}

/// ★【P238a】`JSR` into a callee the crate already **names**. The two operand bytes of the machine's
/// `JSR $addr` are that address split little-endian, so spelling them by hand at every call site was
/// a way of writing a 16-bit address that the four-digit ledger could not see: the same `$510E` was
/// a name in one line (a dispatch key, a return point) and two anonymous bytes in the next.
/// Byte-for-byte the same bus behaviour as [`jsr_push`] with the digits spelled out.
fn jsr_abs<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u16) {
    jsr_push(c, bus, addr as u8, (addr >> 8) as u8);
}

/// [`jsr_to`] for a named callee. ★It delegates rather than repeating the push-run-compare:
/// that sequence is what 【P238a】's own tooth found when it tried to copy it here — a wrapper
/// that re-implements `jsr_to` can lose the `run_to` and keep every behaviour test green, because
/// the equivalence stream enters through the callee, not through the wrapper's tail. One line,
/// one copy of the sequence.
fn jsr_to_abs<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u16, ret: u16) -> bool {
    jsr_to(c, bus, addr as u8, (addr >> 8) as u8, ret)
}

#[inline]
fn zp_read<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) -> u8 {
    let ea = fetch_const(c, bus, addr);
    bus.read(ea as u16)
}

/// `LDA zp,X`: fetch the zero-page base, dummy-read it, then read base+X
/// (the index wraps within the zero page).
#[inline]
fn zp_x_read<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) -> u8 {
    let _ = fetch_const(c, bus, 0xB5);
    let eb = fetch_const(c, bus, addr);
    let _ = bus.read(eb as u16);
    let ea = eb.wrapping_add(c.x) as u16;
    bus.read(ea)
}

#[inline]
fn zp_write<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8, v: u8) {
    let ea = fetch_const(c, bus, addr);
    bus.write(ea as u16, v);
}

/// `INC zp`: dummy write of the old value, then the incremented value.
#[inline]
fn zp_inc<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) {
    let ea = fetch_const(c, bus, addr) as u16;
    let v0 = bus.read(ea);
    bus.write(ea, v0);
    let v = v0.wrapping_add(1);
    c.nz(v);
    bus.write(ea, v);
}

/// `DEC zp`: dummy write of the old value, then the decremented value.
#[inline]
fn zp_dec<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) {
    let ea = fetch_const(c, bus, addr) as u16;
    let v0 = bus.read(ea);
    bus.write(ea, v0);
    let v = v0.wrapping_sub(1);
    c.nz(v);
    bus.write(ea, v);
}

#[inline]
fn ind_y_read<B: Bus>(c: &mut Cpu, bus: &mut B, zp: u8) -> u8 {
    let ez = fetch_const(c, bus, zp) as u16;
    let elo = bus.read(ez);
    let ehi = bus.read((ez + 1) & 0xff);
    let eb = ((ehi as u16) << 8) | elo as u16;
    let ea = eb.wrapping_add(c.y as u16);
    if (ea & HIGH_BYTE_MASK) != (eb & HIGH_BYTE_MASK) {
        let _ = bus.read((eb & HIGH_BYTE_MASK) | (ea & LOW_BYTE_MASK));
    }
    bus.read(ea)
}

#[inline]
fn ind_y_write<B: Bus>(c: &mut Cpu, bus: &mut B, zp: u8, v: u8) {
    let ez = fetch_const(c, bus, zp) as u16;
    let elo = bus.read(ez);
    let ehi = bus.read((ez + 1) & 0xff);
    let eb = ((ehi as u16) << 8) | elo as u16;
    let ea = eb.wrapping_add(c.y as u16);
    let _ = bus.read((eb & HIGH_BYTE_MASK) | (ea & LOW_BYTE_MASK));
    bus.write(ea, v);
}

/// `$4624-$469C`: XOR-erase the old gun sprite and XOR-draw the sprite for the
/// new angle. 12 rows x 4 bytes, each row XORed into HIRES at offsets $11-$14.
fn redraw_gun<B: Bus>(c: &mut Cpu, bus: &mut B) {
    let _ = fetch_const(c, bus, 0xAE);
    let v = abs_read(c, bus, OLD_GUN_ANGLE);
    c.x = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0xEC);
    let v = abs_read(c, bus, CURRENT_GUN_ANGLE);
    c.cmp(c.x, v);
    edge(c);

    let _ = fetch_const(c, bus, 0xF0);
    let _ = fetch_const(c, bus, 0x70);
    let same = c.z;
    if same {
        branch_taken(c, bus, 0x0070, 0xBC);
    }
    edge(c);
    if same {
        do_rts(c, bus, 0x60, 0x00);
        return;
    }

    let _ = fetch_const(c, bus, 0xBC);
    let v = abs_x_read(c, bus, 0x469D);
    c.y = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0xB9);
    let v = abs_y_read(c, bus, 0x46D5);
    c.a = v;
    c.nz(v);
    edge(c);
    let _ = fetch_const(c, bus, 0x85);
    zp_write(c, bus, 0x78, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0xB9);
    let v = abs_y_read(c, bus, 0x46D6);
    c.a = v;
    c.nz(v);
    edge(c);
    let _ = fetch_const(c, bus, 0x85);
    zp_write(c, bus, 0x79, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0xAE);
    let v = abs_read(c, bus, CURRENT_GUN_ANGLE);
    c.x = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0xBC);
    let v = abs_x_read(c, bus, 0x469D);
    c.y = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0xB9);
    let v = abs_y_read(c, bus, 0x46D5);
    c.a = v;
    c.nz(v);
    edge(c);
    let _ = fetch_const(c, bus, 0x85);
    zp_write(c, bus, 0x7A, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0xB9);
    let v = abs_y_read(c, bus, 0x46D6);
    c.a = v;
    c.nz(v);
    edge(c);
    let _ = fetch_const(c, bus, 0x85);
    zp_write(c, bus, 0x7B, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0xA0);
    let v = fetch_const(c, bus, 0x00);
    c.y = v;
    c.nz(v);
    edge(c);
    let _ = fetch_const(c, bus, 0x84);
    zp_write(c, bus, 0x7C, c.y);
    edge(c);

    let _ = fetch_const(c, bus, 0xA2);
    let v = fetch_const(c, bus, 0x9D);
    c.x = v;
    c.nz(v);
    edge(c);

    loop {
        let _ = fetch_const(c, bus, 0xBD);
        let v = abs_x_read(c, bus, HIRES_ROW_HIGH_TABLE);
        c.a = v;
        c.nz(v);
        edge(c);
        let _ = fetch_const(c, bus, 0x85);
        zp_write(c, bus, 0x77, c.a);
        edge(c);

        let _ = fetch_const(c, bus, 0xBD);
        let v = abs_x_read(c, bus, HIRES_ROW_LOW_TABLE);
        c.a = v;
        c.nz(v);
        edge(c);
        let _ = fetch_const(c, bus, 0x85);
        zp_write(c, bus, 0x76, c.a);
        edge(c);

        for k in 0..4u8 {
            let _ = fetch_const(c, bus, 0xA4);
            let v = zp_read(c, bus, 0x7C);
            c.y = v;
            c.nz(v);
            edge(c);

            let _ = fetch_const(c, bus, 0xB1);
            let v = ind_y_read(c, bus, 0x78);
            c.a = v;
            c.nz(v);
            edge(c);

            let _ = fetch_const(c, bus, 0x51);
            let v = ind_y_read(c, bus, 0x7A);
            c.a ^= v;
            c.nz(c.a);
            edge(c);

            let _ = fetch_const(c, bus, 0xE6);
            zp_inc(c, bus, 0x7C);
            edge(c);

            let _ = fetch_const(c, bus, 0xA0);
            let v = fetch_const(c, bus, 0x11 + k);
            c.y = v;
            c.nz(v);
            edge(c);

            let _ = fetch_const(c, bus, 0x51);
            let v = ind_y_read(c, bus, 0x76);
            c.a ^= v;
            c.nz(c.a);
            edge(c);

            let _ = fetch_const(c, bus, 0x91);
            ind_y_write(c, bus, 0x76, c.a);
            edge(c);
        }

        let _ = fetch_const(c, bus, 0xE8);
        let _ = read_const(bus, c.pc, 0xE0);
        c.x = c.x.wrapping_add(1);
        c.nz(c.x);
        edge(c);

        let _ = fetch_const(c, bus, 0xE0);
        let v = fetch_const(c, bus, 0xA9);
        c.cmp(c.x, v);
        edge(c);

        let _ = fetch_const(c, bus, 0x90);
        let _ = fetch_const(c, bus, 0xB9);
        let again = !c.c;
        if again {
            branch_taken(c, bus, 0xFFB9, 0xAD);
        }
        edge(c);
        if !again {
            break;
        }
    }

    let _ = fetch_const(c, bus, 0xAD);
    let v = abs_read(c, bus, CURRENT_GUN_ANGLE);
    c.a = v;
    c.nz(v);
    edge(c);
    let _ = fetch_const(c, bus, 0x8D);
    abs_write(c, bus, OLD_GUN_ANGLE, c.a);
    edge(c);
    do_rts(c, bus, 0x60, 0x00);
}

const SCORE_GLYPH: u16 = 0x5c9d;
const SCORE_ROW_BASES: [u16; 7] = [0x3350, 0x3750, 0x3b50, 0x3f50, 0x23d0, 0x27d0, 0x2bd0];

/// `$5C12-$5C9C`: convert the BCD score at `$42EB/$42EC` into four decimal
/// digits (MSB first) and XOR each 7-row glyph into the HIRES scoreboard.
fn do_draw_score<B: Bus>(c: &mut Cpu, bus: &mut B) {
    let _ = fetch_const(c, bus, 0xAD);
    let v = abs_read(c, bus, SCORE_LO);
    c.a = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x8D);
    abs_write(c, bus, SCORE_SHIFT_LO, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0xAD);
    let v = abs_read(c, bus, SCORE_HI);
    c.a = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x8D);
    abs_write(c, bus, SCORE_SHIFT_HI, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0xA0);
    let v = fetch_const(c, bus, 0x11);
    c.y = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0xA9);
    let v = fetch_const(c, bus, 0x00);
    c.a = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x8D);
    abs_write(c, bus, SCORE_SIGNIFICANT, c.a);
    edge(c);

    loop {
        let _ = fetch_const(c, bus, 0xA9);
        let v = fetch_const(c, bus, 0x00);
        c.a = v;
        c.nz(v);
        edge(c);

        for k in 0..4 {
            let _ = fetch_const(c, bus, 0x2E);
            rol_abs(c, bus, SCORE_SHIFT_LO);
            edge(c);
            let _ = fetch_const(c, bus, 0x2E);
            rol_abs(c, bus, SCORE_SHIFT_HI);
            edge(c);
            let _ = fetch_const(c, bus, 0x2A);
            // The last unrolled ROL A ($5C42) is followed by the ASL at $5C43,
            // so its dummy read sees 0x0A; the first three see 0x2E.
            let _ = read_const(bus, c.pc, if k < 3 { 0x2E } else { 0x0A });
            c.a = c.rol(c.a);
            edge(c);
        }

        let _ = fetch_const(c, bus, 0x0A);
        let _ = read_const(bus, c.pc, 0x0A);
        c.a = c.asl(c.a);
        edge(c);
        let _ = fetch_const(c, bus, 0x0A);
        let _ = read_const(bus, c.pc, 0x0A);
        c.a = c.asl(c.a);
        edge(c);
        let _ = fetch_const(c, bus, 0x0A);
        let _ = read_const(bus, c.pc, 0xAA);
        c.a = c.asl(c.a);
        edge(c);

        let _ = fetch_const(c, bus, 0xAA);
        let _ = read_const(bus, c.pc, 0xD0);
        c.x = c.a;
        c.nz(c.x);
        edge(c);

        let mut do_draw = false;
        let _ = fetch_const(c, bus, 0xD0);
        let _ = fetch_const(c, bus, 0x09);
        let nonzero = !c.z;
        if nonzero {
            branch_taken(c, bus, 0x0009, 0xC0);
        }
        edge(c);

        if nonzero {
            let _ = fetch_const(c, bus, 0xA9);
            let v = fetch_const(c, bus, 0x01);
            c.a = v;
            c.nz(v);
            edge(c);
            let _ = fetch_const(c, bus, 0x8D);
            abs_write(c, bus, SCORE_SIGNIFICANT, c.a);
            edge(c);
            do_draw = true;
        } else {
            let _ = fetch_const(c, bus, 0xC0);
            let v = fetch_const(c, bus, 0x14);
            c.cmp(c.y, v);
            edge(c);

            let _ = fetch_const(c, bus, 0xF0);
            let _ = fetch_const(c, bus, 0x0A);
            let at_last_digit = c.z;
            if at_last_digit {
                branch_taken(c, bus, 0x000A, 0xAD);
            }
            edge(c);

            if at_last_digit {
                do_draw = true;
            } else {
                let _ = fetch_const(c, bus, 0xAD);
                let v = abs_read(c, bus, SCORE_SIGNIFICANT);
                c.a = v;
                c.nz(v);
                edge(c);

                let _ = fetch_const(c, bus, 0xF0);
                let _ = fetch_const(c, bus, 0x44);
                let leading_zero = c.z;
                if leading_zero {
                    branch_taken(c, bus, 0x0044, 0xA9);
                }
                edge(c);

                if !leading_zero {
                    let _ = fetch_const(c, bus, 0xA9);
                    let v = fetch_const(c, bus, 0x01);
                    c.a = v;
                    c.nz(v);
                    edge(c);
                    let _ = fetch_const(c, bus, 0x8D);
                    abs_write(c, bus, SCORE_SIGNIFICANT, c.a);
                    edge(c);
                    do_draw = true;
                }
            }
        }

        if do_draw {
            for (k, &row_base) in SCORE_ROW_BASES.iter().enumerate() {
                let _ = fetch_const(c, bus, 0xBD);
                let v = abs_x_read(c, bus, SCORE_GLYPH + k as u16);
                c.a = v;
                c.nz(v);
                edge(c);

                let _ = fetch_const(c, bus, 0x59);
                let v = abs_y_read(c, bus, row_base);
                c.a ^= v;
                c.nz(c.a);
                edge(c);

                let _ = fetch_const(c, bus, 0x99);
                abs_y_write(c, bus, row_base, c.a);
                edge(c);
            }
        }

        let _ = fetch_const(c, bus, 0xC8);
        let _ = read_const(bus, c.pc, 0xC0);
        c.y = c.y.wrapping_add(1);
        c.nz(c.y);
        edge(c);

        let _ = fetch_const(c, bus, 0xC0);
        let v = fetch_const(c, bus, 0x15);
        c.cmp(c.y, v);
        edge(c);

        let _ = fetch_const(c, bus, 0x90);
        let _ = fetch_const(c, bus, 0x8A);
        let cont = !c.c;
        if cont {
            branch_taken(c, bus, 0xFF8A, 0x60);
        }
        edge(c);
        if !cont {
            break;
        }
    }

    do_rts(c, bus, 0x60, 0x00);
}

/// `$5BB8-$5BDF`: stash the BCD addend in A/X, redraw, add in decimal mode,
/// redraw. The `$42E4` eor/sta pair is the original's scratch write.
fn increase_score<B: Bus>(c: &mut Cpu, bus: &mut B) {
    let _ = fetch_const(c, bus, 0x8D);
    abs_write(c, bus, SCORE_DELTA_LO, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0x8E);
    abs_write(c, bus, SCORE_DELTA_HI, c.x);
    edge(c);

    let _ = fetch_const(c, bus, 0x4D);
    let v = abs_read(c, bus, RNG_WORD_LO);
    c.a ^= v;
    c.nz(c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0x8D);
    abs_write(c, bus, RNG_WORD_LO, c.a);
    edge(c);

    jsr_abs(c, bus, DO_DRAW_SCORE_ENTRY);
    do_draw_score(c, bus);

    let _ = fetch_const(c, bus, 0xF8);
    let _ = read_const(bus, c.pc, 0x18);
    c.d = true;
    edge(c);

    let _ = fetch_const(c, bus, 0x18);
    let _ = read_const(bus, c.pc, 0xAD);
    c.c = false;
    edge(c);

    let _ = fetch_const(c, bus, 0xAD);
    let v = abs_read(c, bus, SCORE_LO);
    c.a = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x6D);
    let v = abs_read(c, bus, SCORE_DELTA_LO);
    c.adc(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x8D);
    abs_write(c, bus, SCORE_LO, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0xAD);
    let v = abs_read(c, bus, SCORE_HI);
    c.a = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x6D);
    let v = abs_read(c, bus, SCORE_DELTA_HI);
    c.adc(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x8D);
    abs_write(c, bus, SCORE_HI, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0xD8);
    let _ = read_const(bus, c.pc, 0x20);
    c.d = false;
    edge(c);

    jsr_abs(c, bus, DO_DRAW_SCORE_ENTRY);
    do_draw_score(c, bus);

    do_rts(c, bus, 0x60, 0x00);
}

/// `$5BE6-$5C11`: subtract the BCD subtrahend in A/X, clamp at zero when the
/// subtraction borrowed, redraw before and after.
fn reduce_score<B: Bus>(c: &mut Cpu, bus: &mut B) {
    let _ = fetch_const(c, bus, 0x8D);
    abs_write(c, bus, SCORE_DELTA_LO, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0x8E);
    abs_write(c, bus, SCORE_DELTA_HI, c.x);
    edge(c);

    jsr_abs(c, bus, DO_DRAW_SCORE_ENTRY);
    do_draw_score(c, bus);

    let _ = fetch_const(c, bus, 0xF8);
    let _ = read_const(bus, c.pc, 0xAD);
    c.d = true;
    edge(c);

    let _ = fetch_const(c, bus, 0xAD);
    let v = abs_read(c, bus, SCORE_LO);
    c.a = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x38);
    let _ = read_const(bus, c.pc, 0xED);
    c.c = true;
    edge(c);

    let _ = fetch_const(c, bus, 0xED);
    let v = abs_read(c, bus, SCORE_DELTA_LO);
    c.sbc(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x8D);
    abs_write(c, bus, SCORE_LO, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0xAD);
    let v = abs_read(c, bus, SCORE_HI);
    c.a = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0xED);
    let v = abs_read(c, bus, SCORE_DELTA_HI);
    c.sbc(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x8D);
    abs_write(c, bus, SCORE_HI, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0xD8);
    let _ = read_const(bus, c.pc, 0xB0);
    c.d = false;
    edge(c);

    let _ = fetch_const(c, bus, 0xB0);
    let _ = fetch_const(c, bus, 0x08);
    let redraw = c.c;
    if redraw {
        branch_taken(c, bus, 0x0008, 0xA9);
    }
    edge(c);

    if !redraw {
        let _ = fetch_const(c, bus, 0xA9);
        let v = fetch_const(c, bus, 0x00);
        c.a = v;
        c.nz(v);
        edge(c);
        let _ = fetch_const(c, bus, 0x8D);
        abs_write(c, bus, SCORE_LO, c.a);
        edge(c);
        let _ = fetch_const(c, bus, 0x8D);
        abs_write(c, bus, SCORE_HI, c.a);
        edge(c);
    }

    jsr_abs(c, bus, DO_DRAW_SCORE_ENTRY);
    do_draw_score(c, bus);

    do_rts(c, bus, 0x60, 0xAD);
}

/// `$718A-$7199`: latch the column in `$78`, then load the text-row pointer
/// from `text_line_addrs[row*2]` into `$76/$77`.
fn set_text_ptr<B: Bus>(c: &mut Cpu, bus: &mut B) {
    let _ = fetch_const(c, bus, 0x86);
    let ea = fetch_const(c, bus, 0x78) as u16;
    bus.write(ea, c.x);
    edge(c);

    let _ = fetch_const(c, bus, 0x98);
    let _ = read_const(bus, c.pc, 0x0A);
    c.a = c.y;
    c.nz(c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0x0A);
    let _ = read_const(bus, c.pc, 0xA8);
    c.a = c.asl(c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0xA8);
    let _ = read_const(bus, c.pc, 0xB9);
    c.y = c.a;
    c.nz(c.y);
    edge(c);

    let _ = fetch_const(c, bus, 0xB9);
    let v = abs_y_read(c, bus, 0x71A3);
    c.a = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x85);
    let ea = fetch_const(c, bus, 0x76) as u16;
    bus.write(ea, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0xB9);
    let v = abs_y_read(c, bus, 0x71A4);
    c.a = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x85);
    let ea = fetch_const(c, bus, 0x77) as u16;
    bus.write(ea, c.a);
    edge(c);

    do_rts(c, bus, 0x60, 0xA4);
}

/// `$719A-$71A2`: write `A|$80` to `($76),Y`, then advance the column.
fn output_char<B: Bus>(c: &mut Cpu, bus: &mut B) {
    let _ = fetch_const(c, bus, 0xA4);
    let ea = fetch_const(c, bus, 0x78) as u16;
    let v = bus.read(ea);
    c.y = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x09);
    let v = fetch_const(c, bus, 0x80);
    c.a |= v;
    c.nz(c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0x91);
    ind_y_write(c, bus, 0x76, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0xE6);
    zp_inc(c, bus, 0x78);
    edge(c);

    do_rts(c, bus, 0x60, 0x00);
}

/// `$7160-$7165`: `CLC / ADC #$30 / JMP output_char`, inlined so the caller
/// keeps control after `output_char`'s RTS.
fn print_dec16_char<B: Bus>(c: &mut Cpu, bus: &mut B) {
    let _ = fetch_const(c, bus, 0x18);
    let _ = read_const(bus, c.pc, 0x69);
    c.c = false;
    edge(c);

    let _ = fetch_const(c, bus, 0x69);
    let v = fetch_const(c, bus, 0x30);
    c.adc(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x4C);
    let _ = fetch_const(c, bus, 0x9A);
    let _ = fetch_const(c, bus, 0x71);
    c.pc = OUTPUT_CHAR_ENTRY;
    edge(c);

    output_char(c, bus);
}

/// `$7155-$7165`: suppress leading zeroes, then print one BCD digit.
fn print_dec16_maybe<B: Bus>(c: &mut Cpu, bus: &mut B) {
    let _ = fetch_const(c, bus, 0xA6);
    let ea = fetch_const(c, bus, 0x7E) as u16;
    let v = bus.read(ea);
    c.x = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0xD0);
    let _ = fetch_const(c, bus, 0x07);
    let to_char = !c.z;
    if to_char {
        branch_taken(c, bus, 0x0007, 0x85);
    }
    edge(c);
    if to_char {
        print_dec16_char(c, bus);
        return;
    }

    let _ = fetch_const(c, bus, 0x85);
    let ea = fetch_const(c, bus, 0x7E) as u16;
    bus.write(ea, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0xC9);
    let v = fetch_const(c, bus, 0x00);
    c.cmp(c.a, v);
    edge(c);

    let _ = fetch_const(c, bus, 0xD0);
    let _ = fetch_const(c, bus, 0x01);
    let to_char = !c.z;
    if to_char {
        branch_taken(c, bus, 0x0001, 0x60);
    }
    edge(c);
    if to_char {
        print_dec16_char(c, bus);
        return;
    }

    do_rts(c, bus, 0x60, 0x18);
}

/// `$7131-$7165`: print `$7C/$7D` as four BCD digits, suppressing leading
/// zeroes except for the final digit.
fn print_dec16<B: Bus>(c: &mut Cpu, bus: &mut B) {
    let _ = fetch_const(c, bus, 0xA2);
    let v = fetch_const(c, bus, 0x00);
    c.x = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x86);
    let ea = fetch_const(c, bus, 0x7E) as u16;
    bus.write(ea, c.x);
    edge(c);

    let _ = fetch_const(c, bus, 0xA5);
    let ea = fetch_const(c, bus, 0x7D) as u16;
    let v = bus.read(ea);
    c.a = v;
    c.nz(v);
    edge(c);

    for dummy in [0x4A, 0x4A, 0x4A, 0x20] {
        let _ = fetch_const(c, bus, 0x4A);
        let _ = read_const(bus, c.pc, dummy);
        c.a = c.lsr(c.a);
        edge(c);
    }

    jsr_abs(c, bus, PRINT_DEC16_PRINT_MAYBE);
    print_dec16_maybe(c, bus);

    let _ = fetch_const(c, bus, 0xA5);
    let ea = fetch_const(c, bus, 0x7D) as u16;
    let v = bus.read(ea);
    c.a = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x29);
    let v = fetch_const(c, bus, 0x0F);
    c.a &= v;
    c.nz(c.a);
    edge(c);

    jsr_abs(c, bus, PRINT_DEC16_PRINT_MAYBE);
    print_dec16_maybe(c, bus);

    let _ = fetch_const(c, bus, 0xA5);
    let ea = fetch_const(c, bus, 0x7C) as u16;
    let v = bus.read(ea);
    c.a = v;
    c.nz(v);
    edge(c);

    for dummy in [0x4A, 0x4A, 0x4A, 0x20] {
        let _ = fetch_const(c, bus, 0x4A);
        let _ = read_const(bus, c.pc, dummy);
        c.a = c.lsr(c.a);
        edge(c);
    }

    jsr_abs(c, bus, PRINT_DEC16_PRINT_MAYBE);
    print_dec16_maybe(c, bus);

    let _ = fetch_const(c, bus, 0xA5);
    let ea = fetch_const(c, bus, 0x7C) as u16;
    let v = bus.read(ea);
    c.a = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x29);
    let v = fetch_const(c, bus, 0x0F);
    c.a &= v;
    c.nz(c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0x4C);
    let _ = fetch_const(c, bus, 0x60);
    let _ = fetch_const(c, bus, 0x71);
    c.pc = 0x7160;
    edge(c);

    print_dec16_char(c, bus);
}

/// `$7166-$7189`: print the high-bit-terminated string that follows the JSR
/// in the caller's instruction stream. The two PLAs read the caller's return
/// address as data, then the loop starts one byte later.
fn print_string<B: Bus>(c: &mut Cpu, bus: &mut B) {
    jsr_abs(c, bus, SET_TEXT_PTR_ENTRY);
    set_text_ptr(c, bus);

    let _ = fetch_const(c, bus, 0x68);
    let _ = read_const(bus, c.pc, 0x85);
    let _ = bus.read(STACK_PAGE | c.sp as u16);
    c.a = c.pull(bus);
    c.nz(c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0x85);
    let ea = fetch_const(c, bus, 0x7A) as u16;
    bus.write(ea, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0x68);
    let _ = read_const(bus, c.pc, 0x85);
    let _ = bus.read(STACK_PAGE | c.sp as u16);
    c.a = c.pull(bus);
    c.nz(c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0x85);
    let ea = fetch_const(c, bus, 0x7B) as u16;
    bus.write(ea, c.a);
    edge(c);

    loop {
        let _ = fetch_const(c, bus, 0xE6);
        zp_inc(c, bus, 0x7A);
        edge(c);

        let _ = fetch_const(c, bus, 0xD0);
        let _ = fetch_const(c, bus, 0x02);
        let no_carry = !c.z;
        if no_carry {
            branch_taken(c, bus, 0x0002, 0xE6);
        }
        edge(c);
        if !no_carry {
            let _ = fetch_const(c, bus, 0xE6);
            zp_inc(c, bus, 0x7B);
            edge(c);
        }

        let _ = fetch_const(c, bus, 0xA0);
        let v = fetch_const(c, bus, 0x00);
        c.y = v;
        c.nz(v);
        edge(c);

        let _ = fetch_const(c, bus, 0xB1);
        let v = ind_y_read(c, bus, 0x7A);
        c.a = v;
        c.nz(v);
        edge(c);

        let _ = fetch_const(c, bus, 0xF0);
        let _ = fetch_const(c, bus, 0x08);
        let bail = c.z;
        if bail {
            branch_taken(c, bus, 0x0008, 0x09);
        }
        edge(c);
        if bail {
            break;
        }

        let _ = fetch_const(c, bus, 0x09);
        let v = fetch_const(c, bus, 0x80);
        c.a |= v;
        c.nz(c.a);
        edge(c);

        jsr_abs(c, bus, OUTPUT_CHAR_ENTRY);
        output_char(c, bus);

        let _ = fetch_const(c, bus, 0x4C);
        let _ = fetch_const(c, bus, 0x6F);
        let _ = fetch_const(c, bus, 0x71);
        c.pc = 0x716F;
        edge(c);
    }

    let _ = fetch_const(c, bus, 0xA5);
    let ea = fetch_const(c, bus, 0x7B) as u16;
    let v = bus.read(ea);
    c.a = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x48);
    let _ = read_const(bus, c.pc, 0xA5);
    c.push(bus, c.a);
    edge(c);

    let _ = fetch_const(c, bus, 0xA5);
    let ea = fetch_const(c, bus, 0x7A) as u16;
    let v = bus.read(ea);
    c.a = v;
    c.nz(v);
    edge(c);

    let _ = fetch_const(c, bus, 0x48);
    let _ = read_const(bus, c.pc, 0x60);
    c.push(bus, c.a);
    edge(c);

    do_rts(c, bus, 0x60, 0x86);
}

#[inline]
fn lda_imm<B: Bus>(c: &mut Cpu, bus: &mut B, v0: u8) {
    let _ = fetch_const(c, bus, 0xA9);
    let v = fetch_const(c, bus, v0);
    c.a = v;
    c.nz(v);
    edge(c);
}

#[inline]
fn ldx_imm<B: Bus>(c: &mut Cpu, bus: &mut B, v0: u8) {
    let _ = fetch_const(c, bus, 0xA2);
    let v = fetch_const(c, bus, v0);
    c.x = v;
    c.nz(v);
    edge(c);
}

#[inline]
fn ldy_imm<B: Bus>(c: &mut Cpu, bus: &mut B, v0: u8) {
    let _ = fetch_const(c, bus, 0xA0);
    let v = fetch_const(c, bus, v0);
    c.y = v;
    c.nz(v);
    edge(c);
}

#[inline]
fn lda_abs<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0xAD);
    let v = abs_read(c, bus, base);
    c.a = v;
    c.nz(v);
    edge(c);
}

#[inline]
fn sta_zp<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) {
    let _ = fetch_const(c, bus, 0x85);
    zp_write(c, bus, addr, c.a);
    edge(c);
}

#[inline]
fn call_print_string<B: Bus>(c: &mut Cpu, bus: &mut B) {
    jsr_abs(c, bus, PRINT_STRING_ENTRY);
    print_string(c, bus);
}

#[inline]
fn call_print_dec16<B: Bus>(c: &mut Cpu, bus: &mut B) {
    jsr_abs(c, bus, PRINT_DEC16_ENTRY);
    print_dec16(c, bus);
}

/// `$6D8C-$7130`: clear the 24 text rows, then print the title, score, high
/// score and instruction page. The 24 `print_string` calls carry their string
/// inline, so each `JSR` return address is read back as the data pointer.
fn print_title<B: Bus>(c: &mut Cpu, bus: &mut B) {
    ldx_imm(c, bus, 0x2E);
    loop {
        let _ = fetch_const(c, bus, 0xBD);
        let v = abs_x_read(c, bus, 0x71A3);
        c.a = v;
        c.nz(v);
        edge(c);
        sta_zp(c, bus, 0x76);

        let _ = fetch_const(c, bus, 0xBD);
        let v = abs_x_read(c, bus, 0x71A4);
        c.a = v;
        c.nz(v);
        edge(c);
        sta_zp(c, bus, 0x77);

        lda_imm(c, bus, 0xA0);
        ldy_imm(c, bus, 0x27);

        loop {
            let _ = fetch_const(c, bus, 0x91);
            ind_y_write(c, bus, 0x76, c.a);
            edge(c);

            let _ = fetch_const(c, bus, 0x88);
            let _ = read_const(bus, c.pc, 0x10);
            c.y = c.y.wrapping_sub(1);
            c.nz(c.y);
            edge(c);

            let _ = fetch_const(c, bus, 0x10);
            let _ = fetch_const(c, bus, 0xFB);
            let taken = !c.n;
            if taken {
                branch_taken(c, bus, 0xFFFB, 0xCA);
            }
            edge(c);
            if !taken {
                break;
            }
        }

        let _ = fetch_const(c, bus, 0xCA);
        let _ = read_const(bus, c.pc, 0xCA);
        c.x = c.x.wrapping_sub(1);
        c.nz(c.x);
        edge(c);

        let _ = fetch_const(c, bus, 0xCA);
        let _ = read_const(bus, c.pc, 0x10);
        c.x = c.x.wrapping_sub(1);
        c.nz(c.x);
        edge(c);

        let _ = fetch_const(c, bus, 0x10);
        let _ = fetch_const(c, bus, 0xE9);
        let taken = !c.n;
        if taken {
            branch_taken(c, bus, 0xFFE9, 0xA2);
        }
        edge(c);
        if !taken {
            break;
        }
    }

    ldx_imm(c, bus, 0x06);
    ldy_imm(c, bus, 0x00);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x06);
    ldy_imm(c, bus, 0x01);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x05);
    ldy_imm(c, bus, 0x03);
    call_print_string(c, bus);

    lda_abs(c, bus, SCORE_HI);
    sta_zp(c, bus, 0x7D);
    lda_abs(c, bus, SCORE_LO);
    sta_zp(c, bus, 0x7C);
    call_print_dec16(c, bus);

    ldx_imm(c, bus, 0x15);
    ldy_imm(c, bus, 0x03);
    call_print_string(c, bus);

    lda_abs(c, bus, HIGH_SCORE_HI);
    sta_zp(c, bus, 0x7D);
    lda_abs(c, bus, HIGH_SCORE_LO);
    sta_zp(c, bus, 0x7C);
    call_print_dec16(c, bus);

    ldx_imm(c, bus, 0x00);
    ldy_imm(c, bus, 0x05);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x00);
    ldy_imm(c, bus, 0x06);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x00);
    ldy_imm(c, bus, 0x07);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x00);
    ldy_imm(c, bus, 0x08);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x00);
    ldy_imm(c, bus, 0x09);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x00);
    ldy_imm(c, bus, 0x0A);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x00);
    ldy_imm(c, bus, 0x0B);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x00);
    ldy_imm(c, bus, 0x0C);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x00);
    ldy_imm(c, bus, 0x0D);
    call_print_string(c, bus);

    lda_imm(c, bus, 0x2C);
    jsr_abs(c, bus, OUTPUT_CHAR_ENTRY);
    output_char(c, bus);

    ldx_imm(c, bus, 0x09);
    ldy_imm(c, bus, 0x0D);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x00);
    ldy_imm(c, bus, 0x0E);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x00);
    ldy_imm(c, bus, 0x0F);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x00);
    ldy_imm(c, bus, 0x10);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x0C);
    ldy_imm(c, bus, 0x11);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x0C);
    ldy_imm(c, bus, 0x12);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x0C);
    ldy_imm(c, bus, 0x13);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x0C);
    ldy_imm(c, bus, 0x14);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x0C);
    ldy_imm(c, bus, 0x15);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x0C);
    ldy_imm(c, bus, 0x16);
    call_print_string(c, bus);

    ldx_imm(c, bus, 0x02);
    ldy_imm(c, bus, 0x17);
    call_print_string(c, bus);

    do_rts(c, bus, 0x60, 0xA2);
}

#[inline]
fn sta_abs<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0x8D);
    abs_write(c, bus, base, c.a);
    edge(c);
}

#[inline]
fn sta_abs_x<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0x9D);
    let elo = fetch_const(c, bus, (base & 0xff) as u8);
    let ehi = fetch_const(c, bus, (base >> 8) as u8);
    let eb = ((ehi as u16) << 8) | elo as u16;
    let ea = eb.wrapping_add(c.x as u16);
    let _ = bus.read((eb & HIGH_BYTE_MASK) | (ea & LOW_BYTE_MASK));
    bus.write(ea, c.a);
    edge(c);
}

#[inline]
fn lda_abs_x<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0xBD);
    let v = abs_x_read(c, bus, base);
    c.a = v;
    c.nz(v);
    edge(c);
}

#[inline]
fn dex<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0xCA);
    let _ = read_const(bus, c.pc, dummy);
    c.x = c.x.wrapping_sub(1);
    c.nz(c.x);
    edge(c);
}

#[inline]
fn dey<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0x88);
    let _ = read_const(bus, c.pc, dummy);
    c.y = c.y.wrapping_sub(1);
    c.nz(c.y);
    edge(c);
}

#[inline]
fn iny<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0xC8);
    let _ = read_const(bus, c.pc, dummy);
    c.y = c.y.wrapping_add(1);
    c.nz(c.y);
    edge(c);
}

#[inline]
fn cpx_imm<B: Bus>(c: &mut Cpu, bus: &mut B, v0: u8) {
    let _ = fetch_const(c, bus, 0xE0);
    let v = fetch_const(c, bus, v0);
    c.cmp(c.x, v);
    edge(c);
}

#[inline]
fn cpy_imm<B: Bus>(c: &mut Cpu, bus: &mut B, v0: u8) {
    let _ = fetch_const(c, bus, 0xC0);
    let v = fetch_const(c, bus, v0);
    c.cmp(c.y, v);
    edge(c);
}

#[inline]
fn cpy_zp<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) {
    let _ = fetch_const(c, bus, 0xC4);
    let v = zp_read(c, bus, addr);
    c.cmp(c.y, v);
    edge(c);
}

#[inline]
fn cpx_zp<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) {
    let _ = fetch_const(c, bus, 0xE4);
    let v = zp_read(c, bus, addr);
    c.cmp(c.x, v);
    edge(c);
}

#[inline]
fn jmp_abs<B: Bus>(c: &mut Cpu, bus: &mut B, target: u16) {
    let _ = fetch_const(c, bus, 0x4C);
    let lo = fetch_const(c, bus, (target & 0xff) as u8);
    let hi = fetch_const(c, bus, (target >> 8) as u8);
    c.pc = ((hi as u16) << 8) | lo as u16;
    edge(c);
}

#[inline]
fn sta_ind_y<B: Bus>(c: &mut Cpu, bus: &mut B, zp: u8) {
    let _ = fetch_const(c, bus, 0x91);
    ind_y_write(c, bus, zp, c.a);
    edge(c);
}

#[inline]
fn abs_inc<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let elo = fetch_const(c, bus, (base & 0xff) as u8);
    let ehi = fetch_const(c, bus, (base >> 8) as u8);
    let ea = ((ehi as u16) << 8) | elo as u16;
    let v0 = bus.read(ea);
    bus.write(ea, v0);
    let v = v0.wrapping_add(1);
    c.nz(v);
    bus.write(ea, v);
}

/// `$6C31-$6C5A`: XOR the static gun-base bitmap into HIRES rows $AE..$A9.
fn draw_gun_base<B: Bus>(c: &mut Cpu, bus: &mut B) {
    ldx_imm(c, bus, 0xAE);
    ldy_imm(c, bus, 0x12);
    loop {
        lda_abs_x(c, bus, HIRES_ROW_HIGH_TABLE);
        sta_zp(c, bus, 0x75);
        lda_abs_x(c, bus, HIRES_ROW_LOW_TABLE);
        sta_zp(c, bus, 0x74);

        lda_imm(c, bus, 0xAA);
        let _ = fetch_const(c, bus, 0x51);
        let v = ind_y_read(c, bus, 0x74);
        c.a ^= v;
        c.nz(c.a);
        edge(c);
        sta_ind_y(c, bus, 0x74);

        iny(c, bus, 0xA9);

        lda_imm(c, bus, 0xD5);
        let _ = fetch_const(c, bus, 0x51);
        let v = ind_y_read(c, bus, 0x74);
        c.a ^= v;
        c.nz(c.a);
        edge(c);
        sta_ind_y(c, bus, 0x74);

        iny(c, bus, 0xA9);

        lda_imm(c, bus, 0x80);
        let _ = fetch_const(c, bus, 0x51);
        let v = ind_y_read(c, bus, 0x74);
        c.a ^= v;
        c.nz(c.a);
        edge(c);
        sta_ind_y(c, bus, 0x74);

        dey(c, bus, 0x88);
        dey(c, bus, 0xCA);
        dex(c, bus, 0xE0);
        cpx_imm(c, bus, 0xA9);

        let _ = fetch_const(c, bus, 0xB0);
        let _ = fetch_const(c, bus, 0xDB);
        let taken = c.c;
        if taken {
            branch_taken(c, bus, 0xFFDB, 0x60);
        }
        edge(c);
        if !taken {
            break;
        }
    }
    do_rts(c, bus, 0x60, 0x00);
}

/// `$6C06-$6C30`: zero the gun angle, redraw the gun, erase the base on the
/// first explosion, then push six shrapnel parameters and spawn the burst.
fn explode_gun<B: Bus>(c: &mut Cpu, bus: &mut B) {
    ldx_imm(c, bus, 0x00);
    stx_abs(c, bus, CURRENT_GUN_ANGLE);

    if !jsr_to_abs(c, bus, REDRAW_GUN_ENTRY, EXPLODE_GUN_REDRAW_RETURN) {
        return;
    }

    lda_abs(c, bus, GUN_BASE_ONCE_FLAG);
    let skip = !c.z;
    let _ = branch_rel(c, bus, 0xD0, 0x08, skip, 0x20);
    if !skip {
        if !jsr_to_abs(c, bus, DRAW_GUN_BASE_ENTRY, EXPLODE_GUN_BASE_RETURN) {
            return;
        }
        lda_imm(c, bus, 0x01);
        sta_abs(c, bus, GUN_BASE_ONCE_FLAG);
    }

    lda_imm(c, bus, 0x04);
    pha(c, bus, 0xA9);
    lda_imm(c, bus, 0x12);
    pha(c, bus, 0xA9);
    lda_imm(c, bus, 0x02);
    pha(c, bus, 0xA9);
    lda_imm(c, bus, 0xA4);
    pha(c, bus, 0xA9);
    lda_imm(c, bus, 0x00);
    pha(c, bus, 0xA9);
    lda_imm(c, bus, 0xFC);
    pha(c, bus, 0x20);

    if !jsr_to_abs(c, bus, ADD_SHRAPNEL_ENTRY, EXPLODE_GUN_SHRAPNEL_RETURN) {
        return;
    }
    do_rts(c, bus, 0x60, 0xA2);
}

/// `$6C5C-$6CD4`: advance the sound event, pick the per-event delay and
/// toggle the speaker for nine pulses. Saves and restores A/X/Y/status on the
/// stack exactly like the original.
fn make_sounds<B: Bus>(c: &mut Cpu, bus: &mut B) {
    php(c, bus, 0x48);
    pha(c, bus, 0x8A);
    txa(c, bus, 0x48);
    pha(c, bus, 0x98);
    tya(c, bus, 0x48);
    pha(c, bus, 0xA9);

    lda_imm(c, bus, 0x00);
    sta_zp(c, bus, 0x79);
    lda_imm(c, bus, 0x08);
    sta_zp(c, bus, 0x76);

    lda_abs(c, bus, ACTIVE_BOMB_COUNT);
    let no_force = c.z;
    let _ = branch_rel(c, bus, 0xF0, 0x0F, no_force, 0xAD);
    let mut go_play = false;
    if no_force {
        lda_abs(c, bus, SOUND_EFFECT);
        let advance = !c.n;
        let _ = branch_rel(c, bus, 0x10, 0x0A, advance, 0xAD);
        if !advance {
            lda_abs(c, bus, ACTIVE_BOMBER_COUNT);
            let play = c.z;
            let _ = branch_rel(c, bus, 0xF0, 0x30, play, 0xA9);
            if play {
                go_play = true;
            } else {
                lda_imm(c, bus, 0x09);
                sta_abs(c, bus, SOUND_EFFECT);
            }
        }
    } else {
        lda_abs(c, bus, SOUND_EFFECT);
        cmp_imm(c, bus, 0x06);
        let advance = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x17, advance, 0xA9);
        if !advance {
            lda_imm(c, bus, 0x05);
            sta_zp(c, bus, 0x79);
            sta_zp(c, bus, 0x76);
            let _ = branch_rel(c, bus, 0xD0, 0x3A, true, 0xAD);
            go_play = true;
        }
    }

    if !go_play {
        lda_abs(c, bus, SOUND_STEP);
        and_imm(c, bus, 0x0F);
        tay(c, bus, 0xAD);
        lda_abs(c, bus, SOUND_EFFECT);
        inc_abs(c, bus, SOUND_STEP);
        cpy_imm(c, bus, 0x0F);
        let lookup = !c.z;
        let _ = branch_rel(c, bus, 0xD0, 0x09, lookup, 0xA2);
        if !lookup {
            ldx_imm(c, bus, 0xFF);
            stx_abs(c, bus, SOUND_EFFECT);
            inx(c, bus, 0x8E);
            stx_abs(c, bus, SOUND_STEP);
        }
        asl_a(c, bus, 0xAA);
        tax(c, bus, 0xBD);
        lda_abs_x(c, bus, 0x6D78);
        sta_zp(c, bus, 0x77);
        lda_abs_x(c, bus, 0x6D79);
        sta_zp(c, bus, 0x78);
        lda_ind_y(c, bus, 0x77);
        sta_zp(c, bus, 0x79);
        sta_zp(c, bus, 0x76);
    }

    ldx_imm(c, bus, 0x09);
    loop {
        lda_zp(c, bus, 0x79);
        let delay = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x03, delay, 0xAD);
        if !delay {
            let _ = fetch_const(c, bus, 0xAD);
            let v = abs_read(c, bus, SPKR_TOGGLE);
            c.a = v;
            c.nz(v);
            edge(c);
        }

        ldy_zp(c, bus, 0x76);
        loop {
            nop(c, bus, 0xEA);
            nop(c, bus, 0xEA);
            nop(c, bus, 0xEA);
            nop(c, bus, 0xEA);
            nop(c, bus, 0x88);
            dey(c, bus, 0x10);
            let again = !c.n;
            if !branch_rel(c, bus, 0x10, 0xF8, again, 0xCA) {
                break;
            }
        }

        dex(c, bus, 0xD0);
        let more = !c.z;
        if !branch_rel(c, bus, 0xD0, 0xEC, more, 0x68) {
            break;
        }
    }

    pla(c, bus, 0xA8);
    tay(c, bus, 0x68);
    pla(c, bus, 0xAA);
    tax(c, bus, 0x68);
    pla(c, bus, 0x28);
    plp(c, bus, 0x60);
    do_rts(c, bus, 0x60, 0x00);
}

/// `$44DB-$453F`: try to drop a paratrooper into flier slot X. Returns
/// `false` when the `drop_para` call did not return normally.
fn try_drop_slot<B: Bus>(c: &mut Cpu, bus: &mut B) -> bool {
    lda_abs_x(c, bus, 0x45D9);
    sta_zp(c, bus, 0x7B);
    ldy_abs_x(c, bus, 0x45D5);
    sty_zp(c, bus, 0x7D);
    cpy_imm(c, bus, 0x08);
    let next = c.c;
    let _ = branch_rel(c, bus, 0xB0, 0x56, next, 0xD9);
    if next {
        return true;
    }

    cmp_abs_y(c, bus, 0x4614);
    let next = !c.c;
    let _ = branch_rel(c, bus, 0x90, 0x51, next, 0xD9);
    if next {
        return true;
    }

    cmp_abs_y(c, bus, 0x461C);
    let lr_ok = c.z;
    let _ = branch_rel(c, bus, 0xF0, 0x02, lr_ok, 0xB0);
    if !lr_ok {
        let next = c.c;
        let _ = branch_rel(c, bus, 0xB0, 0x4A, next, 0xA2);
        if next {
            return true;
        }
    }

    ldx_imm(c, bus, 0x03);
    loop {
        lda_zp(c, bus, 0x7D);
        sec(c, bus, 0xFD);
        sbc_abs_x(c, bus, 0x45D5);
        let next1 = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x3A, next1, 0x90);
        if !next1 {
            let next1 = !c.c;
            let _ = branch_rel(c, bus, 0x90, 0x38, next1, 0x0A);
            if !next1 {
                asl_a(c, bus, 0x85);
                sta_zp(c, bus, 0x7E);
                ldy_abs_x(c, bus, 0x45C9);
                let left1 = c.z;
                let _ = branch_rel(c, bus, 0xF0, 0x16, left1, 0x18);
                if left1 {
                    lda_abs_x(c, bus, 0x45D1);
                    sec(c, bus, 0xE5);
                    sbc_zp(c, bus, 0x7E);
                    let next1 = c.n;
                    let _ = branch_rel(c, bus, 0x30, 0x12, next1, 0xC5);
                    if !next1 {
                        cmp_zp(c, bus, 0x7B);
                        let next1 = !c.c;
                        let _ = branch_rel(c, bus, 0x90, 0x0E, next1, 0xBD);
                        if !next1 {
                            lda_abs_x(c, bus, 0x45CD);
                            sec(c, bus, 0xE5);
                            sbc_zp(c, bus, 0x7E);
                            let next1 = c.n;
                            let _ = branch_rel(c, bus, 0x30, 0x06, next1, 0xC5);
                            if !next1 {
                                cmp_zp(c, bus, 0x7B);
                                let next = c.z;
                                let _ = branch_rel(c, bus, 0xF0, 0x08, next, 0x90);
                                if next {
                                    return true;
                                }
                                let next = !c.c;
                                let _ = branch_rel(c, bus, 0x90, 0x06, next, 0xCA);
                                if next {
                                    return true;
                                }
                            }
                        }
                    }
                } else {
                    clc(c, bus, 0x7D);
                    adc_abs_x(c, bus, 0x45D1);
                    cmp_zp(c, bus, 0x7B);
                    let next1 = !c.c;
                    let _ = branch_rel(c, bus, 0x90, 0x28, next1, 0xA5);
                    if !next1 {
                        lda_zp(c, bus, 0x7E);
                        clc(c, bus, 0x7D);
                        adc_abs_x(c, bus, 0x45CD);
                        cmp_zp(c, bus, 0x7B);
                        let next = c.z;
                        let _ = branch_rel(c, bus, 0xF0, 0x24, next, 0x90);
                        if next {
                            return true;
                        }
                        let next = !c.c;
                        let _ = branch_rel(c, bus, 0x90, 0x22, next, 0xB0);
                        if next {
                            return true;
                        }
                        let _ = branch_rel(c, bus, 0xB0, 0x1A, c.c, 0xBD);
                    }
                }
            }
        }

        dex(c, bus, 0x10);
        let more = !c.n;
        if !branch_rel(c, bus, 0x10, 0xBB, more, 0x20) {
            break;
        }
    }

    jsr_abs(c, bus, DROP_PARA_ENTRY);
    run_to(c, bus, 0x453F);
    c.pc == 0x453F
}

/// `$441C-$454D`: decide whether to drop a paratrooper this frame. Counts
/// live paras per ground column, snapshots each flier's projected landing row
/// and span, then rotates through the four flier slots from an RNG-chosen
/// index, dropping into the first slot whose span does not collide.
fn try_drop_para<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_abs(c, bus, SABOTAGE_SIDE);
    ora_abs(c, bus, DELAY_COUNTER);
    ora_abs(c, bus, BOMBER_MODE);
    let do_try = c.z;
    let _ = branch_rel(c, bus, 0xF0, 0x01, do_try, 0x60);
    if !do_try {
        do_rts(c, bus, 0x60, 0xA2);
        return;
    }

    ldx_imm(c, bus, 0x27);
    lda_imm(c, bus, 0x00);
    loop {
        sta_abs_x(c, bus, 0x45A1);
        dex(c, bus, 0x10);
        let more = !c.n;
        if !branch_rel(c, bus, 0x10, 0xFA, more, 0xA0) {
            break;
        }
    }

    ldy_imm(c, bus, 0x00);
    loop {
        lda_abs_y(c, bus, PARA_BASE);
        ora_abs_y(c, bus, PARA_OLD_STATUS);
        let not_alive = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x06, not_alive, 0xBE);
        if !not_alive {
            ldx_abs_y(c, bus, PARA_X);
            inc_abs_x(c, bus, 0x45A1);
        }
        tya(c, bus, 0x18);
        clc(c, bus, 0x69);
        adc_imm(c, bus, 0x05);
        tay(c, bus, 0xC0);
        cpy_imm(c, bus, 0x28);
        let cont = !c.c;
        if !branch_rel(c, bus, 0x90, 0xE9, cont, 0xA2) {
            break;
        }
    }

    ldx_imm(c, bus, 0x04);
    lda_imm(c, bus, 0xFF);
    loop {
        sta_abs_x(c, bus, 0x45D4);
        dex(c, bus, 0xD0);
        let cont = !c.z;
        if !branch_rel(c, bus, 0xD0, 0xFA, cont, 0xA2) {
            break;
        }
    }

    ldx_imm(c, bus, 0x00);
    stx_zp(c, bus, 0x7A);
    loop {
        stx_zp(c, bus, 0x78);
        lda_abs_x(c, bus, FLIER_BASE);
        let next = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x56, next, 0xBC);
        if !next {
            ldy_abs_x(c, bus, FLIER_OLD_X_COLUMN);
            sty_zp(c, bus, 0x7B);
            lsr_a(c, bus, 0x29);
            and_imm(c, bus, 0x01);
            sta_zp(c, bus, 0x79);
            let leftward = c.z;
            let _ = branch_rel(c, bus, 0xF0, 0x02, leftward, 0x88);
            if !leftward {
                dey(c, bus, 0x88);
                dey(c, bus, 0xC0);
            }
            cpy_imm(c, bus, 0x00);
            let on_left = !c.n;
            let _ = branch_rel(c, bus, 0x10, 0x02, on_left, 0xA0);
            if !on_left {
                ldy_imm(c, bus, 0x00);
            }
            sty_zp(c, bus, 0x76);
            tya(c, bus, 0x18);
            clc(c, bus, 0x69);
            adc_imm(c, bus, 0x05);
            cmp_imm(c, bus, 0x28);
            let on_right = !c.c;
            let _ = branch_rel(c, bus, 0x90, 0x02, on_right, 0xA9);
            if !on_right {
                lda_imm(c, bus, 0x27);
            }
            sta_zp(c, bus, 0x77);

            ldy_abs(c, bus, WAVE_COUNTER);
            lda_abs_y(c, bus, FLIER_ROWS_TABLE);
            ldy_imm(c, bus, 0x00);
            sec(c, bus, 0xFD);
            sbc_abs_x(c, bus, FLIER_OLD_Y);
            jmp_abs(c, bus, 0x4495);
            loop {
                let iter = !c.z;
                if !branch_rel(c, bus, 0xD0, 0xFA, iter, 0xA6) {
                    break;
                }
                iny(c, bus, 0x38);
                sec(c, bus, 0xE9);
                sbc_imm(c, bus, 0x0E);
            }

            ldx_zp(c, bus, 0x7A);
            tya(c, bus, 0x9D);
            sta_abs_x(c, bus, 0x45D5);
            lda_zp(c, bus, 0x76);
            sta_abs_x(c, bus, 0x45CD);
            lda_zp(c, bus, 0x77);
            sta_abs_x(c, bus, 0x45D1);
            lda_zp(c, bus, 0x79);
            sta_abs_x(c, bus, 0x45C9);
            let rightward = !c.z;
            let _ = branch_rel(c, bus, 0xD0, 0x02, rightward, 0xA9);
            if !rightward {
                lda_imm(c, bus, 0x02);
            }
            clc(c, bus, 0x65);
            adc_zp(c, bus, 0x7B);
            sta_abs_x(c, bus, 0x45D9);
        }

        inc_zp(c, bus, 0x7A);
        lda_zp(c, bus, 0x78);
        clc(c, bus, 0x69);
        adc_imm(c, bus, 0x0A);
        tax(c, bus, 0xE0);
        cpx_imm(c, bus, 0x28);
        let cont = !c.c;
        if !branch_rel(c, bus, 0x90, 0x97, cont, 0xAD) {
            break;
        }
    }

    lda_abs(c, bus, RNG_WORD_LO);
    and_imm(c, bus, 0x1F);
    sec(c, bus, 0xE9);
    loop {
        sbc_imm(c, bus, 0x04);
        let cont = c.c;
        if !branch_rel(c, bus, 0xB0, 0xFC, cont, 0x69) {
            break;
        }
    }
    adc_imm(c, bus, 0x04);
    tax(c, bus, 0x86);
    loop {
        stx_zp(c, bus, 0x78);
        lda_abs(c, bus, RNG_WORD_HI);
        pha(c, bus, 0x2A);
        rol_a(c, bus, 0x68);
        pla(c, bus, 0x2A);
        rol_a(c, bus, 0x8D);
        sta_abs(c, bus, RNG_WORD_HI);
        if !try_drop_slot(c, bus) {
            return;
        }
        ldx_zp(c, bus, 0x78);
        inx(c, bus, 0xE0);
        cpx_imm(c, bus, 0x04);
        let lt4 = !c.c;
        let _ = branch_rel(c, bus, 0x90, 0x02, lt4, 0xA2);
        if !lt4 {
            ldx_imm(c, bus, 0x00);
        }
        dec_zp(c, bus, 0x7A);
        let cont = !c.z;
        if !branch_rel(c, bus, 0xD0, 0x83, cont, 0x60) {
            break;
        }
    }
    do_rts(c, bus, 0x60, 0xAD);
}

/// Advance the flier scan cursor at `$69AC`: `Y += 10`, and report whether the
/// cursor is still below `$28` (continue at `$6949`) or the scan is done.
#[inline]
fn bomb_scan_next<B: Bus>(c: &mut Cpu, bus: &mut B) -> bool {
    tya(c, bus, 0x18);
    clc(c, bus, 0x69);
    adc_imm(c, bus, 0x0A);
    tay(c, bus, 0xC0);
    cpy_imm(c, bus, 0x28);
    let cont = !c.c;
    branch_rel(c, bus, 0x90, 0x94, cont, 0x60)
}

/// `$6928-$69D6`: pick a free bomb slot, scan the flier table for a bomber
/// crossing a drop lane, and initialise the bomb record. Three early-outs
/// gate the routine; a slot scan finds a free bomb slot; an outer flier scan
/// (stride 10) and an inner lane scan decide whether a bomber is over the
/// drop window. On a drop the bomb record is seeded from the flier's column,
/// x position and y, and the drop counter is decremented.
fn try_drop_bomb<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_abs(c, bus, BOMBER_MODE);
    let ret = c.z;
    let _ = branch_rel(c, bus, 0xF0, 0x0A, ret, 0xAD);
    if ret {
        do_rts(c, bus, 0x60, 0xA2);
        return;
    }

    lda_abs(c, bus, DELAY_COUNTER);
    let ret = !c.z;
    let _ = branch_rel(c, bus, 0xD0, 0x05, ret, 0xAD);
    if ret {
        do_rts(c, bus, 0x60, 0xA2);
        return;
    }

    lda_abs(c, bus, BOMB_DROP_COUNTER);
    let drop = !c.z;
    let _ = branch_rel(c, bus, 0xD0, 0x01, drop, 0x60);
    if !drop {
        do_rts(c, bus, 0x60, 0xA2);
        return;
    }

    // $6938: scan the three bomb slots for a free pair ($6B49/$6B51).
    ldx_imm(c, bus, 0x02);
    loop {
        dex(c, bus, 0x30);
        let done = c.n;
        let _ = branch_rel(c, bus, 0x30, 0x78, done, 0xBD);
        if done {
            do_rts(c, bus, 0x60, 0xA6);
            return;
        }
        lda_abs_x(c, bus, BOMB_STATUS);
        ora_abs_x(c, bus, BOMB_OLD_STATUS);
        let cont = !c.z;
        if !branch_rel(c, bus, 0xD0, 0xF5, cont, 0x86) {
            break;
        }
    }

    stx_zp(c, bus, 0x76);
    ldy_imm(c, bus, 0x00);
    'flier: loop {
        // $6949: skip empty flier slots (stride 10).
        lda_abs_y(c, bus, FLIER_BASE);
        let skip = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x5E, skip, 0xB9);
        if !skip {
            // $694E: choose the drop lane by flier direction and x position.
            let mut lane = 0u8;
            let mut to_next = false;
            loop {
                if lane == 0 {
                    lda_abs_y(c, bus, FLIER_X_VELOCITY);
                    let fly_left = c.n;
                    let _ = branch_rel(c, bus, 0x30, 0x0F, fly_left, 0xB9);
                    if fly_left {
                        lane = 1;
                        continue;
                    }
                    lda_abs_y(c, bus, FLIER_OLD_X_COLUMN);
                    cmp_imm(c, bus, 0x04);
                    let next = !c.c;
                    let _ = branch_rel(c, bus, 0x90, 0x52, next, 0xC9);
                    if next {
                        to_next = true;
                        break;
                    }
                    cmp_imm(c, bus, 0x08);
                    let next = c.c;
                    let _ = branch_rel(c, bus, 0xB0, 0x4E, next, 0x69);
                    if next {
                        to_next = true;
                        break;
                    }
                    adc_imm(c, bus, 0x03);
                    let next = !c.c;
                    let _ = branch_rel(c, bus, 0x90, 0x0D, next, 0xB9);
                    if next {
                        break;
                    }
                    lane = 1;
                    continue;
                }

                lda_abs_y(c, bus, FLIER_OLD_X_COLUMN);
                cmp_imm(c, bus, 0x1C);
                let next = !c.c;
                let _ = branch_rel(c, bus, 0x90, 0x43, next, 0xC9);
                if next {
                    to_next = true;
                    break;
                }
                cmp_imm(c, bus, 0x20);
                let next = c.c;
                let _ = branch_rel(c, bus, 0xB0, 0x3F, next, 0xE9);
                if next {
                    to_next = true;
                    break;
                }
                sbc_imm(c, bus, 0x00);
                break;
            }

            if to_next {
                if !bomb_scan_next(c, bus) {
                    do_rts(c, bus, 0x60, 0xA6);
                    return;
                }
                continue 'flier;
            }

            // $696F: bomber is over the lane. Seed the drop window from the
            // flier x and check whether another flier already occupies it.
            ldx_zp(c, bus, 0x76);
            sta_abs_x(c, bus, BOMB_X_HI);
            clc(c, bus, 0x69);
            adc_imm(c, bus, 0x08);
            sta_zp(c, bus, 0x78);
            sec(c, bus, 0xE9);
            sbc_imm(c, bus, 0x0D);
            sta_zp(c, bus, 0x77);
            lda_abs_y(c, bus, FLIER_OLD_Y);
            cmp_abs(c, bus, FLIER_ROWS_TABLE);
            let drop = !c.z;
            let _ = branch_rel(c, bus, 0xD0, 0x30, drop, 0xA2);
            if !drop {
                // $6986: walk the other fliers and reject a colliding lane.
                ldx_imm(c, bus, 0x00);
                let mut to_next = false;
                loop {
                    stx_zp(c, bus, 0x74);
                    cpy_zp(c, bus, 0x74);
                    let mut advance = c.z;
                    let _ = branch_rel(c, bus, 0xF0, 0x13, advance, 0xBD);
                    if !advance {
                        lda_abs_x(c, bus, FLIER_OLD_Y);
                        cmp_abs(c, bus, FLIER_ROWS_TABLE);
                        advance = c.z;
                        let _ = branch_rel(c, bus, 0xF0, 0x0B, advance, 0xBD);
                    }
                    if !advance {
                        lda_abs_x(c, bus, FLIER_OLD_X_COLUMN);
                        cmp_zp(c, bus, 0x77);
                        let below = !c.c;
                        let _ = branch_rel(c, bus, 0x90, 0x04, below, 0xC5);
                        if !below {
                            cmp_zp(c, bus, 0x78);
                            let below = !c.c;
                            let _ = branch_rel(c, bus, 0x90, 0x0B, below, 0x8A);
                            if below {
                                to_next = true;
                            }
                        }
                    }
                    if to_next {
                        break;
                    }
                    txa(c, bus, 0x18);
                    clc(c, bus, 0x69);
                    adc_imm(c, bus, 0x0A);
                    tax(c, bus, 0xE0);
                    cpx_imm(c, bus, 0x28);
                    let cont = !c.c;
                    let _ = branch_rel(c, bus, 0x90, 0xDE, cont, 0xB0);
                    if cont {
                        continue;
                    }
                    let _ = branch_rel(c, bus, 0xB0, 0x0A, true, 0x98);
                    break;
                }
                if to_next {
                    if !bomb_scan_next(c, bus) {
                        do_rts(c, bus, 0x60, 0xA6);
                        return;
                    }
                    continue 'flier;
                }
            }

            // $69B6: commit the bomb record from the flier slot.
            ldx_zp(c, bus, 0x76);
            lda_abs_y(c, bus, FLIER_X_VELOCITY);
            sta_abs_x(c, bus, BOMB_STATUS);
            lda_abs_y(c, bus, FLIER_OLD_X_PIXEL);
            sta_abs_x(c, bus, BOMB_X_LO);
            lda_abs_y(c, bus, FLIER_OLD_Y);
            clc(c, bus, 0x69);
            adc_imm(c, bus, 0x0B);
            sta_abs_x(c, bus, BOMB_Y);
            lda_imm(c, bus, 0x00);
            sta_abs_x(c, bus, BOMB_VELOCITY_INDEX);
            dec_abs(c, bus, BOMB_DROP_COUNTER);
            do_rts(c, bus, 0x60, 0xA2);
            return;
        }

        if !bomb_scan_next(c, bus) {
            do_rts(c, bus, 0x60, 0xA6);
            return;
        }
    }
}

/// `$619A-$6276`: roll the frame rng against the spawn threshold, find a free
/// flier slot, divide the high rng byte into a lane index, then scan the flier
/// table for a same-row neighbour of the opposite type. On a clear lane it
/// seeds a helicopter (fly right) or bomber (fly left) record; a blocked lane
/// advances to the next lane and retries a bounded number of times.
fn try_create_flier<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_abs(c, bus, SABOTAGE_SIDE);
    ora_abs(c, bus, DELAY_COUNTER);
    let pending = !c.z;
    let _ = branch_rel(c, bus, 0xF0, 0x01, !pending, 0x60);
    if pending {
        do_rts(c, bus, 0x60, 0xAD);
        return;
    }

    lda_abs(c, bus, RNG_WORD_LO);
    clc(c, bus, 0x69);
    adc_imm(c, bus, 0x43);
    sta_abs(c, bus, RNG_WORD_LO);
    let inc_hi = c.c;
    let _ = branch_rel(c, bus, 0x90, 0x03, !inc_hi, 0xEE);
    if inc_hi {
        inc_abs(c, bus, RNG_WORD_HI);
    }
    cmp_abs(c, bus, FLIER_CREATE_THRESHOLD);
    let back_off = c.c;
    let _ = branch_rel(c, bus, 0xB0, 0x13, back_off, 0xA2);
    if back_off {
        do_rts(c, bus, 0x60, 0x86);
        return;
    }

    // $61B6: scan the four flier records (stride 10) for a free slot.
    ldx_imm(c, bus, 0x00);
    loop {
        lda_abs_x(c, bus, FLIER_BASE);
        ora_abs_x(c, bus, FLIER_STATUS);
        let empty = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x0A, empty, 0x8A);
        if empty {
            break;
        }
        txa(c, bus, 0x18);
        clc(c, bus, 0x69);
        adc_imm(c, bus, 0x0A);
        tax(c, bus, 0xE0);
        cpx_imm(c, bus, 0x28);
        let again = !c.c;
        let _ = branch_rel(c, bus, 0x90, 0xEF, again, 0x60);
        if again {
            continue;
        }
        do_rts(c, bus, 0x60, 0x86);
        return;
    }

    stx_zp(c, bus, 0x78);
    ldy_abs(c, bus, WAVE_COUNTER);
    iny(c, bus, 0x84);
    sty_zp(c, bus, 0x75);
    lda_imm(c, bus, 0x00);
    sta_zp(c, bus, 0x74);
    lda_abs(c, bus, RNG_WORD_HI);
    ldx_imm(c, bus, 0x08);
    loop {
        ror_zp(c, bus, 0x75);
        ror_zp(c, bus, 0x74);
        tay(c, bus, 0x38);
        sec(c, bus, 0xE5);
        sbc_zp(c, bus, 0x74);
        let gte = c.c;
        let _ = branch_rel(c, bus, 0xB0, 0x01, gte, 0x98);
        if !gte {
            tya(c, bus, 0xCA);
        }
        dex(c, bus, 0xD0);
        let div = !c.z;
        let _ = branch_rel(c, bus, 0xD0, 0xF2, div, 0x85);
        if div {
            continue;
        }
        break;
    }
    sta_zp(c, bus, 0x77);
    lda_abs(c, bus, RNG_WORD_LO);
    and_imm(c, bus, 0x01);
    sta_zp(c, bus, 0x76);
    lda_abs(c, bus, WAVE_COUNTER);
    sta_zp(c, bus, 0x79);

    'outer: loop {
        ldx_imm(c, bus, 0x00);
        let mut next_lane = false;
        loop {
            lda_abs_x(c, bus, FLIER_STATUS);
            let rec_empty = c.z;
            let _ = branch_rel(c, bus, 0xF0, 0x1C, rec_empty, 0xA4);
            if !rec_empty {
                ldy_zp(c, bus, 0x77);
                lda_abs_y(c, bus, FLIER_ROWS_TABLE);
                sec(c, bus, 0xFD);
                sbc_abs_x(c, bus, FLIER_Y);
                cmp_imm(c, bus, 0x0B);
                let mut same_row = !c.c;
                let _ = branch_rel(c, bus, 0x90, 0x04, same_row, 0xC9);
                if !same_row {
                    cmp_imm(c, bus, 0xF5);
                    same_row = c.c;
                    let _ = branch_rel(c, bus, 0x90, 0x0B, !c.c, 0xBD);
                }
                if same_row {
                    lda_abs_x(c, bus, FLIER_STATUS);
                    tay(c, bus, 0xB9);
                    lda_abs_y(c, bus, 0x6281);
                    cmp_zp(c, bus, 0x76);
                    let nl = !c.z;
                    let _ = branch_rel(c, bus, 0xD0, 0x46, nl, 0xBD);
                    if nl {
                        next_lane = true;
                    }
                }
            }
            if next_lane {
                break;
            }
            txa(c, bus, 0x18);
            clc(c, bus, 0x69);
            adc_imm(c, bus, 0x0A);
            tax(c, bus, 0xE0);
            cpx_imm(c, bus, 0x28);
            let loop1 = !c.c;
            let _ = branch_rel(c, bus, 0x90, 0xD6, loop1, 0xA6);
            if loop1 {
                continue;
            }

            // $6223: no conflicting neighbour on this lane, spawn the flier.
            ldx_zp(c, bus, 0x78);
            ldy_zp(c, bus, 0x77);
            lda_abs_y(c, bus, FLIER_ROWS_TABLE);
            sta_abs_x(c, bus, FLIER_Y);
            ldy_zp(c, bus, 0x76);
            let right = c.z;
            let _ = branch_rel(c, bus, 0xF0, 0x0F, right, 0xA9);
            if !right {
                lda_imm(c, bus, 0x26);
                sta_abs_x(c, bus, FLIER_X_COLUMN);
                lda_imm(c, bus, 0xFD);
                sta_abs_x(c, bus, FLIER_X_VELOCITY);
                lda_imm(c, bus, 0x04);
                jmp_abs(c, bus, 0x624C);
            } else {
                lda_imm(c, bus, 0xFE);
                sta_abs_x(c, bus, FLIER_X_COLUMN);
                lda_imm(c, bus, 0x03);
                sta_abs_x(c, bus, FLIER_X_VELOCITY);
                lda_imm(c, bus, 0x02);
            }
            ldy_abs(c, bus, BOMBER_MODE);
            let comm_add = !c.z;
            let _ = branch_rel(c, bus, 0xF0, 0x03, !comm_add, 0x18);
            if comm_add {
                clc(c, bus, 0x69);
                adc_imm(c, bus, 0x04);
            }
            sta_abs_x(c, bus, FLIER_STATUS);
            lda_imm(c, bus, 0x00);
            sta_abs_x(c, bus, FLIER_Y_VELOCITY);
            sta_abs_x(c, bus, FLIER_X_PIXEL);
            do_rts(c, bus, 0x60, 0xE6);
            return;
        }

        // $6260: wrap the lane, consume one retry, restart the record scan.
        inc_zp(c, bus, 0x77);
        lda_zp(c, bus, 0x77);
        cmp_abs(c, bus, WAVE_COUNTER);
        let pick = !c.c;
        let _ = branch_rel(c, bus, 0x90, 0x06, pick, 0xF0);
        if !pick {
            let pick2 = c.z;
            let _ = branch_rel(c, bus, 0xF0, 0x04, pick2, 0xA9);
            if !pick2 {
                lda_imm(c, bus, 0x00);
                sta_zp(c, bus, 0x77);
            }
        }
        dec_zp(c, bus, 0x79);
        let give_up = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x03, give_up, 0x4C);
        if give_up {
            do_rts(c, bus, 0x60, 0x00);
            return;
        }
        jmp_abs(c, bus, 0x61F7);
        continue 'outer;
    }
}

/// `$4BC3-$4BCA`: 18-iteration delay loop (`dex/inx/dex/bne`). The `inx`
/// cancels one `dex` so the loop drains one count per pass.
fn delay_168<B: Bus>(c: &mut Cpu, bus: &mut B) {
    ldx_imm(c, bus, 0x12);
    loop {
        dex(c, bus, 0xE8);
        inx(c, bus, 0xCA);
        dex(c, bus, 0xD0);
        let more = !c.z;
        if !branch_rel(c, bus, 0xD0, 0xFB, more, 0x60) {
            break;
        }
    }
    do_rts(c, bus, 0x60, 0xE8);
}

/// `$4ABE-$4BC2`: per-frame paratrooper update. Walks the five para records
/// (stride 5), ages `old_y`/`old_status`, falls a chute (+1) or free-falls a
/// bomber (+3, decaying its countdown byte), tests the column's stop row
/// against the ground table, resolves landing (safe / ground damage / plain)
/// and repaints erase-old plus draw-new through the drawing helpers. The
/// helpers whose routines are still instruction-level run through `run_to`.
fn update_paras<B: Bus>(c: &mut Cpu, bus: &mut B) {
    // P91a forensic hooks (test-only): the para segment's entry page. Everything
    // the frame's earlier work has done to the page is in it and nothing the para
    // legs are about to do is, which is the second of the census' three feeds.
    #[cfg(test)]
    crate::domain_para_gate_freshness_tests::segment_entry(bus);
    ldx_imm(c, bus, 0x00);
    stx_zp(c, bus, 0x78);
    loop {
        ldx_zp(c, bus, 0x78);
        lda_abs_x(c, bus, PARA_OLD_STATUS);
        sta_zp(c, bus, 0x7A);
        lda_abs_x(c, bus, PARA_X);
        sta_zp(c, bus, 0x7B);
        lda_abs_x(c, bus, PARA_Y);
        sta_zp(c, bus, 0x7D);
        lda_abs_x(c, bus, PARA_OLD_Y);
        sta_zp(c, bus, 0x7C);
        lda_abs_x(c, bus, PARA_Y);
        sta_abs_x(c, bus, PARA_OLD_Y);
        lda_abs_x(c, bus, PARA_BASE);
        sta_zp(c, bus, 0x79);
        sta_abs_x(c, bus, PARA_OLD_STATUS);
        let active = !c.z;
        let _ = branch_rel(c, bus, 0xD0, 0x03, active, 0x4C);
        if !active {
            jmp_abs(c, bus, PARA_ERASE_PASS);
        } else {
            let free_fall = c.n;
            let _ = branch_rel(c, bus, 0x30, 0x08, free_fall, 0x18);
            if !free_fall {
                clc(c, bus, 0xA5);
                lda_zp(c, bus, 0x7D);
                adc_imm(c, bus, 0x01);
                jmp_abs(c, bus, PARA_ROW_STORE_JOIN);
            } else {
                cmp_imm(c, bus, 0xFF);
                let no_dec = c.z;
                let _ = branch_rel(c, bus, 0xF0, 0x03, no_dec, 0xDE);
                if !no_dec {
                    dec_abs_x(c, bus, PARA_BASE);
                }
                clc(c, bus, 0xA5);
                lda_zp(c, bus, 0x7D);
                adc_imm(c, bus, 0x03);
            }

            sta_abs_x(c, bus, PARA_Y);
            ldy_zp(c, bus, 0x7B);
            lda_abs_y(c, bus, GROUND_BASE);
            tay(c, bus, 0xB9);
            lda_abs_y(c, bus, PARA_ROW_TABLE);
            cmp_abs_x(c, bus, PARA_Y);
            let erase = c.c;
            let _ = branch_rel(c, bus, 0xB0, 0x68, erase, 0x85);
            if !erase {
                sta_zp(c, bus, 0x7D);
                lda_imm(c, bus, 0x00);
                sta_abs_x(c, bus, PARA_BASE);
                sta_abs_x(c, bus, PARA_OLD_STATUS);
                ldx_zp(c, bus, 0x7B);
                lda_zp(c, bus, 0x79);
                let safe = !c.n;
                let _ = branch_rel(c, bus, 0x10, 0x49, safe, 0xBD);
                if safe {
                    // $4B6B: clean landing on a chute.
                    lda_imm(c, bus, 0x00);
                    sta_abs(c, bus, SOUND_EFFECT);
                    sta_abs(c, bus, SOUND_STEP);
                    inc_abs_x(c, bus, GROUND_BASE);
                    lda_imm(c, bus, 0xFF);
                    sta_zp(c, bus, 0x79);
                } else {
                    // $4B22: a bomber hits the ground and may take the
                    // column's ground height down with it.
                    lda_abs_x(c, bus, GROUND_BASE);
                    let no_collateral = c.z;
                    let _ = branch_rel(c, bus, 0xF0, 0x27, no_collateral, 0xE0);
                    let mut collateral = !no_collateral;
                    if collateral {
                        cpx_imm(c, bus, 0x10);
                        let is_10 = c.z;
                        let _ = branch_rel(c, bus, 0xF0, 0x23, is_10, 0xE0);
                        if is_10 {
                            collateral = false;
                        } else {
                            cpx_imm(c, bus, 0x15);
                            let is_15 = c.z;
                            let _ = branch_rel(c, bus, 0xF0, 0x1F, is_15, 0xDE);
                            collateral = !is_15;
                        }
                    }
                    if collateral {
                        dec_abs_x(c, bus, GROUND_BASE);
                        tay(c, bus, 0x88);
                        dey(c, bus, 0xA9);
                        lda_imm(c, bus, 0x01);
                        sta_zp(c, bus, 0x7E);
                        ldx_abs_y(c, bus, PARA_ROW_TABLE);
                        ldy_zp(c, bus, 0x7B);
                        jsr_abs(c, bus, DRAW_PARA_NO_CHUTE_ENTRY);
                        run_to(c, bus, PARA_SPRAY_RETURN);
                        if c.pc != PARA_SPRAY_RETURN {
                            return;
                        }
                        ldx_imm(c, bus, 0x00);
                        lda_imm(c, bus, 0x02);
                        jsr_abs(c, bus, INCREASE_SCORE_ENTRY);
                        run_to(c, bus, PARA_COLLATERAL_SCORE_RETURN);
                        if c.pc != PARA_COLLATERAL_SCORE_RETURN {
                            return;
                        }
                        ldx_zp(c, bus, 0x78);
                        lda_imm(c, bus, 0x00);
                        jsr_abs(c, bus, EXPLODE_PARA_ENTRY);
                        run_to(c, bus, PARA_EXPLOSION_ARM);
                        if c.pc != PARA_EXPLOSION_ARM {
                            return;
                        }
                    }

                    // $4B4E: record the explosion and score the kill.
                    lda_imm(c, bus, 0x07);
                    sta_abs(c, bus, SOUND_EFFECT);
                    ldx_zp(c, bus, 0x78);
                    lda_imm(c, bus, 0x00);
                    sta_abs(c, bus, SOUND_STEP);
                    jsr_abs(c, bus, EXPLODE_PARA_ENTRY);
                    run_to(c, bus, PARA_EXPLOSION_RECORD_RETURN);
                    if c.pc != PARA_EXPLOSION_RECORD_RETURN {
                        return;
                    }
                    ldx_imm(c, bus, 0x00);
                    lda_imm(c, bus, 0x02);
                    jsr_abs(c, bus, INCREASE_SCORE_ENTRY);
                    run_to(c, bus, PARA_EXPLOSION_SCORE_RETURN);
                    if c.pc != PARA_EXPLOSION_SCORE_RETURN {
                        return;
                    }
                    lda_imm(c, bus, 0x00);
                    sta_zp(c, bus, 0x79);
                    jmp_abs(c, bus, PARA_ERASE_PASS);
                }
            }
        }

        // $4B7A: erase the previous frame's sprite.
        lda_imm(c, bus, 0x01);
        sta_zp(c, bus, 0x7E);
        ldy_zp(c, bus, 0x7B);
        ldx_zp(c, bus, 0x7C);
        lda_zp(c, bus, 0x7A);
        let no_erase = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x0E, no_erase, 0x10);
        if !no_erase {
            let has_chute = !c.n;
            let _ = branch_rel(c, bus, 0x10, 0x06, has_chute, 0x20);
            if has_chute {
                jsr_abs(c, bus, DRAW_PARA_CHUTE_ENTRY);
                run_to(c, bus, PARA_ERASE_CHUTE_RETURN);
                if c.pc != PARA_ERASE_CHUTE_RETURN {
                    return;
                }
            } else {
                jsr_abs(c, bus, DRAW_PARA_NO_CHUTE_ENTRY);
                run_to(c, bus, PARA_ERASE_BODY_RETURN);
                if c.pc != PARA_ERASE_BODY_RETURN {
                    return;
                }
            }
            jmp_abs(c, bus, PARA_DRAW_PASS);
        } else {
            jsr_abs(c, bus, DELAY_168_ENTRY);
            run_to(c, bus, PARA_DRAW_PASS);
            if c.pc != PARA_DRAW_PASS {
                return;
            }
        }

        // $4B97: draw the new frame.
        lda_imm(c, bus, 0x00);
        sta_zp(c, bus, 0x7E);
        ldy_zp(c, bus, 0x7B);
        ldx_zp(c, bus, 0x7D);
        lda_zp(c, bus, 0x79);
        let inactive = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x0E, inactive, 0x10);
        if !inactive {
            let has_chute = !c.n;
            let _ = branch_rel(c, bus, 0x10, 0x06, has_chute, 0x20);
            if has_chute {
                jsr_abs(c, bus, DRAW_PARA_CHUTE_ENTRY);
                run_to(c, bus, PARA_DRAW_CHUTE_RETURN);
                if c.pc != PARA_DRAW_CHUTE_RETURN {
                    return;
                }
            } else {
                jsr_abs(c, bus, DRAW_PARA_NO_CHUTE_ENTRY);
                run_to(c, bus, PARA_DRAW_BODY_RETURN);
                if c.pc != PARA_DRAW_BODY_RETURN {
                    return;
                }
            }
            jmp_abs(c, bus, PARA_NEXT_RECORD);
        } else {
            jsr_abs(c, bus, DELAY_168_ENTRY);
            run_to(c, bus, PARA_NEXT_RECORD);
            if c.pc != PARA_NEXT_RECORD {
                return;
            }
        }

        // $4BB4: advance to the next record; stop once the cursor reaches $28.
        lda_zp(c, bus, 0x78);
        clc(c, bus, 0x69);
        adc_imm(c, bus, 0x05);
        sta_zp(c, bus, 0x78);
        cmp_imm(c, bus, 0x28);
        let done = c.c;
        let _ = branch_rel(c, bus, 0xB0, 0x03, done, 0x4C);
        if done {
            do_rts(c, bus, 0x60, 0xA2);
            return;
        }
        jmp_abs(c, bus, 0x4AC2);
    }
}

/// `$69D6-$6A86`: per-frame bomb update for the two bomb slots. Erases the
/// previous sprite, copies status to old_status, draws the current sprite,
/// then integrates the horizontal velocity (with a 7-pixel tile wrap) and the
/// vertical velocity. A bomb that falls past `$9B` either hits the gun
/// (when the hit flag is set, or below `$AC`) or is retired; a hit clears the
/// status, runs the shrapnel tail and arms the gun-destroy timer.
fn update_bombs<B: Bus>(c: &mut Cpu, bus: &mut B) {
    ldx_imm(c, bus, 0x00);
    stx_abs(c, bus, ACTIVE_BOMB_COUNT);
    stx_zp(c, bus, 0x7F);
    loop {
        stx_zp(c, bus, 0x76);
        lda_imm(c, bus, 0x00);
        sta_zp(c, bus, 0x81);
        lda_abs_x(c, bus, BOMB_OLD_STATUS);
        let skip_erase = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x11, skip_erase, 0xBD);
        if !skip_erase {
            lda_abs_x(c, bus, BOMB_OLD_Y);
            sta_zp(c, bus, 0x77);
            ldy_abs_x(c, bus, BOMB_OLD_X_HI);
            lda_abs_x(c, bus, BOMB_OLD_X_LO);
            tax(c, bus, 0x20);
            jsr_abs(c, bus, DRAW_BOMB_ENTRY);
            run_to(c, bus, UPDATE_BOMBS_ERASE_RETURN);
            if c.pc != UPDATE_BOMBS_ERASE_RETURN {
                return;
            }
            ldx_zp(c, bus, 0x76);
        }

        lda_abs_x(c, bus, BOMB_STATUS);
        sta_abs_x(c, bus, BOMB_OLD_STATUS);
        let next = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x7D, next, 0xE6);
        if !next {
            inc_zp(c, bus, 0x7F);
            lda_abs_x(c, bus, BOMB_Y);
            sta_zp(c, bus, 0x77);
            ldy_abs_x(c, bus, BOMB_X_HI);
            lda_abs_x(c, bus, BOMB_X_LO);
            tax(c, bus, 0x20);
            jsr_abs(c, bus, DRAW_BOMB_ENTRY);
            run_to(c, bus, UPDATE_BOMBS_DRAW_RETURN);
            if c.pc != UPDATE_BOMBS_DRAW_RETURN {
                return;
            }
            inc_abs(c, bus, ACTIVE_BOMB_COUNT);
            dec_zp(c, bus, 0x7F);
            ldx_zp(c, bus, 0x76);
            ldy_abs_x(c, bus, BOMB_VELOCITY_INDEX);
            lda_abs_x(c, bus, BOMB_X_HI);
            sta_abs_x(c, bus, BOMB_OLD_X_HI);
            lda_abs_x(c, bus, BOMB_STATUS);
            let to_left = c.n;
            let _ = branch_rel(c, bus, 0x30, 0x16, to_left, 0xBD);
            if !to_left {
                lda_abs_x(c, bus, BOMB_X_LO);
                sta_abs_x(c, bus, BOMB_OLD_X_LO);
                clc(c, bus, 0x79);
                adc_abs_y(c, bus, BOMB_DX_TABLE);
                cmp_imm(c, bus, 0x07);
                let no_overflow = !c.c;
                let _ = branch_rel(c, bus, 0x90, 0x19, no_overflow, 0xE9);
                if !no_overflow {
                    sbc_imm(c, bus, 0x07);
                    inc_abs_x(c, bus, BOMB_X_HI);
                    jmp_abs(c, bus, UPDATE_BOMBS_NO_OVFL);
                }
            } else {
                lda_abs_x(c, bus, BOMB_X_LO);
                sta_abs_x(c, bus, BOMB_OLD_X_LO);
                sec(c, bus, 0xF9);
                sbc_abs_y(c, bus, BOMB_DX_TABLE);
                let no_borrow = c.c;
                let _ = branch_rel(c, bus, 0xB0, 0x05, no_borrow, 0x69);
                if !no_borrow {
                    adc_imm(c, bus, 0x07);
                    dec_abs_x(c, bus, BOMB_X_HI);
                }
            }

            sta_abs_x(c, bus, BOMB_X_LO);
            inc_abs_x(c, bus, BOMB_VELOCITY_INDEX);
            lda_abs_x(c, bus, BOMB_Y);
            sta_abs_x(c, bus, BOMB_OLD_Y);
            clc(c, bus, 0x79);
            adc_abs_y(c, bus, BOMB_DY_TABLE);
            sta_abs_x(c, bus, BOMB_Y);
            cmp_imm(c, bus, 0x9B);
            let below_floor = !c.c;
            let _ = branch_rel(c, bus, 0x90, 0x19, below_floor, 0xA4);
            if !below_floor {
                ldy_zp(c, bus, 0x81);
                let hit_flag_clear = c.z;
                let _ = branch_rel(c, bus, 0xD0, 0x04, !hit_flag_clear, 0xC9);
                let mut hit = !hit_flag_clear;
                if hit_flag_clear {
                    cmp_imm(c, bus, 0xAC);
                    let above_gun = c.c;
                    let _ = branch_rel(c, bus, 0x90, 0x11, !above_gun, 0xA9);
                    hit = above_gun;
                }
                if hit {
                    lda_imm(c, bus, 0x00);
                    sta_abs_x(c, bus, BOMB_STATUS);
                    ldx_zp(c, bus, 0x76);
                    jsr_abs(c, bus, ADD_BOMB_SHRAPNEL_ENTRY);
                    run_to(c, bus, UPDATE_BOMBS_SHRAPNEL_RETURN);
                    if c.pc != UPDATE_BOMBS_SHRAPNEL_RETURN {
                        return;
                    }
                    lda_imm(c, bus, 0xFF);
                    sta_abs(c, bus, GUN_DESTROY_TIMER);
                    ldx_zp(c, bus, 0x76);
                }
            }
        }

        inx(c, bus, 0xE0);
        cpx_imm(c, bus, 0x02);
        let done = c.c;
        let _ = branch_rel(c, bus, 0xB0, 0x03, done, 0x4C);
        if done {
            do_rts(c, bus, 0x60, 0xA9);
            return;
        }
        jmp_abs(c, bus, UPDATE_BOMBS_LOOP);
    }
}

/// `$628A-$6367`: update the four flier records. Each record mirrors its
/// status into the type byte, counts helicopters/bombers, rebuilds the old and
/// new sprite pointers from the type and pixel offset, erases the old frame and
/// draws the new one, integrates horizontal velocity with the 7-pixel tile
/// wrap, retires off-screen records, integrates vertical velocity, then emits
/// the rotor tone when any helicopter is active.
fn update_fliers<B: Bus>(c: &mut Cpu, bus: &mut B) {
    ldx_imm(c, bus, 0x00);
    stx_abs(c, bus, HELI_COUNT);
    stx_abs(c, bus, ACTIVE_BOMBER_COUNT);

    loop {
        stx_zp(c, bus, 0x7D);
        lda_abs_x(c, bus, FLIER_BASE);
        sta_zp(c, bus, 0x79);
        tay(c, bus, 0xB9);
        lda_abs_y(c, bus, 0x641F);
        sta_zp(c, bus, 0x76);
        lda_abs_y(c, bus, 0x6420);
        sta_zp(c, bus, 0x77);
        lda_abs_x(c, bus, FLIER_STATUS);
        sta_abs_x(c, bus, FLIER_BASE);
        sta_zp(c, bus, 0x7A);

        let inactive = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x0C, inactive, 0xC9);
        if !inactive {
            cmp_imm(c, bus, 0x06);
            let bomber = c.c;
            let _ = branch_rel(c, bus, 0xB0, 0x05, bomber, 0xEE);
            if !bomber {
                inc_abs(c, bus, HELI_COUNT);
                let _ = branch_rel(c, bus, 0x90, 0x03, !c.c, 0xEE);
            } else {
                inc_abs(c, bus, ACTIVE_BOMBER_COUNT);
            }
        }

        tay(c, bus, 0xB9);
        lda_abs_y(c, bus, 0x641F);
        sta_zp(c, bus, 0x7B);
        lda_abs_y(c, bus, 0x6420);
        sta_zp(c, bus, 0x7C);

        ldy_abs_x(c, bus, FLIER_OLD_X_PIXEL);
        lda_abs_y(c, bus, 0x6418);
        clc(c, bus, 0x65);
        adc_zp(c, bus, 0x76);
        sta_zp(c, bus, 0x76);
        let no_carry = !c.c;
        let _ = branch_rel(c, bus, 0x90, 0x02, no_carry, 0xE6);
        if !no_carry {
            inc_zp(c, bus, 0x77);
        }

        ldy_abs_x(c, bus, FLIER_X_PIXEL);
        tya(c, bus, 0x9D);
        sta_abs_x(c, bus, FLIER_OLD_X_PIXEL);
        lda_abs_y(c, bus, 0x6418);
        clc(c, bus, 0x65);
        adc_zp(c, bus, 0x7B);
        sta_zp(c, bus, 0x7B);
        let no_carry = !c.c;
        let _ = branch_rel(c, bus, 0x90, 0x02, no_carry, 0xE6);
        if !no_carry {
            inc_zp(c, bus, 0x7C);
        }

        lda_abs_x(c, bus, FLIER_OLD_Y);
        sta_zp(c, bus, 0x7E);
        lda_abs_x(c, bus, FLIER_Y);
        sta_abs_x(c, bus, FLIER_OLD_Y);
        sta_zp(c, bus, 0x7F);
        lda_abs_x(c, bus, FLIER_OLD_X_COLUMN);
        sta_zp(c, bus, 0x80);
        lda_abs_x(c, bus, FLIER_X_COLUMN);
        sta_abs_x(c, bus, FLIER_OLD_X_COLUMN);
        sta_zp(c, bus, 0x81);

        if !jsr_to_abs(
            c,
            bus,
            ERASE_DRAW_FLIER_ENTRY,
            UPDATE_FLIERS_ERASE_DRAW_RETURN,
        ) {
            return;
        }

        ldx_zp(c, bus, 0x7D);
        clc(c, bus, 0xBD);
        lda_abs_x(c, bus, FLIER_X_VELOCITY);
        let leftward = c.n;
        let _ = branch_rel(c, bus, 0x30, 0x0F, leftward, 0x7D);
        if !leftward {
            adc_abs_x(c, bus, FLIER_X_PIXEL);
            cmp_imm(c, bus, 0x07);
            let no_wrap = !c.c;
            let _ = branch_rel(c, bus, 0x90, 0x13, no_wrap, 0xFE);
            if !no_wrap {
                inc_abs_x(c, bus, FLIER_X_COLUMN);
                sbc_imm(c, bus, 0x07);
                jmp_abs(c, bus, 0x6326);
            }
        } else {
            adc_abs_x(c, bus, FLIER_X_PIXEL);
            let no_wrap = !c.n;
            let _ = branch_rel(c, bus, 0x10, 0x06, no_wrap, 0xDE);
            if !no_wrap {
                dec_abs_x(c, bus, FLIER_X_COLUMN);
                clc(c, bus, 0x69);
                adc_imm(c, bus, 0x07);
            }
        }

        sta_abs_x(c, bus, FLIER_X_PIXEL);
        lda_abs_x(c, bus, FLIER_X_COLUMN);
        cmp_imm(c, bus, 0x2B);
        let below_right = !c.c;
        let _ = branch_rel(c, bus, 0x90, 0x09, below_right, 0xC9);
        if !below_right {
            cmp_imm(c, bus, 0xFD);
            let past_left = c.c;
            let _ = branch_rel(c, bus, 0xB0, 0x05, past_left, 0xA9);
            if !past_left {
                lda_imm(c, bus, 0x00);
                sta_abs_x(c, bus, FLIER_STATUS);
            }
        }

        lda_abs_x(c, bus, FLIER_Y);
        clc(c, bus, 0x7D);
        adc_abs_x(c, bus, FLIER_Y_VELOCITY);
        sta_abs_x(c, bus, FLIER_Y);
        txa(c, bus, 0x18);
        clc(c, bus, 0x69);
        adc_imm(c, bus, 0x0A);
        tax(c, bus, 0xC9);
        cmp_imm(c, bus, 0x28);
        let last = c.c;
        let _ = branch_rel(c, bus, 0xB0, 0x03, last, 0x4C);
        if !last {
            jmp_abs(c, bus, 0x6292);
            continue;
        }

        lda_abs(c, bus, HELI_COUNT);
        asl_a(c, bus, 0x0A);
        asl_a(c, bus, 0x8D);
        sta_abs(c, bus, HELI_COUNT);
        let silent = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x0E, silent, 0xA9);
        if silent {
            do_rts(c, bus, 0x60, 0xA0);
            return;
        }

        lda_imm(c, bus, 0x23);
        sec(c, bus, 0xED);
        sbc_abs(c, bus, HELI_COUNT);
        tay(c, bus, 0x2C);
        loop {
            bit_abs(c, bus, SPKR_TOGGLE);
            nop(c, bus, 0x88);
            dey(c, bus, 0xD0);
            if !branch_rel(c, bus, 0xD0, 0xF9, !c.z, 0x60) {
                break;
            }
        }
        do_rts(c, bus, 0x60, 0xA0);
        return;
    }
}

/// `$58F8-$5A6B`: detect a breached ground column and walk the saboteur
/// toward the gun. Mirrors the JS idiom implementation instruction by
/// instruction; the two `draw_walking_para` calls fall back to the generated
/// stream through `run_to()`.
fn check_sabotage<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_abs(c, bus, GUN_DESTROY_TIMER);
    let gun_dead = c.z;
    let _ = branch_rel(c, bus, 0xF0, 0x01, gun_dead, 0x60);
    if !gun_dead {
        do_rts(c, bus, 0x60, 0xAD);
        return;
    }

    lda_abs(c, bus, WALK_IN_PROGRESS);
    let walking = !c.z;
    let _ = branch_rel(c, bus, 0xD0, 0x6F, walking, 0xA9);
    if walking {
        sabo_anim(c, bus);
        return;
    }

    lda_imm(c, bus, 0x00);
    sta_abs(c, bus, SABOTAGE_SIDE);

    lda_abs(c, bus, SIDE_PICK_INNER_LEFT);
    cmp_imm(c, bus, 0x04);
    let left = c.c;
    let _ = branch_rel(c, bus, 0xB0, 0x34, left, 0xAD);
    if left {
        sabo_left(c, bus);
        return;
    }

    lda_abs(c, bus, SIDE_PICK_INNER_RIGHT);
    cmp_imm(c, bus, 0x04);
    let right = c.c;
    let _ = branch_rel(c, bus, 0xB0, 0x31, right, 0xAD);
    if right {
        sabo_right(c, bus);
        return;
    }

    lda_abs(c, bus, SIDE_PICK_OUTER_LEFT);
    cmp_imm(c, bus, 0x03);
    let left = c.c;
    let _ = branch_rel(c, bus, 0xB0, 0x26, left, 0xAD);
    if left {
        sabo_left(c, bus);
        return;
    }

    lda_abs(c, bus, SIDE_PICK_OUTER_RIGHT);
    cmp_imm(c, bus, 0x03);
    let right = c.c;
    let _ = branch_rel(c, bus, 0xB0, 0x23, right, 0xA2);
    if right {
        sabo_right(c, bus);
        return;
    }

    // The counter starts on the last column the window actually adds: `LDX #$0F`,
    // and the `DEX` before the `BNE` drops `base + 0` out of the sum.
    ldx_imm(c, bus, SIDE_PICK_WINDOW_ADDS as u8);
    lda_imm(c, bus, 0x00);
    loop {
        clc(c, bus, 0x7D);
        adc_abs_x(c, bus, SIDE_PICK_INNER_RIGHT);
        dex(c, bus, 0xD0);
        if branch_rel(c, bus, 0xD0, 0xF9, !c.z, 0xC9) {
            continue;
        }
        break;
    }
    cmp_imm(c, bus, 0x04);
    let right = c.c;
    let _ = branch_rel(c, bus, 0xB0, 0x14, right, 0xA2);
    if right {
        sabo_right(c, bus);
        return;
    }

    // The counter starts on the last column the window actually adds: `LDX #$0F`,
    // and the `DEX` before the `BNE` drops `base + 0` out of the sum.
    ldx_imm(c, bus, SIDE_PICK_WINDOW_ADDS as u8);
    lda_imm(c, bus, 0x00);
    loop {
        clc(c, bus, 0x7D);
        adc_abs_x(c, bus, GROUND_BASE);
        dex(c, bus, 0xD0);
        if branch_rel(c, bus, 0xD0, 0xF9, !c.z, 0xC9) {
            continue;
        }
        break;
    }
    cmp_imm(c, bus, 0x04);
    let left = c.c;
    let _ = branch_rel(c, bus, 0xB0, 0x01, left, 0x60);
    if left {
        sabo_left(c, bus);
        return;
    }
    do_rts(c, bus, 0x60, 0xA9);
}

fn sabo_left<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_imm(c, bus, 0x01);
    let _ = branch_rel(c, bus, 0x10, 0x02, !c.n, 0xA9);
    sabo_comm(c, bus);
}

fn sabo_right<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_imm(c, bus, 0x02);
    sabo_comm(c, bus);
}

fn sabo_comm<B: Bus>(c: &mut Cpu, bus: &mut B) {
    sta_abs(c, bus, SABOTAGE_SIDE);
    ldx_imm(c, bus, 0x00);
    loop {
        lda_abs_x(c, bus, PARA_BASE);
        ora_abs_x(c, bus, PARA_OLD_STATUS);
        ora_abs(c, bus, ACTIVE_BOMBER_COUNT);
        ora_abs(c, bus, HELI_COUNT);
        let busy = !c.z;
        let _ = branch_rel(c, bus, 0xD0, 0xE6, busy, 0x8A);
        if busy {
            do_rts(c, bus, 0x60, 0xA9);
            return;
        }
        txa(c, bus, 0x18);
        clc(c, bus, 0x69);
        adc_imm(c, bus, 0x05);
        tax(c, bus, 0xE0);
        cpx_imm(c, bus, 0x28);
        if branch_rel(c, bus, 0x90, 0xE9, !c.c, 0xA9) {
            continue;
        }
        break;
    }

    lda_imm(c, bus, 0x01);
    sta_abs(c, bus, WALK_IN_PROGRESS);
    lda_imm(c, bus, 0x00);
    sta_abs(c, bus, PARA_HORIZ_MVMT);
    sta_abs(c, bus, PARA_EXTRA_DROP);
    sabo_anim(c, bus);
}

fn sabo_anim<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_abs(c, bus, PARA_EXTRA_DROP);
    ora_abs(c, bus, PARA_HORIZ_MVMT);
    let moving = !c.z;
    let _ = branch_rel(c, bus, 0xD0, 0x7F, moving, 0xAD);
    if moving {
        update_anim(c, bus);
        return;
    }

    lda_abs(c, bus, SABOTAGE_SIDE);
    cmp_imm(c, bus, 0x01);
    let right_side = !c.z;
    let _ = branch_rel(c, bus, 0xD0, 0x1E, right_side, 0xA2);
    if right_side {
        on_right_599f(c, bus);
        return;
    }

    ldx_imm(c, bus, 0x11);
    loop {
        dex(c, bus, 0xBD);
        lda_abs_x(c, bus, GROUND_BASE);
        if branch_rel(c, bus, 0xF0, 0xFA, c.z, 0x38) {
            continue;
        }
        sec(c, bus, 0xFD);
        // Same table, one column over: the candidate stays in `X`, and the column this
        // base names is the candidate's neighbour towards the city centre.
        sbc_abs_x(c, bus, GROUND_CENTREWARD_RIGHT_BASE);
        if branch_rel(c, bus, 0x90, 0xF4, !c.c, 0xE0) {
            continue;
        }
        cpx_imm(c, bus, GROUND_CENTRE_LEFT_COLUMN as u8);
        let need_move = !c.z;
        let _ = branch_rel(c, bus, 0xD0, 0x06, need_move, 0xA9);
        if need_move {
            // Raise the **neighbour**, not the column about to be dug.
            inc_abs_x(c, bus, GROUND_CENTREWARD_RIGHT_BASE);
            jmp_abs(c, bus, 0x59B4);
            prep_anim(c, bus);
            return;
        }
        explode_gun_exit(c, bus);
        return;
    }
}

fn on_right_599f<B: Bus>(c: &mut Cpu, bus: &mut B) {
    ldx_imm(c, bus, 0x14);
    loop {
        inx(c, bus, 0xBD);
        lda_abs_x(c, bus, GROUND_BASE);
        if branch_rel(c, bus, 0xF0, 0xFA, c.z, 0x38) {
            continue;
        }
        sec(c, bus, 0xFD);
        // Mirror image: this half walks columns **up** from the centre, so the centre-ward
        // neighbour is the one below the candidate.
        sbc_abs_x(c, bus, GROUND_CENTREWARD_LEFT_BASE);
        if branch_rel(c, bus, 0x90, 0xF4, !c.c, 0xE0) {
            continue;
        }
        cpx_imm(c, bus, GROUND_CENTRE_RIGHT_COLUMN as u8);
        let _ = branch_rel(c, bus, 0xF0, 0xE2, c.z, 0xFE);
        if c.z {
            explode_gun_exit(c, bus);
            return;
        }
        inc_abs_x(c, bus, GROUND_CENTREWARD_LEFT_BASE);
        prep_anim(c, bus);
        return;
    }
}

fn explode_gun_exit<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_imm(c, bus, 0xFF);
    sta_abs(c, bus, GUN_DESTROY_TIMER);
    do_rts(c, bus, 0x60, 0xFE);
}

fn prep_anim<B: Bus>(c: &mut Cpu, bus: &mut B) {
    ldy_imm(c, bus, 0x00);
    sty_abs(c, bus, PARWALK_X_LO);
    ldy_imm(c, bus, 0x07);
    sty_abs(c, bus, PARA_HORIZ_MVMT);
    stx_abs(c, bus, PARWALK_X_HI);
    dec_abs_x(c, bus, GROUND_BASE);
    sta_abs(c, bus, SABO_ANIM_MODE);
    let _ = branch_rel(c, bus, 0xF0, 0x09, c.z, 0xC9);
    if !c.z {
        cmp_imm(c, bus, 0x01);
        let _ = branch_rel(c, bus, 0xD0, 0x05, !c.z, 0xA0);
        if !c.z {
            got_height(c, bus);
            return;
        }
        ldy_imm(c, bus, 0x03);
        sty_abs(c, bus, SABO_ANIM_MODE);
    }
    got_height(c, bus);
}

fn got_height<B: Bus>(c: &mut Cpu, bus: &mut B) {
    sec(c, bus, 0xE9);
    sbc_imm(c, bus, 0x02);
    let _ = branch_rel(c, bus, 0x30, 0x15, c.n, 0x8D);
    if !c.n {
        sta_abs(c, bus, PARA_EXTRA_DROP);
        asl_abs(c, bus, PARA_EXTRA_DROP);
        asl_abs(c, bus, PARA_EXTRA_DROP);
        clc(c, bus, 0x6D);
        adc_abs(c, bus, PARA_EXTRA_DROP);
        sta_abs(c, bus, PARA_EXTRA_DROP);
        lda_imm(c, bus, 0x02);
        sta_abs(c, bus, SABO_ANIM_MODE);
    }
    simple_move(c, bus);
}

fn simple_move<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_abs_x(c, bus, GROUND_BASE);
    tax(c, bus, 0xBD);
    lda_abs_x(c, bus, PARA_ROW_TABLE);
    clc(c, bus, 0x69);
    adc_imm(c, bus, 0x04);
    sta_abs(c, bus, PARWALK_Y);
    update_anim(c, bus);
}

fn update_anim<B: Bus>(c: &mut Cpu, bus: &mut B) {
    if !jsr_to_abs(
        c,
        bus,
        DRAW_WALKING_PARA_ENTRY,
        CHECK_SABOTAGE_ANIM_WALK_RETURN,
    ) {
        return;
    }

    ldy_abs(c, bus, PARA_HORIZ_MVMT);
    let _ = branch_rel(c, bus, 0xF0, 0x58, c.z, 0xCE);
    if c.z {
        move_down(c, bus);
        return;
    }

    dec_abs(c, bus, PARA_HORIZ_MVMT);
    lda_abs(c, bus, SABO_ANIM_MODE);
    cmp_imm(c, bus, 0x01);
    let _ = branch_rel(c, bus, 0x90, 0x12, !c.c, 0xF0);
    if !c.c {
        set0(c, bus);
        return;
    }
    let _ = branch_rel(c, bus, 0xF0, 0x16, c.z, 0xC9);
    if c.z {
        set1(c, bus);
        return;
    }
    cmp_imm(c, bus, 0x03);
    let _ = branch_rel(c, bus, 0xD0, 0x06, !c.z, 0xB9);
    if !c.z {
        set2(c, bus);
        return;
    }
    set3(c, bus);
}

fn set3<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_abs_y(c, bus, 0x5B3B);
    jmp_abs(c, bus, 0x5A26);
    got_set(c, bus);
}

fn set2<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_abs_y(c, bus, 0x5B42);
    jmp_abs(c, bus, 0x5A26);
    got_set(c, bus);
}

fn set0<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_abs_y(c, bus, PARA_EXTRA_DROP);
    jmp_abs(c, bus, 0x5A26);
    got_set(c, bus);
}

fn set1<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_abs_y(c, bus, 0x5B34);
    got_set(c, bus);
}

fn got_set<B: Bus>(c: &mut Cpu, bus: &mut B) {
    clc(c, bus, 0x6D);
    adc_abs(c, bus, PARWALK_Y);
    sta_abs(c, bus, PARWALK_Y);
    lda_abs(c, bus, SABOTAGE_SIDE);
    cmp_imm(c, bus, 0x01);
    let _ = branch_rel(c, bus, 0xD0, 0x15, !c.z, 0xEE);
    if !c.z {
        on_right_5a49(c, bus);
        return;
    }

    inc_abs(c, bus, PARWALK_X_LO);
    lda_abs(c, bus, PARWALK_X_LO);
    cmp_imm(c, bus, 0x07);
    let _ = branch_rel(c, bus, 0xD0, 0x29, !c.z, 0xEE);
    if !c.z {
        do_draw(c, bus);
        return;
    }
    inc_abs(c, bus, PARWALK_X_HI);
    lda_imm(c, bus, 0x00);
    sta_abs(c, bus, PARWALK_X_LO);
    jmp_abs(c, bus, 0x5A67);
    do_draw(c, bus);
}

fn on_right_5a49<B: Bus>(c: &mut Cpu, bus: &mut B) {
    dec_abs(c, bus, PARWALK_X_LO);
    let _ = branch_rel(c, bus, 0x10, 0x19, !c.n, 0xCE);
    if !c.n {
        do_draw(c, bus);
        return;
    }
    dec_abs(c, bus, PARWALK_X_HI);
    lda_imm(c, bus, 0x06);
    sta_abs(c, bus, PARWALK_X_LO);
    jmp_abs(c, bus, 0x5A67);
    do_draw(c, bus);
}

fn move_down<B: Bus>(c: &mut Cpu, bus: &mut B) {
    inc_abs(c, bus, PARWALK_Y);
    dec_abs(c, bus, PARA_EXTRA_DROP);
    let _ = branch_rel(c, bus, 0xF0, 0x06, c.z, 0xEE);
    if c.z {
        do_draw(c, bus);
        return;
    }
    inc_abs(c, bus, PARWALK_Y);
    dec_abs(c, bus, PARA_EXTRA_DROP);
    do_draw(c, bus);
}

fn do_draw<B: Bus>(c: &mut Cpu, bus: &mut B) {
    if !jsr_to_abs(
        c,
        bus,
        DRAW_WALKING_PARA_ENTRY,
        CHECK_SABOTAGE_DRAW_WALK_RETURN,
    ) {
        return;
    }
    do_rts(c, bus, 0x60, 0xAD);
}

/// `$6368-$6418`: copy four bytes from each of the old/new flier bitmaps into
/// `$85-$8C`, resolve the HIRES row addresses, then XOR four-byte runs into the
/// old and new rows, skipping bytes at or past column `$26`.
fn erase_draw_flier<B: Bus>(c: &mut Cpu, bus: &mut B) {
    ldy_imm(c, bus, 0x00);
    loop {
        for i in 0..4u8 {
            lda_ind_y(c, bus, 0x76);
            sta_zp(c, bus, 0x85 + i);
            lda_ind_y(c, bus, 0x7B);
            sta_zp(c, bus, 0x89 + i);
            iny(c, bus, if i == 3 { 0x84 } else { 0xB1 });
        }
        sty_zp(c, bus, 0x84);
        ldx_zp(c, bus, 0x7E);
        lda_abs_x(c, bus, HIRES_ROW_HIGH_TABLE);
        sta_zp(c, bus, 0x83);
        lda_abs_x(c, bus, HIRES_ROW_LOW_TABLE);
        sta_zp(c, bus, 0x82);
        inc_zp(c, bus, 0x7E);
        ldx_zp(c, bus, 0x7F);
        lda_abs_x(c, bus, HIRES_ROW_HIGH_TABLE);
        sta_zp(c, bus, 0x8E);
        lda_abs_x(c, bus, HIRES_ROW_LOW_TABLE);
        sta_zp(c, bus, 0x8D);
        inc_zp(c, bus, 0x7F);

        lda_zp(c, bus, 0x79);
        let zero = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x2D, zero, 0xA4);
        if !zero {
            ldy_zp(c, bus, 0x80);
            for i in 0..4u8 {
                cpy_imm(c, bus, 0x26);
                let carry = c.c;
                let _ = branch_rel(c, bus, 0xB0, 0x06, carry, 0xA5);
                if !carry {
                    lda_zp(c, bus, 0x85 + i);
                    eor_ind_y(c, bus, 0x82);
                    sta_ind_y(c, bus, 0x82);
                }
                if i < 3 {
                    iny(c, bus, 0xC0);
                }
            }
        }

        lda_zp(c, bus, 0x7A);
        let zero = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x2D, zero, 0xA4);
        if !zero {
            ldy_zp(c, bus, 0x81);
            for i in 0..4u8 {
                cpy_imm(c, bus, 0x26);
                let carry = c.c;
                let _ = branch_rel(c, bus, 0xB0, 0x06, carry, 0xA5);
                if !carry {
                    lda_zp(c, bus, 0x89 + i);
                    eor_ind_y(c, bus, 0x8D);
                    sta_ind_y(c, bus, 0x8D);
                }
                if i < 3 {
                    iny(c, bus, 0xC0);
                }
            }
        }

        ldy_zp(c, bus, 0x84);
        cpy_imm(c, bus, 0x26);
        let carry = c.c;
        let _ = branch_rel(c, bus, 0xB0, 0x03, carry, 0x4C);
        if carry {
            do_rts(c, bus, 0x60, 0x00);
            return;
        }
        jmp_abs(c, bus, 0x636A);
    }
}

/// `$6A87-$6B1D`: XOR the bomb bitmap into the hires page. Four scan lines,
/// two bytes per row; a mismatch against the original bitmap enters the shell
/// collision scan, which walks five shell records and, on a pixel hit, clears
/// the bomb and tail-calls `bomb_shot_fx` at `$6B1D`.
fn draw_bomb<B: Bus>(c: &mut Cpu, bus: &mut B) {
    // P71b freshness hook (test-only): one entry of the per-slot
    // sprite pass ($69F4 erase / $6A0F draw; $7F is the pass flag).
    #[cfg(test)]
    crate::domain_shell_chain_feed_tests::merge_enter(bus);
    lda_imm(c, bus, 0x04);
    sta_zp(c, bus, 0x79);
    lda_abs_x(c, bus, 0x6BC7);
    sta_zp(c, bus, 0x78);
    loop {
        ldx_zp(c, bus, 0x77);
        lda_abs_x(c, bus, HIRES_ROW_LOW_TABLE);
        sta_zp(c, bus, 0x7D);
        lda_abs_x(c, bus, HIRES_ROW_HIGH_TABLE);
        sta_zp(c, bus, 0x7E);
        inc_zp(c, bus, 0x77);
        ldx_zp(c, bus, 0x78);
        lda_abs_x(c, bus, 0x6BCE);
        eor_ind_y(c, bus, 0x7D);
        // P71b freshness hook (test-only): the XOR store this merge
        // pass is about to land, read before it lands.
        #[cfg(test)]
        crate::domain_shell_chain_feed_tests::merge_write(c, bus);
        sta_ind_y(c, bus, 0x7D);
        cmp_abs_x(c, bus, 0x6BCE);
        let zero = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x03, zero, 0x20);
        if !zero {
            jsr_abs(c, bus, DRAW_BOMB_CHECK_COLL1);
            if !check_bomb_coll(c, bus, DRAW_BOMB_CHECK_COLL1) {
                return;
            }
        }
        iny(c, bus, 0xBD);
        lda_abs_x(c, bus, 0x6BCF);
        eor_ind_y(c, bus, 0x7D);
        // P71b freshness hook (test-only): the XOR store this merge
        // pass is about to land, read before it lands.
        #[cfg(test)]
        crate::domain_shell_chain_feed_tests::merge_write(c, bus);
        sta_ind_y(c, bus, 0x7D);
        cmp_abs_x(c, bus, 0x6BCF);
        let zero = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x03, zero, 0x20);
        if !zero {
            jsr_abs(c, bus, DRAW_BOMB_CHECK_COLL2);
            if !check_bomb_coll(c, bus, DRAW_BOMB_CHECK_COLL2) {
                return;
            }
        }
        dey(c, bus, 0xE8);
        inx(c, bus, 0xE8);
        inx(c, bus, 0x86);
        stx_zp(c, bus, 0x78);
        dec_zp(c, bus, 0x79);
        if branch_rel(c, bus, 0xD0, 0xC8, !c.z, 0x60) {
            continue;
        }
        break;
    }
    do_rts(c, bus, 0x60, 0xBD);
}

/// `$6B1D-$6B2F`: JSR into `add_bomb_shrapnel`; the post-call tail at
/// `$6B20` (explosion sound + score) stays in the generated stream.
fn bomb_shot_fx<B: Bus>(c: &mut Cpu, bus: &mut B) {
    jsr_abs(c, bus, ADD_BOMB_SHRAPNEL_ENTRY);
}

/// `$6B2F-$6B49`: push type 3, bomb x (hi, lo+3) and y plus two zero bytes,
/// then tail-call `add_shrapnel` at `$510E`.
fn add_bomb_shrapnel<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_imm(c, bus, 0x03);
    pha(c, bus, 0xBD);
    lda_abs_x(c, bus, BOMB_X_HI);
    pha(c, bus, 0xBD);
    lda_abs_x(c, bus, BOMB_X_LO);
    clc(c, bus, 0x69);
    adc_imm(c, bus, 0x03);
    pha(c, bus, 0xBD);
    lda_abs_x(c, bus, BOMB_Y);
    pha(c, bus, 0xA9);
    lda_imm(c, bus, 0x00);
    pha(c, bus, 0x48);
    pha(c, bus, 0x20);
    jsr_abs(c, bus, ADD_SHRAPNEL_ENTRY);
}

/// `$6AC9-$6B1C`: shell collision scan for one bomb bitmap byte. Called with a
/// JSR from `draw_bomb`; returns `false` when the `bomb_shot_fx` tail does not
/// return to `$6B0C` (the caller then bails out to the dispatcher).
fn check_bomb_coll<B: Bus>(c: &mut Cpu, bus: &mut B, entry: u16) -> bool {
    // P111a kill census (test-only): this helper is entered once per merged byte
    // whose stored value was non-zero, whether or not `$7F` is armed; arrivals with
    // `$7F` clear leave at the `$6AD6 BEQ $6B1C` below and never reach the scan.
    // Off by default; see `domain_shell_window_owner_tests`.
    #[cfg(test)]
    crate::domain_shell_window_owner_tests::note_contact();
    if entry == DRAW_BOMB_CHECK_COLL1 {
        lda_abs_x(c, bus, 0x6BCE);
        jmp_abs(c, bus, DRAW_BOMB_CHECK_COMM);
    } else {
        lda_abs_x(c, bus, 0x6BCF);
    }
    sta_zp(c, bus, 0x7C);
    lda_zp(c, bus, 0x7F);
    let zero = c.z;
    // P113a pass census (test-only): the latch this instruction loads is what tells
    // the two passes of `$69D6` apart at this point — the erase pass runs with `$7F`
    // clear and leaves below, the armed draw pass goes on to the `$6AE2` scan. Read
    // here rather than guessed from the call site, because the helper cannot tell who
    // called it: both passes JSR to the same `$6AC9`.
    // Off by default; see `domain_shell_window_owner_tests`.
    #[cfg(test)]
    crate::domain_shell_window_owner_tests::note_contact_phase(!zero);
    let _ = branch_rel(c, bus, 0xF0, 0x44, zero, 0xA9);
    if zero {
        do_rts(c, bus, 0x60, 0x20);
        return true;
    }
    lda_imm(c, bus, 0x01);
    sta_zp(c, bus, 0x81);
    stx_zp(c, bus, 0x7A);
    sty_zp(c, bus, 0x7B);
    // P111a kill census (test-only): this point is the armed side of
    // `$6AD6 BEQ $6B1C`, reached once per contacted byte with `$7F` set — the only
    // way the `$6AE2` scan below can run at all.
    // Off by default; see `domain_shell_window_owner_tests`.
    #[cfg(test)]
    crate::domain_shell_window_owner_tests::note_armed_scan();
    ldx_imm(c, bus, 0x00);
    loop {
        ldy_abs_x(c, bus, SHELL_ACTIVE);
        let zero = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x28, zero, 0xBC);
        if !zero {
            ldy_abs_x(c, bus, SHELL_Y_HI);
            cpy_zp(c, bus, 0x77);
            let zero = c.z;
            let _ = branch_rel(c, bus, 0xD0, 0x21, !zero, 0xBC);
            if zero {
                ldy_abs_x(c, bus, SHELL_X_HI);
                lda_abs_y(c, bus, XC_TO_BYTE_TABLE);
                cmp_zp(c, bus, 0x7B);
                let zero = c.z;
                let _ = branch_rel(c, bus, 0xD0, 0x17, !zero, 0xB9);
                if zero {
                    lda_abs_y(c, bus, XC_TO_PIXEL_TABLE);
                    and_zp(c, bus, 0x7C);
                    let zero = c.z;
                    let _ = branch_rel(c, bus, 0xF0, 0x10, zero, 0xA9);
                    if !zero {
                        lda_imm(c, bus, 0x00);
                        // P111a kill census (test-only): the byte about to be
                        // zeroed is `$431D + X`, and X is one of `0,5,…,35`, so
                        // which shell record owns it is the stride law of
                        // `twin_target`; see `domain_shell_window_owner_tests`.
                        #[cfg(test)]
                        crate::domain_shell_window_owner_tests::note_kill(c.x);
                        sta_abs_x(c, bus, 0x431D);
                        ldx_zp(c, bus, 0x76);
                        sta_abs_x(c, bus, BOMB_STATUS);
                        if !jsr_to_abs(c, bus, BOMB_SHOT_FX_ENTRY, DRAW_BOMB_BOMB_FX_RETURN) {
                            return false;
                        }
                        jmp_abs(c, bus, 0x6B18);
                        ldy_zp(c, bus, 0x7B);
                        ldx_zp(c, bus, 0x7A);
                        do_rts(c, bus, 0x60, 0x20);
                        return true;
                    }
                }
            }
        }
        txa(c, bus, 0x18);
        clc(c, bus, 0x69);
        adc_imm(c, bus, 0x05);
        tax(c, bus, 0xE0);
        cpx_imm(c, bus, 0x28);
        if branch_rel(c, bus, 0x90, 0xCA, !c.c, 0xA4) {
            continue;
        }
        break;
    }
    ldy_zp(c, bus, 0x7B);
    ldx_zp(c, bus, 0x7A);
    do_rts(c, bus, 0x60, 0x20);
    true
}

/// `$4C32-$4CE6`: draw the para body/chute rows. Entry A is the already-XORed
/// first body pixel. `$7E` nonzero takes the plain XOR rows; zero takes the
/// body rows, where each nonzero pixel calls `check_fall_hit` first.
fn draw_para_body<B: Bus>(c: &mut Cpu, bus: &mut B) {
    sta_ind_y(c, bus, 0x76);
    inx(c, bus, 0xBD);
    lda_abs_x(c, bus, HIRES_ROW_HIGH_TABLE);
    sta_zp(c, bus, 0x77);
    lda_abs_x(c, bus, HIRES_ROW_LOW_TABLE);
    sta_zp(c, bus, 0x76);
    lda_ind_y(c, bus, 0x76);
    eor_imm(c, bus, 0x3E);
    sta_ind_y(c, bus, 0x76);
    inx(c, bus, 0xA5);
    lda_zp(c, bus, 0x7E);
    let zero = c.z;
    let _ = branch_rel(c, bus, 0xF0, 0x44, zero, 0xBD);
    if zero {
        draw_para_body_check(c, bus);
    } else {
        draw_para_body_plain(c, bus);
    }
}

/// `$4C4A-$4C8D`: plain XOR rows, no collision test.
fn draw_para_body_plain<B: Bus>(c: &mut Cpu, bus: &mut B) {
    const IMM: [u8; 4] = [0x5D, 0x1C, 0x14, 0x22];
    for (i, &imm) in IMM.iter().enumerate() {
        lda_abs_x(c, bus, HIRES_ROW_HIGH_TABLE);
        sta_zp(c, bus, 0x77);
        lda_abs_x(c, bus, HIRES_ROW_LOW_TABLE);
        sta_zp(c, bus, 0x76);
        lda_ind_y(c, bus, 0x76);
        eor_imm(c, bus, imm);
        sta_ind_y(c, bus, 0x76);
        if i != 3 {
            inx(c, bus, 0xBD);
        }
    }
    do_rts(c, bus, 0x60, 0xBD);
}

/// `$4C8E-$4CE5`: body rows; each nonzero pixel calls `check_fall_hit`.
fn draw_para_body_check<B: Bus>(c: &mut Cpu, bus: &mut B) {
    const IMM: [u8; 4] = [0x5D, 0x1C, 0x14, 0x22];
    const RET: [u16; 4] = [0x4C9F, 0x4CB5, 0x4CCB, 0x4CE1];
    for (i, &imm) in IMM.iter().enumerate() {
        if i != 0 {
            inx(c, bus, 0xBD);
        }
        lda_abs_x(c, bus, HIRES_ROW_HIGH_TABLE);
        sta_zp(c, bus, 0x77);
        lda_abs_x(c, bus, HIRES_ROW_LOW_TABLE);
        sta_zp(c, bus, 0x76);
        lda_ind_y(c, bus, 0x76);
        let zero = c.z;
        // P91a forensic hooks (test-only): `LDA ($76),Y` has run and the store
        // that follows has not, so the page read here is the page this gate read,
        // `!zero` is the answer its `BEQ` gave, and `$76:$77` plus `Y` still hold
        // the address it asked about. Off by default; only the P91a census arms it.
        #[cfg(test)]
        crate::domain_para_gate_freshness_tests::note_gate(c, bus, !zero);
        let _ = branch_rel(c, bus, 0xF0, 0x03, zero, 0x20);
        if !zero && !jsr_to_abs(c, bus, CHECK_FALL_HIT_ENTRY, RET[i]) {
            return;
        }
        eor_imm(c, bus, imm);
        sta_ind_y(c, bus, 0x76);
    }
    do_rts(c, bus, 0x60, 0x48);
}

/// `$4BCB-$4C32`: draws the chute-less falling paratrooper row. Bumps X to
/// the body row, projects the hires address through the column tables, XORs
/// the `$08` body pixel and tail-jumps into `draw_para_body` at `$4C32`.
fn draw_para_no_chute<B: Bus>(c: &mut Cpu, bus: &mut B) {
    inx(c, bus, 0xE8);
    inx(c, bus, 0xE8);
    inx(c, bus, 0xE8);
    inx(c, bus, 0xBD);
    lda_abs_x(c, bus, HIRES_ROW_HIGH_TABLE);
    sta_zp(c, bus, 0x77);
    lda_abs_x(c, bus, HIRES_ROW_LOW_TABLE);
    sta_zp(c, bus, 0x76);
    lda_ind_y(c, bus, 0x76);
    eor_imm(c, bus, 0x08);
    jmp_abs(c, bus, DRAW_PARA_BODY_ENTRY);
}

/// `$4CE6-$4D36`: scan the eight para records for one that overlaps the gun's
/// column/row window. On a hit the record is marked `$FF` and `explode_para`
/// is called; the routine then returns to the dispatcher at the `jsr` target.
fn check_fall_hit<B: Bus>(c: &mut Cpu, bus: &mut B) {
    // P91a forensic hooks (test-only): the scan's own entry count, which the
    // census checks against the gates it logged — if the two disagree, the census
    // is not standing where the machine's `JSR $4CE6` stands.
    #[cfg(test)]
    crate::domain_para_gate_freshness_tests::note_scan();
    pha(c, bus, 0x8A);
    txa(c, bus, 0x48);
    pha(c, bus, 0xA2);
    ldx_imm(c, bus, 0x00);
    stx_zp(c, bus, 0x7F);
    loop {
        ldx_zp(c, bus, 0x7F);
        lda_abs_x(c, bus, PARA_BASE);
        ora_abs_x(c, bus, PARA_OLD_STATUS);
        let zero = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x30, zero, 0xBD);
        if !zero {
            lda_abs_x(c, bus, PARA_X);
            cmp_zp(c, bus, 0x7B);
            let zero = c.z;
            let _ = branch_rel(c, bus, 0xD0, 0x29, !zero, 0xE4);
            if zero {
                cpx_zp(c, bus, 0x78);
                let zero = c.z;
                let _ = branch_rel(c, bus, 0xF0, 0x25, zero, 0xA5);
                if !zero {
                    lda_zp(c, bus, 0x7D);
                    clc(c, bus, 0x69);
                    adc_imm(c, bus, 0x09);
                    cmp_abs_x(c, bus, PARA_Y);
                    let carry = c.c;
                    let _ = branch_rel(c, bus, 0x90, 0x1B, !carry, 0xBD);
                    if carry {
                        lda_abs_x(c, bus, PARA_Y);
                        clc(c, bus, 0x69);
                        adc_imm(c, bus, 0x04);
                        cmp_zp(c, bus, 0x7D);
                        let carry = c.c;
                        let _ = branch_rel(c, bus, 0x90, 0x11, !carry, 0xBD);
                        if carry {
                            lda_abs_x(c, bus, PARA_BASE);
                            cmp_imm(c, bus, 0xFF);
                            let zero = c.z;
                            let _ = branch_rel(c, bus, 0xF0, 0x0A, zero, 0xA9);
                            if !zero {
                                lda_imm(c, bus, 0xFF);
                                sta_abs_x(c, bus, PARA_BASE);
                                lda_imm(c, bus, 0x01);
                                jsr_abs(c, bus, EXPLODE_PARA_ENTRY);
                                explode_para(c, bus);
                                return;
                            }
                        }
                    }
                }
            }
        }
        lda_zp(c, bus, 0x7F);
        clc(c, bus, 0x69);
        adc_imm(c, bus, 0x05);
        sta_zp(c, bus, 0x7F);
        cmp_imm(c, bus, 0x28);
        if branch_rel(c, bus, 0x90, 0xBB, !c.c, 0x68) {
            continue;
        }
        break;
    }
    pla(c, bus, 0xAA);
    tax(c, bus, 0x68);
    pla(c, bus, 0x60);
    do_rts(c, bus, 0x60, 0x48);
}

/// `$4D36-$4D4A`: push the para's x/y position plus three zero bytes and tail
/// into `AddShrapnel` at `$510E`. The routine leaves `pc` at `$510E`; the
/// generated stream runs the callee and its `rts` at `$4D49` returns to the
/// caller.
fn explode_para<B: Bus>(c: &mut Cpu, bus: &mut B) {
    pha(c, bus, 0xBD);
    lda_abs_x(c, bus, PARA_X);
    pha(c, bus, 0xA9);
    lda_imm(c, bus, 0x00);
    pha(c, bus, 0xBD);
    lda_abs_x(c, bus, PARA_Y);
    pha(c, bus, 0xA9);
    lda_imm(c, bus, 0x00);
    pha(c, bus, 0x48);
    pha(c, bus, 0x20);
    jsr_abs(c, bus, ADD_SHRAPNEL_ENTRY);
}

/// `$510E-$526C`: allocate up to N shrapnel fragments of a type at a
/// column/row position. Eight `PLA`s pop the `JSR` return address plus six
/// spawn parameters; the RNG is stepped per fragment, velocity/colour come
/// from the `$526C..$52DC` tables, and the x/y offsets are sign-flipped when
/// the RNG half-byte lands below the per-type threshold. The slot scan wraps X
/// at `$0E` and gives up after `$0F` misses unless the fragment type is >= 3.
fn add_shrapnel<B: Bus>(c: &mut Cpu, bus: &mut B) {
    stx_abs(c, bus, SHRAPNEL_SPAWN_ENTRY_X);
    sty_abs(c, bus, SHRAPNEL_SPAWN_ENTRY_Y);
    pla(c, bus, 0xAA);
    tax(c, bus, 0x68);
    pla(c, bus, 0xA8);
    tay(c, bus, 0x68);
    pla(c, bus, 0x0A);
    asl_a(c, bus, 0x0A);
    asl_a(c, bus, 0x0A);
    asl_a(c, bus, 0x8D);
    sta_abs(c, bus, SHRAPNEL_SPAWN_Y_VELOCITY_BIAS);
    pla(c, bus, 0x0A);
    asl_a(c, bus, 0x0A);
    asl_a(c, bus, 0x0A);
    asl_a(c, bus, 0x8D);
    sta_abs(c, bus, SHRAPNEL_SPAWN_X_VELOCITY_BIAS);
    pla(c, bus, 0x8D);
    sta_abs(c, bus, SHRAPNEL_SPAWN_ROW);
    pla(c, bus, 0x8D);
    sta_abs(c, bus, SHRAPNEL_SPAWN_COL_LO);
    pla(c, bus, 0x8D);
    sta_abs(c, bus, SHRAPNEL_SPAWN_COL_HI);
    pla(c, bus, 0x8D);
    sta_abs(c, bus, SHRAPNEL_SPAWN_KIND);
    asl_a(c, bus, 0x0A);
    asl_a(c, bus, 0x0A);
    asl_a(c, bus, 0x0A);
    asl_a(c, bus, 0x8D);
    sta_abs(c, bus, SHRAPNEL_SPAWN_COLOR_TABLE_OFFSET);
    tya(c, bus, 0x48);
    pha(c, bus, 0x8A);
    txa(c, bus, 0x48);
    pha(c, bus, 0xA9);
    lda_imm(c, bus, 0x01);
    sta_abs(c, bus, SHRAPNEL_SPAWN_COLOR_REROLLS);
    lda_abs(c, bus, RNG_WORD_HI);
    lsr_a(c, bus, 0x29);
    and_imm(c, bus, 0x03);
    let pos_keep = !c.z;
    if !branch_rel(c, bus, 0xD0, 0x05, pos_keep, 0xA9) {
        lda_imm(c, bus, 0xFF);
        sta_abs(c, bus, SHRAPNEL_SPAWN_COLOR_REROLLS);
    }
    ldy_abs(c, bus, SHRAPNEL_SPAWN_KIND);
    lda_abs(c, bus, RNG_WORD_LO);
    and_imm(c, bus, 0x03);
    adc_abs_y(c, bus, SHRAPNEL_SPAWN_COUNT_TABLE);
    sta_abs(c, bus, SHRAPNEL_SPAWN_FRAGMENTS_LEFT);
    ldx_abs(c, bus, SHRAPNEL_SPAWN_SCAN_CURSOR);

    loop {
        lda_abs(c, bus, RNG_WORD_LO);
        adc_imm(c, bus, 0x7B);
        sta_abs(c, bus, RNG_WORD_LO);
        lda_abs(c, bus, RNG_WORD_HI);
        adc_imm(c, bus, 0xCF);
        sta_abs(c, bus, RNG_WORD_HI);
        lda_abs(c, bus, RNG_WORD_LO);
        and_imm(c, bus, 0x0F);
        clc(c, bus, 0x6D);
        adc_abs(c, bus, SHRAPNEL_SPAWN_COLOR_TABLE_OFFSET);
        tay(c, bus, 0xB9);
        lda_abs_y(c, bus, SHRAPNEL_SPAWN_FRAGMENT_TABLE);
        tay(c, bus, 0xA9);
        lda_imm(c, bus, 0x0F);
        sta_zp(c, bus, 0x74);

        let mut use_slot = false;
        loop {
            inx(c, bus, 0xE0);
            cpx_imm(c, bus, 0x0E);
            let no_wrap = !c.c;
            if !branch_rel(c, bus, 0x90, 0x02, no_wrap, 0xA2) {
                ldx_imm(c, bus, 0x00);
            }
            lda_abs_x(c, bus, SHRAPNEL_STATUS);
            cmp_imm(c, bus, 0x03);
            let free = !c.c;
            if branch_rel(c, bus, 0x90, 0x0B, free, 0xC6) {
                use_slot = true;
                break;
            }
            dec_zp(c, bus, 0x74);
            let retry = !c.z;
            if branch_rel(c, bus, 0xD0, 0xEE, retry, 0xC0) {
                continue;
            }
            cpy_imm(c, bus, 0x03);
            let keep = c.c;
            if branch_rel(c, bus, 0xB0, 0x03, keep, 0x4C) {
                use_slot = true;
                break;
            }
            jmp_abs(c, bus, 0x525A);
            break;
        }

        if use_slot {
            tya(c, bus, 0x9D);
            sta_abs_x(c, bus, SHRAPNEL_STATUS);
            tay(c, bus, 0xAD);
            lda_abs(c, bus, RNG_WORD_HI);
            and_abs_y(c, bus, SHRAPNEL_SPAWN_VELOCITY_MASK);
            sta_abs_x(c, bus, SHRAPNEL_X_VELOCITY);
            lda_abs(c, bus, RNG_WORD_HI);
            rol_a(c, bus, 0xAD);
            lda_abs(c, bus, RNG_WORD_LO);
            ror_a(c, bus, 0x6A);
            ror_a(c, bus, 0x6A);
            ror_a(c, bus, 0x6A);
            ror_a(c, bus, 0x39);
            and_abs_y(c, bus, SHRAPNEL_SPAWN_VELOCITY_MASK);
            sta_abs_x(c, bus, SHRAPNEL_Y_VELOCITY);
            lda_abs(c, bus, SHRAPNEL_SPAWN_KIND);
            cmp_imm(c, bus, 0x03);
            let dbl = c.c;
            if !branch_rel(c, bus, 0x90, 0x06, !dbl, 0x1E) {
                asl_abs_x(c, bus, SHRAPNEL_Y_VELOCITY);
                asl_abs_x(c, bus, SHRAPNEL_X_VELOCITY);
            }
            lda_abs(c, bus, SHRAPNEL_SPAWN_COL_HI);
            sta_abs_x(c, bus, SHRAPNEL_X_COLUMN);
            lda_abs(c, bus, RNG_WORD_LO);
            eor_abs(c, bus, RNG_WORD_HI);
            pha(c, bus, 0xAC);
            ldy_abs(c, bus, SHRAPNEL_SPAWN_KIND);
            and_abs_y(c, bus, SHRAPNEL_SPAWN_XPOS_MASK);
            cmp_abs_y(c, bus, SHRAPNEL_SPAWN_XPOS_HALF);
            let dont_neg = c.c;
            if !branch_rel(c, bus, 0xB0, 0x0C, dont_neg, 0x48) {
                pha(c, bus, 0xBD);
                lda_abs_x(c, bus, SHRAPNEL_X_VELOCITY);
                eor_imm(c, bus, 0xFF);
                adc_imm(c, bus, 0x01);
                sta_abs_x(c, bus, SHRAPNEL_X_VELOCITY);
                pla(c, bus, 0x18);
            }
            clc(c, bus, 0x6D);
            adc_abs(c, bus, SHRAPNEL_SPAWN_COL_LO);
            jmp_abs(c, bus, 0x51FB);
            loop {
                cmp_imm(c, bus, 0x07);
                let sub = c.c;
                if !branch_rel(c, bus, 0xB0, 0xF7, sub, 0x0A) {
                    break;
                }
                sbc_imm(c, bus, 0x07);
                inc_abs_x(c, bus, SHRAPNEL_X_COLUMN);
            }
            asl_a(c, bus, 0x0A);
            asl_a(c, bus, 0x0A);
            asl_a(c, bus, 0x9D);
            sta_abs_x(c, bus, SHRAPNEL_X_PIXEL_X8);
            pla(c, bus, 0x4A);
            lsr_a(c, bus, 0x4A);
            lsr_a(c, bus, 0x4A);
            lsr_a(c, bus, 0x4A);
            lsr_a(c, bus, 0x39);
            and_abs_y(c, bus, SHRAPNEL_SPAWN_YPOS_MASK);
            cpy_imm(c, bus, 0x04);
            let neg_y = c.z;
            let mut do_neg = neg_y;
            if !branch_rel(c, bus, 0xF0, 0x05, neg_y, 0xD9) {
                cmp_abs_y(c, bus, SHRAPNEL_SPAWN_YPOS_HALF);
                let pos_y = c.c;
                if !branch_rel(c, bus, 0xB0, 0x0C, pos_y, 0x48) {
                    do_neg = true;
                }
            }
            if do_neg {
                pha(c, bus, 0xBD);
                lda_abs_x(c, bus, SHRAPNEL_Y_VELOCITY);
                eor_imm(c, bus, 0xFF);
                adc_imm(c, bus, 0x01);
                sta_abs_x(c, bus, SHRAPNEL_Y_VELOCITY);
                pla(c, bus, 0x18);
            }
            clc(c, bus, 0x6D);
            adc_abs(c, bus, SHRAPNEL_SPAWN_ROW);
            sta_abs_x(c, bus, SHRAPNEL_Y);
            lda_abs(c, bus, SHRAPNEL_SPAWN_X_VELOCITY_BIAS);
            clc(c, bus, 0x7D);
            adc_abs_x(c, bus, SHRAPNEL_X_VELOCITY);
            sta_abs_x(c, bus, SHRAPNEL_X_VELOCITY);
            lda_abs(c, bus, SHRAPNEL_SPAWN_Y_VELOCITY_BIAS);
            clc(c, bus, 0x7D);
            adc_abs_x(c, bus, SHRAPNEL_Y_VELOCITY);
            sta_abs_x(c, bus, SHRAPNEL_Y_VELOCITY);
            lda_abs(c, bus, SHRAPNEL_SPAWN_COLOR_REROLLS);
            let reuse = c.z;
            if !branch_rel(c, bus, 0xF0, 0x12, reuse, 0xCE) {
                dec_abs(c, bus, SHRAPNEL_SPAWN_COLOR_REROLLS);
                lda_abs(c, bus, RNG_WORD_LO);
                eor_abs(c, bus, RNG_WORD_HI);
                and_imm(c, bus, 0x03);
                tay(c, bus, 0xB9);
                lda_abs_y(c, bus, SHRAPNEL_SPAWN_COLOR_SET);
                sta_abs(c, bus, SHRAPNEL_SPAWN_COLOR);
            }
            lda_abs(c, bus, SHRAPNEL_SPAWN_COLOR);
            sta_abs_x(c, bus, SHRAPNEL_COLOR);
        }

        dec_abs(c, bus, SHRAPNEL_SPAWN_FRAGMENTS_LEFT);
        let done = c.z;
        if branch_rel(c, bus, 0xF0, 0x03, done, 0x4C) {
            break;
        }
        jmp_abs(c, bus, 0x5164);
    }

    stx_abs(c, bus, SHRAPNEL_SPAWN_SCAN_CURSOR);
    ldx_abs(c, bus, SHRAPNEL_SPAWN_ENTRY_X);
    ldy_abs(c, bus, SHRAPNEL_SPAWN_ENTRY_Y);
    do_rts(c, bus, 0x60, 0x00);
}

/// `$52EE-$5401`: two passes over the 14 shrapnel fragments. Pass 1 redraws
/// the old frame from the `*_old_*` mirrors (XOR erase); pass 2 advances the
/// RNG LCG with the 6502's live carry chain, probes collisions (background,
/// para, flier), copies the new state into the old mirrors, then integrates x
/// with the `$38` wrap and the sign-preserving `yvel >> 3` gravity shift.
fn update_shrapnel<B: Bus>(c: &mut Cpu, bus: &mut B) {
    // P65b screen-feed hooks (test-only): the entry half of one full
    // `$52EE` call. Off by default; see `domain_screenfeed_tests`.
    #[cfg(test)]
    crate::domain_screenfeed_tests::routine_entry(bus);
    #[cfg(test)]
    crate::domain_shrapnel_gate_freshness_tests::segment_entry(bus);
    ldx_imm(c, bus, 0x00);
    stx_zp(c, bus, 0x85);
    loop {
        lda_abs_x(c, bus, SHRAPNEL_OLD_X_PIXEL_X8);
        lsr_a(c, bus, 0x4A);
        lsr_a(c, bus, 0x4A);
        lsr_a(c, bus, 0x85);
        sta_zp(c, bus, 0x83);
        lda_abs_x(c, bus, SHRAPNEL_OLD_STATUS);
        sta_zp(c, bus, 0x86);
        if !jsr_to_abs(
            c,
            bus,
            GET_SHRAPNEL_BITMAP_ENTRY,
            UPDATE_SHRAPNEL_ERASE_BITMAP_RETURN,
        ) {
            return;
        }
        ldx_zp(c, bus, 0x85);
        ldy_abs_x(c, bus, SHRAPNEL_OLD_X_COLUMN);
        lda_abs_x(c, bus, SHRAPNEL_OLD_COLOR);
        sta_zp(c, bus, 0x8F);
        lda_abs_x(c, bus, SHRAPNEL_OLD_Y);
        tax(c, bus, 0x20);
        if !jsr_to_abs(
            c,
            bus,
            DRAW_SHRAP_FRAG_ENTRY,
            UPDATE_SHRAPNEL_ERASE_FRAG_RETURN,
        ) {
            return;
        }
        inc_zp(c, bus, 0x85);
        ldx_zp(c, bus, 0x85);
        cpx_imm(c, bus, 0x0E);
        let more = !c.c;
        if !branch_rel(c, bus, 0x90, 0xD7, more, 0xA2) {
            break;
        }
    }

    ldx_imm(c, bus, 0x00);
    loop {
        stx_zp(c, bus, 0x85);
        lda_abs(c, bus, RNG_WORD_LO);
        adc_imm(c, bus, 0xCB);
        sta_abs(c, bus, RNG_WORD_LO);
        lda_abs(c, bus, RNG_WORD_HI);
        adc_imm(c, bus, 0x39);
        sta_abs(c, bus, RNG_WORD_HI);
        ldx_zp(c, bus, 0x85);
        lda_abs_x(c, bus, SHRAPNEL_X_PIXEL_X8);
        lsr_a(c, bus, 0x4A);
        lsr_a(c, bus, 0x4A);
        lsr_a(c, bus, 0x85);
        sta_zp(c, bus, 0x83);
        lda_abs_x(c, bus, SHRAPNEL_STATUS);
        sta_zp(c, bus, 0x86);
        if !jsr_to_abs(
            c,
            bus,
            GET_SHRAPNEL_BITMAP_ENTRY,
            UPDATE_SHRAPNEL_DRAW_BITMAP_RETURN,
        ) {
            return;
        }
        ldx_zp(c, bus, 0x85);
        ldy_abs_x(c, bus, SHRAPNEL_X_COLUMN);
        lda_abs_x(c, bus, SHRAPNEL_Y);
        tax(c, bus, 0x20);
        // P65a forensic hooks (test-only): log every `$5460` gate call of
        // natural play and the para/flier rule outcomes. The gate only
        // reads, so the bitmap `$76-$7F` and the screen block are still
        // valid when `capture_post` runs; the carry is the gate result.
        #[cfg(test)]
        let gate_pre = crate::domain_gate_forensics_tests::capture_pre(c, bus);
        #[cfg(test)]
        let feed_pre = crate::domain_screenfeed_tests::gate_pre(c, bus);
        #[cfg(test)]
        let fresh_pre = crate::domain_shrapnel_gate_freshness_tests::gate_pre(c, bus);
        if !jsr_to_abs(c, bus, SHRAP_FRAG_GATE_ENTRY, UPDATE_SHRAPNEL_GATE_RETURN) {
            return;
        }
        #[cfg(test)]
        crate::domain_gate_forensics_tests::capture_post(c, bus, gate_pre);
        #[cfg(test)]
        crate::domain_screenfeed_tests::gate_post(c, bus, feed_pre);
        #[cfg(test)]
        crate::domain_shrapnel_gate_freshness_tests::gate_post(c, fresh_pre);
        let no_coll = c.c;
        if !branch_rel(c, bus, 0xB0, 0x13, no_coll, 0xA6) {
            ldx_zp(c, bus, 0x85);
            lda_abs_x(c, bus, SHRAPNEL_STATUS);
            cmp_imm(c, bus, 0x03);
            let skip = !c.c;
            if !branch_rel(c, bus, 0x90, 0x0A, skip, 0x20) {
                if !jsr_to_abs(
                    c,
                    bus,
                    TEST_SHRP_HIT_PARA_ENTRY,
                    UPDATE_SHRAPNEL_TEST_PARA_RETURN,
                ) {
                    return;
                }
                #[cfg(test)]
                crate::domain_gate_forensics_tests::note_para(c);
                let p_miss = !c.c;
                if !branch_rel(c, bus, 0x90, 0x05, p_miss, 0x20) {
                    if !jsr_to_abs(
                        c,
                        bus,
                        TEST_SHRP_HIT_FLIER_ENTRY,
                        UPDATE_SHRAPNEL_TEST_FLIER_RETURN,
                    ) {
                        return;
                    }
                    #[cfg(test)]
                    crate::domain_gate_forensics_tests::note_flier(c);
                    let f_miss = !c.c;
                    let _ = branch_rel(c, bus, 0x90, 0x00, f_miss, 0xA6);
                }
            }
        }

        ldx_zp(c, bus, 0x85);
        ldy_abs_x(c, bus, SHRAPNEL_X_COLUMN);
        lda_abs_x(c, bus, SHRAPNEL_COLOR);
        sta_zp(c, bus, 0x8F);
        lda_abs_x(c, bus, SHRAPNEL_Y);
        tax(c, bus, 0x20);
        if !jsr_to_abs(
            c,
            bus,
            DRAW_SHRAP_FRAG_ENTRY,
            UPDATE_SHRAPNEL_NO_COLL_FRAG_RETURN,
        ) {
            return;
        }
        ldx_zp(c, bus, 0x85);
        lda_abs_x(c, bus, SHRAPNEL_COLOR);
        sta_abs_x(c, bus, SHRAPNEL_OLD_COLOR);
        lda_abs_x(c, bus, SHRAPNEL_X_PIXEL_X8);
        sta_abs_x(c, bus, SHRAPNEL_OLD_X_PIXEL_X8);
        lda_abs_x(c, bus, SHRAPNEL_X_COLUMN);
        sta_abs_x(c, bus, SHRAPNEL_OLD_X_COLUMN);
        lda_abs_x(c, bus, SHRAPNEL_Y);
        sta_abs_x(c, bus, SHRAPNEL_OLD_Y);
        lda_abs_x(c, bus, SHRAPNEL_STATUS);
        sta_abs_x(c, bus, SHRAPNEL_OLD_STATUS);

        let dead = c.z;
        let mut disable = false;
        if !branch_rel(c, bus, 0xF0, 0x64, dead, 0xBD) {
            lda_abs_x(c, bus, SHRAPNEL_X_PIXEL_X8);
            clc(c, bus, 0x7D);
            adc_abs_x(c, bus, SHRAPNEL_X_VELOCITY);
            let non_neg = !c.n;
            if !branch_rel(c, bus, 0x10, 0x09, non_neg, 0x18) {
                clc(c, bus, 0x69);
                adc_imm(c, bus, 0x38);
                dec_abs_x(c, bus, SHRAPNEL_X_COLUMN);
                jmp_abs(c, bus, 0x53B0);
            } else {
                cmp_imm(c, bus, 0x38);
                let in_range = !c.c;
                if !branch_rel(c, bus, 0x90, 0x05, in_range, 0xE9) {
                    sbc_imm(c, bus, 0x38);
                    inc_abs_x(c, bus, SHRAPNEL_X_COLUMN);
                }
            }
            sta_abs_x(c, bus, SHRAPNEL_X_PIXEL_X8);
            lda_abs_x(c, bus, SHRAPNEL_X_COLUMN);

            let t1 = c.n;
            if branch_rel(c, bus, 0x30, 0x3C, t1, 0xF0) {
                disable = true;
            }
            if !disable {
                let t2 = c.z;
                if branch_rel(c, bus, 0xF0, 0x3A, t2, 0xC9) {
                    disable = true;
                }
            }
            if !disable {
                cmp_imm(c, bus, 0x26);
                let t3 = c.c;
                if branch_rel(c, bus, 0xB0, 0x36, t3, 0xAD) {
                    disable = true;
                }
            }
            if !disable {
                lda_abs(c, bus, RNG_WORD_LO);
                and_imm(c, bus, 0x1F);
                let t4 = c.z;
                if branch_rel(c, bus, 0xF0, 0x2F, t4, 0x38) {
                    disable = true;
                }
            }
            if !disable {
                sec(c, bus, 0xFE);
                inc_abs_x(c, bus, SHRAPNEL_Y_VELOCITY);
                inc_abs_x(c, bus, SHRAPNEL_Y_VELOCITY);
                let neg_y = c.n;
                if !branch_rel(c, bus, 0x30, 0x01, neg_y, 0x18) {
                    clc(c, bus, 0x08);
                }
                php(c, bus, 0xBD);
                lda_abs_x(c, bus, SHRAPNEL_Y_VELOCITY);
                ror_a(c, bus, 0x28);
                plp(c, bus, 0x08);
                php(c, bus, 0x6A);
                ror_a(c, bus, 0x28);
                plp(c, bus, 0x6A);
                ror_a(c, bus, 0x18);
                clc(c, bus, 0x7D);
                adc_abs_x(c, bus, SHRAPNEL_Y);
                sta_abs_x(c, bus, SHRAPNEL_Y);
                cmp_imm(c, bus, 0xBE);
                let t5 = c.c;
                if branch_rel(c, bus, 0xB0, 0x10, t5, 0xAC) {
                    disable = true;
                }
            }
            if !disable {
                ldy_abs(c, bus, GUN_DESTROY_TIMER);
                let t6 = !c.z;
                if !branch_rel(c, bus, 0xD0, 0x10, t6, 0xBC) {
                    ldy_abs_x(c, bus, SHRAPNEL_STATUS);
                    cpy_imm(c, bus, 0x03);
                    let t7 = !c.c;
                    if !branch_rel(c, bus, 0x90, 0x09, t7, 0xC9) {
                        cmp_imm(c, bus, 0x96);
                        let t8 = !c.c;
                        if !branch_rel(c, bus, 0x90, 0x05, t8, 0xA9) {
                            disable = true;
                        }
                    }
                }
            }
        }
        if disable {
            lda_imm(c, bus, 0x00);
            sta_abs_x(c, bus, SHRAPNEL_STATUS);
        }
        inx(c, bus, 0xE0);
        cpx_imm(c, bus, 0x0E);
        let done = c.c;
        if branch_rel(c, bus, 0xB0, 0x03, done, 0x4C) {
            break;
        }
        jmp_abs(c, bus, 0x531D);
    }
    // P65b screen-feed hooks (test-only): the exit half of the call.
    #[cfg(test)]
    crate::domain_screenfeed_tests::routine_exit(bus);
    do_rts(c, bus, 0x60, 0xA5);
}

/// `$5420-$545F`: XOR a 2x5 shrapnel fragment into HIRES. The caller passes
/// the screen row in X and the fragment's Y offset in Y; the routine picks the
/// even/odd color masks from `$5646/$5647` and walks ten bitmap bytes, advancing
/// the row pointer once per iteration.
fn draw_shrap_frag<B: Bus>(c: &mut Cpu, bus: &mut B) {
    stx_zp(c, bus, 0x84);
    tya(c, bus, 0x29);
    let _ = fetch_const(c, bus, 0x29);
    let v = fetch_const(c, bus, 0x01);
    c.a &= v;
    c.nz(c.a);
    edge(c);
    clc(c, bus, 0x65);
    adc_zp(c, bus, 0x8F);
    tax(c, bus, 0xBD);
    lda_abs_x(c, bus, 0x5646);
    sta_zp(c, bus, 0x8D);
    lda_abs_x(c, bus, 0x5647);
    sta_zp(c, bus, 0x8E);
    ldx_imm(c, bus, 0x00);
    loop {
        stx_zp(c, bus, 0x82);
        ldx_zp(c, bus, 0x84);
        lda_abs_x(c, bus, HIRES_ROW_HIGH_TABLE);
        sta_zp(c, bus, 0x81);
        lda_abs_x(c, bus, HIRES_ROW_LOW_TABLE);
        sta_zp(c, bus, 0x80);
        inc_zp(c, bus, 0x84);
        ldx_zp(c, bus, 0x82);
        let v = zp_x_read(c, bus, 0x76);
        c.a = v;
        c.nz(v);
        edge(c);
        and_zp(c, bus, 0x8D);
        eor_ind_y(c, bus, 0x80);
        sta_ind_y(c, bus, 0x80);
        iny(c, bus, 0xE8);
        inx(c, bus, 0xB5);
        let v = zp_x_read(c, bus, 0x76);
        c.a = v;
        c.nz(v);
        edge(c);
        and_zp(c, bus, 0x8E);
        eor_ind_y(c, bus, 0x80);
        sta_ind_y(c, bus, 0x80);
        dey(c, bus, 0xE8);
        inx(c, bus, 0xE0);
        cpx_imm(c, bus, 0x0A);
        if branch_rel(c, bus, 0x90, 0xD6, !c.c, 0x60) {
            continue;
        }
        break;
    }
    do_rts(c, bus, 0x60, 0x86);
}

/// `$5A6B-$5B26`: copy the 12-byte walking-trooper frame selected by
/// `$5B2A` (x lo) into the `$5B58` staging buffer, then XOR six 2-byte rows
/// into HIRES.  Each row reloads the row address from the `$4D5E`/`$4E1E`
/// tables, XORs the staged pair, and steps Y back for the next row.
fn draw_walking_para<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_abs(c, bus, PARWALK_X_LO);
    asl_a(c, bus, 0xAA);
    tax(c, bus, 0xBD);
    lda_abs_x(c, bus, 0x5B4A);
    sta_zp(c, bus, 0x76);
    lda_abs_x(c, bus, 0x5B4B);
    sta_zp(c, bus, 0x77);
    ldy_imm(c, bus, 0x0B);
    loop {
        lda_ind_y(c, bus, 0x76);
        sta_abs_y(c, bus, 0x5B58);
        dey(c, bus, 0x10);
        if !branch_rel(c, bus, 0x10, 0xF8, !c.n, 0xAE) {
            break;
        }
    }
    ldx_abs(c, bus, PARWALK_Y);
    ldy_abs(c, bus, PARWALK_X_HI);
    for row in 0..6u16 {
        lda_abs_x(c, bus, HIRES_ROW_HIGH_TABLE + row);
        sta_zp(c, bus, 0x77);
        lda_abs_x(c, bus, HIRES_ROW_LOW_TABLE + row);
        sta_zp(c, bus, 0x76);
        lda_ind_y(c, bus, 0x76);
        eor_abs(c, bus, 0x5B58 + row * 2);
        sta_ind_y(c, bus, 0x76);
        iny(c, bus, 0xB1);
        lda_ind_y(c, bus, 0x76);
        eor_abs(c, bus, 0x5B59 + row * 2);
        sta_ind_y(c, bus, 0x76);
        if row < 5 {
            dey(c, bus, 0xBD);
        }
    }
    do_rts(c, bus, 0x60, 0x00);
}

/// `$5491-$5503`: test the current shrapnel fragment against every live
/// parachute slot. Overlap shifts the 2x5 fragment window and ANDs it against
/// the para image mask `$60AE,Y`; a clash below row 4 pops the chute, a body
/// hit clears the slot and scores +2, then six spawn params are pushed and
/// `add_shrapnel` is called before re-arming `$83/$86` and tail-calling
/// `$5402`.
fn test_shrp_hit_para<B: Bus>(c: &mut Cpu, bus: &mut B) {
    ldx_zp(c, bus, 0x85);
    lda_abs_x(c, bus, SHRAPNEL_Y);
    sta_zp(c, bus, 0x84);
    lda_abs_x(c, bus, SHRAPNEL_X_COLUMN);
    sta_zp(c, bus, 0x87);
    ldx_imm(c, bus, 0x00);
    'outer: loop {
        stx_zp(c, bus, 0x88);
        ldy_abs_x(c, bus, PARA_BASE);
        let skip = c.z;
        if branch_rel(c, bus, 0xF0, 0x53, skip, 0xBC) {
            if para_next(c, bus) {
                return;
            }
            continue 'outer;
        }
        ldy_abs_x(c, bus, PARA_OLD_STATUS);
        let skip = c.z;
        if branch_rel(c, bus, 0xF0, 0x4E, skip, 0x38) {
            if para_next(c, bus) {
                return;
            }
            continue 'outer;
        }
        sec(c, bus, 0xBD);
        lda_abs_x(c, bus, PARA_X);
        sbc_zp(c, bus, 0x87);
        cmp_imm(c, bus, 0x02);
        let skip = c.c;
        if branch_rel(c, bus, 0xB0, 0x44, skip, 0x85) {
            if para_next(c, bus) {
                return;
            }
            continue 'outer;
        }
        sta_zp(c, bus, 0x87);
        lda_zp(c, bus, 0x84);
        sec(c, bus, 0xFD);
        sbc_abs_x(c, bus, PARA_OLD_Y);
        cpy_imm(c, bus, 0x00);
        let has_chute = !c.n;
        if branch_rel(c, bus, 0x10, 0x06, has_chute, 0xC9) {
            // @HasChute_54C7
            cmp_imm(c, bus, 0xFC);
            let overlap = c.c;
            if !branch_rel(c, bus, 0xB0, 0x04, overlap, 0xC9) {
                cmp_imm(c, bus, 0x0A);
                let next = c.c;
                if branch_rel(c, bus, 0xB0, 0x2A, next, 0xC9) {
                    if para_next(c, bus) {
                        return;
                    }
                    continue 'outer;
                }
            }
        } else {
            cmp_imm(c, bus, 0x0A);
            let overlap = !c.c;
            if !branch_rel(c, bus, 0x90, 0x0A, overlap, 0xB0) {
                let next = c.c;
                if branch_rel(c, bus, 0xB0, 0x32, next, 0xC9) {
                    if para_next(c, bus) {
                        return;
                    }
                    continue 'outer;
                }
            }
        }
        // @Overlap_54CF
        cmp_imm(c, bus, 0x00);
        let below = c.n;
        if branch_rel(c, bus, 0x30, 0x06, below, 0xA8) {
            // @ParaBelow_54D9
            eor_imm(c, bus, 0xFF);
            clc(c, bus, 0x69);
            adc_imm(c, bus, 0x01);
            tax(c, bus, 0xA0);
            ldy_imm(c, bus, 0x00);
        } else {
            tay(c, bus, 0xA2);
            ldx_imm(c, bus, 0x00);
            jmp_abs(c, bus, 0x54E1);
        }
        // @Comm_54E1
        txa(c, bus, 0x0A);
        asl_a(c, bus, 0x18);
        clc(c, bus, 0x65);
        adc_zp(c, bus, 0x87);
        tax(c, bus, 0xB5);
        let mut clash = false;
        loop {
            let v = zp_x_read(c, bus, 0x76);
            c.a = v;
            c.nz(v);
            edge(c);
            and_abs_y(c, bus, 0x60AE);
            let hit = !c.z;
            if branch_rel(c, bus, 0xD0, 0x16, hit, 0xC8) {
                clash = true;
                break;
            }
            iny(c, bus, 0xC0);
            cpy_imm(c, bus, 0x0A);
            let next = c.c;
            if branch_rel(c, bus, 0xB0, 0x06, next, 0xE8) {
                break;
            }
            inx(c, bus, 0xE8);
            inx(c, bus, 0xE0);
            cpx_imm(c, bus, 0x0A);
            let cont = !c.c;
            if branch_rel(c, bus, 0x90, 0xEE, cont, 0xA5) {
                continue;
            }
            break;
        }
        if !clash {
            if para_next(c, bus) {
                return;
            }
            continue 'outer;
        }
        // @Clash_5504
        ldx_zp(c, bus, 0x88);
        cpy_imm(c, bus, 0x04);
        let body = c.c;
        let mut popped = false;
        if branch_rel(c, bus, 0xB0, 0x0A, body, 0xA9) {
            // @BodyShot_5514
            lda_abs_x(c, bus, PARA_BASE);
            let already = c.z;
            if !branch_rel(c, bus, 0xF0, 0x05, already, 0xA9) {
                lda_imm(c, bus, 0x00);
                sta_abs_x(c, bus, PARA_BASE);
            }
        } else {
            lda_imm(c, bus, 0xFF);
            sta_abs_x(c, bus, PARA_BASE);
            lda_imm(c, bus, 0x01);
            jmp_abs(c, bus, 0x5527);
            popped = true;
        }
        if !popped {
            // @SkipZ_551E
            lda_imm(c, bus, 0x02);
            ldx_imm(c, bus, 0x00);
            if !jsr_to_abs(
                c,
                bus,
                INCREASE_SCORE_ENTRY,
                TEST_SHRP_HIT_PARA_SCORE_RETURN,
            ) {
                return;
            }
            lda_imm(c, bus, 0x00);
        }
        // @Explode_5527
        ldx_zp(c, bus, 0x88);
        pha(c, bus, 0xBD);
        lda_abs_x(c, bus, PARA_X);
        pha(c, bus, 0xA9);
        lda_imm(c, bus, 0x00);
        pha(c, bus, 0xBD);
        lda_abs_x(c, bus, PARA_OLD_Y);
        pha(c, bus, 0xA9);
        lda_imm(c, bus, 0x00);
        pha(c, bus, 0xA9);
        lda_imm(c, bus, 0x01);
        pha(c, bus, 0x20);
        if !jsr_to_abs(
            c,
            bus,
            ADD_SHRAPNEL_ENTRY,
            TEST_SHRP_HIT_PARA_SHRAPNEL_RETURN,
        ) {
            return;
        }
        // $553E tail: re-arm $83/$86 and tail-call $5402.
        ldx_zp(c, bus, 0x85);
        lda_abs_x(c, bus, SHRAPNEL_X_PIXEL_X8);
        lsr_a(c, bus, 0x4A);
        lsr_a(c, bus, 0x4A);
        lsr_a(c, bus, 0x85);
        sta_zp(c, bus, 0x83);
        lda_abs_x(c, bus, SHRAPNEL_STATUS);
        sta_zp(c, bus, 0x86);
        if !jsr_to_abs(
            c,
            bus,
            GET_SHRAPNEL_BITMAP_ENTRY,
            TEST_SHRP_HIT_PARA_BITMAP_RETURN,
        ) {
            return;
        }
        clc(c, bus, 0x60);
        do_rts(c, bus, 0x60, 0xA6);
        return;
    }
}

/// `$54F9-$5503`: advance X by one 5-byte para record; returns true when the
/// scan is exhausted and the routine should return.
#[inline]
fn para_next<B: Bus>(c: &mut Cpu, bus: &mut B) -> bool {
    lda_zp(c, bus, 0x88);
    clc(c, bus, 0x69);
    adc_imm(c, bus, 0x05);
    tax(c, bus, 0xE0);
    cpx_imm(c, bus, 0x28);
    let back = !c.c;
    if branch_rel(c, bus, 0x90, 0x9C, back, 0x60) {
        return false;
    }
    do_rts(c, bus, 0x60, 0xA6);
    true
}

/// `$5552-$560A`: test the current shrapnel fragment against every live flier
/// record. X-overlap gate first (dx < 4 or dx == $FF), then the dy window
/// (< $0A or >= $FC), then a 2-column fragment window ANDed against the
/// flier's CHR-derived bitmap through the `($89)` pointer; a clash clears the
/// flier, pushes six `add_shrapnel` arguments, scores +2 and re-arms `$83/$86`
/// before JSR `$5402`.
fn test_shrp_hit_flier<B: Bus>(c: &mut Cpu, bus: &mut B) {
    ldx_zp(c, bus, 0x85);
    lda_abs_x(c, bus, SHRAPNEL_Y);
    sta_zp(c, bus, 0x84);
    lda_abs_x(c, bus, SHRAPNEL_X_COLUMN);
    sta_zp(c, bus, 0x87);
    ldx_imm(c, bus, 0x00);
    'outer: loop {
        stx_zp(c, bus, 0x88);
        lda_abs_x(c, bus, FLIER_BASE);
        let inactive = c.z;
        if branch_rel(c, bus, 0xF0, 0x05, inactive, 0xBD) {
            if flier_next_via_jmp(c, bus) {
                return;
            }
            continue 'outer;
        }
        lda_abs_x(c, bus, FLIER_STATUS);
        let active = !c.z;
        if !branch_rel(c, bus, 0xD0, 0x03, active, 0x4C) {
            if flier_next_via_jmp(c, bus) {
                return;
            }
            continue 'outer;
        }
        // @Active_556F
        sec(c, bus, 0xA5);
        lda_zp(c, bus, 0x87);
        sbc_abs_x(c, bus, FLIER_OLD_X_COLUMN);
        cmp_imm(c, bus, 0x04);
        let mut xok = false;
        if branch_rel(c, bus, 0x90, 0x07, !c.c, 0xC9) {
            xok = true;
        } else {
            cmp_imm(c, bus, 0xFF);
            if branch_rel(c, bus, 0xF0, 0x03, c.z, 0x4C) {
                xok = true;
            }
        }
        if !xok {
            if flier_next_via_jmp(c, bus) {
                return;
            }
            continue 'outer;
        }
        // @XOverlap_5580
        sta_zp(c, bus, 0x8B);
        lda_zp(c, bus, 0x84);
        sec(c, bus, 0xFD);
        sbc_abs_x(c, bus, FLIER_OLD_Y);
        cmp_imm(c, bus, 0x0A);
        if !branch_rel(c, bus, 0x90, 0x04, !c.c, 0xC9) {
            cmp_imm(c, bus, 0xFC);
            if branch_rel(c, bus, 0x90, 0x6D, !c.c, 0xC9) {
                if flier_next(c, bus) {
                    return;
                }
                continue 'outer;
            }
        }
        // @Overlap_5590
        cmp_imm(c, bus, 0x00);
        let below = c.n;
        if branch_rel(c, bus, 0x30, 0x06, below, 0xA8) {
            // @FlierBelow_559A
            eor_imm(c, bus, 0xFF);
            clc(c, bus, 0x69);
            adc_imm(c, bus, 0x01);
            tax(c, bus, 0xA0);
            ldy_imm(c, bus, 0x00);
        } else {
            tay(c, bus, 0xA2);
            ldx_imm(c, bus, 0x00);
            jmp_abs(c, bus, 0x55A2);
        }
        // @Comm_55A2
        txa(c, bus, 0x0A);
        asl_a(c, bus, 0x85);
        sta_zp(c, bus, 0x8C);
        tya(c, bus, 0x0A);
        asl_a(c, bus, 0x85);
        sta_zp(c, bus, 0x82);
        asl_a(c, bus, 0x0A);
        asl_a(c, bus, 0x65);
        adc_zp(c, bus, 0x82);
        adc_zp(c, bus, 0x8B);
        sta_zp(c, bus, 0x8B);
        ldx_zp(c, bus, 0x88);
        lda_abs_x(c, bus, FLIER_BASE);
        tay(c, bus, 0xB9);
        lda_abs_y(c, bus, 0x641F);
        sta_zp(c, bus, 0x89);
        lda_abs_y(c, bus, 0x6420);
        sta_zp(c, bus, 0x8A);
        ldy_abs_x(c, bus, FLIER_OLD_X_PIXEL);
        lda_abs_y(c, bus, 0x6418);
        clc(c, bus, 0x65);
        adc_zp(c, bus, 0x89);
        sta_zp(c, bus, 0x89);
        if !branch_rel(c, bus, 0x90, 0x02, !c.c, 0xE6) {
            inc_zp(c, bus, 0x8A);
        }
        // @NoInc_55D1
        ldx_zp(c, bus, 0x8C);
        ldy_zp(c, bus, 0x8B);
        let mut clash = false;
        loop {
            lda_zp(c, bus, 0x8B);
            let neg = c.n;
            if !branch_rel(c, bus, 0x30, 0x08, neg, 0xB5) {
                let v = zp_x_read(c, bus, 0x76);
                c.a = v;
                c.nz(v);
                edge(c);
                and_imm(c, bus, 0x7F);
                and_ind_y(c, bus, 0x89);
                if branch_rel(c, bus, 0xD0, 0x2A, !c.z, 0xC8) {
                    clash = true;
                    break;
                }
            }
            // @SkipNeg_55E1
            iny(c, bus, 0xE8);
            inx(c, bus, 0xA5);
            lda_zp(c, bus, 0x8B);
            cmp_imm(c, bus, 0x03);
            if !branch_rel(c, bus, 0xF0, 0x08, c.z, 0xB5) {
                let v = zp_x_read(c, bus, 0x76);
                c.a = v;
                c.nz(v);
                edge(c);
                and_imm(c, bus, 0x7F);
                and_ind_y(c, bus, 0x89);
                if branch_rel(c, bus, 0xD0, 0x1A, !c.z, 0xC8) {
                    clash = true;
                    break;
                }
            }
            // @NoChk2_55F1
            iny(c, bus, 0xC8);
            iny(c, bus, 0xC8);
            iny(c, bus, 0xE8);
            inx(c, bus, 0xC0);
            cpy_imm(c, bus, 0x28);
            if branch_rel(c, bus, 0xB0, 0x04, c.c, 0xE0) {
                break;
            }
            cpx_imm(c, bus, 0x0A);
            if branch_rel(c, bus, 0x90, 0xD8, !c.c, 0xA5) {
                continue;
            }
            break;
        }
        if !clash {
            if flier_next(c, bus) {
                return;
            }
            continue 'outer;
        }
        // @Clash_560B
        ldx_zp(c, bus, 0x88);
        lda_imm(c, bus, 0x00);
        sta_abs_x(c, bus, FLIER_STATUS);
        lda_imm(c, bus, 0x02);
        pha(c, bus, 0xBD);
        lda_abs_x(c, bus, FLIER_OLD_X_COLUMN);
        pha(c, bus, 0xBD);
        lda_abs_x(c, bus, FLIER_OLD_X_PIXEL);
        pha(c, bus, 0xBD);
        lda_abs_x(c, bus, FLIER_OLD_Y);
        pha(c, bus, 0xBD);
        lda_abs_x(c, bus, FLIER_X_VELOCITY);
        pha(c, bus, 0xA9);
        lda_imm(c, bus, 0x00);
        pha(c, bus, 0x20);
        if !jsr_to_abs(
            c,
            bus,
            ADD_SHRAPNEL_ENTRY,
            TEST_SHRP_HIT_FLIER_SHRAPNEL_RETURN,
        ) {
            return;
        }
        lda_imm(c, bus, 0x05);
        ldx_imm(c, bus, 0x00);
        if !jsr_to_abs(
            c,
            bus,
            INCREASE_SCORE_ENTRY,
            TEST_SHRP_HIT_FLIER_SCORE_RETURN,
        ) {
            return;
        }
        ldx_zp(c, bus, 0x85);
        lda_abs_x(c, bus, SHRAPNEL_X_PIXEL_X8);
        lsr_a(c, bus, 0x4A);
        lsr_a(c, bus, 0x4A);
        lsr_a(c, bus, 0x85);
        sta_zp(c, bus, 0x83);
        lda_abs_x(c, bus, SHRAPNEL_STATUS);
        sta_zp(c, bus, 0x86);
        if !jsr_to_abs(
            c,
            bus,
            GET_SHRAPNEL_BITMAP_ENTRY,
            TEST_SHRP_HIT_FLIER_BITMAP_RETURN,
        ) {
            return;
        }
        clc(c, bus, 0x60);
        do_rts(c, bus, 0x60, 0x00);
        return;
    }
}

/// `$55FD-$560A`: advance X by one 10-byte flier record; returns true when the
/// scan is exhausted and the routine should return.
#[inline]
fn flier_next<B: Bus>(c: &mut Cpu, bus: &mut B) -> bool {
    lda_zp(c, bus, 0x88);
    clc(c, bus, 0x69);
    adc_imm(c, bus, 0x0A);
    tax(c, bus, 0xE0);
    cpx_imm(c, bus, 0x28);
    let back = c.c;
    if !branch_rel(c, bus, 0xB0, 0x03, back, 0x4C) {
        jmp_abs(c, bus, 0x5560);
        return false;
    }
    do_rts(c, bus, 0x60, 0xA6);
    true
}

/// `$556C`/`$557D`: the inactive-record paths reach `NextFlier` through an
/// explicit `JMP $55FD`.
#[inline]
fn flier_next_via_jmp<B: Bus>(c: &mut Cpu, bus: &mut B) -> bool {
    jmp_abs(c, bus, 0x55FD);
    flier_next(c, bus)
}

/// `$454D-$4571`: RNG gate and free-slot scan for a paratrooper drop.
/// When a free slot is found the routine leaves `pc` at `$4571` so the
/// generated stream continues with `drop_para_cont`.
fn drop_para<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_abs(c, bus, RNG_WORD_LO);
    adc_imm(c, bus, 0x57);
    sta_abs(c, bus, RNG_WORD_LO);
    eor_abs(c, bus, RNG_WORD_HI);
    cmp_abs(c, bus, PARA_DROP_THRESHOLD);
    let bail = c.c;
    let _ = branch_rel(c, bus, 0xB0, 0x13, bail, 0xA0);
    if bail {
        do_rts(c, bus, 0x60, 0xA6);
        return;
    }

    ldy_imm(c, bus, 0x00);
    loop {
        lda_abs_y(c, bus, PARA_BASE);
        ora_abs_y(c, bus, PARA_OLD_STATUS);
        let free = c.z;
        let _ = branch_rel(c, bus, 0xF0, 0x0A, free, 0x98);
        if free {
            return;
        }
        tya(c, bus, 0x18);
        clc(c, bus, 0x69);
        adc_imm(c, bus, 0x05);
        tay(c, bus, 0xC0);
        cpy_imm(c, bus, 0x28);
        if branch_rel(c, bus, 0x90, 0xEF, !c.c, 0x60) {
            continue;
        }
        break;
    }
    do_rts(c, bus, 0x60, 0xA6);
}

#[inline]
fn branch_rel<B: Bus>(
    c: &mut Cpu,
    bus: &mut B,
    opcode: u8,
    off: u8,
    taken: bool,
    dummy: u8,
) -> bool {
    let _ = fetch_const(c, bus, opcode);
    let _ = fetch_const(c, bus, off);
    if taken {
        branch_taken(c, bus, (off as i8) as u16, dummy);
    }
    edge(c);
    taken
}

/// `$5CEC-$5DE9`: clear the entity arrays and playfield, repaint the ground
/// and score boxes, redraw the gun base, zero the score and tail-jump to
/// DrawScore.
fn init_game<B: Bus>(c: &mut Cpu, bus: &mut B) {
    ldx_imm(c, bus, 0x48);
    lda_imm(c, bus, 0x00);
    loop {
        sta_abs_x(c, bus, SHELL_PRE_BYTE);
        dex(c, bus, 0xD0);
        if !branch_rel(c, bus, 0xD0, 0xFA, !c.z, 0xA2) {
            break;
        }
    }

    ldx_imm(c, bus, 0x01);
    loop {
        for base in [
            0x6B49u16,
            BOMB_OLD_X_LO,
            BOMB_OLD_X_HI,
            BOMB_OLD_Y,
            BOMB_STATUS,
            BOMB_X_LO,
            BOMB_X_HI,
            BOMB_Y,
        ] {
            sta_abs_x(c, bus, base);
        }
        dex(c, bus, 0x10);
        if !branch_rel(c, bus, 0x10, 0xE5, !c.n, 0xA2) {
            break;
        }
    }

    ldx_imm(c, bus, 0x28);
    lda_imm(c, bus, 0x00);
    loop {
        sta_abs_x(c, bus, 0x4344);
        dex(c, bus, 0xD0);
        if !branch_rel(c, bus, 0xD0, 0xFA, !c.z, 0xA2) {
            break;
        }
    }

    ldx_imm(c, bus, 0x0D);
    loop {
        lda_imm(c, bus, 0x00);
        for base in [
            SHRAPNEL_COLOR,
            SHRAPNEL_OLD_COLOR,
            SHRAPNEL_STATUS,
            SHRAPNEL_OLD_STATUS,
            SHRAPNEL_X_VELOCITY,
            SHRAPNEL_Y_VELOCITY,
        ] {
            sta_abs_x(c, bus, base);
        }
        lda_imm(c, bus, 0x03);
        for base in [
            SHRAPNEL_Y,
            SHRAPNEL_OLD_Y,
            SHRAPNEL_X_COLUMN,
            SHRAPNEL_X_COLUMN,
            SHRAPNEL_OLD_X_PIXEL_X8,
            SHRAPNEL_OLD_X_COLUMN,
        ] {
            sta_abs_x(c, bus, base);
        }
        dex(c, bus, 0x10);
        if !branch_rel(c, bus, 0x10, 0xD5, !c.n, 0xA9) {
            break;
        }
    }

    lda_imm(c, bus, 0x34);
    sta_abs(c, bus, CURRENT_GUN_ANGLE);

    lda_imm(c, bus, 0x00);
    for base in [
        GUN_DESTROY_TIMER,
        SABOTAGE_SIDE,
        WALK_IN_PROGRESS,
        GUN_BASE_ONCE_FLAG,
    ] {
        sta_abs(c, bus, base);
    }

    lda_imm(c, bus, 0x00);
    ldx_imm(c, bus, GROUND_INIT_LAST_COLUMN as u8);
    loop {
        // Two tables, one column index, forty bytes apart — and the loop stops at
        // column 1, so neither base is ever written.
        sta_abs_x(c, bus, GROUND_BASE);
        sta_abs_x(c, bus, GROUND_TWIN_BASE);
        dex(c, bus, 0xD0);
        if !branch_rel(c, bus, 0xD0, 0xF7, !c.z, 0xA9) {
            break;
        }
    }

    lda_imm(c, bus, 0x04);
    for column in 0..GROUND_CREST_COLUMNS as u16 {
        sta_abs(c, bus, GROUND_CREST_BASE + column);
    }
    lda_imm(c, bus, 0x03);
    for base in [SIDE_PICK_INNER_LEFT, SIDE_PICK_INNER_RIGHT] {
        sta_abs(c, bus, base);
    }

    lda_imm(c, bus, 0x20);
    sta_zp(c, bus, 0x77);
    lda_imm(c, bus, 0x00);
    sta_zp(c, bus, 0x76);

    ldx_imm(c, bus, 0x20);
    let _ = fetch_const(c, bus, 0xA8);
    let _ = read_const(bus, c.pc, 0x91);
    c.y = c.a;
    c.nz(c.y);
    edge(c);

    loop {
        loop {
            sta_ind_y(c, bus, 0x76);
            iny(c, bus, 0xD0);
            if !branch_rel(c, bus, 0xD0, 0xFB, !c.z, 0xE6) {
                break;
            }
        }
        let _ = fetch_const(c, bus, 0xE6);
        zp_inc(c, bus, 0x77);
        edge(c);
        dex(c, bus, 0xD0);
        if !branch_rel(c, bus, 0xD0, 0xF6, !c.z, 0xA2) {
            break;
        }
    }

    ldx_imm(c, bus, 0xBF);
    loop {
        lda_abs_x(c, bus, HIRES_ROW_HIGH_TABLE);
        sta_zp(c, bus, 0x77);
        lda_abs_x(c, bus, HIRES_ROW_LOW_TABLE);
        sta_zp(c, bus, 0x76);
        ldy_imm(c, bus, 0x24);
        loop {
            lda_abs(c, bus, 0x5649);
            sta_ind_y(c, bus, 0x76);
            dey(c, bus, 0xAD);
            lda_abs(c, bus, 0x564A);
            sta_ind_y(c, bus, 0x76);
            dey(c, bus, 0xD0);
            if !branch_rel(c, bus, 0xD0, 0xF2, !c.z, 0xCA) {
                break;
            }
        }
        dex(c, bus, 0xE0);
        cpx_imm(c, bus, 0xBE);
        if !branch_rel(c, bus, 0xF0, 0xE1, c.z, 0xA2) {
            break;
        }
    }

    ldx_imm(c, bus, 0xBD);
    loop {
        lda_abs_x(c, bus, HIRES_ROW_HIGH_TABLE);
        sta_zp(c, bus, 0x77);
        lda_abs_x(c, bus, HIRES_ROW_LOW_TABLE);
        sta_zp(c, bus, 0x76);
        ldy_imm(c, bus, 0x10);
        lda_imm(c, bus, 0x7E);
        sta_ind_y(c, bus, 0x76);
        iny(c, bus, 0xA9);
        lda_imm(c, bus, 0x7F);
        loop {
            sta_ind_y(c, bus, 0x76);
            iny(c, bus, 0xC0);
            cpy_imm(c, bus, 0x15);
            if !branch_rel(c, bus, 0x90, 0xF9, !c.c, 0xA9) {
                break;
            }
        }
        lda_imm(c, bus, 0x3F);
        sta_ind_y(c, bus, 0x76);
        dex(c, bus, 0xE0);
        cpx_imm(c, bus, 0xAF);
        if !branch_rel(c, bus, 0xB0, 0xDD, c.c, 0x20) {
            break;
        }
    }

    jsr_abs(c, bus, DRAW_GUN_BASE_ENTRY);
    draw_gun_base(c, bus);

    lda_imm(c, bus, 0x00);
    sta_abs(c, bus, SCORE_LO);
    sta_abs(c, bus, SCORE_HI);

    jmp_abs(c, bus, DRAW_SCORE_TRAMPOLINE);
    jsr_abs(c, bus, DO_DRAW_SCORE_ENTRY);
    do_draw_score(c, bus);
    do_rts(c, bus, 0x60, 0x00);
}

/// Execute the generated/interpreter stream until `pc == target`. Used for
/// nested calls whose callee is still instruction-level (the JS idiom layer
/// calls its compiled subroutines the same way).
fn run_to<B: Bus>(c: &mut Cpu, bus: &mut B, target: u16) {
    for _ in 0..65536 {
        if c.pc == target || c.crashed || c.pending_nmi || c.pending_irq {
            return;
        }
        if dispatch(c, bus) {
            continue;
        }
        if !generated::dispatch(c, bus) {
            c.step(bus);
        }
    }
}

/// Call a still-instruction-level subroutine the way the JS idiom layer's
/// `jsrTo` does: push the return address, run until it is reached, and report
/// whether the callee returned normally.
fn jsr_to<B: Bus>(c: &mut Cpu, bus: &mut B, lo: u8, hi: u8, ret: u16) -> bool {
    jsr_push(c, bus, lo, hi);
    run_to(c, bus, ret);
    c.pc == ret
}

/// `$427A-$42BA`: per-frame update fan-out plus the copy-protection hole
/// check every 256th frame.
fn do_updates<B: Bus>(c: &mut Cpu, bus: &mut B) {
    jsr_abs(c, bus, UPDATE_FLIERS_ENTRY);
    run_to(c, bus, UPDATES_FLIERS_RETURN);

    jsr_abs(c, bus, CHECK_BUTTON_ENTRY);
    run_to(c, bus, UPDATES_BUTTON_RETURN);

    jsr_abs(c, bus, MAKE_SOUNDS_ENTRY);
    run_to(c, bus, UPDATES_SOUND_RETURN);

    jsr_abs(c, bus, UPDATE_SHRAPNEL_ENTRY);
    run_to(c, bus, UPDATES_SHRAPNEL_RETURN);

    let _ = fetch_const(c, bus, 0xEE);
    abs_inc(c, bus, CP_CHECK_COUNTER);
    edge(c);

    let _ = fetch_const(c, bus, 0xD0);
    let _ = fetch_const(c, bus, 0x2F);
    let taken = !c.z;
    if taken {
        branch_taken(c, bus, 0x002F, 0xA9);
    }
    edge(c);
    if taken {
        do_rts(c, bus, 0x60, 0x00);
        return;
    }

    lda_imm(c, bus, 0x04);
    sta_zp(c, bus, 0x01);
    lda_imm(c, bus, 0x78);
    sta_zp(c, bus, 0x00);
    ldx_imm(c, bus, 0x08);
    lda_imm(c, bus, 0x34);

    'outer: loop {
        ldy_imm(c, bus, 0x07);
        loop {
            let _ = fetch_const(c, bus, 0x49);
            let v = fetch_const(c, bus, 0x65);
            c.a ^= v;
            c.nz(c.a);
            edge(c);

            let _ = fetch_const(c, bus, 0x18);
            let _ = read_const(bus, c.pc, 0x69);
            c.c = false;
            edge(c);

            let _ = fetch_const(c, bus, 0x69);
            let v = fetch_const(c, bus, 0x92);
            c.adc(v);
            edge(c);

            let _ = fetch_const(c, bus, 0xD1);
            let v = ind_y_read(c, bus, 0x00);
            c.cmp(c.a, v);
            edge(c);

            let _ = fetch_const(c, bus, 0xF0);
            let _ = fetch_const(c, bus, 0x03);
            let taken = c.z;
            if taken {
                branch_taken(c, bus, 0x0003, 0x20);
            }
            edge(c);
            if !taken {
                jsr_abs(c, bus, SELF_DESTRUCT_ENTRY);
                return;
            }

            dey(c, bus, 0x10);
            if branch_rel(c, bus, 0x10, 0xF1, !c.n, 0xCA) {
                continue;
            }

            dex(c, bus, 0xF0);
            if branch_rel(c, bus, 0xF0, 0x0F, c.z, 0x48) {
                do_rts(c, bus, 0x60, 0x00);
                return;
            }

            let _ = fetch_const(c, bus, 0x48);
            let _ = read_const(bus, c.pc, 0xA5);
            c.push(bus, c.a);
            edge(c);

            let _ = fetch_const(c, bus, 0xA5);
            let v = zp_read(c, bus, 0x00);
            c.a = v;
            c.nz(v);
            edge(c);

            let _ = fetch_const(c, bus, 0x18);
            let _ = read_const(bus, c.pc, 0x69);
            c.c = false;
            edge(c);

            let _ = fetch_const(c, bus, 0x69);
            let v = fetch_const(c, bus, 0x80);
            c.adc(v);
            edge(c);

            let _ = fetch_const(c, bus, 0x85);
            zp_write(c, bus, 0x00, c.a);
            edge(c);

            let _ = fetch_const(c, bus, 0x68);
            let _ = read_const(bus, c.pc, 0x90);
            let _ = bus.read(STACK_PAGE | c.sp as u16);
            c.a = c.pull(bus);
            c.nz(c.a);
            edge(c);

            if branch_rel(c, bus, 0x90, 0xE1, !c.c, 0xE6) {
                continue 'outer;
            }

            let _ = fetch_const(c, bus, 0xE6);
            zp_inc(c, bus, 0x01);
            edge(c);

            if branch_rel(c, bus, 0xB0, 0xDD, c.c, 0x60) {
                continue 'outer;
            }

            do_rts(c, bus, 0x60, 0x00);
            return;
        }
    }
}

#[inline]
fn ldx_abs<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0xAE);
    let v = abs_read(c, bus, base);
    c.x = v;
    c.nz(v);
    edge(c);
}

#[inline]
fn stx_abs<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0x8E);
    abs_write(c, bus, base, c.x);
    edge(c);
}

#[inline]
fn abs_dec<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let elo = fetch_const(c, bus, (base & 0xff) as u8);
    let ehi = fetch_const(c, bus, (base >> 8) as u8);
    let ea = ((ehi as u16) << 8) | elo as u16;
    let v0 = bus.read(ea);
    bus.write(ea, v0);
    let v = v0.wrapping_sub(1);
    c.nz(v);
    bus.write(ea, v);
}

#[inline]
fn dec_abs<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0xCE);
    abs_dec(c, bus, base);
    edge(c);
}

#[inline]
fn inc_abs<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0xEE);
    abs_inc(c, bus, base);
    edge(c);
}

#[inline]
fn txa<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0x8A);
    let _ = read_const(bus, c.pc, dummy);
    c.a = c.x;
    c.nz(c.a);
    edge(c);
}

#[inline]
fn tya<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0x98);
    let _ = read_const(bus, c.pc, dummy);
    c.a = c.y;
    c.nz(c.a);
    edge(c);
}

#[inline]
fn tay<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0xA8);
    let _ = read_const(bus, c.pc, dummy);
    c.y = c.a;
    c.nz(c.y);
    edge(c);
}

#[inline]
fn asl_a<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0x0A);
    let _ = read_const(bus, c.pc, dummy);
    let b = c.a;
    c.c = (b >> 7) & 1 != 0;
    c.a = b << 1;
    c.nz(c.a);
    edge(c);
}

#[inline]
fn eor_imm<B: Bus>(c: &mut Cpu, bus: &mut B, v0: u8) {
    let _ = fetch_const(c, bus, 0x49);
    let v = fetch_const(c, bus, v0);
    c.a ^= v;
    c.nz(c.a);
    edge(c);
}

#[inline]
fn cmp_imm<B: Bus>(c: &mut Cpu, bus: &mut B, v0: u8) {
    let _ = fetch_const(c, bus, 0xC9);
    let v = fetch_const(c, bus, v0);
    c.cmp(c.a, v);
    edge(c);
}

#[inline]
fn adc_imm<B: Bus>(c: &mut Cpu, bus: &mut B, v0: u8) {
    let _ = fetch_const(c, bus, 0x69);
    let v = fetch_const(c, bus, v0);
    c.adc(v);
    edge(c);
}

#[inline]
fn sbc_imm<B: Bus>(c: &mut Cpu, bus: &mut B, v0: u8) {
    let _ = fetch_const(c, bus, 0xE9);
    let v = fetch_const(c, bus, v0);
    c.sbc(v);
    edge(c);
}

#[inline]
fn sbc_abs_x<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0xFD);
    let v = abs_x_read(c, bus, base);
    c.sbc(v);
    edge(c);
}

#[inline]
fn sbc_abs<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0xED);
    let v = abs_read(c, bus, base);
    c.sbc(v);
    edge(c);
}

/// `BIT abs`: read the operand, then copy bit 6 to V, bit 7 to N, and
/// `A & operand == 0` to Z.
#[inline]
fn bit_abs<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0x2C);
    let v = abs_read(c, bus, base);
    c.v = ((v >> 6) & 1) != 0;
    c.z = (v & c.a) == 0;
    c.n = (v >> 7) != 0;
    edge(c);
}

/// `$40B4-$40DC`: per-frame entry dispatch. Leaves `pc` at `$40DD`, `$40F0`
/// or `$412A`; the latter two resume through the instruction-level stream.
fn main_loop<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_abs(c, bus, DELAY_COUNTER);
    let taken = c.z;
    if !branch_rel(c, bus, 0xF0, 0x06, taken, 0xCE) {
        dec_abs(c, bus, DELAY_COUNTER);
        jmp_abs(c, bus, LATE_UPDATE_GAME);
        return;
    }

    lda_abs(c, bus, BOMBER_MODE);
    let taken = c.z;
    if branch_rel(c, bus, 0xF0, 0x2C, taken, 0xAD) {
        return;
    }

    lda_abs(c, bus, BOMB_DROP_COUNTER);
    let taken = !c.z;
    if branch_rel(c, bus, 0xD0, 0x61, taken, 0xA9) {
        return;
    }

    lda_imm(c, bus, 0x64);
    sta_abs(c, bus, DELAY_COUNTER);
    lda_imm(c, bus, 0x00);
    sta_abs(c, bus, WAVE_COUNTER);
    sta_abs(c, bus, BOMBER_MODE);
    ldx_abs(c, bus, DIFFICULTY);
    cpx_imm(c, bus, 0x05);
    let taken = c.z;
    branch_rel(c, bus, 0xF0, 0x4D, taken, 0xE8);
}

/// `$40DD-$4206`: per-frame game update reached from `main_loop`.
///
/// ★【P232a】: every stage of this body is addressed by a `LATE_*` constant, so the routine
/// reads in the order the world is updated in instead of in sixteen numbers. Each name says
/// which call returns here (or which ROM label lives here) — see [`crate::ram_map`] for the
/// rows and [`crate::domain_frame_stage_naming_tests`] for the witness that ties them to the
/// tracked listing.
fn late_entry<B: Bus>(c: &mut Cpu, bus: &mut B) {
    let _ = fetch_const(c, bus, 0xE8);
    let _ = read_const(bus, c.pc, 0x8E);
    c.x = c.x.wrapping_add(1);
    c.nz(c.x);
    edge(c);
    stx_abs(c, bus, DIFFICULTY);
    sta_abs(c, bus, BOMB_DROP_COUNTER);
    lda_abs_x(c, bus, PARA_DROP_RAMP);
    sta_abs(c, bus, PARA_DROP_THRESHOLD);
    lda_abs_x(c, bus, FLIER_CREATE_RAMP);
    sta_abs(c, bus, FLIER_CREATE_THRESHOLD);

    inc_abs(c, bus, HELI_MODE_COUNTER);
    let taken = !c.z;
    if !branch_rel(c, bus, 0xD0, 0x35, taken, 0xEE) {
        inc_abs(c, bus, HELI_MODE_WRAP_COUNT);
        lda_abs(c, bus, HELI_MODE_WRAP_COUNT);
        cmp_imm(c, bus, 0x03);
        let taken = !c.c;
        if !branch_rel(c, bus, 0x90, 0x2B, taken, 0xA9) {
            lda_imm(c, bus, 0x00);
            sta_abs(c, bus, HELI_MODE_WRAP_COUNT);
            lda_imm(c, bus, 0x06);
            sta_abs(c, bus, DELAY_COUNTER);
            inc_abs(c, bus, WAVE_COUNTER);
            lda_abs(c, bus, WAVE_COUNTER);
            cmp_imm(c, bus, 0x06);
            let taken = !c.c;
            if !branch_rel(c, bus, 0x90, 0x17, taken, 0xA9) {
                lda_imm(c, bus, 0x01);
                sta_abs(c, bus, WAVE_COUNTER);
                lda_imm(c, bus, 0x64);
                sta_abs(c, bus, DELAY_COUNTER);
                sta_abs(c, bus, BOMBER_MODE);
                ldx_abs(c, bus, DIFFICULTY);
                let _ = fetch_const(c, bus, 0xE8);
                let _ = read_const(bus, c.pc, 0x8A);
                c.x = c.x.wrapping_add(1);
                c.nz(c.x);
                edge(c);
                txa(c, bus, 0x0A);
                asl_a(c, bus, 0x0A);
                asl_a(c, bus, 0x8D);
                sta_abs(c, bus, BOMB_DROP_COUNTER);
            }
        }
    }

    lda_abs(c, bus, SET_TO_ONE);
    let taken = c.z;
    if !branch_rel(c, bus, 0xF0, 0x22, taken, 0x20) {
        if !jsr_to_abs(c, bus, CHECK_SABOTAGE_ENTRY, LATE_CHECK_SABOTAGE_RETURN) {
            return;
        }
        if !jsr_to_abs(c, bus, UPDATE_PARAS_ENTRY, LATE_UPDATE_PARAS_RETURN) {
            return;
        }
        if !jsr_to_abs(c, bus, CHECK_BUTTON_ENTRY, LATE_CHECK_BUTTON_RETURN) {
            return;
        }
        if !jsr_to_abs(c, bus, MAKE_SOUNDS_ENTRY, LATE_MAKE_SOUNDS_RETURN) {
            return;
        }
        if !jsr_to_abs(c, bus, UPDATE_SHELLS_ENTRY, LATE_UPDATE_SHELLS_RETURN) {
            return;
        }
        if !jsr_to_abs(c, bus, UPDATE_BOMBS_ENTRY, LATE_UPDATE_BOMBS_RETURN) {
            return;
        }
        dec_abs(c, bus, DROP_EVENT_COUNTER);
        let taken = !c.z;
        if !branch_rel(c, bus, 0xD0, 0x0B, taken, 0xA9) {
            lda_imm(c, bus, 0x15);
            sta_abs(c, bus, DROP_EVENT_COUNTER);
            if !jsr_to_abs(c, bus, TRY_DROP_PARA_ENTRY, LATE_DROP_PARA_RETURN) {
                return;
            }
            if !jsr_to_abs(c, bus, TRY_DROP_BOMB_ENTRY, LATE_SKIP_MOST) {
                return;
            }
        }
    }

    if !jsr_to_abs(c, bus, DO_UPDATES_ENTRY, LATE_DO_UPDATES_RETURN) {
        return;
    }
    lda_abs(c, bus, GUN_DESTROY_TIMER);
    let taken = !c.z;
    if !branch_rel(c, bus, 0xD0, 0x03, taken, 0x20)
        && !jsr_to_abs(c, bus, REDRAW_GUN_ENTRY, LATE_SKIP_DRAW)
    {
        return;
    }
    if !jsr_to_abs(c, bus, CHECK_BUTTON_ENTRY, LATE_CHECK_BUTTON_AGAIN_RETURN) {
        return;
    }
    dec_abs(c, bus, FLIER_CREATE_COUNTER);
    let taken = !c.z;
    if !branch_rel(c, bus, 0xD0, 0x08, taken, 0xA9) {
        lda_imm(c, bus, 0x0A);
        sta_abs(c, bus, FLIER_CREATE_COUNTER);
        if !jsr_to_abs(c, bus, TRY_CREATE_FLIER_ENTRY, LATE_READ_KEYBOARD) {
            return;
        }
    }

    lda_abs(c, bus, KBD_READ);
    let taken = !c.n;
    if !branch_rel(c, bus, 0x10, 0x30, taken, 0xA2) {
        ldx_imm(c, bus, 0x00);
        stx_abs(c, bus, KBDSTRB_CLEAR);
        cmp_imm(c, bus, 0xC4);
        let taken = !c.z;
        let mut set_new = false;
        let mut check_rt = false;
        if !branch_rel(c, bus, 0xD0, 0x0D, taken, 0xAD) {
            lda_abs(c, bus, DESIRED_GUN_ANGLE);
            adc_imm(c, bus, 0x05);
            cmp_imm(c, bus, 0x35);
            let taken = !c.c;
            if branch_rel(c, bus, 0x90, 0x15, taken, 0xA9) {
                set_new = true;
            } else {
                lda_imm(c, bus, 0x34);
                let taken = c.c;
                if branch_rel(c, bus, 0xB0, 0x11, taken, 0xC9) {
                    set_new = true;
                } else {
                    check_rt = true;
                }
            }
        } else {
            check_rt = true;
        }
        if check_rt {
            cmp_imm(c, bus, 0xC6);
            let taken = !c.z;
            if !branch_rel(c, bus, 0xD0, 0x13, taken, 0xAD) {
                lda_abs(c, bus, DESIRED_GUN_ANGLE);
                sbc_imm(c, bus, 0x06);
                let taken = c.n;
                if branch_rel(c, bus, 0x30, 0x04, taken, 0xC9) {
                    lda_imm(c, bus, 0x04);
                    set_new = true;
                } else {
                    cmp_imm(c, bus, 0x04);
                    let taken = c.c;
                    if !branch_rel(c, bus, 0xB0, 0x02, taken, 0xA9) {
                        lda_imm(c, bus, 0x04);
                    }
                    set_new = true;
                }
            }
        }
        if set_new {
            sta_abs(c, bus, DESIRED_GUN_ANGLE);
            jmp_abs(c, bus, LATE_NO_KEY_HIT);
        } else if !jsr_to_abs(c, bus, FIRE_SHELL_ENTRY, LATE_NO_KEY_HIT) {
            return;
        }
    }

    if !jsr_to_abs(c, bus, READ_PADDLE_ENTRY, LATE_READ_PADDLE_RETURN) {
        return;
    }
    tay(c, bus, 0x38);
    let _ = fetch_const(c, bus, 0x38);
    let _ = read_const(bus, c.pc, 0xFD);
    c.c = true;
    edge(c);
    sbc_abs_x(c, bus, PADDLE_PREV_BASE);
    cmp_imm(c, bus, 0xFF);
    let taken = c.c;
    if !branch_rel(c, bus, 0xB0, 0x10, taken, 0xC9) {
        cmp_imm(c, bus, 0x02);
        let taken = !c.c;
        if !branch_rel(c, bus, 0x90, 0x0C, taken, 0x98) {
            tya(c, bus, 0x9D);
            sta_abs_x(c, bus, PADDLE_PREV_BASE);
            sta_abs(c, bus, DESIRED_GUN_ANGLE);
            lda_imm(c, bus, 0x01);
            sta_abs(c, bus, PADDLE_SEL_FLAG);
        }
    }

    lda_abs(c, bus, PADDLE_SEL_FLAG);
    let taken = !c.z;
    if !branch_rel(c, bus, 0xD0, 0x08, taken, 0xAD) {
        lda_abs(c, bus, PADDLE_NUM);
        eor_imm(c, bus, 0x01);
        sta_abs(c, bus, PADDLE_NUM);
    }

    lda_abs(c, bus, DESIRED_GUN_ANGLE);
    let _ = fetch_const(c, bus, 0x38);
    let _ = read_const(bus, c.pc, 0xED);
    c.c = true;
    edge(c);
    let _ = fetch_const(c, bus, 0xED);
    let v = abs_read(c, bus, CURRENT_GUN_ANGLE);
    c.sbc(v);
    edge(c);
    let taken = !c.n;
    if !branch_rel(c, bus, 0x10, 0x08, taken, 0xC9) {
        cmp_imm(c, bus, 0xFC);
        let taken = c.c;
        if !branch_rel(c, bus, 0xB0, 0x0A, taken, 0xA9) {
            lda_imm(c, bus, 0xFC);
            let taken = c.n;
            branch_rel(c, bus, 0x30, 0x06, taken, 0xC9);
        }
    } else {
        cmp_imm(c, bus, 0x05);
        let taken = !c.c;
        if !branch_rel(c, bus, 0x90, 0x02, taken, 0xA9) {
            lda_imm(c, bus, 0x04);
        }
    }

    let _ = fetch_const(c, bus, 0x18);
    let _ = read_const(bus, c.pc, 0x6D);
    c.c = false;
    edge(c);
    let _ = fetch_const(c, bus, 0x6D);
    let v = abs_read(c, bus, CURRENT_GUN_ANGLE);
    c.adc(v);
    edge(c);
    sta_abs(c, bus, CURRENT_GUN_ANGLE);

    lda_abs(c, bus, GUN_DESTROY_TIMER);
    let taken = !c.z;
    if !branch_rel(c, bus, 0xD0, 0x03, taken, 0x4C) {
        jmp_abs(c, bus, MAIN_LOOP_ENTRY);
        return;
    }
    cmp_imm(c, bus, 0xFF);
    let taken = !c.z;
    if !branch_rel(c, bus, 0xD0, 0x08, taken, 0x20) {
        if !jsr_to_abs(c, bus, EXPLODE_GUN_ENTRY, LATE_EXPLODE_GUN_RETURN) {
            return;
        }
        lda_imm(c, bus, 0x64);
        sta_abs(c, bus, GUN_DESTROY_TIMER);
    }
    dec_abs(c, bus, GUN_DESTROY_TIMER);
    let taken = c.z;
    if branch_rel(c, bus, 0xF0, 0x03, taken, 0x4C) {
        jmp_abs(c, bus, WARM_INIT_ENTRY);
        return;
    }
    jmp_abs(c, bus, MAIN_LOOP_ENTRY);
}

#[inline]
fn lda_abs_y<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0xB9);
    let v = abs_y_read(c, bus, base);
    c.a = v;
    c.nz(v);
    edge(c);
}

#[inline]
fn ldy_abs<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0xAC);
    let v = abs_read(c, bus, base);
    c.y = v;
    c.nz(v);
    edge(c);
}

#[inline]
fn ldy_abs_x<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0xBC);
    let v = abs_x_read(c, bus, base);
    c.y = v;
    c.nz(v);
    edge(c);
}

#[inline]
fn tax<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0xAA);
    let _ = read_const(bus, c.pc, dummy);
    c.x = c.a;
    c.nz(c.x);
    edge(c);
}

#[inline]
fn eor_abs<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0x4D);
    let v = abs_read(c, bus, base);
    c.a ^= v;
    c.nz(c.a);
    edge(c);
}

/// `$5DEA-$5E82`: allocate a shell slot, seed its position/velocity from the
/// gun-angle tables, XOR the muzzle pixel into HIRES, arm the fire sound and
/// subtract one point.
fn fire_shell<B: Bus>(c: &mut Cpu, bus: &mut B) {
    lda_abs(c, bus, GUN_DESTROY_TIMER);
    let taken = !c.z;
    if branch_rel(c, bus, 0xD0, 0x10, taken, 0xA2) {
        do_rts(c, bus, 0x60, 0xA9);
        return;
    }

    ldx_imm(c, bus, 0x00);
    loop {
        lda_abs_x(c, bus, SHELL_ACTIVE);
        let found = c.z;
        if branch_rel(c, bus, 0xF0, 0x0A, found, 0x8A) {
            break;
        }
        txa(c, bus, 0x18);
        let _ = fetch_const(c, bus, 0x18);
        let _ = read_const(bus, c.pc, 0x69);
        c.c = false;
        edge(c);
        adc_imm(c, bus, 0x09);
        tax(c, bus, 0xE0);
        cpx_imm(c, bus, 0x48);
        let more = !c.c;
        if !branch_rel(c, bus, 0x90, 0xF2, more, 0x60) {
            do_rts(c, bus, 0x60, 0xA9);
            return;
        }
    }

    lda_imm(c, bus, 0x01);
    sta_abs_x(c, bus, SHELL_ACTIVE);
    lda_imm(c, bus, 0x00);
    sta_abs_x(c, bus, SHELL_X_LO);
    sta_abs_x(c, bus, SHELL_Y_LO);

    lda_abs(c, bus, CURRENT_GUN_ANGLE);
    asl_a(c, bus, 0x0A);
    asl_a(c, bus, 0xA8);
    tay(c, bus, 0xB9);
    lda_abs_y(c, bus, 0x60B8);
    sta_abs_x(c, bus, SHELL_DY_LO);
    lda_abs_y(c, bus, 0x60B9);
    sta_abs_x(c, bus, SHELL_DY_HI);
    lda_abs_y(c, bus, 0x60BA);
    sta_abs_x(c, bus, SHELL_DX_LO);
    lda_abs_y(c, bus, 0x60BB);
    sta_abs_x(c, bus, SHELL_DX_HI);

    ldy_abs(c, bus, CURRENT_GUN_ANGLE);
    lda_abs_y(c, bus, 0x469D);
    tay(c, bus, 0xB9);
    lda_abs_y(c, bus, 0x5E83);
    sta_abs_x(c, bus, SHELL_X_HI);
    eor_abs(c, bus, RNG_WORD_LO);
    sta_abs(c, bus, RNG_WORD_LO);
    lda_abs_y(c, bus, 0x5E84);
    sta_abs_x(c, bus, SHELL_Y_HI);
    tay(c, bus, 0xB9);
    lda_abs_y(c, bus, HIRES_ROW_HIGH_TABLE);
    sta_zp(c, bus, 0x77);
    eor_abs(c, bus, RNG_WORD_HI);
    sta_abs(c, bus, RNG_WORD_HI);
    lda_abs_y(c, bus, HIRES_ROW_LOW_TABLE);
    sta_zp(c, bus, 0x76);
    eor_abs(c, bus, RNG_WORD_LO);
    sta_abs(c, bus, RNG_WORD_LO);

    lda_abs_x(c, bus, SHELL_X_HI);
    tax(c, bus, 0xBC);
    ldy_abs_x(c, bus, XC_TO_BYTE_TABLE);
    lda_abs_x(c, bus, XC_TO_PIXEL_TABLE);
    let _ = fetch_const(c, bus, 0x51);
    let v = ind_y_read(c, bus, 0x76);
    c.a ^= v;
    c.nz(c.a);
    edge(c);
    sta_ind_y(c, bus, 0x76);

    lda_abs(c, bus, SOUND_EFFECT);
    let neg = c.n;
    if branch_rel(c, bus, 0x30, 0x04, neg, 0xC9) {
        ldx_imm(c, bus, 0x01);
        stx_abs(c, bus, SOUND_EFFECT);
        dex(c, bus, 0x8E);
        stx_abs(c, bus, SOUND_STEP);
    } else {
        cmp_imm(c, bus, 0x01);
        let sub = !c.z;
        if !branch_rel(c, bus, 0xD0, 0x09, sub, 0xA2) {
            ldx_imm(c, bus, 0x01);
            stx_abs(c, bus, SOUND_EFFECT);
            dex(c, bus, 0x8E);
            stx_abs(c, bus, SOUND_STEP);
        }
    }

    lda_imm(c, bus, 0x01);
    ldx_imm(c, bus, 0x00);
    if !jsr_to_abs(c, bus, REDUCE_SCORE_ENTRY, FIRE_SHELL_SCORE_RETURN) {
        return;
    }
    do_rts(c, bus, 0x60, 0x00);
}

#[inline]
fn lda_zp<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) {
    let _ = fetch_const(c, bus, 0xA5);
    let v = zp_read(c, bus, addr);
    c.a = v;
    c.nz(v);
    edge(c);
}

#[inline]
fn ldx_zp<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) {
    let _ = fetch_const(c, bus, 0xA6);
    let v = zp_read(c, bus, addr);
    c.x = v;
    c.nz(v);
    edge(c);
}

#[inline]
fn ldy_zp<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) {
    let _ = fetch_const(c, bus, 0xA4);
    let v = zp_read(c, bus, addr);
    c.y = v;
    c.nz(v);
    edge(c);
}

#[inline]
fn sty_zp<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) {
    let _ = fetch_const(c, bus, 0x84);
    zp_write(c, bus, addr, c.y);
    edge(c);
}

#[inline]
fn stx_zp<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) {
    let _ = fetch_const(c, bus, 0x86);
    zp_write(c, bus, addr, c.x);
    edge(c);
}

#[inline]
fn dec_zp<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) {
    let _ = fetch_const(c, bus, 0xC6);
    zp_dec(c, bus, addr);
    edge(c);
}

#[inline]
fn adc_zp<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) {
    let _ = fetch_const(c, bus, 0x65);
    let v = zp_read(c, bus, addr);
    c.adc(v);
    edge(c);
}

#[inline]
fn sbc_zp<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) {
    let _ = fetch_const(c, bus, 0xE5);
    let v = zp_read(c, bus, addr);
    c.sbc(v);
    edge(c);
}

#[inline]
fn inx<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0xE8);
    let _ = read_const(bus, c.pc, dummy);
    c.x = c.x.wrapping_add(1);
    c.nz(c.x);
    edge(c);
}

#[inline]
fn clc<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0x18);
    let _ = read_const(bus, c.pc, dummy);
    c.c = false;
    edge(c);
}

#[inline]
fn sec<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0x38);
    let _ = read_const(bus, c.pc, dummy);
    c.c = true;
    edge(c);
}

#[inline]
fn ldx_abs_y<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0xBE);
    let v = abs_y_read(c, bus, base);
    c.x = v;
    c.nz(v);
    edge(c);
}

#[inline]
fn sta_abs_y<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0x99);
    abs_y_write(c, bus, base, c.a);
    edge(c);
}

#[inline]
fn and_ind_y<B: Bus>(c: &mut Cpu, bus: &mut B, zp: u8) {
    let _ = fetch_const(c, bus, 0x31);
    let v = ind_y_read(c, bus, zp);
    c.a &= v;
    c.nz(c.a);
    edge(c);
}

#[inline]
fn eor_ind_y<B: Bus>(c: &mut Cpu, bus: &mut B, zp: u8) {
    let _ = fetch_const(c, bus, 0x51);
    let v = ind_y_read(c, bus, zp);
    c.a ^= v;
    c.nz(c.a);
    edge(c);
}

#[inline]
fn ora_abs_x<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0x1D);
    let v = abs_x_read(c, bus, base);
    c.a |= v;
    c.nz(c.a);
    edge(c);
}

#[inline]
fn and_zp<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) {
    let _ = fetch_const(c, bus, 0x25);
    let v = zp_read(c, bus, addr);
    c.a &= v;
    c.nz(c.a);
    edge(c);
}

#[inline]
fn cmp_zp<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) {
    let _ = fetch_const(c, bus, 0xC5);
    let v = zp_read(c, bus, addr);
    c.cmp(c.a, v);
    edge(c);
}

#[inline]
fn cmp_abs<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0xCD);
    let v = abs_read(c, bus, base);
    c.cmp(c.a, v);
    edge(c);
}

#[inline]
fn adc_abs_y<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0x79);
    let v = abs_y_read(c, bus, base);
    c.adc(v);
    edge(c);
}

#[inline]
fn sbc_abs_y<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0xF9);
    let v = abs_y_read(c, bus, base);
    c.sbc(v);
    edge(c);
}

#[inline]
fn and_abs<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0x2D);
    let v = abs_read(c, bus, base);
    c.a &= v;
    c.nz(c.a);
    edge(c);
}

#[inline]
fn and_abs_y<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0x39);
    let v = abs_y_read(c, bus, base);
    c.a &= v;
    c.nz(c.a);
    edge(c);
}

#[inline]
fn sty_abs<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0x8C);
    abs_write(c, bus, base, c.y);
    edge(c);
}

#[inline]
fn lda_ind_y<B: Bus>(c: &mut Cpu, bus: &mut B, zp: u8) {
    let _ = fetch_const(c, bus, 0xB1);
    let v = ind_y_read(c, bus, zp);
    c.a = v;
    c.nz(v);
    edge(c);
}

#[inline]
fn ora_abs<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0x0D);
    let v = abs_read(c, bus, base);
    c.a |= v;
    c.nz(c.a);
    edge(c);
}

#[inline]
fn ora_abs_y<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0x19);
    let v = abs_y_read(c, bus, base);
    c.a |= v;
    c.nz(c.a);
    edge(c);
}

#[inline]
fn inc_abs_x<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0xFE);
    let elo = fetch_const(c, bus, (base & 0xff) as u8);
    let ehi = fetch_const(c, bus, (base >> 8) as u8);
    let eb = ((ehi as u16) << 8) | elo as u16;
    let ea = eb.wrapping_add(c.x as u16);
    let _ = bus.read((eb & HIGH_BYTE_MASK) | (ea & LOW_BYTE_MASK));
    let v0 = bus.read(ea);
    bus.write(ea, v0);
    let v = v0.wrapping_add(1);
    c.nz(v);
    bus.write(ea, v);
    edge(c);
}

#[inline]
fn asl_abs_x<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0x1E);
    let elo = fetch_const(c, bus, (base & 0xff) as u8);
    let ehi = fetch_const(c, bus, (base >> 8) as u8);
    let eb = ((ehi as u16) << 8) | elo as u16;
    let ea = eb.wrapping_add(c.x as u16);
    let _ = bus.read((eb & HIGH_BYTE_MASK) | (ea & LOW_BYTE_MASK));
    let v0 = bus.read(ea);
    bus.write(ea, v0);
    let v = c.asl(v0);
    bus.write(ea, v);
    edge(c);
}

#[inline]
fn dec_abs_x<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0xDE);
    let elo = fetch_const(c, bus, (base & 0xff) as u8);
    let ehi = fetch_const(c, bus, (base >> 8) as u8);
    let eb = ((ehi as u16) << 8) | elo as u16;
    let ea = eb.wrapping_add(c.x as u16);
    let _ = bus.read((eb & HIGH_BYTE_MASK) | (ea & LOW_BYTE_MASK));
    let v0 = bus.read(ea);
    bus.write(ea, v0);
    let v = v0.wrapping_sub(1);
    c.nz(v);
    bus.write(ea, v);
    edge(c);
}

#[inline]
fn inc_zp<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) {
    let _ = fetch_const(c, bus, 0xE6);
    zp_inc(c, bus, addr);
    edge(c);
}

/// `ROR zp`: dummy write of the old value, then the rotated result.
#[inline]
fn ror_zp<B: Bus>(c: &mut Cpu, bus: &mut B, addr: u8) {
    let _ = fetch_const(c, bus, 0x66);
    let ea = fetch_const(c, bus, addr) as u16;
    let v0 = bus.read(ea);
    bus.write(ea, v0);
    let v = c.ror(v0);
    bus.write(ea, v);
    edge(c);
}

#[inline]
fn lsr_a<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0x4A);
    let _ = read_const(bus, c.pc, dummy);
    let v = c.lsr(c.a);
    c.a = v;
    edge(c);
}

#[inline]
fn rol_a<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0x2A);
    let _ = read_const(bus, c.pc, dummy);
    let v = c.rol(c.a);
    c.a = v;
    edge(c);
}

#[inline]
fn ror_a<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0x6A);
    let _ = read_const(bus, c.pc, dummy);
    let v = c.ror(c.a);
    c.a = v;
    edge(c);
}

#[inline]
fn cmp_abs_y<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0xD9);
    let v = abs_y_read(c, bus, base);
    c.cmp(c.a, v);
    edge(c);
}

#[inline]
fn cmp_abs_x<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0xDD);
    let v = abs_x_read(c, bus, base);
    c.cmp(c.a, v);
    edge(c);
}

#[inline]
fn adc_abs_x<B: Bus>(c: &mut Cpu, bus: &mut B, base: u16) {
    let _ = fetch_const(c, bus, 0x7D);
    let v = abs_x_read(c, bus, base);
    c.adc(v);
    edge(c);
}

/// `PHP`: dummy fetch of the next opcode, then push status with B/unused set.
#[inline]
fn php<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0x08);
    let _ = read_const(bus, c.pc, dummy);
    c.push(bus, c.status() | 0x30);
    edge(c);
}

/// `PLA`: dummy fetch of the next opcode, then pull A.
#[inline]
fn pla<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0x68);
    let _ = read_const(bus, c.pc, dummy);
    let _ = c.read(bus, STACK_PAGE | c.sp as u16);
    c.a = c.pull(bus);
    c.nz(c.a);
    edge(c);
}

/// `PLP`: dummy fetch of the next opcode, then pull the status byte.
#[inline]
fn plp<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0x28);
    let _ = read_const(bus, c.pc, dummy);
    let _ = c.read(bus, STACK_PAGE | c.sp as u16);
    let s = c.pull(bus);
    c.set_flags_from_stack(s);
    edge(c);
}

/// `NOP`: opcode fetch plus the dummy read of the following byte.
#[inline]
fn nop<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0xEA);
    let _ = read_const(bus, c.pc, dummy);
    edge(c);
}

/// `AND #imm`.
#[inline]
fn and_imm<B: Bus>(c: &mut Cpu, bus: &mut B, v0: u8) {
    let _ = fetch_const(c, bus, 0x29);
    let v = fetch_const(c, bus, v0);
    c.a &= v;
    c.nz(c.a);
    edge(c);
}

/// `PHA`: dummy fetch of the next opcode, then push A.
#[inline]
fn pha<B: Bus>(c: &mut Cpu, bus: &mut B, dummy: u8) {
    let _ = fetch_const(c, bus, 0x48);
    let _ = read_const(bus, c.pc, dummy);
    c.push(bus, c.a);
    edge(c);
}

/// `$5EAC-$5FCE`: move active shells, erase/redraw their pixel, and run the
/// para/bomb/flier collision tests. Inactive slots burn the original delay
/// loops so cycle counts stay identical.
fn update_shells<B: Bus>(c: &mut Cpu, bus: &mut B) {
    // P71 chain-feed hooks (test-only): the entry half of one full
    // `$5EAC` call. Off by default; see `domain_shell_chain_feed_tests`.
    #[cfg(test)]
    crate::domain_shell_chain_feed_tests::routine_entry(bus);
    // P110a freshness census hooks (test-only): the `$5EAC` entry page, the two
    // shell paint strokes, each `$5F70` reading and the para-test JSR that only an
    // open gate reaches. Off by default; see `domain_shell_probe_freshness_tests`.
    #[cfg(test)]
    crate::domain_shell_probe_freshness_tests::note_segment_entry(bus);
    ldy_imm(c, bus, 0x00);
    loop {
        sty_zp(c, bus, 0x78);
        lda_abs_y(c, bus, SHELL_ACTIVE);
        let active = !c.z;
        let mut disable = false;
        if branch_rel(c, bus, 0xD0, 0x15, active, 0xA0) {
            ldx_abs_y(c, bus, SHELL_Y_HI);
            lda_abs_x(c, bus, HIRES_ROW_HIGH_TABLE);
            sta_zp(c, bus, 0x77);
            lda_abs_x(c, bus, HIRES_ROW_LOW_TABLE);
            sta_zp(c, bus, 0x76);
            ldx_abs_y(c, bus, SHELL_X_HI);
            ldy_abs_x(c, bus, XC_TO_BYTE_TABLE);
            lda_abs_x(c, bus, XC_TO_PIXEL_TABLE);
            #[cfg(test)]
            crate::domain_shell_probe_freshness_tests::note_erase(c, bus);
            eor_ind_y(c, bus, 0x76);
            sta_ind_y(c, bus, 0x76);

            lda_abs(c, bus, 0x60AD);
            let steerable = !c.z;
            if branch_rel(c, bus, 0xD0, 0x19, steerable, 0xA6) {
                lda_abs(c, bus, CURRENT_GUN_ANGLE);
                asl_a(c, bus, 0x0A);
                asl_a(c, bus, 0xAA);
                tax(c, bus, 0xBD);
                lda_abs_x(c, bus, 0x60B8);
                sta_zp(c, bus, 0x7B);
                lda_abs_x(c, bus, 0x60B9);
                sta_zp(c, bus, 0x7C);
                lda_abs_x(c, bus, 0x60BA);
                sta_zp(c, bus, 0x79);
                lda_abs_x(c, bus, 0x60BB);
                sta_zp(c, bus, 0x7A);
            } else {
                ldx_zp(c, bus, 0x78);
                lda_abs_x(c, bus, SHELL_DX_HI);
                sta_zp(c, bus, 0x7A);
                lda_abs_x(c, bus, SHELL_DX_LO);
                sta_zp(c, bus, 0x79);
                lda_abs_x(c, bus, SHELL_DY_HI);
                sta_zp(c, bus, 0x7C);
                lda_abs_x(c, bus, SHELL_DY_LO);
                sta_zp(c, bus, 0x7B);
                jmp_abs(c, bus, 0x5F1C);
            }

            ldx_zp(c, bus, 0x78);
            lda_abs_x(c, bus, SHELL_X_HI);
            sta_zp(c, bus, 0x7D);
            lda_abs_x(c, bus, SHELL_X_LO);
            sta_zp(c, bus, 0x7E);
            lda_abs_x(c, bus, SHELL_Y_HI);
            sta_zp(c, bus, 0x7F);
            lda_abs_x(c, bus, SHELL_Y_LO);
            sta_zp(c, bus, 0x80);
            lda_abs(c, bus, 0x60AD);
            eor_imm(c, bus, 0x01);
            asl_a(c, bus, 0x0A);
            asl_a(c, bus, 0x69);
            adc_imm(c, bus, 0x08);
            sta_zp(c, bus, 0x84);

            loop {
                lda_zp(c, bus, 0x7E);
                clc(c, bus, 0x65);
                adc_zp(c, bus, 0x79);
                sta_zp(c, bus, 0x7E);
                lda_zp(c, bus, 0x7D);
                adc_zp(c, bus, 0x7A);
                sta_zp(c, bus, 0x7D);
                let x_off = c.z;
                if branch_rel(c, bus, 0xF0, 0x6F, x_off, 0xA5) {
                    disable = true;
                    break;
                }
                lda_zp(c, bus, 0x80);
                sec(c, bus, 0xE5);
                sbc_zp(c, bus, 0x7B);
                sta_zp(c, bus, 0x80);
                lda_zp(c, bus, 0x7F);
                sbc_zp(c, bus, 0x7C);
                sta_zp(c, bus, 0x7F);
                cmp_imm(c, bus, 0xBE);
                let y_off = c.c;
                if branch_rel(c, bus, 0xB0, 0x5E, y_off, 0xAA) {
                    disable = true;
                    break;
                }
                tax(c, bus, 0xBD);
                lda_abs_x(c, bus, HIRES_ROW_HIGH_TABLE);
                sta_zp(c, bus, 0x77);
                lda_abs_x(c, bus, HIRES_ROW_LOW_TABLE);
                sta_zp(c, bus, 0x76);
                ldx_zp(c, bus, 0x7D);
                ldy_abs_x(c, bus, XC_TO_BYTE_TABLE);
                lda_abs_x(c, bus, XC_TO_PIXEL_TABLE);
                and_ind_y(c, bus, 0x76);
                let no_hit = c.z;
                // P68a forensic hook (test-only): log this `$5F70` probe
                // gate call — the screen byte, the nose mask, the AND.
                // Off by default; see `domain_shell_screenfeed_tests`.
                #[cfg(test)]
                crate::domain_shell_screenfeed_tests::probe_gate(c, bus);
                // P71: capture the byte this probe consumed, for the tail
                // frame the tests feed.
                #[cfg(test)]
                crate::domain_shell_chain_feed_tests::probe_post(c, bus);
                #[cfg(test)]
                crate::domain_shell_probe_freshness_tests::note_probe(c, bus, !no_hit);
                if !branch_rel(c, bus, 0xF0, 0x23, no_hit, 0x86) {
                    stx_zp(c, bus, 0x85);
                    sty_zp(c, bus, 0x86);
                    ldx_zp(c, bus, 0x78);
                    if !jsr_to_abs(c, bus, TEST_PARA_SHOT_ENTRY, UPDATE_SHELLS_TEST_PARA_RETURN) {
                        return;
                    }
                    #[cfg(test)]
                    crate::domain_shell_screenfeed_tests::note_para(c);
                    #[cfg(test)]
                    crate::domain_shell_chain_feed_tests::note_para(c);
                    #[cfg(test)]
                    crate::domain_shell_probe_freshness_tests::note_para_test();
                    let para_miss = !c.c;
                    if branch_rel(c, bus, 0x90, 0x3C, para_miss, 0x20) {
                        disable = true;
                        break;
                    }
                    if !jsr_to_abs(c, bus, TEST_BOMB_SHOT_ENTRY, UPDATE_SHELLS_TEST_BOMB_RETURN) {
                        return;
                    }
                    #[cfg(test)]
                    crate::domain_shell_screenfeed_tests::note_bomb(c);
                    #[cfg(test)]
                    crate::domain_shell_chain_feed_tests::note_bomb(c);
                    let bomb_miss = !c.c;
                    if branch_rel(c, bus, 0x90, 0x37, bomb_miss, 0xA4) {
                        disable = true;
                        break;
                    }
                    ldy_zp(c, bus, 0x7D);
                    ldx_abs_y(c, bus, XC_TO_BYTE_TABLE);
                    lda_abs_y(c, bus, XC_TO_PIXEL_TABLE);
                    ldy_zp(c, bus, 0x7F);
                    if !jsr_to_abs(
                        c,
                        bus,
                        TEST_FLIER_SHOT_ENTRY,
                        UPDATE_SHELLS_TEST_FLIER_RETURN,
                    ) {
                        return;
                    }
                    #[cfg(test)]
                    crate::domain_shell_screenfeed_tests::note_flier(c);
                    #[cfg(test)]
                    crate::domain_shell_chain_feed_tests::note_flier(c);
                    let flier_miss = !c.c;
                    if branch_rel(c, bus, 0x90, 0x28, flier_miss, 0xA6) {
                        disable = true;
                        break;
                    }
                    ldx_zp(c, bus, 0x85);
                    ldy_zp(c, bus, 0x86);
                }
                dec_zp(c, bus, 0x84);
                let more = !c.z;
                if branch_rel(c, bus, 0xD0, 0xA2, more, 0xBD) {
                    continue;
                }
                lda_abs_x(c, bus, XC_TO_PIXEL_TABLE);
                #[cfg(test)]
                crate::domain_shell_probe_freshness_tests::note_draw(c, bus);
                eor_ind_y(c, bus, 0x76);
                sta_ind_y(c, bus, 0x76);
                ldy_zp(c, bus, 0x78);
                lda_zp(c, bus, 0x7D);
                sta_abs_y(c, bus, SHELL_X_HI);
                lda_zp(c, bus, 0x7E);
                sta_abs_y(c, bus, SHELL_X_LO);
                lda_zp(c, bus, 0x7F);
                sta_abs_y(c, bus, SHELL_Y_HI);
                lda_zp(c, bus, 0x80);
                sta_abs_y(c, bus, SHELL_Y_LO);
                jmp_abs(c, bus, 0x5FC2);
                break;
            }
        } else {
            ldy_imm(c, bus, 0x08);
            loop {
                ldx_imm(c, bus, 0x00);
                loop {
                    inx(c, bus, 0xCA);
                    dex(c, bus, 0xE8);
                    inx(c, bus, 0xCA);
                    dex(c, bus, 0xE8);
                    inx(c, bus, 0xE0);
                    cpx_imm(c, bus, 0x30);
                    let back = c.z;
                    if !branch_rel(c, bus, 0xF0, 0xF7, back, 0x88) {
                        break;
                    }
                }
                dey(c, bus, 0xD0);
                let again = !c.z;
                if !branch_rel(c, bus, 0xD0, 0xF2, again, 0xA4) {
                    break;
                }
            }
            ldy_zp(c, bus, 0x78);
            jmp_abs(c, bus, 0x5FC2);
        }

        if disable {
            ldy_zp(c, bus, 0x78);
            lda_imm(c, bus, 0x00);
            sta_abs_y(c, bus, SHELL_ACTIVE);
        }

        tya(c, bus, 0x18);
        clc(c, bus, 0x69);
        adc_imm(c, bus, 0x09);
        tay(c, bus, 0xC0);
        cpy_imm(c, bus, 0x48);
        let done = c.c;
        if branch_rel(c, bus, 0xB0, 0x03, done, 0x4C) {
            break;
        }
        jmp_abs(c, bus, 0x5EAE);
    }
    // P71 chain-feed hooks (test-only): the exit half of the call.
    #[cfg(test)]
    crate::domain_shell_chain_feed_tests::routine_exit(bus);
    do_rts(c, bus, 0x60, 0xA2);
}

/// `$5FCF-$6018`: scan the two falling bombs, project the shell into the bomb
/// bitmap, test the sprite mask, and on a clash clear the bomb and tail-call
/// `bomb_shot_fx`.
fn test_bomb_shot<B: Bus>(c: &mut Cpu, bus: &mut B) {
    ldx_imm(c, bus, 0x00);
    loop {
        lda_abs_x(c, bus, BOMB_OLD_STATUS);
        ora_abs_x(c, bus, BOMB_STATUS);
        let skip = c.z;
        if !branch_rel(c, bus, 0xF0, 0x2F, skip, 0xA5) {
            lda_zp(c, bus, 0x7F);
            sec(c, bus, 0xFD);
            sbc_abs_x(c, bus, BOMB_OLD_Y);
            cmp_imm(c, bus, 0x04);
            let skip = c.c;
            if !branch_rel(c, bus, 0xB0, 0x25, skip, 0x0A) {
                asl_a(c, bus, 0x85);
                sta_zp(c, bus, 0x74);
                ldy_zp(c, bus, 0x7D);
                lda_abs_y(c, bus, XC_TO_PIXEL_TABLE);
                sta_zp(c, bus, 0x87);
                lda_abs_y(c, bus, XC_TO_BYTE_TABLE);
                sec(c, bus, 0xFD);
                sbc_abs_x(c, bus, BOMB_OLD_X_HI);
                cmp_imm(c, bus, 0x02);
                let skip = c.c;
                if !branch_rel(c, bus, 0xB0, 0x10, skip, 0x65) {
                    adc_zp(c, bus, 0x74);
                    ldy_abs_x(c, bus, BOMB_OLD_X_LO);
                    adc_abs_y(c, bus, 0x6BC7);
                    tay(c, bus, 0xB9);
                    lda_abs_y(c, bus, 0x6BCE);
                    and_zp(c, bus, 0x87);
                    let clash = !c.z;
                    if branch_rel(c, bus, 0xD0, 0x06, clash, 0xE8) {
                        lda_imm(c, bus, 0x00);
                        sta_abs_x(c, bus, BOMB_STATUS);
                        jsr_abs(c, bus, BOMB_SHOT_FX_ENTRY);
                        return;
                    }
                }
            }
        }
        // @Next
        inx(c, bus, 0xE0);
        cpx_imm(c, bus, 0x02);
        let back = !c.c;
        if branch_rel(c, bus, 0x90, 0xC4, back, 0x60) {
            continue;
        }
        break;
    }
    do_rts(c, bus, 0x60, 0xA9);
}

/// `$6018-$60AD`: scan the five para records for one in the shell's column and
/// row window, test the para body mask, then spawn shrapnel and update the
/// para/score state.
fn test_para_shot<B: Bus>(c: &mut Cpu, bus: &mut B) {
    ldx_zp(c, bus, 0x7D);
    lda_abs_x(c, bus, XC_TO_BYTE_TABLE);
    sta_zp(c, bus, 0x81);
    ldx_imm(c, bus, 0x00);
    loop {
        // @Loop_6021
        'scan: {
            lda_abs_x(c, bus, PARA_OLD_STATUS);
            let skip = c.z;
            if branch_rel(c, bus, 0xF0, 0x29, skip, 0xBD) {
                break 'scan;
            }
            lda_abs_x(c, bus, PARA_X);
            cmp_zp(c, bus, 0x81);
            let skip = !c.z;
            if branch_rel(c, bus, 0xD0, 0x22, skip, 0xA5) {
                break 'scan;
            }
            lda_zp(c, bus, 0x7F);
            sec(c, bus, 0xFD);
            sbc_abs_x(c, bus, PARA_OLD_Y);
            let skip = c.n;
            if branch_rel(c, bus, 0x30, 0x1A, skip, 0xC9) {
                break 'scan;
            }
            cmp_imm(c, bus, 0x0A);
            let skip = c.c;
            if branch_rel(c, bus, 0xB0, 0x16, skip, 0xA8) {
                break 'scan;
            }
            tay(c, bus, 0xBD);
            lda_abs_x(c, bus, PARA_OLD_STATUS);
            let with_chute = !c.n;
            if !branch_rel(c, bus, 0x10, 0x04, with_chute, 0xC0) {
                cpy_imm(c, bus, 0x04);
                let skip = !c.c;
                if branch_rel(c, bus, 0x90, 0x0C, skip, 0x84) {
                    break 'scan;
                }
            }
            // @WithChute_6043
            sty_zp(c, bus, 0x83);
            lda_abs_y(c, bus, 0x60AE);
            ldy_zp(c, bus, 0x7D);
            and_abs_y(c, bus, XC_TO_PIXEL_TABLE);
            let clash = !c.z;
            if !branch_rel(c, bus, 0xD0, 0x0A, clash, 0x8A) {
                break 'scan;
            }
            // @Clash_6059
            stx_zp(c, bus, 0x82);
            lda_imm(c, bus, 0x00);
            ldy_zp(c, bus, 0x83);
            cpy_imm(c, bus, 0x04);
            let hit_body = c.c;
            if !branch_rel(c, bus, 0xB0, 0x02, hit_body, 0xA9) {
                lda_imm(c, bus, 0x01);
            }
            // @HitBody_6065
            pha(c, bus, 0xC9);
            cmp_imm(c, bus, 0x00);
            let body1 = c.z;
            if branch_rel(c, bus, 0xF0, 0x04, body1, 0xA9) {
                lda_imm(c, bus, 0x04);
            } else {
                lda_imm(c, bus, 0x03);
                let _ = branch_rel(c, bus, 0xD0, 0x02, true, 0xA9);
            }
            // @SetSound_6070
            sta_abs(c, bus, SOUND_EFFECT);
            lda_imm(c, bus, 0x00);
            sta_abs(c, bus, SOUND_STEP);
            lda_abs_x(c, bus, PARA_X);
            pha(c, bus, 0xA9);
            lda_imm(c, bus, 0x00);
            pha(c, bus, 0xBD);
            lda_abs_x(c, bus, PARA_OLD_Y);
            pha(c, bus, 0xA9);
            lda_imm(c, bus, 0x00);
            pha(c, bus, 0xA9);
            lda_imm(c, bus, 0x02);
            pha(c, bus, 0x20);
            if !jsr_to_abs(c, bus, ADD_SHRAPNEL_ENTRY, TEST_PARA_SHOT_SHRAPNEL_RETURN) {
                return;
            }
            ldx_zp(c, bus, 0x82);
            lda_zp(c, bus, 0x83);
            cmp_imm(c, bus, 0x04);
            let tail = c.c;
            if !branch_rel(c, bus, 0xB0, 0x07, tail, 0xA9) {
                lda_imm(c, bus, 0xFF);
                sta_abs_x(c, bus, PARA_BASE);
                clc(c, bus, 0x60);
                do_rts(c, bus, 0x60, 0xA9);
                return;
            }
            lda_imm(c, bus, 0x00);
            sta_abs_x(c, bus, PARA_BASE);
            stx_zp(c, bus, 0x83);
            lda_imm(c, bus, 0x02);
            ldx_imm(c, bus, 0x00);
            if !jsr_to_abs(c, bus, INCREASE_SCORE_ENTRY, TEST_PARA_SHOT_SCORE_RETURN) {
                return;
            }
            ldx_zp(c, bus, 0x83);
            clc(c, bus, 0x60);
            do_rts(c, bus, 0x60, 0x00);
            return;
        }
        // @Next_604F
        if !next_para(c, bus) {
            break;
        }
    }
    do_rts(c, bus, 0x60, 0x86);
}

/// `$604F-$6058`: advance X by one 5-byte para record; returns whether the
/// scan should continue (carry clear).
#[inline]
fn next_para<B: Bus>(c: &mut Cpu, bus: &mut B) -> bool {
    txa(c, bus, 0x18);
    clc(c, bus, 0x69);
    adc_imm(c, bus, 0x05);
    tax(c, bus, 0xC9);
    cmp_imm(c, bus, 0x28);
    branch_rel(c, bus, 0x90, 0xC9, !c.c, 0x60)
}

/// `$688A-$6922`: scan the four flier records, project the shell into the old
/// flier bitmap, test the sprite mask, and on a hit clear the status, push the
/// six add_shrapnel arguments, arm the explosion sound and add score.
fn test_flier_shot<B: Bus>(c: &mut Cpu, bus: &mut B) {
    sta_abs(c, bus, TEST_FLIER_SHOT_C_PIXEL);
    stx_abs(c, bus, TEST_FLIER_SHOT_C_X_HI);
    sty_abs(c, bus, TEST_FLIER_SHOT_C_Y);
    ldx_imm(c, bus, 0x00);
    loop {
        // @Loop_6895
        stx_abs(c, bus, TEST_FLIER_SHOT_C_IDX);
        lda_abs_x(c, bus, FLIER_BASE);
        if branch_rel(c, bus, 0xF0, 0x4F, c.z, 0xBD) {
            if !next_flier(c, bus) {
                return;
            }
            continue;
        }
        lda_abs_x(c, bus, FLIER_STATUS);
        if branch_rel(c, bus, 0xF0, 0x4A, c.z, 0x38) {
            if !next_flier(c, bus) {
                return;
            }
            continue;
        }
        sec(c, bus, 0xAD);
        lda_abs(c, bus, TEST_FLIER_SHOT_C_X_HI);
        sbc_abs_x(c, bus, FLIER_OLD_X_COLUMN);
        cmp_imm(c, bus, 0x04);
        if branch_rel(c, bus, 0xB0, 0x3F, c.c, 0xA8) {
            if !next_flier(c, bus) {
                return;
            }
            continue;
        }
        tay(c, bus, 0x38);
        sec(c, bus, 0xAD);
        lda_abs(c, bus, TEST_FLIER_SHOT_C_Y);
        sbc_abs_x(c, bus, FLIER_OLD_Y);
        cmp_imm(c, bus, 0x0A);
        if branch_rel(c, bus, 0xB0, 0x33, c.c, 0x0A) {
            if !next_flier(c, bus) {
                return;
            }
            continue;
        }
        asl_a(c, bus, 0x0A);
        asl_a(c, bus, 0x84);
        sty_zp(c, bus, 0x74);
        adc_zp(c, bus, 0x74);
        sta_abs(c, bus, TEST_FLIER_SHOT_C_OFF);
        ldy_abs_x(c, bus, FLIER_OLD_X_PIXEL);
        lda_abs_y(c, bus, 0x6418);
        ldy_abs_x(c, bus, FLIER_BASE);
        clc(c, bus, 0x79);
        adc_abs_y(c, bus, 0x641F);
        sta_zp(c, bus, 0x74);
        lda_abs_y(c, bus, 0x6420);
        sta_zp(c, bus, 0x75);
        let noinc = !c.c;
        if !branch_rel(c, bus, 0x90, 0x02, noinc, 0xE6) {
            let _ = fetch_const(c, bus, 0xE6);
            zp_inc(c, bus, 0x75);
            edge(c);
        }
        ldy_abs(c, bus, TEST_FLIER_SHOT_C_OFF);
        lda_ind_y(c, bus, 0x74);
        and_abs(c, bus, TEST_FLIER_SHOT_C_PIXEL);
        if branch_rel(c, bus, 0xF0, 0x08, c.z, 0xA9) {
            if !next_flier(c, bus) {
                return;
            }
            continue;
        }
        lda_imm(c, bus, 0x00);
        sta_abs_x(c, bus, FLIER_STATUS);
        jmp_abs(c, bus, 0x68F8);
        break;
    }

    // @FlierHit_68F8
    lda_imm(c, bus, 0x02);
    pha(c, bus, 0xBD);
    lda_abs_x(c, bus, FLIER_OLD_X_COLUMN);
    pha(c, bus, 0xBD);
    lda_abs_x(c, bus, FLIER_OLD_X_PIXEL);
    pha(c, bus, 0xBD);
    lda_abs_x(c, bus, FLIER_OLD_Y);
    pha(c, bus, 0xBD);
    lda_abs_x(c, bus, FLIER_X_VELOCITY);
    pha(c, bus, 0xBD);
    lda_abs_x(c, bus, FLIER_Y_VELOCITY);
    pha(c, bus, 0x20);
    if !jsr_to_abs(c, bus, ADD_SHRAPNEL_ENTRY, TEST_FLIER_SHOT_SHRAPNEL_RETURN) {
        return;
    }
    lda_imm(c, bus, 0x08);
    sta_abs(c, bus, SOUND_EFFECT);
    lda_imm(c, bus, 0x05);
    ldx_imm(c, bus, 0x00);
    stx_abs(c, bus, SOUND_STEP);
    if !jsr_to_abs(c, bus, INCREASE_SCORE_ENTRY, TEST_FLIER_SHOT_SCORE_RETURN) {
        return;
    }
    clc(c, bus, 0x60);
    do_rts(c, bus, 0x60, 0x00);
}

/// `$68EC-$68F7`: advance X by one 10-byte flier record; returns whether the
/// scan should continue (carry clear).
#[inline]
fn next_flier<B: Bus>(c: &mut Cpu, bus: &mut B) -> bool {
    lda_abs(c, bus, TEST_FLIER_SHOT_C_IDX);
    clc(c, bus, 0x69);
    adc_imm(c, bus, 0x0A);
    tax(c, bus, 0xC9);
    cmp_imm(c, bus, 0x28);
    branch_rel(c, bus, 0x90, 0x9E, !c.c, 0x60)
}
