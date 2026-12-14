//! P77f: the shrapnel drawer's page side — `$5402`'s bitmap, `$5420`'s masked
//! merge, and the two legs `UpdateShrapnel` runs per frame (`$5310` erase via
//! the `old_*` mirrors, `$5370` draw of the live record) — pinned against the
//! machine itself.
//!
//! P77e found the frame-model residual as "the same frame's `$52EE` drawer
//! stacking erase under the gun's redraw" (`post == mid ^ old ^ erase`, 8
//! seeds × 48 bytes) but attributed it without owning it. This module owns the
//! **legs**: the frozen sprite region against ROM through the machine's own
//! `$5402` (all 49 set×fine pairs), the masked merge against the fused
//! `$5420` over a colour×parity×row sweep on a patterned page, and a crafted
//! 14-slot frame whose **whole page** the domain reproduces as
//! [`shrapnel_erase_pass`] + one [`shrapnel_draw_leg`] per slot.
//!
//! What stays out, and is P77g's: the legs are not yet wired **into**
//! [`update_shrapnel_with_tails`] — the draw leg runs between the collision
//! tails and the mirror sync in the machine's per-slot loop, and a burst the
//! tails write into a later slot is drawn by that slot in the same frame. No
//! claim here says the legs are frame-integrated; they are proven, not hung.
//!
//! Harness shape follows `domain_screen_drawleg_tests`: `$5420`/`$52EE` are
//! fused routine arms (`semantic_routines::dispatch`), so entering them runs
//! the whole routine plus its `rts` in one [`SemanticMachine::step`]; `$5402`
//! has **no** fused arm and is stepped one generated instruction at a time to
//! the same stub. The stub frame is `jsr`-shaped: `sp = $FD` with the return
//! address at `$01FE`/`$01FF` (`Cpu::pull` increments before reading).

use crate::domain_tick_frame_tests::boot_quiet_game;
use crate::SemanticMachine;
use sabotage_domain::rules::{
    SHRAPNEL_COLOR_MASKS, SHRAPNEL_IMAGE_OFFSETS, SHRAPNEL_SET_BASES, SHRAPNEL_SPRITE_REGION,
};
use sabotage_domain::{
    shrapnel_bitmap, shrapnel_draw_leg, shrapnel_erase_pass, Screen, Shrapnel, HIRES_PAGE_BASE,
    HIRES_PAGE_SIZE, SHRAPNEL_SLOTS,
};

/// `$5402`: bitmap copy, instruction-stepped (no fused arm).
const BITMAP_ENTRY: u16 = 0x5402;
/// `$5420`: the masked merge — a fused arm, one step per call.
const MERGE_ENTRY: u16 = 0x5420;
/// `$52EE`: the whole two-pass frame — also fused.
pub(crate) const FRAME_ENTRY: u16 = 0x52ee;
pub(crate) const RETURN_STUB: u16 = 0x0300;
const PULLED_RETURN: u16 = RETURN_STUB - 1;

/// The shrapnel **field tables**: one 14-entry contiguous table per field
/// (structure of arrays, stride 1 — same constants as `domain_shrapnel_update_tests`).
/// The `$52EE` legs index every one as `table + slot`.
/// Table base for each field (`shrp_xlo_x8` … `shrp_old_color`).
const T_XLO: u16 = 0x5850;
const T_XHI: u16 = 0x585e;
const T_XVEL: u16 = 0x586c;
const T_Y: u16 = 0x587a;
const T_YVEL: u16 = 0x5888;
const T_STATUS: u16 = 0x5896;
const T_COLOR: u16 = 0x58a4;
const T_OLD_XLO: u16 = 0x58b2;
const T_OLD_XHI: u16 = 0x58c0;
const T_OLD_Y: u16 = 0x58ce;
const T_OLD_STATUS: u16 = 0x58dc;
const T_OLD_COLOR: u16 = 0x58ea;
/// Half-open span covering every field table (all 14 slots).
pub(crate) const RECORD_SPAN: std::ops::Range<u16> = 0x5850..(0x58ea + 14);

