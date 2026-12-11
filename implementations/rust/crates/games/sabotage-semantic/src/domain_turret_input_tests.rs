//! D4 differential: the turret input ports (`$416C`–`$41BA` + the `$4212`
//! normalization half) against `turret_input_step`.
//!
//! Like the frame-head fixture, the input section has no clean routine
//! boundary — it is inline between the flier-create gate and the turret
//! step — so the board runs a whole machine frame from `MAIN` and compares
//! only the bytes the input section owns: `$42E1`, `$42DC`/`$42DD`,
//! `$42DE` and `$42DF`. The body is seeded inert (`$4263` = 0 skips the
//! `$412F` group and with it the drop gate; the flier-create counter stays
//! above its gate; the gun timer is mid-count, so no redraw and no
//! warm-init jump — which also gates `fire_shell` to a bare RTS, making the
//! fire-key case side-effect-free; the copy-protection counter stays clear
//! of its wrap; the flier footprint is zeroed). `check_button`'s run at
//! `$415C` sees the seeded sel flag and an unpressed fire button and
//! writes nothing the diff reads. Nothing outside the input section writes
//! the compared bytes in that configuration.
//!
//! The paddle stimulus is deterministic without instrumenting the bus: a
//! released paddle (`set_paddle(_, 0.0)`) clears bit 7 on the first
//! `$C064` read — count 0, reading `$34` — and a wound-up paddle
//! (`set_paddle(_, 2.0)`, a 5512-access threshold against the ~9-access
//! loop iteration) keeps bit 7 set past the 255-count wrap — count `$FF`,
//! reading `$04`. The domain side gets the same count through `GunInput`.

use crate::{SemanticMachine, MAIN};
use sabotage_domain::{turret_input_step, GunInput, TurretInputWorld};

const DESIRED_GUN_ANGLE: u16 = 0x42e1;
const PADDLE_PREV: u16 = 0x42dc;
const PADDLE_NUM: u16 = 0x42de;
const PADDLE_SEL_FLAG: u16 = 0x42df;
const DELAY_COUNTER: u16 = 0x42d9;
const BOMBER_MODE: u16 = 0x42da;
const BOMB_DROP_COUNTER: u16 = 0x42db;
const DIFFICULTY: u16 = 0x42e0;
const HELI_MODE_LO: u16 = 0x42e2;
const HELI_MODE_HI: u16 = 0x42e3;
const PARA_DROP_THRESHOLD: u16 = 0x42ed;
const FLIER_CREATE_THRESHOLD: u16 = 0x42ee;
const WAVE_COUNTER: u16 = 0x42ef;
const SET_TO_ONE: u16 = 0x4263;
const FLIER_CREATE_COUNTER: u16 = 0x42d7;
const GUN_TIMER: u16 = 0x42e8;
const CP_CHECK_CTR: u16 = 0x42bb;
const FLIER_BASE: u16 = 0x4345;
const FLIER_FOOTPRINT: u16 = 4 * 10;

/// The bytes the input section owns.
#[derive(Clone, Debug, PartialEq, Eq)]
struct InputBoard {
    desired_gun_angle: u8,
    paddle_prev: [u8; 2],
    paddle_num: u8,
    paddle_sel_flag: u8,
}

impl Default for InputBoard {
    fn default() -> Self {
        Self {
            desired_gun_angle: 0,
            paddle_prev: [0, 0],
            paddle_num: 0,
            paddle_sel_flag: 0,
        }
    }
}

/// The machine-side stimulus: an ASCII key strobed for the frame (the
/// machine reads it from `$C000` with bit 7 set) and the paddle counter
/// count (`0` released, `$FF` wound up — see the module doc).
#[derive(Clone, Copy, Debug)]
struct InputStimulus {
    key: Option<u8>,
    paddle_count: u8,
}

impl Default for InputStimulus {
    fn default() -> Self {
        Self {
            key: None,
            paddle_count: 0,
        }
    }
}

impl InputStimulus {
    fn key(key: u8) -> Self {
        Self {
            key: Some(key),
            paddle_count: 0,
        }
    }

    fn full_count() -> Self {
        Self {
            key: None,
            paddle_count: 0xff,
        }
    }

    fn gun_input(&self) -> GunInput {
        GunInput {
            keyboard: self.key.map_or(0, |ascii| ascii | 0x80),
            paddle_count: self.paddle_count,
            paddle_buttons: [false, false],
        }
    }
}

