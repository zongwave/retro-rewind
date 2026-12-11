//! D4 differential: the `$52EE` shrapnel motion slice against
//! `update_shrapnel`.
//!
//! The slice covers the fourteen fragment records (`$5850`, seven field
//! arrays of 14 bytes plus the five `old_*` mirrors): the per-slot RNG step
//! with the live carry chain (slot 0 enters with C=1, the rest with C=0),
//! the unconditional mirror sync, the `$38` x wrap with the column
//! carry/borrow, the column retirement (`0` / `>= $26`), the random fizzle
//! (`rng_lo & $1F == 0`), the `+2` gravity with the sign-preserving `>> 3`
//! row step, and the retirement boundaries (`y >= $BE`, and the ground line
//! `y >= $96` for `status >= 3` while the gun timer is zero).
//!
//! Machine facts the cases pin down: pass 1 XOR-erases the old frame from
//! the mirrors (rendering, outside the model); the screen probe and the
//! para/flier hit tests (`$5460`/`$5491`/`$5552`) read the sprite buffer,
//! HIRES and sprite masks and never write the fragment record, so the diff
//! isolates the motion — the fixtures run on the zeroed boot RAM with the
//! para/flier records cleared, and the collision rules belong to the
//! collision slices (the way the shell parity tests did). A retired
//! fragment only clears `status`; position, velocities, color and mirrors
//! keep their values.

use crate::SemanticMachine;
use sabotage_domain::{update_shrapnel, Shrapnel, SHRAPNEL_RNG_STEP, SHRAPNEL_SLOTS};

const SENTINEL: u16 = 0x02ff;
const SHR_XPIX8: u16 = 0x5850;
const SHR_XCOL: u16 = 0x585e;
const SHR_XVEL: u16 = 0x586c;
const SHR_Y: u16 = 0x587a;
const SHR_YVEL: u16 = 0x5888;
const SHR_STATUS: u16 = 0x5896;
const SHR_COLOR: u16 = 0x58a4;
const SHR_OLD_XPIX8: u16 = 0x58b2;
const SHR_OLD_XCOL: u16 = 0x58c0;
const SHR_OLD_Y: u16 = 0x58ce;
const SHR_OLD_STATUS: u16 = 0x58dc;
const SHR_OLD_COLOR: u16 = 0x58ea;
const SHR_FOOTPRINT: u16 = 14 * 12;
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
const GUN_TIMER: u16 = 0x42e8;
const PARA_BASE: u16 = 0x436d;
const PARA_RECORDS: u16 = 8 * 5;
const FLIER_BASE: u16 = 0x4345;
const FLIER_RECORDS: u16 = 4 * 10;

fn run_update(m: &mut SemanticMachine) {
    m.cpu.sp = 0xfd;
    m.bus.ram[0x01fe] = (SENTINEL & 0xff) as u8;
    m.bus.ram[0x01ff] = (SENTINEL >> 8) as u8;
    m.cpu.pc = 0x52ee;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    let mut steps = 0u64;
    while m.cpu.pc != SENTINEL + 1 {
        m.step();
        steps += 1;
        assert!(steps < 4_000_000, "routine stuck at ${:04X}", m.cpu.pc);
    }
}

/// Seeds the machine, runs the routine, then applies the pure function to
/// `expected` and compares the full record board plus the RNG.
fn diff_case(
    name: &str,
    slots: &[Shrapnel; SHRAPNEL_SLOTS],
    rng: u16,
    gun_timer: u8,
) -> [Shrapnel; SHRAPNEL_SLOTS] {
    let mut expected = *slots;
    let mut expected_rng = rng;
    update_shrapnel(&mut expected, &mut expected_rng, gun_timer);

    let mut m = SemanticMachine::new();
    seed_machine(&mut m, slots, rng, gun_timer);
    run_update(&mut m);

    assert_eq!(read_slots(&m), expected, "{name}: shrapnel arrays");
    assert_eq!(read_rng(&m), expected_rng, "{name}: rng");
    assert_eq!(
        m.peek(GUN_TIMER),
        gun_timer,
        "{name}: gun timer is read-only"
    );
    expected
}

