//! Machine-independent Sabotage domain model.
//!
//! This crate deliberately has no dependency on `apple2-machine`,
//! `mos6502-core`, or any ROM image. It describes the game state that the
//! compatibility backend exports and that future native/WASM front ends can
//! consume without carrying an Apple II emulator.
//!
//! Current scope (D1/D2/D3 + D4 slices): the snapshot protocol, a read-only
//! mirror, pure rules, the fixed-step clock with the flier, bomb-motion,
//! para-motion and saboteur subsystems migrated, and the `add_shrapnel`
//! spawn allocator that the landing and detonation slices call. Further
//! subsystems join the tick incrementally, with `sabotage-semantic` kept as
//! the behavioural oracle. P72 adds [`screen`] — the HIRES page geometry, the XOR
//! merge and the two contact tests the machine distinguishes; P74c gives the
//! frame a page to carry — [`tick_with_screen`] runs the bomb's erase pass, draw
//! pass and detonation over it, so the `$81` contact flag the detonation tail
//! reads is computed inside the frame instead of supplied by the caller.
//!
//! P161a adds [`player_policy`] — the player's own reading of a frame boundary
//! ([`BoundarySight`]) and the aiming laws that turn it into a gun angle. Until now
//! that law lived only in `sabotage-semantic`'s test harness, so the "player" of a
//! domain ride was test code; the laws and their lead estimate are now domain items a
//! front end can call. The trigger law (when the hand presses) is not there yet.

pub mod clock;
pub mod entities;
pub mod flier_art;
pub mod front_end;
pub mod game;
pub mod input;
pub mod player_policy;
pub mod restart;
pub mod rules;
pub mod score;
pub mod screen;
pub mod sound;
pub mod spawn;
pub mod state;
pub mod text;
pub mod title;
pub mod updates;