/// Apply the step to the board and run the machine frame with the
/// stimulus; compare the five bytes and return the domain's expected board
/// plus the fire request the domain side reported.
fn diff_case(name: &str, board: &InputBoard, stim: &InputStimulus) -> (InputBoard, bool) {
    let input = stim.gun_input();
    let mut expected = board.clone();
    let fire = turret_input_step(
        &mut TurretInputWorld {
            desired_gun_angle: &mut expected.desired_gun_angle,
            paddle_prev: &mut expected.paddle_prev,
            paddle_num: &mut expected.paddle_num,
            paddle_sel_flag: &mut expected.paddle_sel_flag,
        },
        input,
    );

    let mut m = SemanticMachine::new();
    seed_machine(&mut m, board);
    if let Some(ascii) = stim.key {
        m.key_down(ascii);
    }
    // Both paddles get the same stimulus — the machine reads `$C064,X` at
    // the seeded paddle number, and the number never changes before the
    // read.
    let wound = stim.paddle_count == 0xff;
    m.set_paddle(0, if wound { 2.0 } else { 0.0 });
    m.set_paddle(1, if wound { 2.0 } else { 0.0 });
    m.cpu.pc = MAIN;
    m.cpu.sp = 0xfd;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    let end = m.run_frame(4_000_000);
    assert_eq!(
        end, MAIN,
        "{name}: the frame did not return to the boundary (pc=${end:04X})"
    );

    assert_eq!(
        m.peek(DESIRED_GUN_ANGLE),
        expected.desired_gun_angle,
        "{name}: desired"
    );
    assert_eq!(
        m.peek(PADDLE_PREV),
        expected.paddle_prev[0],
        "{name}: prev 0"
    );
    assert_eq!(
        m.peek(PADDLE_PREV + 1),
        expected.paddle_prev[1],
        "{name}: prev 1"
    );
    assert_eq!(
        m.peek(PADDLE_NUM),
        expected.paddle_num,
        "{name}: paddle num"
    );
    assert_eq!(
        m.peek(PADDLE_SEL_FLAG),
        expected.paddle_sel_flag,
        "{name}: sel flag"
    );
    (expected, fire)
}

fn seed_machine(m: &mut SemanticMachine, board: &InputBoard) {
    // Zero the flier footprint first — the boot image leaks ROM bytes into
    // `$4345`, and `update_fliers` moves the records every frame.
    for addr in FLIER_BASE..FLIER_BASE + FLIER_FOOTPRINT {
        m.poke(addr, 0);
    }
    // The inert body seed: every frame the head runs the body, and the
    // body must stay clear of the compared bytes.
    m.poke(SET_TO_ONE, 0);
    m.poke(FLIER_CREATE_COUNTER, 2);
    m.poke(GUN_TIMER, 5);
    m.poke(CP_CHECK_CTR, 0);
    // The frame-head bytes: zero keeps the head on its simplest path (the
    // mode counters bump once and the head jumps to the update group).
    m.poke(DELAY_COUNTER, 0);
    m.poke(BOMBER_MODE, 0);
    m.poke(BOMB_DROP_COUNTER, 0);
    m.poke(DIFFICULTY, 0);
    m.poke(HELI_MODE_LO, 0);
    m.poke(HELI_MODE_HI, 0);
    m.poke(PARA_DROP_THRESHOLD, 0);
    m.poke(FLIER_CREATE_THRESHOLD, 0);
    m.poke(WAVE_COUNTER, 0);
    // The input bytes.
    m.poke(DESIRED_GUN_ANGLE, board.desired_gun_angle);
    m.poke(PADDLE_PREV, board.paddle_prev[0]);
    m.poke(PADDLE_PREV + 1, board.paddle_prev[1]);
    m.poke(PADDLE_NUM, board.paddle_num);
    m.poke(PADDLE_SEL_FLAG, board.paddle_sel_flag);
}

#[test]
fn the_zero_count_paddle_big_move_latches_and_drives_the_gun() {
    // Count 0 → reading $34; diff $34 - 0 = $34 → big move. This is also
    // the fixture's proof that the machine's count really is 0 (a different
    // count would read a different angle and diverge).
    let mut board = InputBoard::default();
    board.desired_gun_angle = 0x20;
    let (expected, fire) = diff_case("zero-count big move", &board, &InputStimulus::default());
    assert!(!fire);
    assert_eq!(expected.desired_gun_angle, 0x34);
    assert_eq!(expected.paddle_prev, [0x34, 0]);
    assert_eq!(expected.paddle_num, 0);
    assert_eq!(expected.paddle_sel_flag, 1);
}

#[test]
fn an_unmoved_paddle_with_the_sel_clear_flips_the_paddle_number() {
    let mut board = InputBoard::default();
    board.desired_gun_angle = 0x20;
    board.paddle_prev = [0x34, 0x34];
    let (expected, fire) = diff_case("unmoved, sel clear", &board, &InputStimulus::default());
    assert!(!fire);
    assert_eq!(expected.paddle_num, 1);
    assert_eq!(expected.desired_gun_angle, 0x20);
    assert_eq!(expected.paddle_sel_flag, 0);
    assert_eq!(expected.paddle_prev, [0x34, 0x34]);
}

