//! Read-only projection of the compatibility machine into `sabotage-domain`.
//!
//! Every address here is part of the verified layout documented in
//! `implementations/js/games/sabotage_js/docs/LAYOUT.md`. This module only
//! reads RAM; it never writes, steps, or changes bus timing.

use apple2_machine::bus::Apple2Bus;
use sabotage_domain::{
    Bcd16, Bomb, DomainSnapshot, Fixed8x8, Flier, Para, SaboteurWalk, Shell, Shrapnel,
};

const CUR_SCORE: usize = 0x42eb;
const HIGH_SCORE: usize = 0x42e6;

const ACTIVE_BOMBER_COUNT: usize = 0x42d5;
const DROP_EVENT_COUNTER: usize = 0x42d6;
const FLIER_CREATE_COUNTER: usize = 0x42d7;
const BUTTON_FIRE_COUNTER: usize = 0x42d8;
const DELAY_COUNTER: usize = 0x42d9;
const BOMBER_MODE: usize = 0x42da;
const BOMB_DROP_COUNTER: usize = 0x42db;
const SABOTAGE_SIDE: usize = 0x5b28;
/// The `$5B26-$5B2D` saboteur walk block (minus `$5B28`).
const PARA_HORIZ_MVMT: usize = 0x5b26;
const WALK_IN_PROGRESS: usize = 0x5b27;
const PARWALK_X_HI: usize = 0x5b29;
const PARWALK_X_LO: usize = 0x5b2a;
const PARWALK_Y: usize = 0x5b2b;
const SABO_ANIM_MODE: usize = 0x5b2c;
const PARA_EXTRA_DROP: usize = 0x5b2d;
/// `$6429`: helicopter count — `$58F8` defers the saboteur walk while it is
/// nonzero, so it belongs to the domain contract (see `FlierFrame`).
const HELICOPTER_COUNT: usize = 0x6429;
/// `$6CD7`: the sound mute gate — the live bomb count `$69D6` republishes
/// every frame. Nonzero mutes every effect but effect `6` in the player `$6C5C`.
const ACTIVE_BOMB_COUNT: usize = 0x6cd7;
/// `$6CD5:$6CD6`: the sound pair — effect/voice byte and step byte. See
/// [`sabotage_domain::advance_sound`] for the player's three exits.
const SOUND_EFFECT: usize = 0x6cd5;
const SOUND_STEP: usize = 0x6cd6;
const DIFFICULTY: usize = 0x42e0;
const DESIRED_GUN_ANGLE: usize = 0x42e1;
/// `$42DC`/`$42DD`: the last paddle reading per paddle, indexed by
/// `$42DE` (the machine's `SBC $42DC,X`).
const PADDLE_PREV: usize = 0x42dc;
const PADDLE_NUM: usize = 0x42de;
const PADDLE_SEL_FLAG: usize = 0x42df;
const HELI_MODE_COUNTER: usize = 0x42e2;
const RNG_STATE: usize = 0x42e4;
const EXPLODING_GUN_COUNTER: usize = 0x42e8;
const OLD_GUN_ANGLE: usize = 0x42e9;
const CURRENT_GUN_ANGLE: usize = 0x42ea;
/// `$60AD`: shell guidance mode (stored launch vector vs live gun angle).
const IS_STEERABLE: usize = 0x60ad;
const PARA_DROP_THRESHOLD: usize = 0x42ed;
const FLIER_CREATE_THRESHOLD: usize = 0x42ee;
const WAVE_COUNTER: usize = 0x42ef;

const SHELL_BASE: usize = 0x42f5;
/// `$4340`: scan slot 7's twin byte — outside the eight nine-byte records, so it
/// exports as its own field rather than as part of a shell (see P111a).
const SHELL_WINDOW_TAIL: usize = 0x4340;
const SHELL_STRIDE: usize = 9;
const FLIER_BASE: usize = 0x4345;
const FLIER_STRIDE: usize = 10;
const PARA_BASE: usize = 0x436d;
const PARA_STRIDE: usize = 5;
const GROUND_BASE: usize = 0x43e5;
const BOMB_OLD_STATUS: usize = 0x6b49;
const BOMB_OLD_X_LO: usize = 0x6b4b;
const BOMB_OLD_X_HI: usize = 0x6b4d;
const BOMB_OLD_Y: usize = 0x6b4f;
const BOMB_STATUS: usize = 0x6b51;
const BOMB_X_LO: usize = 0x6b53;
const BOMB_X_HI: usize = 0x6b55;
const BOMB_Y: usize = 0x6b57;
const BOMB_VELOCITY_INDEX: usize = 0x6b59;

