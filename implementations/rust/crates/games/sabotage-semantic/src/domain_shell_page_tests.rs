//! P77: the shell leg's two HIRES passes — the `$5ECA` entry erase and the
//! `$5F9B` exit draw — against the machine, byte for byte.
//!
//! Every earlier shell entry point left the page out on purpose: P63 put the
//! probe behind a caller-resolved closure, P72b moved the **address law** into
//! [`Screen::probe_pixel`] but kept the page immutable, and P71 had to measure
//! from outside how far an entry-time page snapshot drifts once the routine
//! paints. [`update_shells_with_page`] ends that: the page is domain state, the
//! probe reads the bytes the routine has already toggled, and both passes are
//! [`shell_pixel_pass`].
//!
//! # What this module compares
//!
//! Each case runs the machine's own `$5EAC` to the return sentinel (the
//! `domain_shell_screenfeed_tests` harness: sentinel `$02FF` at `$01FE`, so the
//! routine's `RTS` lands at `$0300`) with every target board empty, then runs
//! the domain's `update_shells_with_page` from the **same** shell records and
//! the **same** page bytes, and requires:
//!
//! - all 8 KiB of HIRES equal, address by address, with no exempt byte;
//! - the eight `$42F5` records equal field by field.
//!
//! The page is copied out of the machine **before** the run, so the domain never
//! sees a byte the machine did not start with. The cases are chosen around what
//! the passes actually do rather than around the motion the motion slice already
//! pinned: a survivor's two bytes; a retired shell's one byte; a shell that never
//! leaves its own pixel, whose frame is silent on a page it toggled twice; a page
//! that is not dark, where an "erase" erases and the whole-byte contact answer
//! means something; and both velocity latches (the stored vector's 12 steps and
//! the gun table's 8).
//!
//! # What this does **not** prove
//!
//! Nothing about the frame. These are direct calls at `$5EAC`, so no other
//! routine ran: the page here has exactly one drawer, which is a stronger claim
//! about the pass and a weaker claim about the game than a frame would give.
//! `$4263` stays 0 in these runs only because nothing else is being called; the
//! in-frame version (`update_shells` inside a `MAIN`-to-`MAIN` frame, with
//! `fire_shell` allocating a shell the same frame then painting it) is the next
//! batch. Hit tails are out, as everywhere else in this family: the boards are
//! empty precisely so the gate cannot retire a shell and the page diff stays a
//! statement about pixels.
#![allow(clippy::too_many_arguments)]

use crate::SemanticMachine;
use sabotage_domain::{
    update_shells_with_page, Bomb, Fixed8x8, Flier, Para, Screen, Shell, ShellCollisionWorld,
    BOMB_SLOTS, FLIER_SLOTS, FLIER_SUB_IMAGE, HIRES_PAGE_BASE, HIRES_PAGE_SIZE, PARA_SLOTS,
    SHELL_SLOTS,
};

const SHELL_BASE: u16 = 0x42f5;
const SHELL_STRIDE: u16 = 9;
const IS_STEERABLE: u16 = 0x60ad;
const GUN_ANGLE: u16 = 0x42ea;
const PARA_BASE: u16 = 0x436d;
const BOMB_BASE: u16 = 0x6b49;
const FLIER_BASE: u16 = 0x4345;
const FLIER_FOOTPRINT: u16 = FLIER_SLOTS as u16 * 10;
/// The fragment pool's head, as `domain_shell_screenfeed_tests` seeds it —
/// fourteen slots of twelve bytes. **Not** `$5000`: the `xc_to_pixel` table the
/// erase and draw legs index starts at `$4FF6` and runs well past it, so a
/// wide-handed clear here silences the machine's own painting (it XORs with a
/// zero mask) and the diff would compare two no-ops.
const SHRAP_BASE: u16 = 0x5850;
const SHRAP_FOOTPRINT: u16 = 14 * 12;

fn shell(active: u8, x: (u8, u8), y: (u8, u8), dx: (u8, u8), dy: (u8, u8)) -> Shell {
    Shell {
        active,
        x: Fixed8x8::new(x.0, x.1),
        y: Fixed8x8::new(y.0, y.1),
        dx: Fixed8x8::new(dx.0, dx.1),
        dy: Fixed8x8::new(dy.0, dy.1),
    }
}

