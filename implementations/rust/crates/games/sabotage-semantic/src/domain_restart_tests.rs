//! D4 differential: the restart transition (KEYLOOP + `init_game` + reload
//! tail) against `restart_step`, diffed as full `DomainSnapshot`s.
//!
//! The machine cold-boots to the title key loop (`boot_to_title` parks at
//! `$4044`), the fixture seeds a garbage board — every entity region a
//! solid pattern, every counter/angle away from its reset value, plus the
//! out-of-domain canaries (`$42F4`/`$4344` pre-bytes, the `$43BD`
//! pre-ground array, the `$6C5B` once flag) — and takes the pre-state as
//! the machine's own `domain_snapshot()` export. The domain side replays
//! the transition with `restart_step`; the machine side presses the key and
//! runs to `late_entry` (`$40DD`), one instruction before the first
//! post-restart frame (whose entry quirk — the `INX` difficulty restack and
//! the `$42DB` ← A store — is a pending slice). The two full snapshots must
//! be equal.
//!
//! The seed keeps the transition isolated: no update routine runs between
//! the key loop and `late_entry`, so every board byte the diff sees is a
//! restart write or a surviving seed byte. The still-wait cases (no key,
//! stray key) run one key-loop pass and diff the untouched board.

use crate::domain_tick_frame_tests::{diff_fields, quiet_input};
use crate::flier_windows::{flier_bmp_windows, flier_leg_art};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::{
    hires_line, late_entry_step, restart_step, restart_step_with_page, tick_with_screen,
    update_game_with_screen, LateEntryInput, PageFrame, RestartInput, RestartOutcome, Screen,
    HIRES_PAGE_BASE, HIRES_PAGE_SIZE, HIRES_ROWS,
};

const LATE_ENTRY: u16 = 0x40dd;

// The seeded board addresses (the domain_export map).
const ACTIVE_BOMBER_COUNT: u16 = 0x42d5;
const DROP_EVENT_COUNTER: u16 = 0x42d6;
const FLIER_CREATE_COUNTER: u16 = 0x42d7;
const BUTTON_FIRE_COUNTER: u16 = 0x42d8;
const DELAY_COUNTER: u16 = 0x42d9;
const BOMBER_MODE: u16 = 0x42da;
const BOMB_DROP_COUNTER: u16 = 0x42db;
const DIFFICULTY: u16 = 0x42e0;
const DESIRED_GUN_ANGLE: u16 = 0x42e1;
const HELI_MODE_LO: u16 = 0x42e2;
const HELI_MODE_HI: u16 = 0x42e3;
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
const HIGH_LO: u16 = 0x42e6;
const HIGH_HI: u16 = 0x42e7;
const GUN_TIMER: u16 = 0x42e8;
const OLD_GUN_ANGLE: u16 = 0x42e9;
const GUN_ANGLE: u16 = 0x42ea;
const SCORE_LO: u16 = 0x42eb;
const SCORE_HI: u16 = 0x42ec;
const PADDLE_PREV: u16 = 0x42dc;
const PADDLE_NUM: u16 = 0x42de;
const PADDLE_SEL_FLAG: u16 = 0x42df;
const PARA_DROP_THRESHOLD: u16 = 0x42ed;
const FLIER_CREATE_THRESHOLD: u16 = 0x42ee;
const WAVE_COUNTER: u16 = 0x42ef;
const SHELL_PRE_BYTE: u16 = 0x42f4;
const SHELL_REGION: u16 = 73; // `$42F4+X`, X=`$48..0`
const FLIER_PRE_BYTE: u16 = 0x4344;
const FLIER_REGION: u16 = 41; // `$4344+X`, X=`$28..0`
const PARA_BASE: u16 = 0x436d;
const PARA_REGION: u16 = 40; // 8 slots × 5
const GROUND_BASE: u16 = 0x43e5;
const GROUND_PRE_ARRAY: u16 = 0x43bd;
const GROUND_PRE_ARRAY_LEN: u16 = 37;
const SHR_BASE: u16 = 0x5850;
const SHR_REGION: u16 = 168; // 12 arrays × 14
const SHR_CURSOR: u16 = 0x52e5;
const BOMB_BASE: u16 = 0x6b49;
const BOMB_REGION: u16 = 18; // 9 fields × 2 slots
const ONCE_FLAG: u16 = 0x6c5b;
const IS_STEERABLE: u16 = 0x60ad;
const SABOTAGE_SIDE: u16 = 0x5b28;
const WALK_IN_PROGRESS: u16 = 0x5b27;
const PARA_HORIZ_MVMT: u16 = 0x5b26;
const PARWALK_X_HI: u16 = 0x5b29;
const PARWALK_X_LO: u16 = 0x5b2a;
const PARWALK_Y: u16 = 0x5b2b;
const SABO_ANIM_MODE: u16 = 0x5b2c;
const PARA_EXTRA_DROP: u16 = 0x5b2d;
const HELICOPTER_COUNT: u16 = 0x6429;