/// `$42E4`: the RNG the frame advances per slot; `$42E8`: gun-exploding timer.
pub(crate) const RNG: u16 = 0x42e4;
pub(crate) const GUN_EXPLODING: u16 = 0x42e8;

pub(crate) fn step_until(m: &mut SemanticMachine, target: u16, cap: u32) -> u32 {
    let mut steps = 0u32;
    while m.cpu.pc != target {
        m.step();
        steps += 1;
        assert!(
            steps < cap,
            "never reached ${target:04X} within {cap} steps; pc is ${:04X}",
            m.cpu.pc
        );
    }
    steps
}

/// Stack a `jsr`-shaped return and park `pc` at `entry`.
pub(crate) fn arm_call(m: &mut SemanticMachine, entry: u16) {
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    m.cpu.sp = 0xfd;
    m.poke(0x01fe, PULLED_RETURN as u8);
    m.poke(0x01ff, (PULLED_RETURN >> 8) as u8);
    m.cpu.pc = entry;
}

pub(crate) fn page_bytes(m: &SemanticMachine) -> Vec<u8> {
    (0..HIRES_PAGE_SIZE)
        .map(|k| m.peek(HIRES_PAGE_BASE + k as u16))
        .collect()
}

pub(crate) fn dark_page(m: &mut SemanticMachine) {
    for addr in HIRES_PAGE_BASE..HIRES_PAGE_BASE + HIRES_PAGE_SIZE as u16 {
        m.poke(addr, 0);
    }
}

/// The frozen assets are the machine's, and the frozen **layout** is the
/// machine's derivation: every `(set, fine)` bitmap equals what `$5402`
/// copies from the `$5658` word plus the `$5651` offset — including its
/// descending copy, which the `10 × fine + 9` offsets turn into a forward
/// `zp[k] = image[k]` (see [`SHRAPNEL_IMAGE_OFFSETS`]).
#[test]
fn sprite_assets_match_the_machine() {
    let mut m = boot_quiet_game(0);
    for (i, &byte) in SHRAPNEL_COLOR_MASKS.iter().enumerate() {
        assert_eq!(m.peek(0x5646 + i as u16), byte, "mask table at ${i:02X}");
    }
    for (fine, &off) in SHRAPNEL_IMAGE_OFFSETS.iter().enumerate() {
        assert_eq!(m.peek(0x5651 + fine as u16), off, "offset table at {fine}");
        assert_eq!(usize::from(off), 10 * fine + 9, "offset law at {fine}");
    }
    for (set, &base) in SHRAPNEL_SET_BASES.iter().enumerate() {
        let lo = m.peek(0x5658 + 2 * set as u16);
        let hi = m.peek(0x5659 + 2 * set as u16);
        assert_eq!((hi as u16) << 8 | lo as u16, base, "addrs at {set}");
        assert_eq!(base, 0x5666 + 70 * set as u16, "base law at {set}");
    }
    for (i, row) in SHRAPNEL_SPRITE_REGION.iter().enumerate() {
        for (k, &byte) in row.iter().enumerate() {
            assert_eq!(
                m.peek(0x5666 + i as u16 * 10 + k as u16),
                byte,
                "region at image {i} byte {k}"
            );
        }
    }
    for set in 0..7u8 {
        for fine in 0..7u8 {
            m.poke(0x83, fine);
            m.poke(0x86, set);
            for zp in 0x76..0x80 {
                m.poke(zp, 0xa5); // canary: a short copy must show up
            }
            arm_call(&mut m, BITMAP_ENTRY);
            step_until(&mut m, RETURN_STUB, 4000);
            let expected = shrapnel_bitmap(set, fine);
            for k in 0..10 {
                assert_eq!(
                    m.peek(0x76 + k),
                    expected[k as usize],
                    "$5402 set {set} fine {fine} byte {k}"
                );
            }
        }
    }
}