fn seed_machine(
    m: &mut SemanticMachine,
    slots: &[Shrapnel; SHRAPNEL_SLOTS],
    rng: u16,
    gun_timer: u8,
) {
    for addr in SHR_XPIX8..SHR_XPIX8 + SHR_FOOTPRINT {
        m.poke(addr, 0);
    }
    for (slot, s) in slots.iter().enumerate() {
        let i = slot as u16;
        m.poke(SHR_XPIX8 + i, s.x_pixel_x8);
        m.poke(SHR_XCOL + i, s.x_column);
        m.poke(SHR_XVEL + i, s.x_velocity);
        m.poke(SHR_Y + i, s.y);
        m.poke(SHR_YVEL + i, s.y_velocity);
        m.poke(SHR_STATUS + i, s.status);
        m.poke(SHR_COLOR + i, s.color);
        m.poke(SHR_OLD_XPIX8 + i, s.old_x_pixel_x8);
        m.poke(SHR_OLD_XCOL + i, s.old_x_column);
        m.poke(SHR_OLD_Y + i, s.old_y);
        m.poke(SHR_OLD_STATUS + i, s.old_status);
        m.poke(SHR_OLD_COLOR + i, s.old_color);
    }
    m.poke(RNG_LO, rng as u8);
    m.poke(RNG_HI, (rng >> 8) as u8);
    m.poke(GUN_TIMER, gun_timer);
    // The para/flier hit tests only fire on a screen-probe hit, and even
    // then they write those records; clearing them keeps the collision path
    // provably side-effect-free for the motion diff.
    for addr in PARA_BASE..PARA_BASE + PARA_RECORDS {
        m.poke(addr, 0);
    }
    for addr in FLIER_BASE..FLIER_BASE + FLIER_RECORDS {
        m.poke(addr, 0);
    }
}

fn read_slots(m: &SemanticMachine) -> [Shrapnel; SHRAPNEL_SLOTS] {
    std::array::from_fn(|slot| {
        let i = slot as u16;
        Shrapnel {
            x_pixel_x8: m.peek(SHR_XPIX8 + i),
            x_column: m.peek(SHR_XCOL + i),
            x_velocity: m.peek(SHR_XVEL + i),
            y: m.peek(SHR_Y + i),
            y_velocity: m.peek(SHR_YVEL + i),
            status: m.peek(SHR_STATUS + i),
            color: m.peek(SHR_COLOR + i),
            old_x_pixel_x8: m.peek(SHR_OLD_XPIX8 + i),
            old_x_column: m.peek(SHR_OLD_XCOL + i),
            old_y: m.peek(SHR_OLD_Y + i),
            old_status: m.peek(SHR_OLD_STATUS + i),
            old_color: m.peek(SHR_OLD_COLOR + i),
        }
    })
}

fn read_rng(m: &SemanticMachine) -> u16 {
    (m.peek(RNG_HI) as u16) << 8 | m.peek(RNG_LO) as u16
}

fn slots_with(index: usize, slot: Shrapnel) -> [Shrapnel; SHRAPNEL_SLOTS] {
    let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
    slots[index] = slot;
    slots
}

fn frag(status: u8, xpix: u8, xcol: u8, xvel: u8, y: u8, yvel: u8) -> Shrapnel {
    Shrapnel {
        x_pixel_x8: xpix,
        x_column: xcol,
        x_velocity: xvel,
        y,
        y_velocity: yvel,
        status,
        color: 0x07,
        ..Shrapnel::default()
    }
}

/// A distinct pattern in every field: any field the routine misses keeps the
/// pattern instead of the computed value.
fn patterned() -> Shrapnel {
    Shrapnel {
        x_pixel_x8: 0xa5,
        x_column: 0x5a,
        x_velocity: 0xa5,
        y: 0x3c,
        y_velocity: 0xc3,
        status: 0x02,
        color: 0x08,
        old_x_pixel_x8: 0x11,
        old_x_column: 0x22,
        old_y: 0x33,
        old_status: 0x01,
        old_color: 0x9e,
    }
}