fn seed_machine(m: &mut SemanticMachine) {
    // Counters and angles — every byte the tail or init_game rewrites starts
    // away from its reset value.
    m.poke(SCORE_LO, 0x34);
    m.poke(SCORE_HI, 0x12);
    m.poke(HIGH_LO, 0x56);
    m.poke(HIGH_HI, 0x78);
    m.poke(DIFFICULTY, 3);
    m.poke(DESIRED_GUN_ANGLE, 0x28);
    m.poke(GUN_ANGLE, 0x20);
    m.poke(OLD_GUN_ANGLE, 0x18);
    m.poke(GUN_TIMER, 1);
    m.poke(IS_STEERABLE, 1);
    m.poke(ACTIVE_BOMBER_COUNT, 2);
    m.poke(DROP_EVENT_COUNTER, 0x14);
    m.poke(FLIER_CREATE_COUNTER, 7);
    m.poke(BUTTON_FIRE_COUNTER, 0x0c);
    m.poke(DELAY_COUNTER, 0x64);
    m.poke(BOMBER_MODE, 1);
    m.poke(BOMB_DROP_COUNTER, 0x0a);
    m.poke(PADDLE_PREV, 0x10);
    m.poke(PADDLE_PREV + 1, 0x20);
    m.poke(PADDLE_NUM, 0);
    m.poke(PADDLE_SEL_FLAG, 1);
    m.poke(PARA_DROP_THRESHOLD, 0x11);
    m.poke(FLIER_CREATE_THRESHOLD, 0x22);
    m.poke(WAVE_COUNTER, 3);
    m.poke(RNG_LO, 0xcd);
    m.poke(RNG_HI, 0xab);
    m.poke(HELI_MODE_LO, 0x02);
    m.poke(HELI_MODE_HI, 0x01);
    // The saboteur block: only `$5B27`/`$5B28` reset — the rest survive.
    m.poke(SABOTAGE_SIDE, 1);
    m.poke(WALK_IN_PROGRESS, 1);
    m.poke(PARA_HORIZ_MVMT, 5);
    m.poke(PARWALK_X_HI, 0x12);
    m.poke(PARWALK_X_LO, 3);
    m.poke(PARWALK_Y, 0x40);
    m.poke(SABO_ANIM_MODE, 2);
    m.poke(PARA_EXTRA_DROP, 0x0a);
    m.poke(HELICOPTER_COUNT, 1);
    // The entity regions: solid garbage so every cleared field diffs, and
    // the survivors (paras, bomb velocity indexes, shrapnel x-pixel bytes)
    // prove non-reset.
    for offset in 0..SHELL_REGION {
        m.poke(SHELL_PRE_BYTE + offset, 0x5a);
    }
    for offset in 0..FLIER_REGION {
        m.poke(FLIER_PRE_BYTE + offset, 0xa5);
    }
    for offset in 0..PARA_REGION {
        m.poke(PARA_BASE + offset, 0xc3);
    }
    for offset in 0..BOMB_REGION {
        m.poke(BOMB_BASE + offset, 0x77);
    }
    for offset in 0..SHR_REGION {
        m.poke(SHR_BASE + offset, 0x3c);
    }
    m.poke(SHR_CURSOR, 9);
    // The ground: nonzero columns including the turret-base range and the
    // never-cleared tail.
    for column in 0..40u16 {
        m.poke(GROUND_BASE + column, 0);
    }
    m.poke(GROUND_BASE, 2);
    m.poke(GROUND_BASE + 5, 4);
    m.poke(GROUND_BASE + 16, 9);
    m.poke(GROUND_BASE + 17, 1);
    m.poke(GROUND_BASE + 18, 2);
    m.poke(GROUND_BASE + 19, 3);
    m.poke(GROUND_BASE + 20, 7);
    m.poke(GROUND_BASE + 21, 6);
    m.poke(GROUND_BASE + 36, 3);
    m.poke(GROUND_BASE + 37, 8);
    m.poke(GROUND_BASE + 38, 1);
    m.poke(GROUND_BASE + 39, 5);
    // The out-of-domain canaries (no snapshot field): init_game clears them;
    // a still-wait pass must leave them alone.
    for offset in 0..GROUND_PRE_ARRAY_LEN {
        m.poke(GROUND_PRE_ARRAY + offset, 0x96);
    }
    m.poke(ONCE_FLAG, 0xdd);
}

