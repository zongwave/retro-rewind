//! P77b: the shell leg inside the **real** frame.
//!
//! Every earlier entry in this family ran `$5EAC` by hand — `domain_shell_tests`
//! at the routine entry, `domain_shell_page_tests` at `$5EAC` with a page,
//! `domain_shell_tails_tests` with the tails. All of them left `$4263 = 0`, which
//! is how the frame harnesses keep the body inert: the whole `$412F` group is
//! skipped, and with it `$413B`'s `jsr $5EAC`. So the passes P77a put in the
//! domain had never run inside a `MAIN`-to-`MAIN` frame, where the shell leg
//! shares the frame with the fire leg that allocated the shell, the bomb frame
//! that recomputes the mute gate, the drop gates, `do_updates` and the gun-timer
//! tail.
//!
//! This file opens that gate. The seed is the fire harness's (`domain_fire_tests`)
//! with three changes: `$4263 = 1` so the group runs, the two frame-event
//! counters (`$42D6`/`$42D7`) parked far from zero so no drop or create fires
//! inside the span, and the boards empty so the probe can open and retire nobody.
//! The fire button is held, so shells are allocated by the machine's own
//! `check_button` → `fire_shell` and then moved, probed, erased and drawn by the
//! machine's own `update_shells` — nothing about the shell leg is driven from
//! here.
//!
//! At every frame boundary the test asks two questions, both with no exemptions:
//!
//! - **the page**: all 8 KiB, address by address, against the domain page that
//!   [`tick_with_screen`] advanced — the muzzle flash, the scoreboard's two
//!   `$5C12` passes, the shell's `$5ECA` entry erase and `$5F9B` exit draw, all
//!   in the machine's in-frame order;
//! - **the state**: every [`DomainSnapshot`] field, through the same
//!   `diff_fields` the 600-frame quiet lockstep uses. With a page in the frame the
//!   shell leg now runs the probe and the parity legs too, so this is where the
//!   shell-probe family that `clock::tick` registered as a divergence either
//!   closes or does not.
//!
//! # What this does **not** prove
//!
//! Only an empty sky. The boards are cleared on purpose, which makes the page
//! diff a statement about the fire and shell legs and **not** about a frame where
//! a shell shoots something down: hit tails run in the domain (P77b wired them
//! into `frame_body`, and `updates.rs` pins the pairing at the routine level) but
//! a killing frame also draws the para/flier/bomb sprites, and those drawers are
//! still out of the domain — the next writer after this batch. Same for the
//! saboteur's `draw_walking_para`, whose gate this seed keeps shut by leaving the
//! sky empty. `init_game`'s opening digits and `redraw_gun` stay out too; the
//! angle is seeded still, so `$4159` is the `BEQ` no-op.

use crate::domain_tick_frame_tests::diff_fields;
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::machine_shape::GunInput;
use sabotage_domain::{
    tick, tick_with_screen, PageFrame, Screen, HIRES_PAGE_BASE, HIRES_PAGE_SIZE, SHELL_SLOTS,
};

const SHELL_BASE: u16 = 0x42f5;
const SHELL_STRIDE: u16 = 9;
const BUTTON_FIRE_COUNTER: u16 = 0x42d8;
/// The `$412F` group's gate. Zero is what every other frame harness pokes to keep
/// `update_shells` out of the frame; this file's whole point is that it is one.
const SET_TO_ONE: u16 = 0x4263;
const PARA_BASE: u16 = 0x436d;
const BOMB_BASE: u16 = 0x6b49;
const FLIER_BASE: u16 = 0x4345;
const FLIER_FOOTPRINT: u16 = 4 * 10;
/// The fragment pool's head — fourteen slots of twelve bytes. Not `$5000`: the
/// `xc_to_pixel` table the two passes index starts at `$4FF6`, so a wide-handed
/// clear silences the machine's own painting and both sides go dark together.
const SHRAP_BASE: u16 = 0x5850;
const SHRAP_FOOTPRINT: u16 = 14 * 12;
/// The frame-event counters: the `$4141` drop gate (`$42D6`) and the `$415F`
/// flier-create gate (`$42D7`). Parked high so the span never reaches the reload;
/// a drop or a spawn would bring an unmodelled sprite drawer onto the page.
const DROP_EVENT_COUNTER: u16 = 0x42d6;
const FLIER_CREATE_COUNTER: u16 = 0x42d7;
const EVENT_PARK: u8 = 0xc8;
const GUN_TIMER: u16 = 0x42e8;
const CP_CHECK_CTR: u16 = 0x42bb;
const DESIRED_GUN_ANGLE: u16 = 0x42e1;
const OLD_GUN_ANGLE: u16 = 0x42e9;
const GUN_ANGLE: u16 = 0x42ea;
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
const SCORE_LO: u16 = 0x42eb;
const SCORE_HI: u16 = 0x42ec;
const PADDLE_PREV: u16 = 0x42dc;
const PADDLE_NUM: u16 = 0x42de;
const PADDLE_SEL_FLAG: u16 = 0x42df;

