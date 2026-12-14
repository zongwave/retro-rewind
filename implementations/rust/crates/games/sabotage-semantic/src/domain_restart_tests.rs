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

use crate::{SemanticMachine, KEYLOOP};
use sabotage_domain::{
    restart_step, restart_step_with_page, RestartInput, RestartOutcome, Screen, HIRES_PAGE_BASE,
    HIRES_PAGE_SIZE,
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