/// Press `key`, run the machine transition and diff the full snapshots.
fn diff_restart(name: &str, key: u8) {
    let mut m = SemanticMachine::new();
    let parked = m.boot_to_title(None);
    assert_eq!(
        parked, KEYLOOP,
        "{name}: cold boot did not park at the key loop (pc=${parked:04X})"
    );
    seed_machine(&mut m);
    m.button_down(0, false);
    m.button_down(1, false);
    // Both paddles released: the calibration reads normalize to `$34`.
    m.set_paddle(0, 0.0);
    m.set_paddle(1, 0.0);

    // The domain side replays the transition from the machine's own export
    // (the tick would have raised restart_pending on the gun timer's
    // restart).
    let mut snapshot = m.domain_snapshot();
    snapshot.restart_pending = true;
    let outcome = restart_step(
        &mut snapshot,
        RestartInput {
            keyboard: key,
            paddle_counts: [0, 0],
        },
    );

    if key & 0x80 != 0 && (key == 0xce || key == 0xd9) {
        assert_eq!(outcome, RestartOutcome::Restarted, "{name}");
        assert!(
            !snapshot.restart_pending,
            "{name}: the restart did not consume the pending flag"
        );
        m.key_down(key);
        m.run_until(|pc| pc == LATE_ENTRY, 4_000_000)
            .unwrap_or_else(|n| {
                panic!("{name}: the transition did not reach late_entry in {n} steps")
            });
        assert_eq!(
            m.cpu.pc, LATE_ENTRY,
            "{name}: the machine did not tail into late_entry"
        );
        // The out-of-domain canaries: the `$42F4`/`$4344` pre-bytes and the
        // `$43BD` first byte sit before the store loops' X range and
        // survive; the `$43BD` tail and the once flag clear.
        assert_eq!(
            m.peek(SHELL_PRE_BYTE),
            0x5a,
            "{name}: the shell pre-byte cleared"
        );
        assert_eq!(
            m.peek(FLIER_PRE_BYTE),
            0xa5,
            "{name}: the flier pre-byte cleared"
        );
        assert_eq!(
            m.peek(GROUND_PRE_ARRAY),
            0x96,
            "{name}: the pre-ground array first byte cleared"
        );
        assert_eq!(
            m.peek(GROUND_PRE_ARRAY + 1),
            0,
            "{name}: the pre-ground array did not clear"
        );
        assert_eq!(m.peek(ONCE_FLAG), 0, "{name}: the once flag survived");
    } else {
        assert_eq!(outcome, RestartOutcome::StillWaiting, "{name}");
        assert!(
            snapshot.restart_pending,
            "{name}: the still-wait pass consumed the pending flag"
        );
        // No key or a stray key: the wait loop spins; one pass suffices to
        // show the board (and the canaries) untouched. A stray key must
        // actually be pressed — the machine only latches is_steerable on a
        // `$C000` read that sees bit 7.
        if key & 0x80 != 0 {
            m.key_down(key);
        }
        m.step();
        m.run_until(|pc| pc == KEYLOOP, 10_000)
            .unwrap_or_else(|_| panic!("{name}: the wait loop did not return to the key loop"));
        assert_eq!(m.cpu.pc, KEYLOOP, "{name}");
        assert_eq!(
            m.peek(SHELL_PRE_BYTE),
            0x5a,
            "{name}: the still-wait pass touched the shell pre-byte"
        );
        assert_eq!(
            m.peek(ONCE_FLAG),
            0xdd,
            "{name}: the still-wait pass touched the once flag"
        );
    }

    // restart_pending is domain-only — the export hardcodes it false — so
    // the full-snapshot diff normalizes it away; the flag's consumption
    // rides the outcome branches above.
    let mut expected = snapshot;
    expected.restart_pending = false;
    assert_eq!(
        m.domain_snapshot(),
        expected,
        "{name}: the board drifted from the domain transition"
    );
}