#[test]
fn an_unmoved_paddle_with_the_sel_set_holds_the_paddle_number() {
    let mut board = InputBoard::default();
    board.desired_gun_angle = 0x20;
    board.paddle_prev = [0x34, 0x34];
    board.paddle_sel_flag = 1;
    let (expected, fire) = diff_case("unmoved, sel set", &board, &InputStimulus::default());
    assert!(!fire);
    assert_eq!(expected, board);
}

#[test]
fn the_backwards_one_step_counts_as_small() {
    // prev $35 vs reading $34: diff $FF — the backwards one-step the
    // machine's CMP #$FF/BCS sends to the SmallMove path.
    let mut board = InputBoard::default();
    board.paddle_prev = [0x35, 0x35];
    let (expected, fire) = diff_case("backwards one-step", &board, &InputStimulus::default());
    assert!(!fire);
    assert_eq!(expected.paddle_num, 1);
    assert_eq!(expected.paddle_prev, [0x35, 0x35]);
}

#[test]
fn the_left_key_raises_the_desired_angle() {
    // 'D' → $C4 strobed. The sel flag stays set so the paddle half only
    // contributes the neutral small move.
    let mut board = InputBoard::default();
    board.desired_gun_angle = 0x20;
    board.paddle_prev = [0x34, 0x34];
    board.paddle_sel_flag = 1;
    let (expected, fire) = diff_case("left key", &board, &InputStimulus::key(b'D'));
    assert!(!fire);
    assert_eq!(expected.desired_gun_angle, 0x26);
    assert_eq!(expected.paddle_num, 0);
}

#[test]
fn the_left_key_clamps_at_the_max_angle() {
    let mut board = InputBoard::default();
    board.desired_gun_angle = 0x30;
    board.paddle_prev = [0x34, 0x34];
    board.paddle_sel_flag = 1;
    let (expected, fire) = diff_case("left key clamp", &board, &InputStimulus::key(b'D'));
    assert!(!fire);
    assert_eq!(expected.desired_gun_angle, 0x34);
}

#[test]
fn the_right_key_lowers_to_the_floor() {
    // 'F' → $C6 strobed; $09 - 6 = $03 < 4 → the floor.
    let mut board = InputBoard::default();
    board.desired_gun_angle = 0x09;
    board.paddle_prev = [0x34, 0x34];
    board.paddle_sel_flag = 1;
    let (expected, fire) = diff_case("right key floor", &board, &InputStimulus::key(b'F'));
    assert!(!fire);
    assert_eq!(expected.desired_gun_angle, 0x04);
}

#[test]
fn the_keyboard_move_is_overwritten_by_a_big_paddle_move() {
    // The keyboard runs first ($20 + 6 = $26), then the paddle big move
    // drives the desired angle to the reading — the machine's order.
    let mut board = InputBoard::default();
    board.desired_gun_angle = 0x20;
    let (expected, fire) = diff_case("keyboard then paddle", &board, &InputStimulus::key(b'D'));
    assert!(!fire);
    assert_eq!(expected.desired_gun_angle, 0x34);
    assert_eq!(expected.paddle_prev, [0x34, 0]);
    assert_eq!(expected.paddle_sel_flag, 1);
}

#[test]
fn the_full_count_paddle_jumps_to_the_other_extreme() {
    // Count $FF → reading $04; diff $04 - $34 = $D0 — still a big move:
    // the machine only treats 0, 1 and $FF as small. This is also the
    // fixture's proof that the wound-up paddle really counts to the wrap.
    let mut board = InputBoard::default();
    board.desired_gun_angle = 0x20;
    board.paddle_prev = [0x34, 0x34];
    board.paddle_sel_flag = 1;
    let (expected, fire) = diff_case("full count", &board, &InputStimulus::full_count());
    assert!(!fire);
    assert_eq!(expected.desired_gun_angle, 0x04);
    assert_eq!(expected.paddle_prev, [0x04, 0x34]);
}

#[test]
fn the_fire_key_requests_a_shell_without_touching_the_aim_bytes() {
    // 'A' → $C1: neither aim key → the machine JSRs fire_shell — which the
    // mid-count gun timer ($42E8 = 5) gates to a bare RTS, so the frame
    // stays side-effect-free and the diff reads clean. The domain side
    // reports the request (the tick drops it until fire_shell lands).
    let mut board = InputBoard::default();
    board.desired_gun_angle = 0x20;
    board.paddle_prev = [0x34, 0x34];
    board.paddle_sel_flag = 1;
    let (expected, fire) = diff_case("fire key", &board, &InputStimulus::key(b'A'));
    assert!(fire);
    assert_eq!(expected, board);
}