const SHRP_X_PIXEL_X8: usize = 0x5850;
const SHRP_X_COLUMN: usize = 0x585e;
const SHRP_X_VELOCITY: usize = 0x586c;
const SHRP_Y: usize = 0x587a;
const SHRP_Y_VELOCITY: usize = 0x5888;
const SHRP_STATUS: usize = 0x5896;
const SHRP_COLOR: usize = 0x58a4;
const SHRP_OLD_X_PIXEL_X8: usize = 0x58b2;
const SHRP_OLD_X_COLUMN: usize = 0x58c0;
const SHRP_OLD_Y: usize = 0x58ce;
const SHRP_OLD_STATUS: usize = 0x58dc;
const SHRP_OLD_COLOR: usize = 0x58ea;
/// `$52E5`: shrapnel slot-scan cursor (the next `add_shrapnel` start).
const SHRP_CURSOR: usize = 0x52e5;

/// `$6C5B`: `explode_gun`'s gun-pedestal once flag (a spare byte living in code space).
const GUN_BASE_ONCE_FLAG: usize = 0x6c5b;

pub fn snapshot(bus: &Apple2Bus) -> DomainSnapshot {
    let ram: &[u8] = &bus.ram[..];
    DomainSnapshot {
        score: Bcd16::new(ram[CUR_SCORE], ram[CUR_SCORE + 1]),
        high_score: Bcd16::new(ram[HIGH_SCORE], ram[HIGH_SCORE + 1]),
        // The restart flag is domain-only — no RAM byte feeds it.
        restart_pending: false,
        // 【P90a】so is the printout claim: this export reads RAM only, and the
        // 40-column page is not RAM state this contract maps. A claim is a
        // rider's knowledge (boot pair / death pair), never an export's guess.
        printout: None,

        difficulty: ram[DIFFICULTY],
        desired_gun_angle: ram[DESIRED_GUN_ANGLE],
        paddle_prev: [ram[PADDLE_PREV], ram[PADDLE_PREV + 1]],
        paddle_num: ram[PADDLE_NUM],
        paddle_sel_flag: ram[PADDLE_SEL_FLAG],
        current_gun_angle: ram[CURRENT_GUN_ANGLE],
        old_gun_angle: ram[OLD_GUN_ANGLE],
        exploding_gun_counter: ram[EXPLODING_GUN_COUNTER],
        is_steerable: ram[IS_STEERABLE],

        active_bomber_count: ram[ACTIVE_BOMBER_COUNT],
        active_bomb_count: ram[ACTIVE_BOMB_COUNT],
        sound_pair: [ram[SOUND_EFFECT], ram[SOUND_STEP]],
        drop_event_counter: ram[DROP_EVENT_COUNTER],
        flier_create_counter: ram[FLIER_CREATE_COUNTER],
        button_fire_counter: ram[BUTTON_FIRE_COUNTER],
        delay_counter: ram[DELAY_COUNTER],
        bomber_mode: ram[BOMBER_MODE],
        bomb_drop_counter: ram[BOMB_DROP_COUNTER],
        sabotage_side: ram[SABOTAGE_SIDE],
        saboteur: SaboteurWalk {
            horizontal_mvmt: ram[PARA_HORIZ_MVMT],
            walk_in_progress: ram[WALK_IN_PROGRESS],
            walk_x_hi: ram[PARWALK_X_HI],
            walk_x_lo: ram[PARWALK_X_LO],
            walk_y: ram[PARWALK_Y],
            anim_mode: ram[SABO_ANIM_MODE],
            extra_drop: ram[PARA_EXTRA_DROP],
        },
        helicopter_count: ram[HELICOPTER_COUNT],
        heli_mode_counter: word(ram, HELI_MODE_COUNTER),
        rng_state: word(ram, RNG_STATE),
        para_drop_threshold: ram[PARA_DROP_THRESHOLD],
        flier_create_threshold: ram[FLIER_CREATE_THRESHOLD],
        wave_counter: ram[WAVE_COUNTER],

        ground: std::array::from_fn(|column| ram[GROUND_BASE + column]),
        shells: std::array::from_fn(|slot| shell(ram, SHELL_BASE + slot * SHELL_STRIDE)),
        shell_window_tail: ram[SHELL_WINDOW_TAIL],
        fliers: std::array::from_fn(|slot| flier(ram, FLIER_BASE + slot * FLIER_STRIDE)),
        paras: std::array::from_fn(|slot| para(ram, PARA_BASE + slot * PARA_STRIDE)),
        bombs: std::array::from_fn(|slot| bomb(ram, slot)),
        shrapnel: std::array::from_fn(|slot| shrapnel(ram, slot)),
        shrapnel_cursor: ram[SHRP_CURSOR],
        gun_base_drawn: ram[GUN_BASE_ONCE_FLAG] != 0,
    }
}

