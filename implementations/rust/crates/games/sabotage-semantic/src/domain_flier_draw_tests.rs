//! P77i: the flier sprite drawer `$6368-$6417` — its two legs, hung on the
//! machine and on the domain from the **same record**.
//!
//! The flier rows carried 69.5% of what was left unexplained on the page after
//! P77h: eight seeds × 120 frames, **exactly 3,601 differing bytes per seed**, all
//! of them on rows 49-56, and the per-row shape (`215/226/236/577/596/587/597/567`)
//! did not move between seeds at all. That is the signature of a deterministic
//! drawer the domain does not run, not of a rule the domain gets wrong.
//!
//! This module runs the drawer and reproduces it. Both sides start from one
//! flier record:
//!
//! - the machine gets the record poked into `$4345,x` and executes the real
//!   instruction stream from `$6292` — the loop head, so the *prologue* that
//!   latches the zero-page pose and mirrors current into `old_*` runs too — down
//!   to `$6304`, the return address of the `$6301 jsr $6368`;
//! - the domain resolves the two art windows with [`flier_leg_art`] (the same
//!   resolver the page-carrying frame feeds [`PageFrame::flier_legs`]) and merges
//!   the two poses through [`Screen::flier_swing_pass`].
//!
//! The comparison is the **whole 8 KiB page**, on a patterned page rather than a
//! dark one, so an off-by-one column, a dropped guard, a wrong row stride or a
//! leg that erases where the machine only draws all shows up as a byte
//! difference somewhere the test is not looking.
//!
//! Fused arms are bypassed on purpose ([`step_instruction`]): `semantic_routines`
//! has an arm for `$6368` (and for `$628a`), and this test's claim is about what
//! the **instructions** do to the page. Their agreement with the instruction
//! stream is pinned separately, and already, by `routine_equiv_tests`.
//!
//! What stays out, and is the next batch's: the rotor rows 5-12 (the other 30.5%)
//! belong to a different drawer, and the legs are proven here **per slot**, not
//! as a long-run frame sequence — that is the eight-seed ledger below.

use crate::domain_shrapnel_draw_tests::{page_bytes, pattern_byte};
use crate::domain_tick_frame_tests::boot_quiet_game;
use crate::flier_windows::flier_leg_art;
use crate::{generated, SemanticMachine};
use sabotage_domain::{
    Flier, FlierPose, Screen, FLIER_SLOTS, FLIER_SUB_IMAGE, HIRES_PAGE_BASE, HIRES_PAGE_SIZE,
};

/// `$4345`: the flier records, stride `$0A`, four slots.
const FLIER_BASE: u16 = 0x4345;
/// `$6292`: the per-slot loop head — X is the record offset, and the prologue's
/// latches and mirrors are the first thing it runs.
const SLOT_HEAD: u16 = 0x6292;
/// `$628A`: the routine entry, which additionally zeroes `$6429`/`$42D5`/`$7D`.
const ROUTINE_ENTRY: u16 = 0x628a;
/// `$6304`: the return address of the `$6301 jsr $6368` — the first pc that is
/// only reachable once the drawer's `rts` has run, and still *before* any of the
/// velocity integration at `$6304+`.
const POST_DRAWER: u16 = 0x6304;
/// The record footprint: four slots × 10 bytes.
const RECORD_SPAN: u16 = (FLIER_SLOTS as u16) * 10;

/// One instruction, through the generated stream with the generic interpreter
/// behind it — the path [`crate::SemanticMachine::step`] would take if no fused
/// arm matched `pc`.
fn step_instruction(m: &mut SemanticMachine) {
    if !generated::dispatch(&mut m.cpu, &mut m.bus) {
        m.cpu.step(&mut m.bus);
    }
}

/// Step the instruction stream until `pc` reaches `target`.
fn step_until(m: &mut SemanticMachine, target: u16, cap: u32) -> u32 {
    let mut steps = 0u32;
    while m.cpu.pc != target {
        step_instruction(m);
        steps += 1;
        assert!(
            steps < cap,
            "never reached ${target:04X} within {cap} instructions; pc is ${:04X}",
            m.cpu.pc
        );
    }
    steps
}