/// A page that is neither dark nor blank: high bits, palette bits, zeros and
/// ones in a fixed mix, so masked-away bytes, `&$7f`-style accidents and the
/// `$5646` masks are all exercised on real neighbours.
pub(crate) fn pattern_byte(addr: u16) -> u8 {
    let mixed = (addr as usize).wrapping_mul(2654435761);
    (mixed >> 13) as u8
}

/// Every colour set × column parity × top row × corner image: one fused
/// `$5420` call equals [`Screen::shrapnel_pass`] byte for byte over the whole
/// page, and the leg's `touched` answer equals "the machine's page changed".
#[test]
fn draw_shrap_frag_leg_matches_the_machine() {
    let mut m = boot_quiet_game(0);
    let pattern: Vec<u8> = (0..HIRES_PAGE_SIZE)
        .map(|k| pattern_byte(HIRES_PAGE_BASE + k as u16))
        .collect();
    for set in 1..=6u8 {
        for (fine_index, fine) in [0u8, 6].into_iter().enumerate() {
            for color in [3u8, 4, 7, 8] {
                for parity in 0..2u8 {
                    for row in [0u8, 50, 186] {
                        let bits = shrapnel_bitmap(set, fine);
                        for k in 0..10u16 {
                            m.poke(0x76 + k, bits[k as usize]);
                        }
                        m.poke(0x8f, color);
                        m.cpu.x = row;
                        m.cpu.y = 10 + parity;
                        for (k, &byte) in pattern.iter().enumerate() {
                            m.poke(HIRES_PAGE_BASE + k as u16, byte);
                        }
                        arm_call(&mut m, MERGE_ENTRY);
                        let steps = step_until(&mut m, RETURN_STUB, 4000);
                        assert_eq!(steps, 1, "$5420 is a fused arm");
                        let mut page =
                            Screen::from_page(&pattern).expect("pattern is a whole page");
                        let touched = page.shrapnel_pass(row, 10 + parity, &bits, color);
                        let machine = page_bytes(&m);
                        assert_eq!(
                            machine.as_slice(),
                            page.page(),
                            "merge set {set} fine {fine} ({fine_index}) colour {color} parity {parity} row {row}"
                        );
                        assert_eq!(
                            touched,
                            machine.iter().zip(pattern.iter()).any(|(a, b)| a != b),
                            "touched attribution, same call"
                        );
                    }
                }
            }
        }
    }
}

/// One fixture record: live fields first, mirrors second (each lands in its
/// own field table). Everything the
/// frame's **page** output depends on; velocities exist so the machine's own
/// physics walks, and the fixture stays clear of the retired zones
/// (`y + 4 < 192`, columns inside 1..=39).
#[allow(clippy::too_many_arguments)]
pub(crate) fn rec(
    status: u8,
    color: u8,
    column: u8,
    fine: u8,
    y: u8,
    old_status: u8,
    old_color: u8,
    old_column: u8,
    old_fine: u8,
    old_y: u8,
) -> Shrapnel {
    Shrapnel {
        x_pixel_x8: fine * 8 + 3,
        x_column: column,
        x_velocity: 0x08,
        y,
        y_velocity: if status & 1 != 0 { 0x80 } else { 0x04 },
        status,
        color,
        old_x_pixel_x8: old_fine * 8 + 3,
        old_x_column: old_column,
        old_y,
        old_status,
        old_color,
    }
}

