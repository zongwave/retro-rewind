//! P77q: the addressing law behind the flier sprite window, pinned at the ROM's
//! own read sites, plus the domain a ride actually reaches.
//!
//! Why this exists. [PageFrame](sabotage_domain::PageFrame) takes its flier windows
//! and leg art ([FlierLegArt](sabotage_domain::FlierLegArt)) as inputs the
//! **caller** resolves: [flier_leg_ptr](crate::flier_windows::flier_leg_ptr) builds
//! the pointer out of two RAM tables, so the frame still needs a board under it. For the domain to run
//! without one it has to own those tables and that arithmetic, and the first step
//! is to prove the law is what the listing says and to bound what a ride can ask
//! for. Nothing here moves the law; it measures it.
//!
//! The law, spelled the same way at three sites — `update_fliers` `$629A`/`$62BB`
//! with `$62C8`/`$62DB`, the shrapnel twin at `$55B4..$55CF`, and
//! `test_flier_shot` `$68C2..$68D8`:
//!
//! ```text
//! lo = flier_addrs[$641F + status]      ; Y = status, NOT 2 * status
//! hi = flier_addrs[$6420 + status]      ; an overlapping pair
//! lo += flier_bmp_off[$6418 + slot];  hi += carry        (CLC before the ADC)
//! ```
//!
//! The overlap is the ROM's, not a helper bug: statuses 0 and 2 both read
//! `$642A`, while an **odd** status yields the byte-shifted pair (`$2A64`,
//! `$4264`, `$5A65`, `$7266`) which is not art at all. So the reachable status set
//! is load-bearing, and [rides_only_reach_even_flier_statuses_inside_the_slot_table]
//! measures it: eight deep rides produce exactly 21 pose pairs, {0, 2, 4} x 0..=6, the
//! same 21 on every seed. Statuses 6 and 8 - the third and fourth blocks - are never
//! asked for, and statuses 0 and 2 share a block because the address table repeats
//! its first four bytes. So the art a domain-owned copy has to carry is
//! $642A..$6691: two blocks plus the overhang the 95-byte read takes, 615 bytes.

use crate::domain_tick_frame_tests::boot_quiet_game;
use crate::flier_windows::{FLIER_ADDRS, FLIER_BMP_OFF};
use sabotage_domain::{FLIER_BMP_WINDOW, FLIER_SLOTS, FLIER_SUB_IMAGE};
use std::collections::BTreeSet;

/// The art block the first status pair points at.
const ART_BASE: u16 = 0x642a;
/// Bytes per art block: seven sub-images of [`FLIER_SUB_IMAGE`].
const ART_STRIDE: u16 = (FLIER_SUB_IMAGE * 7) as u16;
/// The live helicopter counter, which the address table's tail runs into: at
/// `status == 9` the pointer's **high byte is the counter**.
const HELI_COUNTER: u16 = 0x6429;
/// Sub-image slots: `$6418` has one offset per 40 pixels of screen width.
const SLOT_LAST: u8 = 6;

