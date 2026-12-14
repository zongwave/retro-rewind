//! P77e: the `$81` bomb family with the frame holding a page.
//!
//! The page-less sweep (`the_bomb_contact_family_holds_across_the_eight_seed_sweep`)
//! registers exactly one divergence per seed — frame 38, where the machine's `$81`
//! contact flag detonates the bomb early and the tick, seeing no screen, keeps the
//! record falling. These tests run the same eight seeds through
//! `tick_with_screen`: the page is seeded from the machine's `$2000-$3FFF` at frame
//! 0 and then evolved by the domain alone, and the flier sprite windows the shell
//! parity test reads are resolved from RAM each frame (`crate::flier_windows`).
//!
//! What the measurement pass settled, and what the assertions below pin:
//!
//! 1. **the state family closes.** With the page in the frame the `$81` flag comes
//!    from the page instead of being handed `false`, and no field of the snapshot
//!    diverges on any of the eight seeds — the frame-38 split is gone.
//! 2. **who owns the drifting pixels.** Every differing page byte is attributed by
//!    construction: a byte the domain's own pass ever wrote is modelling debt, a
//!    byte it never wrote belongs to a drawer the domain does not model. The debt
//!    sits on rows 96-168 (the bomb's fall band into the ground); the foreign mass
//!    sat on rows 5-12 (rotor), 49-56 (flier sprite) and 169-174 (`draw_gun_base`,
//!    `$6C31`, the turret base). P77h moved the turret base inside, so 169-174 is
//!    no longer in that list and the debt side of the split is empty.
//! 3. **the one red flag was not the gun.** A per-frame re-seeded page leaves 2-5
//!    bytes per run where the domain cleared the gun window and the machine did not,
//!    all on the explode frame. The mid-frame probe (`$6C06` dispatches as one
//!    machine step) shows why: explosion shrapnel is drawn earlier in the same
//!    frame (`$52EE`) on top of those bytes, then the explode edge erases. The
//!    machine's erase operand is byte-identical to the domain's `gun_swing_pass`
//!    operand on the dirty page — the residual is the shrapnel drawer the domain
//!    does not model, not a redraw bug, so the erase identity itself is pinned here.
use crate::domain_tick_frame_tests::{boot_quiet_game, diff_fields, quiet_input, seed_bomber_wave};
use crate::flier_windows::{flier_bmp_windows, flier_leg_art};
use crate::{SemanticMachine, MAIN};
use sabotage_domain::{
    hires_line, tick_with_screen, PageFrame, Screen, GUN_FIRST_COLUMN, GUN_FIRST_ROW, GUN_ROWS,
    GUN_SPRITES,
};
use std::collections::BTreeMap;

const SCREEN_BASE: u16 = 0x2000;
const SCREEN_LEN: usize = 0x2000;
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
const SPAN: u32 = 120;
/// The explode edge (`$6C06`) dispatches as one machine step; the probe parks on it.
const EXPLODE_GUN: u16 = 0x6c06;
/// The bomb family detonates the gun on this frame for every seed poked below.
const EXPLODE_FRAME: u32 = 38;

fn machine_page(m: &SemanticMachine) -> Vec<u8> {
    (0..SCREEN_LEN)
        .map(|index| m.peek(SCREEN_BASE + index as u16))
        .collect()
}

/// The HIRES row each page byte belongs to, for attribution only. The 64 unused
/// bytes of each 1024-byte block have no row (no legal address law reaches them).
fn page_rows() -> Vec<Option<u16>> {
    let mut rows = vec![None; SCREEN_LEN];
    for row in 0..192u16 {
        let base = hires_line(row as u8) - SCREEN_BASE;
        for column in 0..40u16 {
            rows[usize::from(base + column)] = Some(row);
        }
    }
    rows
}