/// The fixture: live sets across every colour and both column parities, one
/// **dead** record whose `old_status` still holds a picture (P77e's erase
/// attribution), one erase/draw coincidence at the same place (net zero — the
/// frame's idempotent pair), and blank slots that must still run their legs.
pub(crate) fn fixture() -> [Shrapnel; SHRAPNEL_SLOTS] {
    let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
    slots[0] = rec(3, 3, 5, 2, 20, 4, 4, 7, 4, 24);
    slots[1] = rec(1, 4, 8, 0, 33, 1, 4, 8, 0, 33);
    slots[2] = rec(5, 7, 11, 3, 100, 0, 0, 0, 0, 0);
    slots[3] = rec(6, 8, 14, 6, 40, 5, 7, 15, 5, 44);
    slots[4] = rec(0, 0, 0, 0, 0, 5, 7, 17, 1, 120);
    slots[5] = rec(2, 4, 21, 5, 154, 0, 0, 0, 0, 0);
    slots
}

pub(crate) fn poke_record(m: &mut SemanticMachine, index: usize, s: &Shrapnel) {
    let slot = index as u16;
    let mut field = |base: u16, value: u8| m.poke(base + slot, value);
    field(T_XLO, s.x_pixel_x8);
    field(T_XHI, s.x_column);
    field(T_XVEL, s.x_velocity);
    field(T_Y, s.y);
    field(T_YVEL, s.y_velocity);
    field(T_STATUS, s.status);
    field(T_COLOR, s.color);
    field(T_OLD_XLO, s.old_x_pixel_x8);
    field(T_OLD_XHI, s.old_x_column);
    field(T_OLD_Y, s.old_y);
    field(T_OLD_STATUS, s.old_status);
    field(T_OLD_COLOR, s.old_color);
}

/// The frame's page, end to end: run the fused `$52EE` over a dark page and
/// the fixture, and reproduce the **whole page** in the domain with the two
/// proven legs — erase pass over the mirrors, then one draw leg per slot at
/// its frame-start position. The dark page is load-bearing for the *scope*:
/// `$5460`'s probe never lands, so no `$5491`/`$5552` tail, no score redraw —
/// the page is the drawer and nothing else. Motion, mirrors and retirement
/// may move the records however they like; P70b's update tests already own
/// them, and the draw legs read the frame-start records, exactly as
/// `$5362`/`$5364`/`$536c` do before `$5395`.
#[test]
fn update_shrapnel_frame_page_matches_erase_plus_draw() {
    let mut m = boot_quiet_game(0);
    dark_page(&mut m);
    for addr in RECORD_SPAN {
        m.poke(addr, 0);
    }
    let slots = fixture();
    for (index, slot) in slots.iter().enumerate() {
        poke_record(&mut m, index, slot);
    }
    m.poke(RNG, 0x34);
    m.poke(RNG + 1, 0x12);
    m.poke(GUN_EXPLODING, 0);
    let before = page_bytes(&m);

    arm_call(&mut m, FRAME_ENTRY);
    step_until(&mut m, RETURN_STUB, 8000);

    let machine = page_bytes(&m);
    assert_ne!(machine, before, "the fixture frame must paint something");

    let mut page = Screen::from_page(&before).expect("dark page is a whole page");
    let touched = shrapnel_erase_pass(&mut page, &slots);
    for slot in &slots {
        shrapnel_draw_leg(&mut page, slot);
    }
    assert_eq!(page.page(), &machine[..], "frame page, whole 8K");
    // Per-slot erase attribution, pinned by the byte equality above. Three
    // mirrors paint. Slot 1's mirror is NOT blank (set 1, image $80/$88) yet
    // paints nothing: at even column 8 the $5646 masks are $55/$2A and mask
    // every image byte away — the fully-masked case the leg documents, with
    // the machine agreeing through the whole-page equality. Its live draw is
    // the same masked-away no-op, so slot 1 is also the frame's honest
    // erase/draw coincidence, net zero from never touching the page.
    assert_eq!(
        touched,
        [
            true, false, false, true, true, false, false, false, false, false, false, false, false,
            false
        ],
        "erase legs: slots 0/3/4 paint; slot 1's image is fully masked away at even col 8"
    );
}