/// Field order as `$6292` reads it: `+0 old_status` (`$6294`), `+1 old_y`
/// (`$62E7`), `+2 old_x_column` (`$62F4`), `+3 old_x_pixel` (`$62C5`), `+4
/// status` (`$62A4`), `+5 y` (`$62EC`), `+6 x_column` (`$62F9`), `+7 x_pixel`
/// (`$62D4`), `+8 x_velocity` (`$6307`), `+9 y_velocity` (`$633D`).
fn poke_flier(m: &mut SemanticMachine, slot: usize, f: &Flier) {
    let base = FLIER_BASE + slot as u16 * 10;
    for (field, value) in [
        (0u16, f.old_status),
        (1, f.old_y),
        (2, f.old_x_column),
        (3, f.old_x_pixel),
        (4, f.status),
        (5, f.y),
        (6, f.x_column),
        (7, f.x_pixel),
        (8, f.x_velocity),
        (9, f.y_velocity),
    ] {
        m.poke(base + field, value);
    }
}

fn peek_flier(m: &SemanticMachine, slot: usize) -> Flier {
    let base = FLIER_BASE + slot as u16 * 10;
    let at = |field: u16| m.peek(base + field);
    Flier {
        old_status: at(0),
        old_y: at(1),
        old_x_column: at(2),
        old_x_pixel: at(3),
        status: at(4),
        y: at(5),
        x_column: at(6),
        x_pixel: at(7),
        x_velocity: at(8),
        y_velocity: at(9),
    }
}

/// A pose pair worth drawing: helicopter art (`status 2`) by default, distinct
/// old/current poses so the two legs land on different rows and columns.
fn pose(old_status: u8, status: u8, old_y: u8, y: u8, old_column: u8, column: u8) -> Flier {
    Flier {
        old_status,
        old_y,
        old_x_column: old_column,
        old_x_pixel: 3,
        status,
        y,
        x_column: column,
        x_pixel: 4,
        x_velocity: 0x08,
        y_velocity: 0x80,
    }
}

/// Run one fixture through the machine and the domain, and require the whole
/// page to agree.
///
/// `stores` is the store count read off the listing by hand — for one leg, the
/// rows whose table address is a page line times the columns `cpy #$26` lets
/// through — and it is checked against the domain's own answer, never against
/// the page: on a parity surface two overlapping legs cancel, so "bytes stored"
/// and "bytes changed" are different measurements and only the first is what
/// `$6368` does.
///
/// The return value is how many page bytes the **machine** left changed, which is
/// what the caller's `painted`/`net zero` expectations are about.
///
/// `full_entry` sends `pc` to `$628A` instead of `$6292` — only meaningful for
/// slot 0, where the entry's `ldx #$00` is the value the loop head expects.
#[track_caller]
fn assert_page_matches(
    label: &str,
    slot: usize,
    record: &Flier,
    stores: usize,
    full_entry: bool,
) -> usize {
    let mut m = boot_quiet_game(0);
    // A page that is neither dark nor blank: if the domain's leg writes one byte
    // somewhere the machine's does not, an XOR difference survives.
    for k in 0..HIRES_PAGE_SIZE {
        m.poke(
            HIRES_PAGE_BASE + k as u16,
            pattern_byte(HIRES_PAGE_BASE + k as u16),
        );
    }
    for addr in FLIER_BASE..FLIER_BASE + RECORD_SPAN {
        m.poke(addr, 0);
    }
    poke_flier(&mut m, slot, record);

    let pre = page_bytes(&m);
    let at_entry = peek_flier(&m, slot);
    assert_eq!(&at_entry, record, "{label}: the poke is the record");
    // Resolve the art before the run: the routine writes no art table, but a
    // resolver that read a byte the run had since changed would not be the
    // resolver a frame gets, and a frame resolves before it paints.
    let legs = {
        let mut read = |addr| m.peek(addr);
        flier_leg_art(&mut read, &[at_entry; FLIER_SLOTS])
    };
    let mut predicted = Screen::from_page(&pre).expect("a page is always a whole page");
    let legs = &legs[slot];
    let erase = (at_entry.old_status != 0).then_some(FlierPose {
        row: at_entry.old_y,
        column: at_entry.old_x_column,
        art: &legs.erase,
    });
    let draw = (at_entry.status != 0).then_some(FlierPose {
        row: at_entry.y,
        column: at_entry.x_column,
        art: &legs.draw,
    });
    let leg_stores = predicted.flier_swing_pass(erase, draw);

    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    m.cpu.sp = 0xfd;
    m.cpu.x = if full_entry { 0 } else { slot as u8 * 10 };
    m.cpu.pc = if full_entry { ROUTINE_ENTRY } else { SLOT_HEAD };
    let steps = step_until(&mut m, POST_DRAWER, 20_000);
    assert!(
        steps > 100,
        "{label}: ${steps} instructions is too few to have walked ten rows"
    );

    let machine = page_bytes(&m);
    assert_eq!(
        predicted.page(),
        &machine[..],
        "{label}: slot {slot} whole page after one drawer call"
    );
    assert_eq!(
        leg_stores, stores,
        "{label}: stores performed, counted from the guard and the walk"
    );
    machine
        .iter()
        .zip(pre.iter())
        .filter(|(after, before)| after != before)
        .count()
}