const SEEDS: [u32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
/// Frames per seed; 900 clears both deep lives.
const DEEP_FRAMES: u32 = 900;

/// `$6418`: the per-slot sub-image offset, one entry per 40 pixels.
const BMP_OFF_BYTES: [u8; 7] = [0x00, 0x28, 0x50, 0x78, 0xA0, 0xC8, 0xF0];
/// `$641F..$6428`: the low byte of each status's art address, read as an
/// overlapping pair with the byte after it.
const ADDRS_BYTES: [u8; 10] = [0x2A, 0x64, 0x2A, 0x64, 0x42, 0x65, 0x5A, 0x66, 0x72, 0x67];

/// The pointer the ROM's own instruction sequence builds, written out byte by
/// byte so the test does not borrow the helper's arithmetic: `CLC` /
/// `ADC tbl` / `BCC` / `INC hi`.
fn rom_pointer(read: &mut dyn FnMut(u16) -> u8, status: u8, slot: u8) -> u16 {
    let index = u16::from(status);
    let lo = read(FLIER_ADDRS + index);
    let hi = read(FLIER_ADDRS + 1 + index);
    let (sum, carried) = read(FLIER_BMP_OFF + u16::from(slot)).overflowing_add(lo);
    let hi = hi.wrapping_add(u8::from(carried));
    u16::from(sum) | (u16::from(hi) << 8)
}

/// The two tables, read off a live board rather than off a listing, and the
/// overlap that makes `status == 9` a special case.
#[test]
fn the_two_tables_the_pointer_reads_are_as_listed() {
    let mut m = boot_quiet_game(0);
    for (index, want) in BMP_OFF_BYTES.iter().enumerate() {
        assert_eq!(
            m.peek(FLIER_BMP_OFF + index as u16),
            *want,
            "$6418 slot {index}"
        );
    }
    for (index, want) in ADDRS_BYTES.iter().enumerate() {
        assert_eq!(
            m.peek(FLIER_ADDRS + index as u16),
            *want,
            "$641F index {index}"
        );
    }
    assert_eq!(
        m.peek(FLIER_BMP_OFF + BMP_OFF_BYTES.len() as u16),
        ADDRS_BYTES[0],
        "$641F must start where the offset table ends: one table, no padding"
    );
    // The status-9 pointer's high byte is byte 10 of the pair run, which is $6429
    // - the helicopter counter. Proof it is live, not table padding.
    let before = {
        let mut read = |addr| m.peek(addr);
        rom_pointer(&mut read, 9, 0)
    };
    m.poke(HELI_COUNTER, 0x11);
    let after = {
        let mut read = |addr| m.peek(addr);
        rom_pointer(&mut read, 9, 0)
    };
    assert_eq!(
        before >> 8,
        0,
        "status 9 should read the counter as its high"
    );
    assert_eq!(
        after >> 8,
        0x11,
        "the counter byte did not reach the pointer"
    );
}

/// The helper's 16-bit arithmetic and the ROM's `CLC/ADC/BCC/INC` sequence agree
/// everywhere, including the byte-shifted odd statuses and the carry that walks
/// the high byte.
#[test]
fn the_pointer_is_the_roms_overlapping_pair_plus_the_slot_offset() {
    let m = boot_quiet_game(0);
    for status in 0u8..10 {
        let base = {
            let mut read = |addr| m.peek(addr);
            rom_pointer(&mut read, status, 0)
        };
        for slot in 0..=SLOT_LAST {
            let mut read = |addr| m.peek(addr);
            let helper = crate::flier_windows::flier_leg_ptr(&mut read, status, slot);
            let rom = rom_pointer(&mut read, status, slot);
            assert_eq!(helper, rom, "status {status} slot {slot}");
            assert_eq!(
                helper,
                base.wrapping_add(u16::from(BMP_OFF_BYTES[usize::from(slot)])),
                "status {status} slot {slot}: not base plus the table offset"
            );
        }
    }
    // The even statuses are the art; the odd ones are the same bytes shifted by
    // one, which is why the domain cannot treat the table as pairs.
    let base = |status: u8| {
        let mut read = |addr| m.peek(addr);
        rom_pointer(&mut read, status, 0)
    };
    assert_eq!(base(0), ART_BASE);
    assert_eq!(base(2), ART_BASE, "one block serves the pair 0 and 2");
    assert_eq!(base(4), ART_BASE + ART_STRIDE);
    assert_eq!(base(6), ART_BASE + 2 * ART_STRIDE);
    assert_eq!(base(8), ART_BASE + 3 * ART_STRIDE);
    assert_eq!(base(1), 0x2a64);
    assert_eq!(base(3), 0x4264);
    assert_eq!(base(5), 0x5a65);
    assert_eq!(base(7), 0x7266);
}

/// One ride, every frame, collecting what a flier record ever holds where the
/// pointer law reads it: `(status, x_slot)` on the draw side and
/// `(old_status, old_x_slot)` on the erase side.
fn ride_pose_domain(seed: u32, frames: u32) -> BTreeSet<(u8, u8)> {
    let mut m = boot_quiet_game(seed);
    let mut seen = BTreeSet::new();
    for _ in 0..frames {
        let snap = m.domain_snapshot();
        for record in &snap.fliers[..FLIER_SLOTS] {
            seen.insert((record.status, record.x_pixel));
            seen.insert((record.old_status, record.old_x_pixel));
        }
        if m.run_frame(400_000) != crate::MAIN {
            break;
        }
    }
    seen
}

/// Print probe: the pose domain, seed by seed and merged.
#[test]
#[ignore = "print probe: which (status, slot) pairs a ride can ask the pointer for"]
fn observe_flier_pose_domain() {
    let mut all = BTreeSet::new();
    for seed in SEEDS {
        let seen = ride_pose_domain(seed, DEEP_FRAMES);
        all.extend(seen.iter().copied());
        let statuses: BTreeSet<u8> = seen.iter().map(|(status, _)| *status).collect();
        let slots: BTreeSet<u8> = seen.iter().map(|(_, slot)| *slot).collect();
        println!(
            "seed {seed}: {} pairs, statuses {statuses:?}, slots {slots:?}",
            seen.len()
        );
    }
    println!("merged: {all:?}");
}

/// The bound the domain copy has to cover. Every pair a deep ride produces sits
/// on an **even** status and a slot inside the offset table, so the odd
/// byte-shifted pointers above are real ROM behaviour that no ride asks for.
#[test]
fn rides_only_reach_even_flier_statuses_inside_the_slot_table() {
    let mut all = BTreeSet::new();
    for seed in SEEDS {
        all.extend(ride_pose_domain(seed, DEEP_FRAMES));
    }
    println!("merged pose domain ({} pairs): {all:?}", all.len());
    assert!(all.len() > 8, "the rides barely flew anything: {all:?}");
    for (status, slot) in all {
        assert_eq!(status % 2, 0, "an odd status reached the pointer law");
        assert!(status <= 8, "status {status} reads past the address table");
        assert!(slot <= SLOT_LAST, "slot {slot} reads past the offset table");
    }
}

/// How far the two widths reach, and what a domain-owned copy therefore needs.
///
/// The narrow read is exactly one sub-image, so it always ends at or before its
/// block edge; the wide one is 95 bytes and overruns its own slot at slots 5 and
/// 6, walking into the **next** block. Inside the domain rides actually reach -
/// `{0, 2, 4}` x `0..=6`, i.e. only the two blocks at `$642A` (statuses 0 and 2
/// share it) and `$6542` - both widths stay in one contiguous run, so
/// a domain-owned copy needs no bytes from outside the art at all.
#[test]
fn the_two_widths_stay_inside_the_blocks_rides_reach() {
    let m = boot_quiet_game(0);
    let pointer = |status: u8, slot: u8| {
        let mut read = |addr| m.peek(addr);
        rom_pointer(&mut read, status, slot)
    };
    let union_start = ART_BASE;
    let union_end = pointer(4, SLOT_LAST) + FLIER_BMP_WINDOW as u16;
    for status in [0u8, 2, 4] {
        // The block is the pointer at slot 0, not a status formula: the table
        // repeats its first four bytes, so statuses 0 and 2 share one block.
        let block = pointer(status, 0);
        for slot in 0..=SLOT_LAST {
            let base = pointer(status, slot);
            let narrow_end = base + FLIER_SUB_IMAGE as u16;
            let wide_end = base + FLIER_BMP_WINDOW as u16;
            println!(
                "status {status} slot {slot}: ptr {base:04X} block {block:04X} narrow {base:04X}..{narrow_end:04X} wide {base:04X}..{wide_end:04X}"
            );
            assert!(
                narrow_end - block < ART_STRIDE || narrow_end == block + ART_STRIDE,
                "status {status} slot {slot}: the 40-byte read left its block"
            );
            if slot == SLOT_LAST {
                assert_eq!(
                    narrow_end,
                    block + ART_STRIDE,
                    "the last slot fills the block"
                );
            }
            let spills = wide_end - block > ART_STRIDE;
            assert_eq!(
                spills,
                slot >= 5,
                "status {status} slot {slot}: wide overrun moved"
            );
            assert!(base >= union_start, "a window started before the run");
            assert!(
                wide_end <= union_end,
                "status {status} slot {slot}: the wide read ran past the run"
            );
        }
    }
    assert_eq!(union_start, 0x642a);
    assert_eq!(union_end, 0x6691, "the run a domain copy has to carry");
    assert_eq!(
        usize::from(union_end - union_start),
        615,
        "two blocks plus the overhang the wide read needs"
    );
}