/// The foreign ledger's history, so the shape of the last three batches stays
/// readable: **P77g 44,070 -> P77h 41,445 -> P77i 0**. Per seed at P77h it was
/// `4,563 / 6,050 / 5,179 / 4,765 / 4,563 / 5,429 / 6,543 / 4,353`; P77i took
/// 3,601 bytes per seed out of it (the flier drawer's own rows, 49-56) **and**
/// the rest with it, because the band this file had been labelling "rotor,
/// rows 5-12" was never the rotor: wave row 0 of [sabotage_domain::FLIER_ROWS]
/// is $04, and a 10-row sprite hung there covers rows 4-13. One drawer owned
/// both bands, and it is inside the frame now.
///
/// The table is gone rather than kept as eight zeros: the assertion below states
/// zero directly, and a future painter that starts disagreeing should fail with a
/// number in its face rather than a diff against an array of zeros.
const _LEDGER_HISTORY: () = ();

/// The eight-seed bomb wave with the page seeded once and then evolved by the
/// domain: the state family closes, the first page is exact, and every byte of
/// later drift is attributable to a named owner.
#[test]
fn page_carrying_frame_closes_the_bomb_contact_family() {
    let rows = page_rows();
    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        seed_bomber_wave(&mut m);
        let mut snap = m.domain_snapshot();
        let mut page = Screen::from_page(&machine_page(&m)).expect("a page-sized buffer");
        let mut touched = vec![false; SCREEN_LEN];
        let mut first_diff: Option<u32> = None;
        let mut exact_frames = 0u32;
        let mut domain_bytes = 0usize;
        let mut foreign_bytes = 0usize;
        let mut debt_cells: std::collections::BTreeSet<(u16, usize)> =
            std::collections::BTreeSet::new();
        let mut write_events = 0usize;

        for frame in 0..SPAN {
            let windows = flier_bmp_windows(&mut |addr| m.peek(addr), &snap.fliers);
            let before = page.page().to_vec();
            {
                // The drawer's two art windows per slot, resolved the way `$6292` latches them
                // (erase through the `old_*` mirror, draw through the live record).
                let legs = flier_leg_art(&mut |addr| m.peek(addr), &snap.fliers);
                let mut frame_page = PageFrame::new(&mut page, &windows, &legs);
                tick_with_screen(&mut snap, &mut frame_page, quiet_input());
            }
            for (index, (was, now)) in before.iter().zip(page.page().iter()).enumerate() {
                if was != now {
                    touched[index] = true;
                    write_events += 1;
                }
            }
            let pc = m.run_frame(400_000);
            assert_eq!(
                pc, MAIN,
                "seed {seed} frame {frame}: the machine left the loop"
            );
            let diffs = diff_fields(&snap, &m.domain_snapshot());
            assert!(diffs.is_empty(), "seed {seed} frame {frame}: {diffs:?}");
            let theirs = machine_page(&m);
            let mut count = 0usize;
            for index in 0..SCREEN_LEN {
                if page.page()[index] == theirs[index] {
                    continue;
                }
                count += 1;
                if touched[index] {
                    domain_bytes += 1;
                    debt_cells.insert((rows[index].unwrap_or(u16::MAX), (index % 1024) / 40));
                } else {
                    foreign_bytes += 1;
                }
            }
            if count == 0 {
                exact_frames += 1;
            } else {
                first_diff.get_or_insert(frame);
            }
        }
        // P77h's claim, one notch stronger than P77g's shape argument: the debt
        // ledger is now **empty**. P77g could only show the debt had a shape — six
        // cells on rows 169-174, columns 18-20, the footprint of the one named
        // drawer still outside the domain (`draw_gun_base $6C31`). That drawer is
        // inside the frame now, and nothing is left to attribute: across 120 frames
        // on all eight seeds there is not one page byte the domain wrote that the
        // machine does not also have. Whatever still disagrees is a byte the domain
        // never writes, so it belongs to a drawer the domain does not model at all
        // (rotor 5-12, flier sprite 49-56, saboteur, ground, text page).
        assert_eq!(
            domain_bytes, 0,
            "seed {seed}: the domain wrote {domain_bytes} byte-reads the machine rejects: {debt_cells:?}"
        );
        assert!(
            debt_cells.is_empty(),
            "seed {seed}: the debt ledger is not empty: {debt_cells:?}"
        );
        // Anti-vacuity for the line above, so "no debt" cannot mean "no painting":
        // the domain laid down at least this many byte-writes over the same 120
        // frames (measured minimum on these seeds: 2,098), and every one matched.
        assert!(
            write_events >= 2_000,
            "seed {seed}: only {write_events} domain writes — a painter went missing"
        );
        // P77i's claim, and the reason this file exists: with the flier drawer
        // $6368 hung in the frame there is **no residual left at all** on these
        // eight seeds - neither debt (a byte the domain wrote that the machine
        // overruled, asserted zero above) nor foreign (a byte the machine wrote
        // that the domain never paints). With the snapshot diff already required
        // empty, that makes every one of the SPAN frames byte-exact, which is the
        // first time this sweep can say it. Read the scope with care: the page is
        // seeded from the machine's RAM at frame 0 and evolved by the domain
        // alone from there, so what is proven is *no drift from an exact start
        // over 120 frames*, not convergence from a cold page, and not any phase
        // these seeds never reach (the text page, game over, the saboteur's own
        // walk, or a rotor drawer that would own rows if one ever drew there).
        assert_eq!(
            foreign_bytes, 0,
            "seed {seed}: foreign page bytes remain, owned by a drawer the domain does not model"
        );
        assert_eq!(first_diff, None, "seed {seed}: the page drifted");
        assert_eq!(
            exact_frames, SPAN,
            "seed {seed}: only {exact_frames} of {SPAN} frames were byte-exact"
        );
    }
}

