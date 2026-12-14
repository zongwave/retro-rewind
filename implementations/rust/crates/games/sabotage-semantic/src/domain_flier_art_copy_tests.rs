//! P77r: the domain's copy of the flier art (and of the two tables that point
//! at it) equals what a live board holds and reads - byte for byte, over the
//! whole carried run - and a deep ride never writes into either table.
//!
//! This is the load-bearing witness for [`FLIER_ART`]: the static was cut out
//! of the boot-seed data with a "missing byte means zero" rule (the seed table
//! is sparse), and the board alone decides whether that rule is the machine's
//! rule. If a single byte of the run drifts, or any ride dirties `$6418..$6428`,
//! the domain copy stops being board-free and this file goes red.

use crate::data::DATA;
use crate::domain_tick_frame_tests::boot_quiet_game;
use crate::flier_windows::{flier_leg_ptr, flier_sprite_window};
use sabotage_domain::{
    flier_sprite_ptr, flier_sprite_window as domain_window, FLIER_ADDRS_TABLE, FLIER_ART,
    FLIER_ART_BASE, FLIER_ART_BYTES, FLIER_BMP_OFF_TABLE, FLIER_BMP_WINDOW, FLIER_SUB_IMAGE,
};

/// Inclusive-exclusive bounds of the carried run, matching the P77q pin.
const RUN: (u16, u16) = (0x642A, 0x6691);
const SEEDS: [u32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
/// Frames per seed for the table-drift witness; the P77q pose rides used 900.
const DRIFT_FRAMES: u32 = 300;

/// Rebuild a RAM byte from the sparse boot-seed triples: the seed omits zero
/// bytes, so a byte the seed does not carry reads as zero. That this is the
/// board's own behaviour is what the first test below decides.
fn seeded_byte(mem: &std::collections::BTreeMap<u16, u8>, addr: u16) -> u8 {
    mem.get(&addr).copied().unwrap_or(0)
}

fn seed_memory() -> std::collections::BTreeMap<u16, u8> {
    DATA.chunks(3)
        .map(|t| (u16::from(t[0]) | (u16::from(t[1]) << 8), t[2]))
        .collect()
}

/// The whole carried run, live board vs domain copy vs seed reconstruction -
/// three-way byte equality - plus the two tables at boot.
#[test]
fn the_art_copy_equals_the_board_and_the_seed_data() {
    let m = boot_quiet_game(0);
    let mem = seed_memory();
    let mut implied_zero = 0usize;
    for addr in RUN.0..RUN.1 {
        let index = usize::from(addr - RUN.0);
        assert_eq!(
            m.peek(addr),
            FLIER_ART[index],
            "byte ${addr:04X} differs between board and domain copy"
        );
        let seed = seeded_byte(&mem, addr);
        if !mem.contains_key(&addr) {
            implied_zero += 1;
        }
        assert_eq!(
            m.peek(addr),
            seed,
            "the missing-means-zero rule is wrong at ${addr:04X}"
        );
    }
    assert_eq!(
        implied_zero, 231,
        "the sparse-seed omission of the run changed shape"
    );
    assert_eq!(RUN.1 - RUN.0, FLIER_ART_BYTES as u16);
    for (index, want) in FLIER_BMP_OFF_TABLE.iter().enumerate() {
        assert_eq!(m.peek(0x6418 + index as u16), *want, "offset table");
    }
    for (index, want) in FLIER_ADDRS_TABLE.iter().enumerate() {
        assert_eq!(m.peek(0x641F + index as u16), *want, "address table");
    }
}

/// The copy is only safe as a ROM replica while nothing writes the tables at
/// runtime. `$6429` - the live helicopter counter the address table's tail runs
/// into - is deliberately excluded; everything from `$6418` to `$6428` must sit
/// still for eight deep rides, read at every frame boundary.
#[test]
fn the_two_tables_never_move_under_a_deep_ride() {
    for seed in SEEDS {
        let mut m = boot_quiet_game(seed);
        for frame in 0..DRIFT_FRAMES {
            for (index, want) in FLIER_BMP_OFF_TABLE.iter().enumerate() {
                assert_eq!(
                    m.peek(0x6418 + index as u16),
                    *want,
                    "seed {seed} frame {frame} dirtied the offset table"
                );
            }
            for (index, want) in FLIER_ADDRS_TABLE.iter().enumerate() {
                assert_eq!(
                    m.peek(0x641F + index as u16),
                    *want,
                    "seed {seed} frame {frame} dirtied the address table"
                );
            }
            if m.run_frame(400_000) != crate::MAIN {
                break;
            }
        }
    }
}

/// Pointer equality over the table-shaped pose space `{0, 2, 4, 6, 8} x 0..=6`
/// (a superset of the 21 pairs rides reach, P77q): wherever the ROM's helper
/// points, the domain resolver points to the same address - and where the
/// resolver hands out a window, its bytes are exactly what the board would
/// read there. Every pair a ride can reach is `Some` at both widths, so the
/// copy covers the whole reachable domain; the `None`s sit only where the
/// window would walk out of the run (status 6 wide, all of status 8).
#[test]
fn the_domain_resolver_matches_the_board_over_the_reachable_domain() {
    let m = boot_quiet_game(0);
    let mut read = |addr| m.peek(addr);
    for status in [0u8, 2, 4, 6, 8] {
        for slot in 0..=6u8 {
            let board = flier_leg_ptr(&mut read, status, slot);
            assert_eq!(
                flier_sprite_ptr(status, slot),
                Some(board),
                "pointer law differs at status {status} slot {slot}"
            );
            for width in [FLIER_SUB_IMAGE, FLIER_BMP_WINDOW] {
                let inside = usize::from(board - FLIER_ART_BASE) + width <= FLIER_ART_BYTES;
                let slice = domain_window(status, slot, width);
                assert_eq!(
                    slice.is_some(),
                    inside,
                    "coverage differs at status {status} slot {slot} width {width}"
                );
                if let Some(bytes) = slice {
                    if width == FLIER_SUB_IMAGE {
                        let board_win = flier_sprite_window::<FLIER_SUB_IMAGE>(&mut read, board);
                        assert_eq!(
                            bytes,
                            &board_win[..],
                            "window bytes differ at status {status} slot {slot} width {width}"
                        );
                    } else {
                        let board_win = flier_sprite_window::<FLIER_BMP_WINDOW>(&mut read, board);
                        assert_eq!(
                            bytes,
                            &board_win[..],
                            "window bytes differ at status {status} slot {slot} width {width}"
                        );
                    }
                }
            }
        }
    }
    // The named holes, so a future widening of the run is a decision, not an
    // accident. Status 6 starts at `$665A` and the carried run ends at `$6691`
    // - 55 bytes - so only slot 0's 40-byte window is inside; every 95-byte
    // read there and everything from status 8's `$6772` is outside by design.
    assert!(domain_window(6, 0, FLIER_SUB_IMAGE).is_some());
    assert!(domain_window(6, 0, FLIER_BMP_WINDOW).is_none());
    assert!(domain_window(6, 1, FLIER_SUB_IMAGE).is_none());
    assert!(domain_window(6, 6, FLIER_SUB_IMAGE).is_none());
    assert!(domain_window(8, 0, FLIER_SUB_IMAGE).is_none());
}

/// The bound itself: status 9 (whose high byte is the helicopter counter) and
/// slot 7 (past the end of `$6418`) are refusals, not garbage pointers.
#[test]
fn outside_the_bound_the_resolver_refuses() {
    assert_eq!(flier_sprite_ptr(9, 0), None);
    assert_eq!(flier_sprite_ptr(10, 3), None);
    assert_eq!(flier_sprite_ptr(0, 7), None);
    assert_eq!(domain_window(9, 0, FLIER_SUB_IMAGE), None);
}
