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
use crate::domain_tick_frame_tests::{boot_quiet_game, seed_bomber_wave};
use crate::flier_windows::{flier_bmp_windows, flier_leg_art, flier_leg_ptr, flier_sprite_window};
use sabotage_domain::{
    flier_bitmaps, flier_leg_arts, flier_sprite_ptr, flier_sprite_window as domain_window,
    FLIER_ADDRS_TABLE, FLIER_ART, FLIER_ART_BASE, FLIER_ART_BYTES, FLIER_BMP_OFF_TABLE,
    FLIER_BMP_WINDOW, FLIER_SUB_IMAGE,
};

/// Inclusive-exclusive bounds of the carried run: the four art blocks, ending
/// at the first code byte (`$688A`, the start of `$688A..$6923` in
/// `data::CODE_RANGES`). The P77q reachability pin for quiet rides
/// (`$642A..$6691`) is a strict subset of this.
const RUN: (u16, u16) = (0x642A, 0x688A);
/// The RNG poke addresses of the eight-seed stimulus (P77i recipe).
const RNG_LO: u16 = 0x42E4;
const RNG_HI: u16 = 0x42E5;
const SEEDS: [u32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
/// Frames per seed for the table-drift witness; the P77q pose rides used 900.
const DRIFT_FRAMES: u32 = 300;
/// Frames per seed for the supply witness; 900 clears both deep lives (P77q).
const SUPPLY_FRAMES: u32 = 900;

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
        implied_zero, 468,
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
    // The named holes after the P77s widening. The run ends at `$688A`, the
    // first code byte: status 6's widest ask ((6, 6) wide -> `$67A9`) stays
    // inside, status 8's last 40-byte leg ((8, 6) -> `$6862..$688A`) lands
    // exactly on the boundary, and only status 8's wide reads from slot 5 up
    // (`$6899`, `$68BF`) would cross into code - those stay refused.
    assert!(domain_window(6, 6, FLIER_SUB_IMAGE).is_some());
    assert!(domain_window(6, 6, FLIER_BMP_WINDOW).is_some());
    assert!(domain_window(8, 4, FLIER_BMP_WINDOW).is_some());
    assert!(domain_window(8, 6, FLIER_SUB_IMAGE).is_some());
    assert!(domain_window(8, 5, FLIER_BMP_WINDOW).is_none());
    assert!(domain_window(8, 6, FLIER_BMP_WINDOW).is_none());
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

/// P77s source-switch witness. The frame loops in `domain_ground_band_tests`
/// and `domain_page_long_sweep_tests` now feed `PageFrame` from
/// [`flier_bitmaps`]/[`flier_leg_arts`] - records in, bytes out, no `peek` -
/// so the page-diff families ride on the domain copy. This is the witness that
/// made that legal: at every frame boundary of every deep ride the records-only
/// supply is byte-identical to the board supply, windows and both legs, and
/// the sky was not empty the whole way (some frame held a live flier, or the
/// equality was vacuous and this test says so).
#[test]
fn the_records_only_supply_matches_the_board_frame_after_frame() {
    let mut lit_frames = 0u32;
    for seed in SEEDS {
        let mut m = boot_quiet_game(seed);
        // The seeded bomber wave (P50 stimulus): parks a status-8 helicopter,
        // the pose the quiet rides never reach and the reason P77s widened
        // the carried run from 615 to 1120 bytes.
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        seed_bomber_wave(&mut m);
        for frame in 0..SUPPLY_FRAMES {
            let snap = m.domain_snapshot();
            let mut read = |addr| m.peek(addr);
            assert_eq!(
                flier_bitmaps(&snap.fliers),
                flier_bmp_windows(&mut read, &snap.fliers),
                "seed {seed} frame {frame}: bitmap supply diverged from the board"
            );
            assert_eq!(
                flier_leg_arts(&snap.fliers),
                flier_leg_art(&mut read, &snap.fliers),
                "seed {seed} frame {frame}: leg supply diverged from the board"
            );
            lit_frames += u32::from(
                snap.fliers
                    .iter()
                    .any(|f| f.status != 0 && f.old_status != 0),
            );
            if m.run_frame(400_000) != crate::MAIN {
                break;
            }
        }
    }
    assert!(
        lit_frames > 0,
        "no ride ever flew a flier with both poses live - the supply equality above is vacuous"
    );
    println!("lit flier frames across eight rides: {lit_frames}");
}