#[test]
fn the_all_inactive_frame_only_steps_the_rng_chain() {
    // Byte-wise replay of the live carry chain, independent of the u16
    // wrapping the domain uses: slot 0 enters with C=1, the rest with C=0.
    let mut lo = 0x34u8;
    let mut hi = 0x12u8;
    for index in 0..SHRAPNEL_SLOTS {
        let entry = if index == 0 { 1 } else { 0 };
        let wide = lo as u16 + 0xcb + entry;
        lo = wide as u8;
        hi = hi.wrapping_add(0x39).wrapping_add((wide >> 8) as u8);
    }
    let expected_rng = ((hi as u16) << 8) | lo as u16;

    // The patterned slot at status 0 carries a full field pattern — the
    // inactive path syncs the mirrors and leaves every byte of it put.
    let mut dormant = patterned();
    dormant.status = 0;
    let slots = slots_with(0, dormant);
    let rng = 0x1234u16;
    let result = diff_case("inactive-patterned", &slots, rng, 0);
    assert_eq!(result[0].status, 0);
    assert_eq!(result[0].x_pixel_x8, 0xa5);
    assert_eq!(result[0].x_velocity, 0xa5);
    assert_eq!(result[0].old_x_pixel_x8, 0xa5);
    assert_eq!(result[0].old_status, 0);
    assert_eq!(result[0].old_color, 0x08);

    // And the chain itself, from the same seed the replay pins down.
    let mut chain_slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
    let mut chain_rng = rng;
    update_shrapnel(&mut chain_slots, &mut chain_rng, 0);
    assert_eq!(chain_rng, expected_rng);
}

#[test]
fn one_active_fragment_mirrors_and_moves() {
    // rng lo $00: slot 0 steps to $CC (no fizzle), the fragment moves.
    let slots = slots_with(0, frag(0x03, 0x10, 0x10, 0x05, 0x40, 0x08));
    diff_case("one-active", &slots, 0x0000, 0);
}

#[test]
fn x_wrap_low_borrows_the_column() {
    let slots = slots_with(0, frag(0x03, 0x00, 0x02, 0xfe, 0x40, 0x08));
    diff_case("x-wrap-low", &slots, 0x0000, 0);
}

#[test]
fn x_wrap_high_carries_the_column() {
    let slots = slots_with(0, frag(0x03, 0x30, 0x01, 0x10, 0x40, 0x08));
    diff_case("x-wrap-high", &slots, 0x0000, 0);
}

#[test]
fn the_column_zero_edge_disables() {
    let slots = slots_with(0, frag(0x03, 0x30, 0x01, 0x60, 0x40, 0x08));
    let result = diff_case("disable-xhi-low", &slots, 0x0000, 0);
    assert_eq!(result[0].status, 0);
    assert_eq!(result[0].x_column, 0x00);
    // The retirement precedes the gravity: y_velocity never stepped.
    assert_eq!(result[0].y_velocity, 0x08);
}

#[test]
fn the_column_high_edge_disables() {
    let slots = slots_with(0, frag(0x03, 0x30, 0x25, 0x10, 0x40, 0x08));
    let result = diff_case("disable-xhi-high", &slots, 0x0000, 0);
    assert_eq!(result[0].status, 0);
    assert_eq!(result[0].x_column, 0x26);
}

#[test]
fn the_fizzle_seed_kills_slot_zero_after_the_x_motion() {
    // lo $14: $14 + $CC = $E0, and $E0 & $1F == 0 — the first fizzle. The
    // machine checks it after the x integration and before the gravity.
    let slots = slots_with(0, frag(0x01, 0x10, 0x10, 0x05, 0x50, 0x00));
    let result = diff_case("fizzle-slot0", &slots, 0x0014, 0);
    assert_eq!(result[0].status, 0);
    assert_eq!(result[0].x_pixel_x8, 0x15);
    assert_eq!(result[0].y, 0x50);
    assert_eq!(result[0].y_velocity, 0x00);
}