pub use clock::{
    tick, tick_with_screen, update_game, update_game_with_screen, FlierLegArt, FrameReport,
    FrameSound, PageFrame,
};
pub use entities::{Bomb, Flier, Para, Shell, Shrapnel};
pub use flier_art::{
    flier_bitmaps, flier_leg_arts, flier_sprite_ptr, flier_sprite_window, FLIER_ADDRS_TABLE,
    FLIER_ART, FLIER_ART_BASE, FLIER_ART_BYTES, FLIER_BMP_OFF_TABLE,
};
pub use game::{Game, OpeningInput};
pub use input::{
    check_button_step, paddle_count_for_angle, paddle_count_for_position,
    paddle_counts_for_positions, paddle_window_for_count, read_paddle_count_in_window,
    read_paddle_value, turret_input_step, ButtonWorld, GunInput, KeyLatch, TurretInputWorld,
    KEY_CODE_BITS, KEY_STROBE_BIT, PADDLE_COUNT_BAND_MID, PADDLE_COUNT_CEILING, PADDLE_COUNT_SHIFT,
    PADDLE_FULL_TRAVEL_WINDOW_ACCESS, PADDLE_NORMALIZE_CEILING, PADDLE_NORMALIZE_DROP,
    PADDLE_POLL_LOOP_ACCESS, PADDLE_READING_TOP, PADDLE_WINDOW_BAND_MID,
};
pub use player_policy::{
    aim_at_nearest_threat, aimable_angles, angle_aimed_at, angle_led_at, column_centre_pixel,
    crosshair_led_for, flight_vector, lead_flight_frames, lead_nearest_threat, muzzle_at,
    nearest_threat, next_cadence_only_key, next_volley_key, policy_input_for,
    press_when_chamber_clear, press_while_steerable, shoot_bombs_first, BoundarySight,
    FlightVector, ScreenPoint, SightedObject, Sighting, TriggerSight, VolleyMemory, VolleySight,
    ANGLE_LOWER_KEY, ANGLE_RAISE_KEY, COLUMN_AIM_OFFSET, FIRE_KEY, GUN_ANGLE_MAX, GUN_ANGLE_MIN,
    LEAD_MAX_FLIGHT_FRAMES, LEAD_PIXELS_PER_FLIGHT_FRAME, PADDLE_COUNT_AT_REST, PIXELS_PER_COLUMN,
    STEERING_PADDLE, SWEEP_QUARTER_FRAMES, VOLLEY_COOLDOWN_FRAMES,
};
pub use restart::{
    late_entry_step, restart_late_entry, restart_step, restart_step_with_page, LateEntryInput,
    RestartInput, RestartOutcome, RELOAD_TAIL_BODY_PADDLE, RESTART_LATE_ENTRY_X,
};
pub use rules::{
    add_score, adjust_gun_angle, bomb_drop_gate_open, flier_create_gate_open, gun_turn_step,
    para_drop_gate_open, para_pair_collision, promote_high_score, shell_hits_bomb,
    shell_hits_flier, shell_hits_para, shrapnel_bitmap, shrapnel_hits_flier, shrapnel_hits_para,
    subtract_score_clamped, x_pixel_mask, x_pixel_to_column, ShrapnelParaHit, FLIER_BMP_WINDOW,
    FLIER_SUB_IMAGE,
};
pub use score::{Bcd16, Fixed8x8};
pub use screen::{
    gate_probe_fold, gate_probe_position_fold, hires_line, is_hires_address, line_address_raw,
    page_digest_of, para_gate_fold, para_probe_position_fold, shell_probe_fold,
    shell_probe_position_fold, walk_art, BombArrivalPositions, BombDrawArrival, BombDrawLog,
    EffectKind, FlierPose, GateProbe, GateReadPositions, MixedContact, PageChange, PageWriter,
    ParaDrawProbe, ParaGateProbe, ParaReadPositions, ReadPositions, RngArrival, RngArrivals,
    RngStep, RngSteps, RngWriter, Screen, ShellProbe, ShellReadPositions, SideEffect,
    SideEffectStream, SoundArrival, SoundArrivals, SoundSite, SpriteContact, SpriteContacts,
    BOMB_DRAW_LOG_CAPACITY, BOMB_SPRITE_BYTES, FLIER_ART_ROWS, FLIER_PAGE_COLUMN_LIMIT,
    GUN_ADDRS_TABLE, GUN_ANGLES, GUN_BASE_FIRST_COLUMN, GUN_BASE_FIRST_ROW, GUN_BASE_MASKS,
    GUN_BASE_ROWS, GUN_BASE_WALK_START_ROW, GUN_ERASE_IMAGE, GUN_FIRST_COLUMN, GUN_FIRST_ROW,
    GUN_IMAGE_BASE, GUN_ROWS, GUN_ROW_OFF, GUN_ROW_OFF_TABLE, GUN_SPRITES, GUN_SPRITE_BYTES,
    GUN_SPRITE_COUNT, GUN_SPRITE_STRIDE, HIRES_PAGE_BASE, HIRES_PAGE_SIZE, HIRES_ROWS,
    HIRES_ROW_HI, HIRES_ROW_LO, INCREASE_SCORE_ADDR, INIT_BOX_BYTES, INIT_BOX_FIRST_ROW,
    INIT_BOX_LAST_ROW, INIT_GROUND_COLOR_EVEN, INIT_GROUND_COLOR_ODD, INIT_GROUND_LAST_COLUMN,
    INIT_GROUND_ROWS, PARA_BODY_MASKS, PARA_BODY_ROW_OFFSET, PARA_CHUTE_MASKS, PARA_PROBE_STORES,
    READ_LOG_CAPACITY, RNG_ARRIVAL_CAPACITY, SCORE_ARRIVAL_CAPACITY, SCORE_DIGITS,
    SCORE_FIRST_COLUMN, SCORE_FIRST_ROW, SCORE_GLYPHS, SCORE_GLYPH_ROM_BASE, SCORE_GLYPH_ROWS,
    SCORE_ROW_BASES, SCREEN_X_PIXELS, SIDE_EFFECT_STREAM_CAPACITY, SOUND_ARRIVAL_CAPACITY,
    WALK_ART, WALK_ART_BYTES, WALK_ART_FRAMES, WALK_ART_POINTER_TABLE, WALK_ART_ROWS,
};
pub use sound::{
    advance_sound, rotor_strobes, sound_tone, SoundGate, SoundTick, SOUND_BOMBER_ROAR, SOUND_IDLE,
    SOUND_STEP_TABLE,
};
pub use spawn::{
    add_shrapnel, ShrapnelSpawn, ShrapnelSpawnResult, COLOR_SETS, COUNT_TAB, FRAG_TYPE_TABLE,
    VEL_MASK, XPOS_HALF, XPOS_MASK, YPOS_HALF, YPOS_MASK,
};
pub use state::{
    store_high_byte, store_low_byte, DomainSnapshot, GameState, Printout, SaboteurWalk, BOMB_SLOTS,
    FLIER_SLOTS, GROUND_BASELINE, GROUND_COLUMNS, GROUND_STEP, HIGH_BYTE_BITS, LOW_BYTE_BITS,
    PARA_SLOTS, SHELL_SLOTS, SHELL_TABLE_BASE, SHRAPNEL_SLOTS,
};
pub use text::{
    text_line_addr, TextPage, DIGIT_GLYPH_OFFSET, TEXT_COLS, TEXT_PAGE_BASE, TEXT_PAGE_SIZE,
    TEXT_ROWS,
};
pub use title::{
    ScoreSlot, TitleOp, DISPLAYED_CELLS, OFF_SCREEN_BYTES, TITLE_CLEAR_GLYPH, TITLE_OPS,
};
pub use updates::{
    bomb_detonation_step, bomb_frame_with_screen, bomb_frame_with_screen_and_scan,
    bomb_sprite_passes, check_sabotage, check_sabotage_with_screen, fire_shell_step,
    frame_head_step, gun_timer_step, muzzle_flash_pass, reduce_score_with_screen, scan_alias,
    scan_slot_aliases, shell_pixel_pass, shell_record_bytes, shell_table_bytes, shrapnel_draw_leg,
    shrapnel_erase_pass, twin_target, update_bomb_drop, update_bombs, update_flier_create,
    update_fliers, update_para_drop, update_paras, update_paras_with_page, update_shells,
    update_shells_with_collisions, update_shells_with_page, update_shells_with_screen,
    update_shells_with_tails, update_shrapnel, update_shrapnel_with_collisions,
    update_shrapnel_with_page_and_tails, update_shrapnel_with_tails, zero_shell_twin,
    BombDetonationWorld, BombFrame, BombFrameWorld, BombKill, BombScanFrame, BombScanWindow,
    BombScreenFrame, CityEdgeEscape, FireWorld, FlierFrame, FrameFeed, FrameHeadWorld,
    GunTimerOutcome, GunTimerWorld, ParaDropWorld, ParaWorld, ScanAlias, ScanRecord,
    ShellCollisionWorld, ShellField, ShellTailEvent, ShellTailKind, ShellTailReport, ShellTails,
    ShrapnelCollisionWorld, ShrapnelPageWorld, ShrapnelTailReport, ShrapnelTails, TwinTarget,
    BOMB_CONTACT_FLOOR, BOMB_DX, BOMB_DY, BOMB_GUN_FLOOR, BOMB_KILLS_PER_FRAME, BOMB_SCAN_SLOTS,
    BOMB_SCAN_STRIDE, BOMB_SCAN_TWIN_OFFSET, BOMB_VELOCITY_STEPS, FLIER_CREATE_RNG_STEP,
    FLIER_ROWS, FLIER_TYPE_TABLE, LANE_WINDOW_HI, LANE_WINDOW_LO, PARA_FALL_DIST, PARA_STOP_ROW,
    PARA_YMOVE_0, PARA_YMOVE_1, PARA_YMOVE_2, PARA_YMOVE_3, SHELL_DELTA_TABLE,
    SHELL_MUZZLE_ANGLE_TABLE, SHELL_MUZZLE_SCREEN_HI_TABLE, SHELL_MUZZLE_SCREEN_LO_TABLE,
    SHELL_MUZZLE_X_TABLE, SHELL_MUZZLE_Y_TABLE, SHELL_RECORD_STRIDE, SHRAPNEL_RNG_STEP,
};

#[cfg(test)]
mod hex_budget_tests;
#[cfg(test)]
mod lifecycle_tests;
#[cfg(test)]
mod machine_shape_census_tests;
#[cfg(test)]
mod page_stream_tests;