#[test]
fn the_left_steer_key_restarts_the_board() {
    diff_restart("left steer", 0xce);
}

#[test]
fn the_right_steer_key_arms_steering_and_restarts() {
    diff_restart("right steer", 0xd9);
}

#[test]
fn a_stray_key_latches_steering_off_and_waits() {
    diff_restart("stray key", 0xc1);
}

#[test]
fn a_keyless_call_writes_nothing() {
    diff_restart("no key", 0x41);
}
/// The page the restart leaves behind, **whole**: the machine's own
/// `$2000-$3FFF` against a page the domain built out of the listing alone.
///
/// This is the point P77h could only assert from a reading. Its pedestal quirk
/// ("a fresh game shows the pedestal while `$6C5B` is still zero") was a fact
/// about `$5DDB` that `restart_step` could not produce, because the transition
/// owned records and zero page but no page. With `restart_step_with_page` the
/// domain writes the clear, the two ground rows, the fifteen turret rows, the
/// ungated pedestal and the score glyph itself, so the whole fresh playfield is
/// now a prediction.
///
/// The seed gives the comparison its teeth in both directions: the page starts
/// as solid `$a5`, so a domain that only paints the lit bands fails on 8,012
/// dark bytes, and a machine that drew anything the listing does not account for
/// fails on the lit ones. The lit-byte census (180) is checked on the machine's
/// side, not just in the model.
#[test]
fn a_restarted_games_whole_page_comes_from_the_domain() {
    let mut m = SemanticMachine::new();
    let parked = m.boot_to_title(None);
    assert_eq!(
        parked, KEYLOOP,
        "cold boot did not park at the key loop (pc=${parked:04X})"
    );
    seed_machine(&mut m);
    for offset in 0..HIRES_PAGE_SIZE as u16 {
        m.poke(HIRES_PAGE_BASE + offset, 0xa5);
    }
    m.button_down(0, false);
    m.button_down(1, false);
    m.set_paddle(0, 0.0);
    m.set_paddle(1, 0.0);

    let mut snapshot = m.domain_snapshot();
    snapshot.restart_pending = true;
    let mut page = Screen::from_page(&[0xa5; HIRES_PAGE_SIZE]).expect("a full page");
    let outcome = restart_step_with_page(
        &mut snapshot,
        RestartInput {
            keyboard: 0xce,
            paddle_counts: [0, 0],
        },
        &mut page,
    );
    assert_eq!(outcome, RestartOutcome::Restarted);

    m.key_down(0xce);
    m.run_until(|pc| pc == LATE_ENTRY, 4_000_000)
        .unwrap_or_else(|n| panic!("the transition did not reach late_entry in {n} steps"));

    let machine: Vec<u8> = (0..HIRES_PAGE_SIZE as u16)
        .map(|offset| m.peek(HIRES_PAGE_BASE + offset))
        .collect();
    let domain: &[u8] = page.page();
    let first_diff = machine
        .iter()
        .zip(domain.iter())
        .position(|(seen, predicted)| seen != predicted);
    if let Some(offset) = first_diff {
        let seen = machine[offset];
        let predicted = domain[offset];
        let address = HIRES_PAGE_BASE + offset as u16;
        panic!(
            "the fresh page differs at offset ${offset:04X} (address ${address:04X}):              machine {seen:02X}, domain {predicted:02X}"
        );
    }

    // Not vacuously dark on either side, and the same lit census on both.
    let machine_lit = machine.iter().filter(|&&byte| byte != 0).count();
    assert_eq!(
        machine_lit,
        domain.iter().filter(|&&byte| byte != 0).count(),
        "the two pages light a different number of bytes"
    );
    assert_eq!(
        machine_lit, 180,
        "a fresh page is 72 ground + 90 turret + 18 pedestal bytes"
    );
}

