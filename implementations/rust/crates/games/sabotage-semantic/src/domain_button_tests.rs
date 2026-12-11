//! D4 differential: the paddle fire button debounce (`$423F` check_button)
//! against `check_button_step`.
//!
//! The board runs a whole machine frame from `MAIN` and compares only
//! `$42D8` — the debounce counter the routine owns. The sel flag (`$42DF`)
//! and the paddle number (`$42DE`) are input-section bytes (diffed in the
//! turret fixture) and the frame's check_button calls only read them, so
//! the seed carries them but the diff does not.
//!
//! The body is seeded inert: `$4263` = 0 skips the whole `$412F` group —
//! and with it the group's `$4135` check_button call — so the frame runs
//! exactly two calls, the `do_updates` one at `$427D` and the `$415C` one,
//! and the domain side applies the step twice. The flier-create counter
//! stays above its gate; the gun timer is mid-count (`$05`), which skips
//! the redraw, degenerates `fire_shell`'s entry gate (`$42E8 == 0`) to a
//! bare RTS — the fire cases stay side-effect-free, while check_button
//! still reloads `$0C` after the JSR, the machine's quirk — and DEC's to
//! `$04` before the frame jumps back to `MAIN`; the copy-protection
//! counter stays clear of its wrap; the flier footprint is zeroed. The
//! paddles read released (`$34`, equal to the seeded previous readings),
//! so the input section runs its small case after both calls and touches
//! nothing the diff reads.
//!
//! The bus buttons ride `$C061`/`$C062` through `button_down`; check_button
//! indexes them with the seeded `$42DE` exactly like the machine's
//! `LDA $C061,X`.

use crate::{SemanticMachine, MAIN};
use sabotage_domain::{check_button_step, ButtonWorld};

const BUTTON_FIRE_COUNTER: u16 = 0x42d8;
const PADDLE_SEL_FLAG: u16 = 0x42df;
const PADDLE_NUM: u16 = 0x42de;
const SET_TO_ONE: u16 = 0x4263;
const FLIER_CREATE_COUNTER: u16 = 0x42d7;
const GUN_TIMER: u16 = 0x42e8;
const CP_CHECK_CTR: u16 = 0x42bb;
const FLIER_BASE: u16 = 0x4345;
const FLIER_FOOTPRINT: u16 = 4 * 10;
const DELAY_COUNTER: u16 = 0x42d9;
const BOMBER_MODE: u16 = 0x42da;
const BOMB_DROP_COUNTER: u16 = 0x42db;
const DIFFICULTY: u16 = 0x42e0;
const HELI_MODE_LO: u16 = 0x42e2;
const HELI_MODE_HI: u16 = 0x42e3;
const PARA_DROP_THRESHOLD: u16 = 0x42ed;
const FLIER_CREATE_THRESHOLD: u16 = 0x42ee;
const WAVE_COUNTER: u16 = 0x42ef;
const DESIRED_GUN_ANGLE: u16 = 0x42e1;
const PADDLE_PREV: u16 = 0x42dc;

/// The full frame seed: the bytes the button section reads and writes.
#[derive(Clone, Copy, Debug)]
struct ButtonSeed {
    button_fire_counter: u8,
    paddle_sel_flag: u8,
    paddle_num: u8,
    paddle_buttons: [bool; 2],
}

impl ButtonSeed {
    fn new(button_fire_counter: u8, paddle_sel_flag: u8, paddle_buttons: [bool; 2]) -> Self {
        Self {
            button_fire_counter,
            paddle_sel_flag,
            paddle_num: 0,
            paddle_buttons,
        }
    }

    fn with_num(mut self, paddle_num: u8) -> Self {
        self.paddle_num = paddle_num;
        self
    }
}