/// The re-seeded-page oracle: the first frame moves no pixel the domain does not
/// also move, and the only per-frame bytes the domain changes alone are the gun
/// window on the explode frame — the explode-overlay shape the mid-frame probe
/// explains below. Upper bound eight bytes per run; the observed worst is five.
#[test]
fn the_reshoot_page_oracle_blames_only_the_explode_overlay() {
    let rows = page_rows();
    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        seed_bomber_wave(&mut m);
        let mut snap = m.domain_snapshot();
        let mut page = Screen::from_page(&machine_page(&m)).expect("a page-sized buffer");
        // Frame 1 on a fresh quiet game: neither side has moved a pixel yet.
        let before_page = machine_page(&m);
        let windows = flier_bmp_windows(&mut |addr| m.peek(addr), &snap.fliers);
        {
            // The drawer's two art windows per slot, resolved the way `$6292` latches them
            // (erase through the `old_*` mirror, draw through the live record).
            let legs = flier_leg_art(&mut |addr| m.peek(addr), &snap.fliers);
            let mut frame_page = PageFrame::new(&mut page, &windows, &legs);
            tick_with_screen(&mut snap, &mut frame_page, quiet_input());
        }
        m.run_frame(400_000);
        let theirs = machine_page(&m);
        assert_eq!(
            page.page(),
            &before_page[..],
            "seed {seed}: frame 1 moved a pixel on the domain side"
        );
        assert_eq!(
            &theirs[..],
            &before_page[..],
            "seed {seed}: frame 1 moved a pixel on the machine side"
        );

        // The per-frame delta oracle: the page is re-seeded from RAM every frame,
        // so parity drift cannot contaminate the comparison of one frame's effect.
        let mut snap = m.domain_snapshot();
        let mut dom_only_bytes = 0usize;
        let mut dom_only_frames: Vec<u32> = Vec::new();
        for frame in 1..SPAN {
            let mut page = Screen::from_page(&machine_page(&m)).expect("a page-sized buffer");
            let before_page = machine_page(&m);
            let pre_timer = snap.exploding_gun_counter;
            let windows = flier_bmp_windows(&mut |addr| m.peek(addr), &snap.fliers);
            {
                // The drawer's two art windows per slot, resolved the way `$6292` latches them
                // (erase through the `old_*` mirror, draw through the live record).
                let legs = flier_leg_art(&mut |addr| m.peek(addr), &snap.fliers);
                let mut frame_page = PageFrame::new(&mut page, &windows, &legs);
                tick_with_screen(&mut snap, &mut frame_page, quiet_input());
            }
            let reloads = pre_timer == 0 && snap.exploding_gun_counter == 0x63;
            m.run_frame(400_000);
            let theirs = machine_page(&m);
            let mut frame_dom: Vec<u16> = Vec::new();
            for index in 0..SCREEN_LEN {
                let dom = page.page()[index] != before_page[index];
                let mac = theirs[index] != before_page[index];
                if dom && !mac {
                    dom_only_bytes += 1;
                    frame_dom.push(rows[index].unwrap_or(u16::MAX));
                }
            }
            if !frame_dom.is_empty() {
                assert!(
                    reloads,
                    "seed {seed} frame {frame}: domain-only bytes outside the explode edge: {frame_dom:?}"
                );
                assert!(
                    frame_dom.iter().all(|row| (157..=168).contains(row)),
                    "seed {seed} frame {frame}: domain-only bytes outside the gun window: {frame_dom:?}"
                );
                dom_only_frames.push(frame);
            }
            snap = m.domain_snapshot();
        }
        assert!(
            dom_only_bytes <= 8,
            "seed {seed}: {dom_only_bytes} domain-only bytes on {dom_only_frames:?}"
        );
        assert!(
            dom_only_frames.iter().all(|frame| *frame == EXPLODE_FRAME),
            "seed {seed}: residual outside frame {EXPLODE_FRAME}: {dom_only_frames:?}"
        );
    }
}