#[test]
fn the_ground_line_needs_a_heavy_fragment_and_an_intact_gun() {
    // yvel $10 shifts 2 rows: y $94 -> $96, the ground line.
    let heavy = slots_with(0, frag(0x03, 0x10, 0x10, 0x01, 0x94, 0x10));
    let result = diff_case("ground-line-intact", &heavy, 0x0000, 0);
    assert_eq!(result[0].y, 0x96);
    assert_eq!(result[0].status, 0);

    let result = diff_case("ground-line-gun-exploding", &heavy, 0x0000, 1);
    assert_eq!(result[0].y, 0x96);
    assert_eq!(result[0].status, 0x03);

    let light = slots_with(0, frag(0x02, 0x10, 0x10, 0x01, 0x94, 0x10));
    let result = diff_case("ground-line-light", &light, 0x0000, 0);
    assert_eq!(result[0].y, 0x96);
    assert_eq!(result[0].status, 0x02);
}

#[test]
fn the_bottom_edge_disables_any_status() {
    let slots = slots_with(0, frag(0x01, 0x10, 0x10, 0x01, 0xbd, 0x10));
    let result = diff_case("bottom-edge", &slots, 0x0000, 0);
    assert_eq!(result[0].y, 0xbf);
    assert_eq!(result[0].status, 0);
}

#[test]
fn a_retired_fragment_keeps_everything_but_status() {
    let mut seed = frag(0x03, 0x30, 0x01, 0x60, 0x40, 0x08);
    seed.color = 0x05;
    seed.old_x_pixel_x8 = 0x77;
    seed.old_color = 0x66;
    let slots = slots_with(0, seed);
    let result = diff_case("retired-keeps-record", &slots, 0x0000, 0);
    let slot = &result[0];
    assert_eq!(slot.status, 0);
    assert_eq!(slot.x_pixel_x8, 0xc8);
    assert_eq!(slot.x_column, 0x00);
    assert_eq!(slot.x_velocity, 0x60);
    assert_eq!(slot.y, 0x40);
    assert_eq!(slot.y_velocity, 0x08);
    assert_eq!(slot.color, 0x05);
    assert_eq!(slot.old_x_pixel_x8, 0x30);
    assert_eq!(slot.old_color, 0x05);
}

#[test]
fn the_rng_step_constant_matches_the_machine() {
    // The per-slot increment the fixtures exercise: lo += $CB (+1 for the
    // slot-0 entry carry), hi += $39 + carry.
    assert_eq!(SHRAPNEL_RNG_STEP, 0x39cb);
}

#[test]
fn a_multi_slot_frame_mixes_motion_and_retirement() {
    let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
    slots[0] = frag(0x01, 0x02, 0x05, 0x36, 0x20, 0x04);
    slots[1] = frag(0x03, 0x30, 0x10, 0x10, 0x90, 0x00);
    slots[5] = frag(0x06, 0x00, 0x25, 0xff, 0x10, 0xfc);
    slots[13] = frag(0x02, 0x18, 0x0a, 0x07, 0xbc, 0x02);
    diff_case("multi-slot", &slots, 0x7a3c, 0);
}

#[test]
fn random_frames_stay_in_lockstep() {
    // Deterministic pseudo-random seeds (an LCG in the fixture, not the
    // machine's) across all three observable axes.
    let mut state = 0x1234u32;
    let next_u8 = move |state: &mut u32| {
        *state = state.wrapping_mul(1103515245).wrapping_add(12345);
        (*state >> 16) as u8
    };
    for round in 0..6 {
        let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
        for slot in slots.iter_mut() {
            if next_u8(&mut state) % 3 != 0 {
                continue;
            }
            *slot = Shrapnel {
                x_pixel_x8: next_u8(&mut state) % 0x38,
                x_column: next_u8(&mut state) % 0x26,
                x_velocity: next_u8(&mut state),
                y: next_u8(&mut state) % 0xc0,
                y_velocity: next_u8(&mut state),
                status: 1 + next_u8(&mut state) % 6,
                color: next_u8(&mut state) % 9,
                ..Shrapnel::default()
            };
        }
        let rng = (next_u8(&mut state) as u16) << 8 | next_u8(&mut state) as u16;
        let gun = next_u8(&mut state) % 2;
        diff_case(&format!("random-{round}"), &slots, rng, gun);
    }
}