/// The held-fire stimulus: paddles at rest (count 0), the first paddle's button
/// down, no key strobe.
fn fire_input() -> GunInput {
    GunInput {
        keyboard: 0,
        paddle_count: 0,
        paddle_buttons: [true, false],
    }
}

fn page_bytes(m: &SemanticMachine) -> [u8; HIRES_PAGE_SIZE] {
    let mut out = [0u8; HIRES_PAGE_SIZE];
    for (index, byte) in out.iter_mut().enumerate() {
        *byte = m.peek(HIRES_PAGE_BASE + index as u16);
    }
    out
}

fn live_shells(m: &SemanticMachine) -> usize {
    (0..SHELL_SLOTS)
        .filter(|slot| m.peek(SHELL_BASE + *slot as u16 * SHELL_STRIDE) != 0)
        .count()
}

/// Boot a game, empty the sky, park the frame-event counters, hold the gun still
/// and let the fire button be down from the first frame.
fn seed_frame_game(gun_angle: u8) -> SemanticMachine {
    let mut m = SemanticMachine::new();
    assert_eq!(m.boot_to_title(Some(4321)), KEYLOOP);
    m.key_down(b'Y');
    assert_eq!(m.run_frame(400_000), MAIN);
    m.key_up();
    m.set_paddle(0, 0.0);
    m.set_paddle(1, 0.0);
    m.button_down(0, true);
    m.button_down(1, false);

    for addr in PARA_BASE..PARA_BASE + 8 * 5 {
        m.poke(addr, 0);
    }
    for addr in FLIER_BASE..FLIER_BASE + FLIER_FOOTPRINT {
        m.poke(addr, 0);
    }
    for addr in BOMB_BASE..BOMB_BASE + 18 {
        m.poke(addr, 0);
    }
    for addr in SHRAP_BASE..SHRAP_BASE + SHRAP_FOOTPRINT {
        m.poke(addr, 0);
    }
    assert_ne!(
        m.peek(0x4ff6 + 16),
        0,
        "xc_to_pixel[16] must survive the clear, or neither pass draws and both \
         sides go dark together"
    );
    // The gate this batch opens.
    m.poke(SET_TO_ONE, 1);
    m.poke(DROP_EVENT_COUNTER, EVENT_PARK);
    m.poke(FLIER_CREATE_COUNTER, EVENT_PARK);
    m.poke(GUN_TIMER, 0);
    m.poke(CP_CHECK_CTR, 0);
    // The gun held still: desired = current = old, so `redraw_gun` is the BEQ
    // no-op and the `$41CA` step has nothing to do.
    m.poke(DESIRED_GUN_ANGLE, gun_angle);
    m.poke(GUN_ANGLE, gun_angle);
    m.poke(OLD_GUN_ANGLE, gun_angle);
    m.poke(PADDLE_PREV, 0x34);
    m.poke(PADDLE_PREV + 1, 0x34);
    m.poke(PADDLE_SEL_FLAG, 1);
    m.poke(PADDLE_NUM, 0);
    m.poke(SCORE_LO, 0x34);
    m.poke(SCORE_HI, 0x12);
    m.poke(RNG_LO, 0xcd);
    m.poke(RNG_HI, 0xab);
    m.poke(BUTTON_FIRE_COUNTER, 0);
    m
}