/// The mid-frame verdict behind the residual above. Park on `explode_gun`
/// (`$6C06`, one machine step) inside the explode frame, sample the gun window
/// before the step and after it, and compare the machine's erase operand to the
/// table `gun_swing_pass` XORs. The page at that moment is dirty — explosion
/// shrapnel was already drawn over the window earlier in the frame ($52EE) — and
/// the operand still matches byte for byte on all eight seeds: the erase under
/// the `$41E8` edge is modelled exactly, and the 2-5 byte residual in the oracle
/// is entirely the shrapnel pixels the domain has no drawer for.
#[test]
fn the_explode_edge_erase_matches_the_machine_byte_for_byte_under_a_dirty_page() {
    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        seed_bomber_wave(&mut m);
        for frame in 0..EXPLODE_FRAME {
            m.run_frame(400_000);
            assert_eq!(
                m.peek(0x42e8),
                0,
                "seed {seed} frame {frame}: timer armed early"
            );
        }
        let steps = m
            .run_until(|pc| pc == EXPLODE_GUN, 400_000)
            .expect("explode edge reached inside the frame");
        assert_eq!(m.peek(0x42e8), 0xff, "seed {seed}: not the $FF edge");
        let old_angle = m.peek(0x42e9);
        // `explode_gun` zeroes `$42EA` before the redraw, so the erase's new side
        // is the zero angle no matter what the turret was standing at; the old
        // side is whatever the latch holds here at the entry.
        assert_eq!(
            m.peek(0x42ea),
            old_angle,
            "seed {seed}: latch trails the angle"
        );
        assert_ne!(old_angle, 0, "seed {seed}: nothing to erase");
        let mut mid = Vec::with_capacity(GUN_ROWS * 4);
        for row in 0..GUN_ROWS {
            let line = hires_line(GUN_FIRST_ROW + row as u8) + u16::from(GUN_FIRST_COLUMN);
            for col in 0..4u16 {
                mid.push(m.peek(line + col));
            }
        }
        let _ = steps;
        m.step(); // explode_gun: erase + (once) turret base + burst spawn
        let erase = &GUN_SPRITES[Screen::gun_sprite_index(0)];
        let sprite = &GUN_SPRITES[Screen::gun_sprite_index(old_angle)];
        for row in 0..GUN_ROWS {
            let line = hires_line(GUN_FIRST_ROW + row as u8) + u16::from(GUN_FIRST_COLUMN);
            for col in 0..4u16 {
                let index = row * 4 + usize::from(col);
                let got = m.peek(line + col);
                let operand = mid[index] ^ sprite[index] ^ erase[index];
                assert_eq!(
                    got, operand,
                    "seed {seed}: window byte r{row}c{col}: machine stored {got:02X}, table operand {operand:02X}"
                );
            }
        }
        m.run_frame(400_000);
        assert_eq!(m.peek(0x42e8), 0x63, "seed {seed}: timer reload/DEC tail");
        assert_eq!(
            m.peek(0x42e9),
            0,
            "seed {seed}: the redraw tail latches the zeroed angle"
        );
    }
}