/// The same page, one frame later: the machine has not had a chance to draw
/// anything else yet, so the page the domain built survives into the first
/// frame's entry. This is what makes the result about a **state** rather than
/// about a routine — the fresh page is where every later frame diff starts.
#[test]
fn the_fresh_page_is_still_the_pages_at_late_entry() {
    let mut m = SemanticMachine::new();
    assert_eq!(m.boot_to_title(None), KEYLOOP);
    seed_machine(&mut m);
    for offset in 0..HIRES_PAGE_SIZE as u16 {
        m.poke(HIRES_PAGE_BASE + offset, 0x5a);
    }
    m.button_down(0, false);
    m.button_down(1, false);
    m.set_paddle(0, 0.0);
    m.set_paddle(1, 0.0);
    m.key_down(0xce);
    m.run_until(|pc| pc == LATE_ENTRY, 4_000_000)
        .unwrap_or_else(|n| panic!("the transition did not reach late_entry in {n} steps"));
    let at_late_entry: Vec<u8> = (0..HIRES_PAGE_SIZE as u16)
        .map(|offset| m.peek(HIRES_PAGE_BASE + offset))
        .collect();

    let mut snapshot = m.domain_snapshot();
    snapshot.restart_pending = true;
    let mut page = Screen::from_page(&[0x5a; HIRES_PAGE_SIZE]).expect("a full page");
    let outcome = restart_step_with_page(
        &mut snapshot,
        RestartInput {
            keyboard: 0xce,
            paddle_counts: [0, 0],
        },
        &mut page,
    );
    assert_eq!(outcome, RestartOutcome::Restarted);
    assert_eq!(
        page.page(),
        at_late_entry.as_slice(),
        "the reload tail ($405F-$40B1) was assumed to write no page byte"
    );
}
/// Every usable page byte as (row, column, offset): `hires_line` is the only law
/// that reaches the page, so walking rows and columns covers the 7,680 bytes any
/// writer can touch and leaves the 512 holes of each bank alone.
fn page_cells() -> Vec<(u16, u16, usize)> {
    let mut cells = Vec::new();
    for row in 0..HIRES_ROWS as u16 {
        let base = hires_line(row as u8) - HIRES_PAGE_BASE;
        for column in 0..40u16 {
            cells.push((row, column, usize::from(base) + usize::from(column)));
        }
    }
    cells
}

/// One frame in which the two pages disagree.
///
/// `cells` lists every page byte the sides disagree on, in row-major order,
/// with both readings; `paras` is the machine's live paratrooper census at that
/// exact moment (`status`, `old_status`, `x_column`, `y`, `old_y`), dead slots
/// dropped. The witness is deliberately the *machine's own* RAM: attribution
/// then means "the drifted bytes are what some record in the machine would
/// write", not "the author believes a sprite is there".
#[derive(Debug, Clone)]
struct DriftFrame {
    frame: u32,
    cells: Vec<(u16, u16, u8, u8)>,
    paras: Vec<[u8; 5]>,
}