/// The load-bearing case: both legs open, each at its own pose, each reading its
/// own art window. Also the case a single resolved sprite cannot express — the
/// erase leg reads `flier_addrs[old_status] + flier_bmp_off[old_x_pixel]` and the
/// draw leg `flier_addrs[status] + flier_bmp_off[x_pixel]`, so the two legs merge
/// **different bytes** at **different rows** in one call.
#[test]
fn one_drawer_call_is_two_legs_at_two_poses() {
    // Two legs, ten in-table rows each, four unguarded columns each.
    let changed = assert_page_matches(
        "both legs, helicopter art",
        0,
        &pose(2, 2, 60, 64, 8, 9),
        /* stores */ 80,
        /* full_entry */ true,
    );
    assert_ne!(changed, 0, "the fixture must move the page");
}

/// The machine's two gates are independent, and one record exercises each
/// closing on its own: a retiring record (`status == 0`) erases without drawing,
/// a freshly created one (`old_status == 0`) draws without erasing.
#[test]
fn the_two_legs_gate_independently() {
    for (label, record) in [
        ("retiring — erase only", pose(2, 0, 60, 64, 8, 9)),
        ("just created — draw only", pose(0, 6, 60, 64, 8, 9)),
    ] {
        // One open leg: ten rows x four columns = 40 stores, not 80.
        let changed = assert_page_matches(label, 0, &record, /* stores */ 40, false);
        assert_ne!(changed, 0, "{label}: one open leg must still move the page");
    }
    // …and a record that is dead on both sides is not a drawer at all.
    let changed = assert_page_matches(
        "dead both sides",
        0,
        &pose(0, 0, 60, 64, 8, 9),
        /* stores */ 0,
        false,
    );
    assert_eq!(changed, 0, "a dead record must not touch the page");
}

/// `$63B2`/`$63BD`/`$63C8`/`$63D3` and the draw leg's four: **every byte store**
/// is preceded by `cpy #$26`/`bcs`, so a leg starting at column 36 paints columns
/// 36 and 37 and drops 38 and 39, and a leg starting at 38 or 39 paints nothing
/// at all. Three-quarter-page sprites are normal here: the drawer's own bound,
/// separate from any other family's protected columns.
#[test]
fn page_columns_38_and_39_are_immune_to_fliers() {
    // Erase from 36 keeps columns 36 and 37 (2 x 10 rows); draw from 37 keeps
    // only 37 (1 x 10), so 30 stores — of which the seven rows where the two
    // legs share column 37 cancel on the page.
    let changed = assert_page_matches(
        "erase from 36, draw from 37",
        0,
        &pose(4, 4, 55, 58, 36, 37),
        /* stores */ 30,
        false,
    );
    assert_ne!(changed, 0, "columns 36/37 still take the first two bytes");
    let changed = assert_page_matches(
        "both legs inside the immune pair",
        0,
        &pose(4, 8, 55, 58, 38, 39),
        /* stores */ 0,
        false,
    );
    assert_eq!(
        changed, 0,
        "columns 38/39 are guarded byte by byte, so nothing may change"
    );
}