fn word(ram: &[u8], addr: usize) -> u16 {
    u16::from(ram[addr]) | (u16::from(ram[addr + 1]) << 8)
}

fn shell(ram: &[u8], base: usize) -> Shell {
    Shell {
        active: ram[base],
        x: Fixed8x8::new(ram[base + 1], ram[base + 2]),
        y: Fixed8x8::new(ram[base + 3], ram[base + 4]),
        dx: Fixed8x8::new(ram[base + 5], ram[base + 6]),
        dy: Fixed8x8::new(ram[base + 7], ram[base + 8]),
    }
}

fn flier(ram: &[u8], base: usize) -> Flier {
    Flier {
        old_status: ram[base],
        old_y: ram[base + 1],
        old_x_column: ram[base + 2],
        old_x_pixel: ram[base + 3],
        status: ram[base + 4],
        y: ram[base + 5],
        x_column: ram[base + 6],
        x_pixel: ram[base + 7],
        x_velocity: ram[base + 8],
        y_velocity: ram[base + 9],
    }
}

fn para(ram: &[u8], base: usize) -> Para {
    Para {
        status: ram[base],
        old_status: ram[base + 1],
        x: ram[base + 2],
        y: ram[base + 3],
        old_y: ram[base + 4],
    }
}

fn bomb(ram: &[u8], slot: usize) -> Bomb {
    Bomb {
        old_status: ram[BOMB_OLD_STATUS + slot],
        old_x_lo: ram[BOMB_OLD_X_LO + slot],
        old_x_hi: ram[BOMB_OLD_X_HI + slot],
        old_y: ram[BOMB_OLD_Y + slot],
        status: ram[BOMB_STATUS + slot],
        x_lo: ram[BOMB_X_LO + slot],
        x_hi: ram[BOMB_X_HI + slot],
        y: ram[BOMB_Y + slot],
        velocity_index: ram[BOMB_VELOCITY_INDEX + slot],
    }
}

fn shrapnel(ram: &[u8], slot: usize) -> Shrapnel {
    Shrapnel {
        x_pixel_x8: ram[SHRP_X_PIXEL_X8 + slot],
        x_column: ram[SHRP_X_COLUMN + slot],
        x_velocity: ram[SHRP_X_VELOCITY + slot],
        y: ram[SHRP_Y + slot],
        y_velocity: ram[SHRP_Y_VELOCITY + slot],
        status: ram[SHRP_STATUS + slot],
        color: ram[SHRP_COLOR + slot],
        old_x_pixel_x8: ram[SHRP_OLD_X_PIXEL_X8 + slot],
        old_x_column: ram[SHRP_OLD_X_COLUMN + slot],
        old_y: ram[SHRP_OLD_Y + slot],
        old_status: ram[SHRP_OLD_STATUS + slot],
        old_color: ram[SHRP_OLD_COLOR + slot],
    }
}