/// The span: `tick_with_screen` against the machine, page and snapshot at every
/// frame boundary, plus the witnesses that say the run was not vacuous.
fn lockstep(label: &str, gun_angle: u8, frames: usize) -> (usize, usize, usize) {
    let mut m = seed_frame_game(gun_angle);
    let input = fire_input();
    let mut snapshot = m.domain_snapshot();
    let mut page = Screen::from_page(&page_bytes(&m)).expect("a page copy");
    let mut leg_frames = 0;
    let mut painted_frames = 0;
    let mut retirements = 0;
    for frame in 0..frames {
        let before = live_shells(&m);
        let machine_before = page_bytes(&m);
        leg_frames += (before > 0) as usize;
        tick_with_screen(&mut snapshot, &mut PageFrame::no_fliers(&mut page), input);
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "{label} frame {frame}: the machine left the loop at ${pc:04X}"
        );
        let machine_page = page_bytes(&m);
        retirements += before.saturating_sub(live_shells(&m));
        painted_frames += (machine_before != machine_page) as usize;

        let bytes_out = (0..HIRES_PAGE_SIZE)
            .filter(|index| page.page()[*index] != machine_page[*index])
            .map(|index| HIRES_PAGE_BASE + index as u16)
            .collect::<Vec<u16>>();
        assert!(
            bytes_out.is_empty(),
            "{label} frame {frame}: {}/{} page bytes differ — first at {:04X?}",
            bytes_out.len(),
            HIRES_PAGE_SIZE,
            &bytes_out[..bytes_out.len().min(24)]
        );
        let machine = m.domain_snapshot();
        let diffs = diff_fields(&snapshot, &machine);
        assert!(
            diffs.is_empty(),
            "{label} frame {frame}: the page-carrying tick diverged: {diffs:?}"
        );
    }
    (leg_frames, painted_frames, retirements)
}

/// The claim, at three gun angles: with the shell leg on the page, a real
/// `$412F`-group frame leaves the domain's page and the machine's page
/// byte-identical, and the whole `DomainSnapshot` with it. The witnesses make
/// sure the span actually ran the leg: shells in flight, frames that changed the
/// page, and records that retired on the way out of the field.
#[test]
fn the_page_carrying_frame_matches_the_machine_with_the_shell_leg_live() {
    for angle in [0x20u8, 0x0c, 0x34] {
        let (leg_frames, painted, retired) = lockstep(&format!("angle ${angle:02X}"), angle, 40);
        assert!(
            leg_frames > 20,
            "angle ${angle:02X}: only {leg_frames}/40 frames had a shell in flight"
        );
        assert!(
            painted > 10,
            "angle ${angle:02X}: only {painted} frames changed the page — a seed \
             where nothing draws would pass this test for the wrong reason"
        );
        assert!(
            retired > 0,
            "angle ${angle:02X}: no shell ever retired, so the boundary legs \
             (and the erase that precedes them) went unexercised"
        );
    }
}

/// The other side of the same seed: what the frame looked like **before** P77b.
/// The page-less [`tick`] advances the same state and cannot touch a page at all,
/// while the machine's frame of the same seed keeps repainting. The gap is
/// counted, not asserted away: over the span the machine's page moves and the
/// domain's stays exactly where frame 0 left it.
#[test]
fn the_page_less_tick_of_the_same_seed_paints_nothing_the_machine_paints() {
    let mut m = seed_frame_game(0x20);
    let input = fire_input();
    let mut snapshot = m.domain_snapshot();
    let page = Screen::from_page(&page_bytes(&m)).expect("a page copy");
    let start_page = page.page().to_vec();
    let mut painted_frames = 0;
    for frame in 0..24 {
        let before = page_bytes(&m);
        tick(&mut snapshot, input);
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "frame {frame}: the machine left the loop at ${pc:04X}"
        );
        let machine_page = page_bytes(&m);
        painted_frames += (before != machine_page) as usize;
    }
    assert_eq!(
        page.page(),
        start_page.as_slice(),
        "the page-less tick has no page to paint, and must not grow one"
    );
    let machine_bytes_moved = (0..HIRES_PAGE_SIZE)
        .filter(|index| page_bytes(&m)[*index] != start_page[*index])
        .count();
    assert!(
        painted_frames > 10 && machine_bytes_moved > 0,
        "the machine painted {painted_frames}/24 frames and {machine_bytes_moved} \
         bytes: a seed that paints nothing would make this test vacuous"
    );
}