fn seed_shells(m: &mut SemanticMachine, slots: &[Shell; SHELL_SLOTS]) {
    for (slot, s) in slots.iter().enumerate() {
        let base = SHELL_BASE + slot as u16 * SHELL_STRIDE;
        let bytes = [
            s.active, s.x.hi, s.x.lo, s.y.hi, s.y.lo, s.dx.hi, s.dx.lo, s.dy.hi, s.dy.lo,
        ];
        for (field, &value) in bytes.iter().enumerate() {
            m.poke(base + field as u16, value);
        }
    }
}

fn read_shells(m: &SemanticMachine) -> [Shell; SHELL_SLOTS] {
    std::array::from_fn(|slot| {
        let base = SHELL_BASE + slot as u16 * SHELL_STRIDE;
        Shell {
            active: m.peek(base),
            x: Fixed8x8::new(m.peek(base + 1), m.peek(base + 2)),
            y: Fixed8x8::new(m.peek(base + 3), m.peek(base + 4)),
            dx: Fixed8x8::new(m.peek(base + 5), m.peek(base + 6)),
            dy: Fixed8x8::new(m.peek(base + 7), m.peek(base + 8)),
        }
    })
}

/// Empty boards and an empty shrapnel pool, so the gate can open and retire
/// nobody: the page diff then has one possible author.
fn clear_the_field(m: &mut SemanticMachine) {
    for addr in 0x2000..0x4000u16 {
        m.poke(addr, 0);
    }
    for addr in PARA_BASE..PARA_BASE + PARA_SLOTS as u16 * 5 {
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
    // The two tables the passes index, checked rather than assumed: a zeroed
    // mask would make every case below vacuous in the same direction.
    assert_ne!(
        m.peek(0x4ff6 + 16),
        0,
        "xc_to_pixel[16] must survive the clear"
    );
}

/// The `domain_shell_screenfeed_tests` harness: run `$5EAC` until its `RTS`
/// lands on the sentinel at `$0300`.
fn run_update_shells(m: &mut SemanticMachine) {
    m.cpu.sp = 0xfd;
    m.poke(0x01fe, 0xff);
    m.poke(0x01ff, 0x02);
    m.cpu.pc = 0x5eac;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    let mut steps = 0u64;
    while m.cpu.pc != 0x0300 {
        m.step();
        steps += 1;
        assert!(steps < 2_000_000, "$5EAC stuck at ${:04X}", m.cpu.pc);
    }
}

/// One case: `setup` owns the page bytes and the velocity latch, `slots` the
/// `$42F5` records. The domain starts from the machine's own bytes, both sides
/// run one `$5EAC`, and the two pages plus the two record boards have to agree.
fn assert_one_frame_equivalence(
    name: &str,
    slots: [Shell; SHELL_SLOTS],
    steerable: u8,
    gun_angle: u8,
    setup: impl Fn(&mut SemanticMachine),
) {
    let mut m = SemanticMachine::new();
    clear_the_field(&mut m);
    seed_shells(&mut m, &slots);
    m.poke(IS_STEERABLE, steerable);
    m.poke(GUN_ANGLE, gun_angle);
    setup(&mut m);

    // The domain's starting point: the machine's page, copied before either side
    // moves anything.
    let bytes: Vec<u8> = (HIRES_PAGE_BASE..HIRES_PAGE_BASE + HIRES_PAGE_SIZE as u16)
        .map(|addr| m.peek(addr))
        .collect();
    let mut page = Screen::from_page(&bytes).expect("a page is a page");
    let mut shells = slots;
    let mut paras = [Para::default(); PARA_SLOTS];
    let mut bombs = [Bomb::default(); BOMB_SLOTS];
    let mut fliers = [Flier::default(); FLIER_SLOTS];
    let bitmaps = [[0u8; FLIER_SUB_IMAGE]; FLIER_SLOTS];

    run_update_shells(&mut m);
    update_shells_with_page(
        &mut shells,
        steerable,
        gun_angle,
        &mut ShellCollisionWorld {
            paras: &mut paras,
            bombs: &mut bombs,
            fliers: &mut fliers,
            flier_bitmaps: &bitmaps,
        },
        &mut page,
    );

    let mut diff: Vec<String> = Vec::new();
    for (offset, want) in page.page().iter().enumerate() {
        let addr = HIRES_PAGE_BASE + offset as u16;
        if m.peek(addr) != *want {
            diff.push(format!(
                "${addr:04X}: machine ${:02X}, domain ${want:02X}",
                m.peek(addr)
            ));
            if diff.len() == 6 {
                break;
            }
        }
    }
    assert!(
        diff.is_empty(),
        "{name}: whole-page diff with no exemptions — {}",
        diff.join("; ")
    );
    assert_eq!(read_shells(&m), shells, "{name}: the $42F5 records");
    // Empty boards mean the gate can retire nobody, so the only record changes in
    // play are the motion and the boundary retirement. The velocity latches are
    // not a pixel question: neither pass may rewrite them.
    for (slot, want) in slots.iter().enumerate() {
        assert_eq!(
            (shells[slot].dx, shells[slot].dy),
            (want.dx, want.dy),
            "{name}: slot {slot} had its stored vector rewritten by a page pass"
        );
    }
}

/// A survivor's frame is two page bytes: the entry pixel, toggled before the
/// step loop, and the exit pixel, toggled after the budget.
#[test]
fn a_rising_shell_matches_the_machine_on_a_dark_page() {
    let mut slots = [Shell::default(); SHELL_SLOTS];
    slots[0] = shell(1, (0x10, 0x00), (0x30, 0x00), (0x00, 0x00), (0x01, 0x00));
    assert_one_frame_equivalence("rising/dark", slots, 0, 4, |_| {});
}

/// The same frame on a page that is not dark, where the erase really erases and
/// the merge is a parity of what was there. The stripe also puts lit pixels in
/// the flight path, so the gate opens and retires nobody.
#[test]
fn a_rising_shell_matches_the_machine_over_a_lit_page() {
    let mut slots = [Shell::default(); SHELL_SLOTS];
    slots[0] = shell(1, (0x10, 0x00), (0x30, 0x00), (0x00, 0x00), (0x01, 0x00));
    assert_one_frame_equivalence("rising/lit", slots, 0, 4, |m| {
        // A checkerboard over the rows the shell flies through, so every byte in
        // the path is non-zero and no two rows are alike.
        for row in 0x20u16..0x34 {
            let line = sabotage_domain::hires_line(row as u8);
            for column in 0..40u16 {
                let value = if (row + column) % 2 == 0 { 0xaa } else { 0x55 };
                m.poke(line + column, value);
            }
        }
    });
}

/// The pixel a shell is standing on, already lit: the erase takes it away, and
/// the exit draw — same cell, because the vector moves it no whole pixel — puts
/// it back. The frame is silent on the page without the page being untouched.
#[test]
fn a_standing_shell_on_its_own_pixel_matches_the_machine() {
    let mut slots = [Shell::default(); SHELL_SLOTS];
    slots[0] = shell(1, (0x10, 0x00), (0x2c, 0x00), (0x00, 0x00), (0x00, 0x00));
    assert_one_frame_equivalence("standing/lit", slots, 0, 4, |m| {
        let addr = Screen::pixel_addr(0x2c, 0x10);
        m.poke(addr, sabotage_domain::x_pixel_mask(0x10));
    });
}

/// `$5FBB` writes the record and nothing else, so a shell retired by the `y`
/// boundary keeps the page change its entry erase made. This is the one case
/// where the two passes are not a pair.
#[test]
fn a_shell_retired_at_the_top_leaves_the_erased_pixel() {
    let mut slots = [Shell::default(); SHELL_SLOTS];
    slots[0] = shell(1, (0x10, 0x00), (0xbe, 0x00), (0x00, 0x00), (0x00, 0x00));
    slots[3] = shell(1, (0x40, 0x00), (0x40, 0x00), (0x00, 0x01), (0x00, 0x00));
    assert_one_frame_equivalence("retired+travelling", slots, 0, 4, |_| {});
}

/// The steered latch (`$60B8` fan, 8 steps) at the one angle that is exactly
/// vertical, plus an inactive slot next to a live one: an empty slot must not
/// touch a single byte.
#[test]
fn a_steered_shell_matches_the_machine_and_an_empty_slot_touches_nothing() {
    let mut slots = [Shell::default(); SHELL_SLOTS];
    slots[0] = shell(1, (0x10, 0x00), (0x40, 0x00), (0x00, 0x00), (0x01, 0x00));
    slots[1] = Shell::default();
    slots[7] = shell(1, (0x80, 0x00), (0x50, 0x00), (0x00, 0x00), (0x01, 0x00));
    // Angle 28 is straight up in the fan, so the shell rises 8 rows; the record's
    // own vector is deliberately different, to prove which latch was read.
    assert_one_frame_equivalence("steered/up", slots, 1, 28, |_| {});
}