/// Kept as the measurement harness for the next drawer to model: run with
/// `--ignored --nocapture` to print per-seed foreign row histograms (rotor /
/// flier / turret base bands) for the pure-domain page evolution.
#[test]
#[ignore = "measurement pass; prints foreign row histograms"]
fn print_page_drift_histograms() {
    let rows = page_rows();
    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
        m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
        seed_bomber_wave(&mut m);
        let mut snap = m.domain_snapshot();
        let mut page = Screen::from_page(&machine_page(&m)).expect("a page-sized buffer");
        let mut touched = vec![false; SCREEN_LEN];
        let mut foreign_hist: BTreeMap<u16, usize> = BTreeMap::new();
        for _ in 0..SPAN {
            let windows = flier_bmp_windows(&mut |addr| m.peek(addr), &snap.fliers);
            let before = page.page().to_vec();
            {
                // The drawer's two art windows per slot, resolved the way `$6292` latches them
                // (erase through the `old_*` mirror, draw through the live record).
                let legs = flier_leg_art(&mut |addr| m.peek(addr), &snap.fliers);
                let mut frame_page = PageFrame::new(&mut page, &windows, &legs);
                tick_with_screen(&mut snap, &mut frame_page, quiet_input());
            }
            for (index, (was, now)) in before.iter().zip(page.page().iter()).enumerate() {
                if was != now {
                    touched[index] = true;
                }
            }
            m.run_frame(400_000);
            let theirs = machine_page(&m);
            for index in 0..SCREEN_LEN {
                if page.page()[index] != theirs[index] && !touched[index] {
                    *foreign_hist
                        .entry(rows[index].unwrap_or(u16::MAX))
                        .or_default() += 1;
                }
            }
        }
        println!("seed {seed} foreign rows: {foreign_hist:?}");
    }
}

#[test]
#[ignore = "P77f forensics: dump shrapnel draw tables from machine RAM"]
fn dump_shrapnel_tables() {
    let m = boot_quiet_game(0);
    print!("$5646 masks:");
    for a in 0x5646..0x5651 {
        print!(" {:02X}", m.peek(a));
    }
    println!();
    print!("$5651 sprite-offset(status>>3):");
    for a in 0x5651..0x5658 {
        print!(" {:02X}", m.peek(a));
    }
    println!();
    println!("$5658 sprite-ptr(status):");
    let mut seen: std::collections::BTreeMap<u16, u8> = std::collections::BTreeMap::new();
    for status in 0u16..0x20u16 {
        let lo = u16::from(m.peek(0x5658 + 2 * status));
        let hi = u16::from(m.peek(0x5659 + 2 * status));
        let ptr = (hi << 8) | lo;
        println!("  status {status:02X} -> ${ptr:04X}");
        seen.entry(ptr).or_insert(status as u8);
    }
    for (ptr, first) in &seen {
        let off = m.peek(0x5651 + u16::from(*first >> 3));
        let base = ptr + u16::from(off);
        let bytes: Vec<String> = (0..10)
            .map(|i| format!("{:02X}", m.peek(base + i)))
            .collect();
        println!(
            "  block ${ptr:04X} kind {first:X} off {off:02X} bytes: {}",
            bytes.join(" ")
        );
    }
    println!("sprite region $5666..{:04X}:", 0x5666 + 70 * 7);
    for block in 0..7u16 {
        print!("  s{block}:");
        for i in 0..70u16 {
            if i % 10 == 0 {
                print!(" |");
            }
            print!(" {:02X}", m.peek(0x5666 + block * 70 + i));
        }
        println!();
    }
    print!("$5646 lo-mask full:");
    for a in 0x5646..0x5658 {
        print!(" {:02X}", m.peek(a));
    }
    println!();
    println!("$4D5E/$4E1E entries (index -> word):");
    let mut hits = std::collections::BTreeMap::new();
    for idx in 0u16..0xC8u16 {
        let lo = u16::from(m.peek(0x4d5e + idx));
        let hi = u16::from(m.peek(0x4e1e + idx));
        let word = (hi << 8) | lo;
        if idx % 8 == 0 {
            print!("  [{idx:03X}]:");
        }
        print!(" ${word:04X}");
        if idx % 8 == 7 {
            println!();
        }
        if let Some(row) = (0u8..192).find(|&r| hires_line(r) == word) {
            hits.insert(idx, row);
        }
    }
    println!();
    println!("index -> hires_line row: {hits:?}");
}