/// The restart transition on a garbage page, then `span` frames of lockstep in
/// which the **domain's page is never re-seeded from RAM**: each side evolves
/// its own page and the two are compared whole, every frame. Returns every
/// drifted frame with its witness, plus the frames whose *state* fields
/// disagreed — the two lists are separate on purpose, because "the page drifted
/// while the state did not" is the reading this sweep exists to produce.
fn post_restart_sweep(span: u32) -> (Vec<DriftFrame>, Vec<(u32, Vec<String>)>) {
    let mut m = SemanticMachine::new();
    assert_eq!(
        m.boot_to_title(None),
        KEYLOOP,
        "cold boot missed the key loop"
    );
    seed_machine(&mut m);
    // The paratrooper region needs its own, *legal* seed here: `init_game` does
    // not reset the paras, so the garbage `seed_machine` leaves behind survives
    // the restart as a para at column 195 — a state no machine frame can hold,
    // and the domain rightly refuses it. A fresh game's paras come from the
    // previous game's reset, so zero is the honest seed for a sweep.
    for offset in 0..PARA_REGION {
        m.poke(PARA_BASE + offset, 0);
    }
    // Same reason for the shrapnel's live x-pixel array: `$5D1F-$5D48` resets
    // eleven of the twelve arrays and leaves `$5850` alone, so the 0x3c garbage
    // seed would survive into the sweep and hand the fragment drawer sub-column
    // position 7 — a value the machine's own `$539F`/`$53AB` wrap makes
    // unreachable. Seed it the way the wrap leaves it.
    for offset in 0..14 {
        m.poke(SHR_BASE + offset, 3);
    }
    for offset in 0..HIRES_PAGE_SIZE as u16 {
        m.poke(HIRES_PAGE_BASE + offset, 0xa5);
    }
    m.button_down(0, false);
    m.button_down(1, false);
    m.set_paddle(0, 0.0);
    m.set_paddle(1, 0.0);

    let mut snap = m.domain_snapshot();
    snap.restart_pending = true;
    let mut page = Screen::from_page(&[0xa5; HIRES_PAGE_SIZE]).expect("a full page");
    assert_eq!(
        restart_step_with_page(
            &mut snap,
            RestartInput {
                keyboard: 0xd9,
                paddle_counts: [0, 0],
            },
            &mut page,
        ),
        RestartOutcome::Restarted,
        "the steer key did not restart"
    );

    let cells = page_cells();
    let mut drift: Vec<DriftFrame> = Vec::new();
    let mut state_diffs: Vec<(u32, Vec<String>)> = Vec::new();

    // The machine has not seen the key yet — it is still parked in the key loop,
    // and `run_frame` on frame 0 runs the whole transition (key loop pass,
    // `init_game`, reload tail, late-entry header, frame body) back to `MAIN`.
    m.key_down(0xd9);
    // The restart frame enters the body without the frame head, page-carrying.
    late_entry_step(&mut snap, LateEntryInput { x: 0xff, a: 0x34 });
    for frame in 0..span {
        let windows = flier_bmp_windows(&mut |addr| m.peek(addr), &snap.fliers);
        let legs = flier_leg_art(&mut |addr| m.peek(addr), &snap.fliers);
        {
            let mut page_frame = PageFrame::new(&mut page, &windows, &legs);
            if frame == 0 {
                update_game_with_screen(&mut snap, &mut page_frame, quiet_input());
            } else {
                tick_with_screen(&mut snap, &mut page_frame, quiet_input());
            }
        }
        let pc = m.run_frame(400_000);
        m.key_up();
        assert_eq!(
            pc, MAIN,
            "frame {frame}: the machine left the loop at ${pc:04X}"
        );
        let machine = m.domain_snapshot();
        let field_diff = diff_fields(&snap, &machine);
        if !field_diff.is_empty() {
            state_diffs.push((frame, field_diff));
        }
        let mut disagree: Vec<(u16, u16, u8, u8)> = Vec::new();
        for &(row, column, offset) in &cells {
            let machine_byte = m.peek(HIRES_PAGE_BASE + offset as u16);
            if machine_byte != page.page()[offset] {
                disagree.push((row, column, machine_byte, page.page()[offset]));
            }
        }
        if !disagree.is_empty() {
            let paras = (0..8u16)
                .map(|slot| {
                    let base = PARA_BASE + slot * 5;
                    [
                        m.peek(base),
                        m.peek(base + 1),
                        m.peek(base + 2),
                        m.peek(base + 3),
                        m.peek(base + 4),
                    ]
                })
                .filter(|record| record[0] != 0 || record[1] != 0)
                .collect();
            drift.push(DriftFrame {
                frame,
                cells: disagree,
                paras,
            });
        }
    }
    (drift, state_diffs)
}

/// The six bytes the no-chute para leg `$4BCB` paints: `$08` at the row its
/// four opening `INX` land on (the head, `$4BDB`), `$3E` one row lower
/// (`$4C41`), then `$4C8E` — the draw leg's collision-checked tail — with
/// `$5D`/`$1C`/`$14`/`$22`. All six sit in **one page column** on six
/// consecutive rows, which is why an un-modelled para shows up as exactly this
/// shape in a page diff.
const PARA_BODY_MASKS: [u8; 6] = [0x08, 0x3e, 0x5d, 0x1c, 0x14, 0x22];