/// Apply the step the two times the frame runs it and run the machine
/// frame; compare `$42D8` and return the domain's expected counter plus
/// the fire requests the domain side reported.
fn diff_case(name: &str, seed: &ButtonSeed) -> (u8, usize) {
    let mut expected = seed.button_fire_counter;
    let mut sel = seed.paddle_sel_flag;
    let mut fire_requests = 0;
    // `$4263` = 0: the group call at `$4135` is skipped — the frame runs
    // the `do_updates` call at `$427D` and the `$415C` call, in order.
    for _ in 0..2 {
        if check_button_step(
            &mut ButtonWorld {
                paddle_sel_flag: &mut sel,
                button_fire_counter: &mut expected,
            },
            seed.paddle_num,
            seed.paddle_buttons,
        ) {
            fire_requests += 1;
        }
    }

    let mut m = SemanticMachine::new();
    seed_machine(&mut m, seed);
    m.button_down(0, seed.paddle_buttons[0]);
    m.button_down(1, seed.paddle_buttons[1]);
    // Both paddles released: count 0 → reading `$34`, equal to the seeded
    // previous readings — the input section's small case, after both
    // check_button calls and outside the diff anyway.
    m.set_paddle(0, 0.0);
    m.set_paddle(1, 0.0);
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
        m.peek(BUTTON_FIRE_COUNTER),
        expected,
        "{name}: button fire counter"
    );
    (expected, fire_requests)
}

fn seed_machine(m: &mut SemanticMachine, seed: &ButtonSeed) {
    // Zero the flier footprint first — the boot image leaks ROM bytes into
    // `$4345`, and `update_fliers` moves the records every frame.
    for addr in FLIER_BASE..FLIER_BASE + FLIER_FOOTPRINT {
        m.poke(addr, 0);
    }
    // The inert body seed: every frame the head runs the body, and the
    // body must stay clear of the compared byte.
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
    // The input bytes: the previous readings equal the released reading,
    // so the input section runs its small case.
    m.poke(DESIRED_GUN_ANGLE, 0x20);
    m.poke(PADDLE_PREV, 0x34);
    m.poke(PADDLE_PREV + 1, 0x34);
    // The button bytes.
    m.poke(BUTTON_FIRE_COUNTER, seed.button_fire_counter);
    m.poke(PADDLE_SEL_FLAG, seed.paddle_sel_flag);
    m.poke(PADDLE_NUM, seed.paddle_num);
}

#[test]
fn an_inert_sel_flag_leaves_the_counter_alone() {
    // `$423F-$4242`: with the sel flag clear both calls return without
    // touching the counter — even with the button pressed.
    let seed = ButtonSeed::new(5, 0, [true, false]);
    let (counter, fires) = diff_case("inert sel", &seed);
    assert_eq!(counter, 5);
    assert_eq!(fires, 0);
}

#[test]
fn a_fresh_press_reloads_the_counter_and_the_second_call_burns_it() {
    // Call #1 (`$427D`) fires: the `$0C` reload happens after the JSR
    // whatever fire_shell's gate decides. Call #2 (`$415C`) burns one
    // tick: $0C → $0B.
    let seed = ButtonSeed::new(0, 1, [true, false]);
    let (counter, fires) = diff_case("fresh press", &seed);
    assert_eq!(counter, 0x0b);
    assert_eq!(fires, 1);
}

#[test]
fn an_unpressed_button_at_a_zero_counter_writes_nothing() {
    // `$4250-$4256`: the `BPL` on the clear bit 7 returns before the
    // reload — the counter stays at zero both calls.
    let seed = ButtonSeed::new(0, 1, [false, false]);
    let (counter, fires) = diff_case("unpressed", &seed);
    assert_eq!(counter, 0);
    assert_eq!(fires, 0);
}

#[test]
fn a_live_counter_burns_down_without_firing() {
    // `$4244-$424D`: two DEC ticks, $05 → $04 → $03, no fire request.
    let seed = ButtonSeed::new(5, 1, [true, false]);
    let (counter, fires) = diff_case("burn-down", &seed);
    assert_eq!(counter, 3);
    assert_eq!(fires, 0);
}

#[test]
fn the_last_burn_tick_lets_the_second_call_fire() {
    // Call #1 burns the last tick ($01 → $00); call #2 then fires and
    // reloads `$0C`.
    let seed = ButtonSeed::new(1, 1, [true, false]);
    let (counter, fires) = diff_case("last tick", &seed);
    assert_eq!(counter, 0x0c);
    assert_eq!(fires, 1);
}

#[test]
fn paddle_one_reads_the_second_button() {
    // `$4250-$4253`: `LDX $42DE` / `LDA $C061,X` — paddle 1 reads the
    // second entry. A wrong index (button 0, clear) would leave the
    // counter at zero instead of the `$0C` reload minus one burn.
    let seed = ButtonSeed::new(0, 1, [false, true]).with_num(1);
    let (counter, fires) = diff_case("paddle one", &seed);
    assert_eq!(counter, 0x0b);
    assert_eq!(fires, 1);
}