/// The guard is a `cpy` on a **byte** register that `iny` steps, so a leg started
/// near 255 rolls 255→0 and its last two bytes land at columns 0 and 1 of the
/// same line — inside the guard, because the guard only ever sees the wrapped
/// value. No flier is played into that column, but a domain that clamped instead
/// of wrapping would answer differently here, so the machine answers it once.
#[test]
fn a_column_byte_wraps_into_the_window_rather_than_clamping() {
    // Erase from 254: 254 and 255 fail the guard, then `iny` rolls to 0 and 1,
    // which pass — 2 columns x 10 rows. Draw from 255: 255 fails, 0/1/2 pass —
    // 3 x 10. The guard never sees the unwrapped column, so it cannot stop this.
    let changed = assert_page_matches(
        "wrapped column",
        0,
        &pose(2, 2, 70, 71, 254, 255),
        /* stores */ 50,
        false,
    );
    assert_ne!(
        changed, 0,
        "254/255 are guarded away but the wrap reaches columns 0 and 1"
    );
}

/// `$6390`/`$6397` index the row tables with the `$7E` byte and never check it,
/// and the leg walks ten rows: a pose started near the bottom of the table runs
/// off it. Past [`sabotage_domain::HIRES_ROWS`] the high byte keeps reading the
/// **low** table (the two butt together at `$4E1E`), which lands the store off
/// the page — so the leg paints its in-table rows and the rest goes nowhere this
/// page can see. Pinned rather than asserted, because whether those rows come
/// back is the difference between a leg that skips and a leg that clamps.
#[test]
fn rows_past_the_line_table_walk_off_the_page() {
    // Erase rows 187..196 keep 187-191 (5 rows x 4 columns); draw rows 190..199
    // keep 190 and 191 (2 x 4). 28 stores, and the eight rows that walk off the
    // table store nothing at all.
    let changed = assert_page_matches(
        "legs straddling the table's last row",
        0,
        &pose(6, 6, 187, 190, 12, 13),
        /* stores */ 28,
        false,
    );
    assert_ne!(
        changed, 0,
        "rows 187-191 are real page rows; only 192 and past leave the page"
    );
}

/// Bomber art (`status 6`/`8`) at the far end of the sub-image table
/// (`flier_bmp_off[6] = $F0` = 240), plus the slot arithmetic: entering at the
/// loop head with `X = $1E` is slot 3, and slots 0-2 stay dead so their closed
/// legs prove the routine walks them without painting.
#[test]
fn a_late_slot_walks_with_the_tables_it_indexes() {
    let changed = assert_page_matches(
        "slot 3, bomber art, last sub-image",
        3,
        &pose(8, 6, 80, 84, 20, 21),
        /* stores */ 80,
        /* full_entry */ false,
    );
    assert_ne!(changed, 0, "slot 3's legs must move the page");
    // Slot 1 through the same law, so the record offset is not tested once.
    let changed = assert_page_matches(
        "slot 1, bomber art",
        1,
        &pose(6, 8, 40, 43, 30, 31),
        /* stores */ 80,
        false,
    );
    assert_ne!(changed, 0, "slot 1's legs must move the page");
}

/// The page is a parity surface, and the drawer relies on it: the same pose twice
/// is a no-op, which is exactly what makes the erase leg work — it re-merges last
/// frame's pixels rather than "clearing a rectangle". Old and current identical is
/// the degenerate draw/erase coincidence, and the whole 8 KiB must come back
/// byte-for-byte.
#[test]
fn the_same_pose_twice_returns_the_page() {
    let mut record = pose(2, 2, 66, 66, 14, 14);
    record.old_x_pixel = record.x_pixel;
    let changed = assert_page_matches(
        "erase and draw at one pose",
        0,
        &record,
        /* stores */ 80,
        false,
    );
    assert_eq!(
        changed, 0,
        "80 stores happened and the page came back byte for byte: the drawer erases          by re-merging, not by clearing"
    );
}

/// The art is 10 rows × 4 columns and nothing else: the drawer reads
/// `($76),Y`/`($7B),Y` with Y stepping by four and exits on `$6410 cpy #$26`, so
/// 40 bytes is the whole sprite and the row count is not a table the game keeps.
#[test]
fn the_sub_image_is_exactly_ten_rows_of_four() {
    assert_eq!(
        FLIER_SUB_IMAGE,
        sabotage_domain::FLIER_ART_ROWS * 4,
        "the art width the legs walk is the sub-image the parity tests read"
    );
    assert_eq!(
        usize::from(sabotage_domain::FLIER_PAGE_COLUMN_LIMIT),
        sabotage_domain::FLIER_SUB_IMAGE - 2,
        "the loop's exit bound and the store guard are the same $26, and the \
         sprite is a 10x4 block, not a strip"
    );
}