/// Discovery probe for the post-restart sweep. Left ignored on purpose: it
/// prints the first drift frames with their witness, and the pinned test below
/// carries the reading.
#[test]
#[ignore = "P77k discovery: prints where the post-restart page first drifts"]
fn observe_the_post_restart_page_drift() {
    let (drift, state_diffs) = post_restart_sweep(240);
    println!("drift frames: {}", drift.len());
    for probe in drift.iter().take(8) {
        let rows: Vec<u16> = probe.cells.iter().map(|cell| cell.0).collect();
        let columns: Vec<u16> = probe.cells.iter().map(|cell| cell.1).collect();
        println!(
            "  frame {}: {} bytes, rows {:?}, columns {:?}, paras {:?}",
            probe.frame,
            probe.cells.len(),
            rows,
            columns,
            probe.paras
        );
        for (row, column, machine_byte, domain_byte) in probe.cells.iter().take(6) {
            println!(
                "    row {row} column {column}: machine {machine_byte:02X} domain {domain_byte:02X} xor {:02X}",
                machine_byte ^ domain_byte
            );
        }
    }
    println!("state-diff frames: {state_diffs:?}");
}

/// P77k headline: the page the restart **built** (P77j) stays the machine's page
/// byte for byte for fifty-one frames of live play, and the first byte that
/// moves is not a state bug — the state fields never disagree in the whole
/// sweep. It is a writer the domain does not have yet, and the witness pins
/// which one: the six bytes sit in one page column on six consecutive rows
/// starting four rows below the row the live free-falling paratrooper entered
/// the frame on, each exactly the machine's byte against a byte the domain left
/// untouched, with the `$4BCB` mask table (`$08/$3E/$5D/$1C/$14/$22`) as the
/// xor. So the drawer to build next is `draw_para_no_chute` and nothing else,
/// and its geometry — one column, six rows, entry row plus four — is not a
/// guess.
#[test]
fn the_post_restart_page_holds_until_a_paratrooper_draws_itself() {
    let (drift, state_diffs) = post_restart_sweep(240);
    assert!(
        state_diffs.is_empty(),
        "the domain state drifted at frames {:?}: {:?}",
        state_diffs.iter().map(|entry| entry.0).collect::<Vec<_>>(),
        state_diffs.first()
    );
    let probe = drift
        .first()
        .expect("no page drift in 240 frames would mean the para drawers are already modelled");
    assert_eq!(
        probe.frame,
        51,
        "first drift frame moved; earlier frames: {:?}",
        drift.iter().map(|entry| entry.frame).collect::<Vec<_>>()
    );
    assert_eq!(
        probe.cells.len(),
        PARA_BODY_MASKS.len(),
        "the first drift is {:?} — expected the six-byte para body",
        probe.cells
    );
    let no_chute: Vec<[u8; 5]> = probe
        .paras
        .iter()
        .filter(|record| record[0] & 0x80 != 0)
        .cloned()
        .collect();
    assert_eq!(
        no_chute,
        // status / old_status / x_column / y / old_y, read out of the machine at
        // that exact frame: one free-falling para (`$84` has bit 7 set, so the
        // leg that runs is `$4BCB`, not `$4BE0`), column 7, and it entered the
        // frame at row 14 — `old_y` is what `para_old_ypos` holds afterwards,
        // because `$4ADB` restacks the ypos it just advanced into `y`.
        [[0x84, 0x85, 7, 17, 14]],
        "the attribution needs exactly one free-falling para in the machine at the first drift"
    );
    let [status, old_status, column, _y, entry_row] = no_chute[0];
    for (index, &(row, page_column, machine_byte, domain_byte)) in probe.cells.iter().enumerate() {
        assert_eq!(
            (row, page_column),
            (
                u16::from(entry_row) + 4 + u16::try_from(index).expect("six rows fit a u16"),
                u16::from(column)
            ),
            "drift cell {index} is off the para's body column: status {status:02X} old {old_status:02X}"
        );
        assert_eq!(
            machine_byte,
            domain_byte ^ PARA_BODY_MASKS[index],
            "row {row} does not carry the $4BCB mask for offset {}",
            index + 4
        );
    }
}
