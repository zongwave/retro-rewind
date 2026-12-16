//! P74d-2: the `$42F5` kill scan inside the machine's frame — `bomb_frame_with_screen_and_scan`
//! ⇄ one `step()` of the fused `$69D6` arm, with a record live in the window.
//!
//! P74d-1 put the leg's scan (`$6AC9-$6B1C`) into the domain's frame and pinned
//! its four consequences with domain-only unit tests. Those tests read the
//! disassembly; nothing here does. Every case below seeds a record into the same
//! bytes the leg reads (`$42F5`, status/pixel/row at offsets 0/1/3 of a five-byte
//! record, and the `$431D` twin a kill zeroes), runs one machine frame, and
//! compares everything that frame can leave behind — the full 8 KiB page, both
//! bomb records, the shrapnel block, the RNG, the scan cursor, `$42E8`, the score
//! and the sound pair — plus the window itself.
//!
//! The shape of the claim is that a kill is **not a separate phase**. It happens
//! between two merged bytes of one sprite, and everything after it in the same
//! frame is written by a record that has just been retired under a gate that
//! already passed: the count in `$6CD7`, the `old_status` mirror taken before the
//! draw, the motion that re-reads `$6B51` for its direction, the detonation check
//! that reads the `$81` the kill itself raised. Each of those has its own case
//! below, and one case (`one_record_can_kill_both_slots_…`) exists because the
//! two entries differ in *ordering*: a burst in the middle of the passes spends
//! the shared RNG, score and sound ahead of the next slot's work, so only the
//! machine's per-slot interleaving says which burst got which RNG value.
//!
//! What stays out, unchanged from the module whose harness this is: who owns the
//! window's bytes (the leg walks them at stride five where the domain's shells are
//! nine bytes wide, so `ScanRecord` stays an argument rather than a second set of
//! shell records), anything outside this routine that reads or writes them, the
//! erase pass's contacts (they reach the leg but `$7F` is clear, so they neither
//! raise `$81` nor scan), and every other screen writer the machine has.

use crate::domain_bomb_frame_tests::{
    assert_window_matches, machine_frame, scan_window_from_machine, sprite_bytes, Case, DomainSide,
    Seed, Slot, Triple, BOMB_COUNT, FRAME_ENTRY, GUN_TIMER, PULLED_RETURN, RETURN_STUB,
    SCAN_STRIDE, SCAN_TWIN, SHELL_WINDOW, STATUS,
};
// 【P199e】the routine-level placement witness: the census recorder and the three sites
// its claims are named by.
use crate::domain_rng_arrival_tests::{
    Ridden, BURST_RNG_HI_SITE, BURST_RNG_LO_SITE, SCORE_XOR_SITE,
};
use crate::SemanticMachine;
use sabotage_domain::rules::BOMB_IMAGES;
use sabotage_domain::{
    hires_line, x_pixel_mask, x_pixel_to_column, Bcd16, BombKill, BombScanFrame, BombScanWindow,
    RngWriter, BOMB_DX, SCORE_DIGITS, SCORE_FIRST_COLUMN, SCORE_FIRST_ROW, SCORE_GLYPHS,
    SCORE_GLYPH_ROWS, SHRAPNEL_SLOTS,
};

/// The standing fixture: one fresh bomb at `(100, 20)` in sprite frame 0, whose
/// first merged byte is `$b8` — pixel bits `3..=5` in the left column, so the
/// scan's pixel gate can pass — at `row_off` 0.
pub(crate) const ROW: u8 = 100;
pub(crate) const COL: u8 = 20;
pub(crate) const SPRITE: u8 = 0;
pub(crate) const ROW_OFF: u8 = 0;
/// The record's own bytes, so the assertions read as addresses and not as the
/// domain's field names.
const RECORD_STATUS: u16 = SHELL_WINDOW;
/// `$5896 + slot`: the shrapnel status array, to count the bursts a frame spent.
const SHRAPNEL_STATUS: u16 = 0x5896;
const SCORE_LO: u16 = 0x42eb;
const SCORE_HI: u16 = 0x42ec;
const SOUND_NUM: u16 = 0x6cd5;
const SOUND_CTR: u16 = 0x6cd6;
/// `$6B4B`/`$6B4D`/`$6B4F + slot`: the old-frame/old-column/old-row triple the
/// erase pass walks. Read **after** a frame, it is the triple that frame's draw
/// pass merged (the motion step mirrors the drawn position into these fields), so
/// it is also the address the next frame's erase pass will use.
const OLD_FRAME: u16 = 0x6b4b;
const OLD_COL: u16 = 0x6b4d;
const OLD_ROW: u16 = 0x6b4f;
/// `$6B49 + slot`: the status mirror `$69FF` takes **before** the draw pass, which
/// is why a bomb killed mid-draw still owes next frame's erase.
const MIRROR: u16 = 0x6b49;

/// The sprite byte the leg merges for `sprite` at `row_off`, on the left (`side`
/// 0) or right (`side` 1) column.
pub(crate) fn sprite_byte(sprite: u8, row_off: u8, side: u8) -> u8 {
    BOMB_IMAGES[usize::from(sprite)][usize::from(row_off) * 2 + usize::from(side)]
}

/// The page byte that sprite byte is about to be XORed onto.
pub(crate) fn page_byte(row: u8, col: u8, row_off: u8, side: u8) -> u16 {
    hires_line(row.wrapping_add(row_off)) + u16::from(col) + u16::from(side)
}

/// The row the scan's second gate tests for a contact on `row_off`: `$6A9C inc $77`
/// runs before the merge, so it is one past the row whose byte was merged.
pub(crate) fn scanned_row(row: u8, row_off: u8) -> u8 {
    row.wrapping_add(row_off).wrapping_add(1)
}

/// A pixel in `column` whose `$4FF6` mask overlaps `byte`, so the scan's last gate
/// can pass. `None` when the byte carries no pixel bit at all — which is exactly
/// the right-hand column of these sprites, whose bytes are `$80` and up.
pub(crate) fn overlapping_pixel(column: u8, byte: u8) -> Option<u8> {
    (0..7u8).find(|bit| byte & (1u8 << bit) != 0).map(|bit| {
        let pixel = u16::from(column - 1) * 7 + u16::from(bit);
        assert_eq!(x_pixel_to_column(pixel), column);
        assert_eq!(x_pixel_mask(pixel), 1u8 << bit);
        u8::try_from(pixel).expect("a pixel below 280 fits the record's byte")
    })
}

/// The record window as one array of addresses, for the byte-level assertions.
fn record_field(slot: u16, offset: u16) -> u16 {
    SHELL_WINDOW + slot * SCAN_STRIDE + offset
}

/// `x_hi` and `x_lo` ($6B55 / $6B53) as one number, so a motion assertion can
/// say "moved right" without re-deriving the sub-pixel carry: seven sub-steps per
/// column, which is the wrap the record's own integration uses.
const X_HI: u16 = 0x6b55;
const X_LO: u16 = 0x6b53;

fn position(m: &SemanticMachine, slot: u16) -> i32 {
    i32::from(m.peek(X_HI + slot)) * 7 + i32::from(m.peek(X_LO + slot))
}

/// How many shrapnel slots the frame left live, counted off the machine.
///
/// Not a count of bursts: one `add_shrapnel` call allocates as many fragments as
/// its count table and the RNG say (`$52E6` down to zero), so a burst leaves
/// several slots live, and a frame with two bursts can land on any total. The
/// number is read, never asserted to be one.
fn live_fragments(m: &SemanticMachine) -> usize {
    (0..SHRAPNEL_SLOTS)
        .filter(|slot| m.peek(SHRAPNEL_STATUS + u16::try_from(*slot).expect("14 slots")) != 0)
        .count()
}

/// The page bytes a live record is responsible for, measured on the machine.
///
/// One run with the case's seeded window, one run of the same case with the window
/// dark, both frames whole: wherever the two pages disagree, a record in the window
/// is what caused it. That set is the point of this function — the page writer it
/// describes is named in [`a_kill_writes_the_page_too_and_the_scoreboard_drew_it`]: the
/// **scoreboard redraw** the kill's `+$19` pays for (`increase_score $5BB8` →
/// `do_draw_score $5C12`), which is neither the kill tail nor the shrapnel pass —
/// P74d-2 named the shrapnel pass and P74e measured it away. That case is also where
/// the set earns its keep now: the domain reproduces these addresses through its own
/// [`Screen::score_pass`](sabotage_domain::Screen::score_pass)
/// and the page is compared with nothing excused.
#[must_use]
fn record_page_debris(case: &Case) -> Vec<u16> {
    let mut armed = case.boot();
    machine_frame(&mut armed);
    let mut dark = case.boot_control();
    machine_frame(&mut dark);
    (0x2000..0x4000u16)
        .filter(|addr| armed.peek(*addr) != dark.peek(*addr))
        .collect()
}

/// Run one machine frame and one domain frame from the same RAM, with the case's
/// records seeded, and compare everything that frame can leave behind.
///
/// **No page byte is excused.** P74d-2 scoped out the page bytes the seeded record
/// caused (via [`record_page_debris`]) because the domain had no model of the writer
/// behind them; P74e named that writer — the scoreboard redraw the kill's `+$19`
/// pays for, `increase_score`/`$5BB8` → `do_draw_score`/`$5C12` — and
/// [`Screen::score_pass`](sabotage_domain::Screen::score_pass) reproduces it, so
/// every case here now runs on the unscoped, whole-page compare. The debris count is
/// still measured and still reported, because it is what a regression shows up as.
#[must_use]
fn lockstep(case: &Case, context: &str) -> (SemanticMachine, BombScanOutcome) {
    let debris = record_page_debris(case);
    let mut m = case.boot();
    let mut domain = DomainSide::from_machine(&m);
    let mut window = scan_window_from_machine(&m);
    let frame = domain.frame_with_scan(&mut window);
    machine_frame(&mut m);
    domain.assert_matches(&m, context);
    domain.assert_count_and_latch(&m, frame.active_count, context);
    assert_window_matches(&window, &m, context);
    let outcome = BombScanOutcome {
        frame,
        score: (m.peek(SCORE_LO), m.peek(SCORE_HI)),
        sound: [m.peek(SOUND_NUM), m.peek(SOUND_CTR)],
        fragments: live_fragments(&m),
        debris: debris.len(),
    };
    (m, outcome)
}

/// What a lockstepped frame is allowed to have spent, read off the machine.
#[derive(Debug)]
struct BombScanOutcome {
    frame: BombScanFrame,
    score: (u8, u8),
    sound: [u8; 2],
    /// Live shrapnel slots after the frame, counted off the machine.
    fragments: usize,
    /// Page bytes the machine attributes to the seeded record rather than to the
    /// bomb's own drawing. Zero means the page compared in full.
    debris: usize,
}

#[test]
fn a_kill_in_the_draw_is_a_byte_for_byte_frame() {
    // One record, matching the first byte the armed pass merges. Everything the
    // kill costs shows up on both sides at once, and nothing else moves.
    let byte = sprite_byte(SPRITE, ROW_OFF, 0);
    assert_ne!(
        byte & 0x7f,
        0,
        "the fixture needs pixel bits in the left byte"
    );
    let pixel = overlapping_pixel(COL, byte).expect("the left byte carries a pixel bit");
    let case = Case::new([Slot::fresh(Triple::new(ROW, COL, SPRITE)), Slot::IDLE])
        .lit(vec![(page_byte(ROW, COL, ROW_OFF, 0), 0x01)])
        .scan(&[Seed::armed(0, scanned_row(ROW, ROW_OFF), pixel)]);
    let (m, out) = lockstep(&case, "killed mid-draw by the record in slot 0");

    assert_eq!(
        out.frame.killed(),
        &[BombKill {
            bomb_slot: 0,
            scan_slot: 0,
        }][..],
        "the leg retired the bomb on this record"
    );
    assert_eq!(m.peek(STATUS), 0, "a kill retires $6B51 immediately");
    assert_eq!(
        m.peek(MIRROR),
        1,
        "$6B49 holds the status the gate read, so next frame's erase pass still owes \
         this bomb a sprite"
    );
    assert_eq!(
        m.peek(BOMB_COUNT),
        1,
        "the killed bomb is still counted: inc $6CD7 follows the jsr, and the gate at \
         $69FF passed before the kill"
    );
    assert_eq!(m.peek(SCAN_TWIN), 0, "$6B01 zeroed the record's twin");
    assert_ne!(
        m.peek(RECORD_STATUS),
        0,
        "and zeroed nothing else: the record itself stays live"
    );
    assert_eq!(
        out.score,
        (0x61, 0x09),
        "the kill paid +$19 to the score (BCD, so $42 + $19 = $61)"
    );
    assert_eq!(
        out.sound,
        [6, 0],
        "and parked the sound pair on the bomb effect's first step"
    );
    assert_ne!(out.fragments, 0, "the kill's tail allocated no fragments");
    assert!(
        out.frame.video_contact[0],
        "$6AD8 raises the flag before the scan, so a kill is always a contact"
    );
}

#[test]
fn the_leg_keeps_merging_after_a_kill() {
    // The kill is inside the merge loop, not a branch out of it: the seven bytes
    // after the one that killed still land where the sprite says, which is what
    // makes the next frame's erase pass remove a whole sprite rather than a
    // three-row fragment of one.
    let pixel = overlapping_pixel(COL, sprite_byte(SPRITE, ROW_OFF, 0)).expect("fixture");
    let mut m = Case::new([Slot::fresh(Triple::new(ROW, COL, SPRITE)), Slot::IDLE])
        .lit(vec![(page_byte(ROW, COL, ROW_OFF, 0), 0x01)])
        .scan(&[Seed::armed(0, scanned_row(ROW, ROW_OFF), pixel)])
        .boot();
    machine_frame(&mut m);
    for row_off in 0..4u8 {
        for side in 0..2u8 {
            let initial = if row_off == ROW_OFF && side == 0 {
                0x01
            } else {
                0
            };
            assert_eq!(
                m.peek(page_byte(ROW, COL, row_off, side)),
                sprite_byte(SPRITE, row_off, side) ^ initial,
                "row {row_off} column offset {side} did not survive the kill"
            );
        }
    }
}

#[test]
fn one_row_off_either_side_is_not_a_kill() {
    // $6AEA cpy $77 is an equality, and $77 was stepped once per row: the row that
    // kills is exactly one past the row whose byte merged, so a record on the row
    // merged or two past it is a contact with nothing else attached.
    let pixel = overlapping_pixel(COL, sprite_byte(SPRITE, ROW_OFF, 0)).expect("fixture");
    for (delta, note) in [(0u8, "the row it merged"), (2u8, "two past it")] {
        let row = scanned_row(ROW, ROW_OFF)
            .wrapping_add(delta)
            .wrapping_sub(1);
        let context = format!("record on row {row} ({note})");
        let case = Case::new([Slot::fresh(Triple::new(ROW, COL, SPRITE)), Slot::IDLE])
            .lit(vec![(page_byte(ROW, COL, ROW_OFF, 0), 0x01)])
            .scan(&[Seed::armed(0, row, pixel)]);
        let (m, out) = lockstep(&case, &context);
        assert!(out.frame.killed().is_empty(), "{context}: killed anyway");
        assert_eq!(m.peek(STATUS), 1, "{context}: the bomb was retired anyway");
        assert_eq!(
            m.peek(SCAN_TWIN),
            0xff,
            "{context}: the twin was zeroed anyway"
        );
        assert!(
            out.frame.video_contact[0],
            "{context}: the contact itself should have been reported"
        );
        assert_eq!(
            out.fragments, 0,
            "{context}: a non-kill allocated fragments"
        );
        assert_eq!(out.debris, 0, "{context}: a non-kill still moved the page");
    }
}

#[test]
fn a_right_column_contact_raises_the_flag_and_never_kills() {
    // The right byte of these sprites is $80: colour, no pixel. $7C carries it to
    // $6AFB, where and-ing the record's $4FF6 mask (bits 0..=6 only) can only give
    // zero — so the flag goes up and the record survives, even with the row and the
    // column both matching.
    assert_eq!(
        overlapping_pixel(COL + 1, sprite_byte(SPRITE, ROW_OFF, 1)),
        None,
        "the fixture needs the right byte to carry no pixel bit"
    );
    let pixel = overlapping_pixel(COL + 1, 0x01).expect("a page pixel has one");
    let case = Case::new([Slot::fresh(Triple::new(ROW, COL, SPRITE)), Slot::IDLE])
        .lit(vec![(page_byte(ROW, COL, ROW_OFF, 1), 0x01)])
        .scan(&[Seed::armed(0, scanned_row(ROW, ROW_OFF), pixel)]);
    let (m, out) = lockstep(&case, "a contact on the colour-only column");
    assert!(out.frame.killed().is_empty(), "a colour byte killed");
    assert!(
        out.frame.video_contact[0],
        "and still did not report the contact it made"
    );
    assert_eq!(m.peek(STATUS), 1, "the bomb survived the contact");
    assert_eq!(
        m.peek(SCAN_TWIN),
        0xff,
        "and the record's twin survived with it"
    );
}

#[test]
fn a_record_whose_twin_is_already_zero_still_kills() {
    // Nothing reads $431D as a gate: the scan walks status, row, column and mask,
    // and only the kill writes the twin. So a zero there is an outcome, never a
    // reason to skip — which is what lets one record kill more than once.
    let pixel = overlapping_pixel(COL, sprite_byte(SPRITE, ROW_OFF, 0)).expect("fixture");
    let case = Case::new([Slot::fresh(Triple::new(ROW, COL, SPRITE)), Slot::IDLE])
        .lit(vec![(page_byte(ROW, COL, ROW_OFF, 0), 0x01)])
        .scan(&[Seed::spent(0, scanned_row(ROW, ROW_OFF), pixel)]);
    let (_m, out) = lockstep(&case, "a record whose $431D byte was already zero");
    assert_eq!(out.frame.kill_count, 1, "the spent twin skipped the kill");
    assert_eq!(out.score, (0x61, 0x09), "and the score was not paid");
}

#[test]
fn a_killed_left_falling_bomb_takes_its_last_frame_right() {
    // $6A20 re-reads $6B51 for the direction *after* the draw, and a kill has just
    // written zero there. Two runs of one record: an unmatched row leaves the sign
    // bit alone and the bomb falls left as ever; the matching row kills it and its
    // last frame moves right by the same step.
    let pixel = overlapping_pixel(COL, sprite_byte(SPRITE, ROW_OFF, 0)).expect("fixture");
    let lit = vec![(page_byte(ROW, COL, ROW_OFF, 0), 0x01)];
    let step = i32::from(BOMB_DX[1]);
    let dropped = || {
        Case::new([
            Slot::falling_left(Triple::new(ROW, COL, SPRITE)),
            Slot::IDLE,
        ])
        .lit(lit.clone())
    };

    let control_case = dropped().scan(&[Seed::armed(0, scanned_row(ROW, ROW_OFF) + 1, pixel)]);
    let start = position(&control_case.boot(), 0);
    let (control, control_out) = lockstep(&control_case, "a left-falling bomb nobody killed");
    assert_eq!(control_out.frame.kill_count, 0, "the control was killed");
    assert_eq!(
        control_out.score,
        (0x42, 0x09),
        "the control paid a kill's score"
    );
    assert_eq!(control.peek(STATUS), 0x81, "the control must stay live");
    assert_eq!(
        position(&control, 0),
        start - step,
        "an untouched left-falling bomb moves left by one step"
    );

    let killed_case = dropped().scan(&[Seed::armed(0, scanned_row(ROW, ROW_OFF), pixel)]);
    let (killed, out) = lockstep(&killed_case, "a left-falling bomb killed mid-draw");
    assert_eq!(out.frame.kill_count, 1, "the fixture lost its kill");
    assert_eq!(killed.peek(STATUS), 0, "the kill retired it");
    assert_eq!(
        position(&killed, 0),
        start + step,
        "and the motion that still ran read the zeroed status, so its last frame went \
         right instead of left"
    );
}

#[test]
fn a_kill_in_the_contact_band_detonates_the_bomb_a_second_time() {
    // At `$9B` and below the detonation check reads the `$81` the kill itself
    // raised, and the check runs on the record the kill just retired: the frame
    // spends two bursts — the kill's tail and the detonation's — but pays for one,
    // since the detonation tail adds no score and writes no sound.
    let row: u8 = 0x9c;
    let pixel = overlapping_pixel(COL, sprite_byte(SPRITE, ROW_OFF, 0)).expect("fixture");
    let case = Case::new([Slot::fresh(Triple::new(row, COL, SPRITE)), Slot::IDLE])
        .lit(vec![(page_byte(row, COL, ROW_OFF, 0), 0x01)])
        .scan(&[Seed::armed(0, scanned_row(row, ROW_OFF), pixel)]);
    let (m, out) = lockstep(&case, "killed at row $9C, inside the contact band");
    assert_eq!(out.frame.kill_count, 1, "the kill happened");
    assert!(
        out.fragments >= 2,
        "the two bursts did not each allocate: {out:?}"
    );
    assert!(out.debris > 0, "and the frame drew no page debris at all");
    assert_eq!(
        out.score,
        (0x61, 0x09),
        "the detonation added nothing to the kill's +$19"
    );
    assert_eq!(out.sound, [6, 0], "and wrote no sound of its own");
    assert_eq!(
        m.peek(GUN_TIMER),
        0xff,
        "$42E8 leaves this frame armed with $FF and nothing else: the tail that spends          it (`$41E8`, whose `$FF` edge runs `explode_gun` and reloads $64) is a separate          entry of the main loop, not part of the `$69D6` arm, so both sides leave the          timer armed and the spend belongs to a later frame"
    );
}

#[test]
fn one_record_can_kill_both_slots_at_the_same_triple() {
    // Two bombs drawn at one triple, one live record. The leg scans per contacted
    // byte and the record is never retired, so both slots die on it — and the order
    // matters: slot 0's burst spends the RNG, the score add and the sound pair
    // before slot 1's kill runs, which is exactly why this entry interleaves by slot
    // instead of sweeping phases. The byte-for-byte compare is the witness; the
    // kills list says which record each slot died on.
    let pixel = overlapping_pixel(COL, sprite_byte(SPRITE, ROW_OFF, 0)).expect("fixture");
    let case = Case::new([
        Slot::fresh(Triple::new(ROW, COL, SPRITE)),
        Slot::fresh(Triple::new(ROW, COL, SPRITE)),
    ])
    .lit(vec![(page_byte(ROW, COL, ROW_OFF, 0), 0x01)])
    .scan(&[Seed::armed(0, scanned_row(ROW, ROW_OFF), pixel)]);
    let (m, out) = lockstep(&case, "two bombs drawn over one live record");
    assert_eq!(
        out.frame.killed(),
        &[
            BombKill {
                bomb_slot: 0,
                scan_slot: 0
            },
            BombKill {
                bomb_slot: 1,
                scan_slot: 0
            }
        ][..],
        "the same record killed both slots, slot 0 first"
    );
    assert_eq!(
        m.peek(BOMB_COUNT),
        2,
        "both retired bombs are still counted in $6CD7"
    );
    assert_eq!(out.score, (0x80, 0x09), "each kill paid its own +$19");
    assert!(
        out.fragments >= 2,
        "and the two kills did not each allocate"
    );
    assert_eq!(m.peek(record_field(0, 0)), 0xff, "the record outlived both");
    assert_eq!(m.peek(SCAN_TWIN), 0, "and its twin was written twice");
}

#[test]
fn an_empty_window_makes_this_the_plain_frame_entry() {
    // The scan entry has to be a superset: with nothing live in the window, the
    // same contacts and the same page come out of `bomb_frame_with_screen` as come
    // out of `bomb_frame_with_screen_and_scan`, down to the score and the sound pair
    // a kill is the only way to reach. Contacts are in the fixture, so this is not a
    // test of "nothing happened".
    let m = Case::new([
        Slot::fresh(Triple::new(ROW, COL, SPRITE)),
        Slot::fresh(Triple::new(ROW, COL + 1, SPRITE)),
    ])
    .lit(vec![
        (page_byte(ROW, COL, 1, 0), 0x01),
        (page_byte(ROW, COL + 1, 2, 0), 0x01),
    ])
    .boot();
    let mut plain = DomainSide::from_machine(&m);
    let plain_frame = plain.frame();
    let mut scanned = DomainSide::from_machine(&m);
    let mut window = BombScanWindow::default();
    let frame = scanned.frame_with_scan(&mut window);
    DomainSide::assert_domain_sides_match(&plain, &scanned, "empty window");
    assert_eq!(
        plain_frame.active_count, frame.active_count,
        "$6CD7 disagreed between the two entries"
    );
    assert_eq!(
        plain_frame.video_contact, frame.video_contact,
        "the contacts disagreed between the two entries"
    );
    assert!(
        frame.killed().is_empty(),
        "an empty window cannot kill, and the fixture has no records"
    );
    assert_eq!(
        window,
        BombScanWindow::default(),
        "the scan wrote into a window it found empty"
    );
    assert!(
        frame.video_contact.iter().any(|hit| *hit),
        "the fixture needs at least one contact for this to mean anything"
    );
}

#[test]
fn a_kill_writes_the_page_too_and_the_scoreboard_drew_it() {
    // Which page bytes a kill is "extra" responsible for, how big that extra is,
    // and — since P74e — the fact that the domain now draws them itself.
    //
    // ★P74e CORRECTION of P74d-2: that batch wrote these bytes off to the shrapnel
    // draw pass (`$52EE` walking live fragments through `$5420 draw_shrap_frag`).
    // Measured, that is false. Instrumenting the fused arm on this exact frame gives
    // call counts `add_shrapnel / $52EE / $5420 = 1 / 0 / 0` — the arm never enters
    // the shrapnel pass — and the page still holds exactly the one lit fixture pixel
    // when `add_shrapnel` returns, so nothing had been drawn yet when the fragments
    // were allocated. (That is also why this fixture's shrapnel RAM and RNG match a
    // domain frame that runs no shrapnel pass at all.)
    //
    // The writer is the **scoreboard**. Probing the store primitives for
    // `(pc, addr, value)` puts all 13 bytes under pcs `$5C5D/$5C60/$5C69/$5C72/
    // $5C7B/$5C84/$5C8D`, which are the seven `eor`/`sta` pairs of `do_draw_score`
    // (`$5C12-$5C9B`) writing `$3350,Y / $3750,Y / $3B50,Y / $3F50,Y / $23D0,Y /
    // $27D0,Y / $2BD0,Y`. The kill pays `+$19` through `increase_score` (`$5BB8`),
    // which calls `do_draw_score` twice — `$5BC4` takes the old digits off, `$5BDC`
    // puts the new ones on — and the add moves `$42EB` from `$42` to `$61` while
    // `$42EC` stays `$09`, so exactly two of the four digit columns move: `Y = $13`
    // (tens, `4`→`6`) and `Y = $14` (units, `2`→`1`).
    //
    // The domain now runs the same two passes (`increase_score_with_screen` →
    // [`Screen::score_pass`](sabotage_domain::Screen::score_pass)`), so nothing here
    // is scoped out any more: `lockstep` compares the whole 8 KiB page. And the
    // delta is not merely excused, it is **predicted** — from the glyph table and the
    // row bases alone, below.
    let pixel = overlapping_pixel(COL, sprite_byte(SPRITE, ROW_OFF, 0)).expect("fixture");
    let case = Case::new([Slot::fresh(Triple::new(ROW, COL, SPRITE)), Slot::IDLE])
        .lit(vec![(page_byte(ROW, COL, ROW_OFF, 0), 0x01)])
        .scan(&[Seed::armed(0, scanned_row(ROW, ROW_OFF), pixel)]);

    // The control has to be a clean baseline before a delta measured against it can
    // mean anything: the machine's dark-window frame equals the domain's scan-less
    // frame over the whole page with nothing excused.
    let mut dark = case.boot_control();
    let mut plain = DomainSide::from_machine(&dark);
    plain.frame();
    machine_frame(&mut dark);
    plain.assert_matches(&dark, "the dark-window control frame");

    // The machine's own answer to "which bytes did the record cause", measured by
    // running the same case with the window dark.
    let debris = record_page_debris(&case);
    assert_eq!(
        debris.len(),
        13,
        "one armed record on this fixture: {debris:?}"
    );

    // What the kill did to the score, read off the machine rather than assumed.
    let mut armed = case.boot();
    let before = Bcd16::new(armed.peek(SCORE_LO), armed.peek(SCORE_HI));
    machine_frame(&mut armed);
    let after = Bcd16::new(armed.peek(SCORE_LO), armed.peek(SCORE_HI));
    assert_eq!(
        (before.lo, before.hi, after.lo, after.hi),
        (0x42, 0x09, 0x61, 0x09),
        "the fixture's kill stopped paying +$19"
    );

    // The prediction: a column moves only if its digit changes, and a row inside a
    // moved column changes only if the two digits' glyph bytes differ. Written from
    // SCORE_GLYPHS/SCORE_ROW_BASES and $5C49's suppression rule, **not** by calling
    // the domain's drawer, so this is arithmetic the machine can contradict.
    let digits = |value: Bcd16| [value.hi >> 4, value.hi & 0xf, value.lo >> 4, value.lo & 0xf];
    let suppression_stops_at = |value: Bcd16| {
        digits(value)
            .iter()
            .position(|&digit| digit != 0)
            .unwrap_or(SCORE_DIGITS - 1)
    };
    let mut predicted: Vec<u16> = Vec::new();
    let (old_digits, new_digits) = (digits(before), digits(after));
    let first_drawn = suppression_stops_at(before).min(suppression_stops_at(after));
    for column in first_drawn..SCORE_DIGITS {
        if old_digits[column] == new_digits[column] {
            continue;
        }
        for row in 0..SCORE_GLYPH_ROWS {
            let glyph = |digit: u8| SCORE_GLYPHS[usize::from(digit) * 8 + row];
            if glyph(old_digits[column]) != glyph(new_digits[column]) {
                predicted.push(
                    hires_line(SCORE_FIRST_ROW + row as u8)
                        + u16::from(SCORE_FIRST_COLUMN + column as u8),
                );
            }
        }
    }
    // `debris` comes back in address order; the prediction is column-major.
    predicted.sort_unstable();
    assert_eq!(
        debris, predicted,
        "the bytes the machine attributes to the record are not the score digits the \
         +${:02X} moves (columns {}..{}, digits {:?} -> {:?})",
        0x19, first_drawn, SCORE_DIGITS, old_digits, new_digits
    );

    // None of it is the bomb's own drawing. All eight bytes the sprite merges are
    // reproduced exactly by the domain, so every one of these addresses is something
    // the record caused rather than something the draw leg got wrong.
    for row_off in 0..4u8 {
        for side in 0..2u8 {
            let addr = page_byte(ROW, COL, row_off, side);
            assert!(
                !debris.contains(&addr),
                "the record's delta includes ${addr:04X}, which the bomb's own sprite \
                 covers: the dark-window control is not a clean baseline"
            );
        }
    }
    // And the whole-page lockstep — no exemptions — is what turns the prediction
    // above from arithmetic into a reproduction: the domain's page holds the machine's
    // byte at all 13 addresses and at the other 8179.
    let (_m, out) = lockstep(&case, "a kill, page compared in full");
    assert_eq!(out.frame.kill_count, 1, "the fixture lost its kill");
    assert_eq!(out.debris, debris.len(), "the measured delta drifted");
    assert_eq!(out.score, (after.lo, after.hi), "and the score disagrees");
    assert!(
        out.fragments > 0,
        "a kill that allocates nothing has no score to pay with: {out:?}"
    );
}

/// P74f: the kill's page debt crosses the frame boundary.
///
/// The draw pass merges the whole eight-byte sprite before the scan retires the
/// bomb, and `$6B49` keeps the status the gate read rather than the status the kill
/// wrote — so the sprite is owed to the **next** frame's erase pass. Frame three is
/// the other half of the claim: the debt is paid once, not every frame a dead
/// record sits in RAM, or the sprite would be XORed back onto the page.
///
/// Nothing is excused on any of the three frames, so this is also the page-freshness
/// witness for the kill: the page the domain carries through a retirement is the
/// page the machine has, byte for byte, three frames running.
#[test]
fn a_killed_bomb_owes_next_frames_erase_and_pays_it_once() {
    let byte = sprite_byte(SPRITE, ROW_OFF, 0);
    let pixel = overlapping_pixel(COL, byte).expect("the fixture needs a pixel bit");
    let lit = page_byte(ROW, COL, ROW_OFF, 0);
    let case = Case::new([Slot::fresh(Triple::new(ROW, COL, SPRITE)), Slot::IDLE])
        .lit(vec![(lit, 0x01)])
        .scan(&[Seed::armed(0, scanned_row(ROW, ROW_OFF), pixel)]);
    let mut m = case.boot();
    let mut domain = DomainSide::from_machine(&m);
    let mut window = scan_window_from_machine(&m);

    // Frame 1 — the kill. The page carries the merged sprite and the two scoreboard
    // digits the `+$19` redrew; both are the domain's own writes.
    let first = domain.frame_with_scan(&mut window);
    machine_frame(&mut m);
    domain.assert_matches(&m, "frame 1 (the kill)");
    assert_eq!(first.killed().len(), 1, "the fixture has to kill");
    assert_ne!(
        m.peek(MIRROR),
        0,
        "the erase debt exists: $6B49 kept the gate's read"
    );
    assert_ne!(
        m.peek(RECORD_STATUS),
        0,
        "and the kill only zeroed the record's twin: the record stays live"
    );
    assert_eq!(m.peek(STATUS), 0, "the bomb itself is retired at once");
    let owed: Vec<(u16, u8)> = sprite_bytes(m.peek(OLD_ROW), m.peek(OLD_COL), m.peek(OLD_FRAME));
    assert_eq!(owed.len(), 8, "the erase footprint is a whole sprite");
    let after_kill: Vec<u8> = (0x2000..0x4000u16).map(|addr| m.peek(addr)).collect();

    // Frame 2 — the debt. Nothing new is seeded and the bomb is retired, so the
    // erase pass is the only page work the frame has.
    let second = domain.frame_with_scan(&mut window);
    machine_frame(&mut m);
    domain.assert_matches(&m, "frame 2 (the owed erase)");
    assert!(
        second.killed().is_empty(),
        "a retired record cannot be killed a second time"
    );
    let mut changed: Vec<u16> = (0x2000..0x4000u16)
        .filter(|addr| m.peek(*addr) != after_kill[usize::from(*addr - 0x2000)])
        .collect();
    let mut owed_addresses: Vec<u16> = owed.iter().map(|(addr, _)| *addr).collect();
    changed.sort_unstable();
    owed_addresses.sort_unstable();
    assert_eq!(
        changed, owed_addresses,
        "frame 2 moved exactly the sprite the kill owed, and nothing else"
    );

    // Frame 3 — paid once. A second erase would put the sprite back.
    let third = domain.frame_with_scan(&mut window);
    machine_frame(&mut m);
    domain.assert_matches(&m, "frame 3 (the debt is settled)");
    assert!(
        third.killed().is_empty(),
        "still live as a record, still retired as a bomb"
    );
    for (addr, _) in owed {
        assert_eq!(
            m.peek(addr),
            if addr == lit { 0x01 } else { 0 },
            "${addr:04X} came back: the erase pass paid the debt twice"
        );
    }
}

/// 【P199e】The kill tail's burst chain, **dated** on the frame's own write axis.
///
/// 【P199c】wired this chain into the axis and then its own tooth sweep found the
/// firing ride never buys it: 5,128 frames of the shipped volley law and not one bomb
/// shot down, so removing the placement left that witness green. Everything else about
/// this frame has been machine-witnessed here for ages - the whole 8 KiB page, the RNG
/// word, the shrapnel board, the score, the sound pair - which is what makes the one
/// missing fact worth naming: **where in the frame's store stream** the burst spent the
/// word. This case supplies it at routine level: [`Ridden::census_routine`] runs the
/// same `$69D6` frame with the fused layer off, so every store at `$5169`/`$5171`/`$5BC1`
/// carries its pc and the HIRES count that preceded it, and the session's own
/// [`RngArrivals`](sabotage_domain::RngArrivals) window answers for the same writes.
///
/// The claim is the interleaving, not three separate counts: one burst of `2n` stores
/// and the kill's `+$19` XOR, in the machine's order, byte for byte, position for
/// position - so a placement moved after the score, or a chain that forgot a store,
/// reddens here even with every end-state byte still equal.
#[test]
fn a_killed_bombs_burst_is_dated_before_the_score_it_precedes() {
    let byte = sprite_byte(SPRITE, ROW_OFF, 0);
    let pixel = overlapping_pixel(COL, byte).expect("the left byte carries a pixel bit");
    let case = Case::new([Slot::fresh(Triple::new(ROW, COL, SPRITE)), Slot::IDLE])
        .lit(vec![(page_byte(ROW, COL, ROW_OFF, 0), 0x01)])
        .scan(&[Seed::armed(0, scanned_row(ROW, ROW_OFF), pixel)]);

    // The session's side, on the same RAM, with its write axis armed before the frame.
    let booted = case.boot();
    let mut domain = DomainSide::from_machine(&booted);
    domain.arm_page_log();
    let mut window = scan_window_from_machine(&booted);
    let frame = domain.frame_with_scan(&mut window);
    assert_eq!(frame.kill_count, 1, "the fixture lost its kill");

    // The machine's side: the same booted case, one routine, every store recorded.
    let mut r = Ridden::attach(case.boot());
    let steps = r.census_routine(FRAME_ENTRY, RETURN_STUB, PULLED_RETURN, 400_000);
    assert!(
        steps > 1_000,
        "the routine came back in {steps} steps - too few to have drawn, scanned and killed"
    );

    let placed = [BURST_RNG_LO_SITE, BURST_RNG_HI_SITE, SCORE_XOR_SITE];
    let bus: Vec<_> = r
        .logical_draws()
        .iter()
        .filter(|d| placed.contains(&d.pc))
        .cloned()
        .collect();
    let burst = bus
        .iter()
        .filter(|d| d.pc == BURST_RNG_LO_SITE || d.pc == BURST_RNG_HI_SITE)
        .count();
    assert!(
        burst >= 2 && burst % 2 == 0,
        "the kill tail stored its burst {burst} times: a burst is one pair per fragment"
    );
    assert_eq!(
        bus.iter().filter(|d| d.pc == SCORE_XOR_SITE).count(),
        1,
        "this frame's kill pays for exactly one IncreaseScore XOR"
    );

    let arrivals = domain.rng_arrivals();
    assert_eq!(
        arrivals.overflow(),
        0,
        "the kill frame outgrew the arrival window"
    );
    let stamps: Vec<_> = arrivals
        .arrivals()
        .iter()
        .filter(|a| {
            matches!(
                a.writer,
                RngWriter::ShrapnelBurst | RngWriter::IncreaseScoreXor
            )
        })
        .collect();
    assert_eq!(
        stamps.len(),
        bus.len(),
        "the machine stored {} writes at the kill tail's sites while the session placed {}",
        bus.len(),
        stamps.len()
    );
    for (index, (arrival, draw)) in stamps.iter().zip(bus.iter()).enumerate() {
        let expected = if draw.pc == SCORE_XOR_SITE {
            RngWriter::IncreaseScoreXor
        } else {
            RngWriter::ShrapnelBurst
        };
        assert_eq!(
            arrival.writer, expected,
            "store {index}: the machine wrote ${:#06X} while the session placed {:?}",
            draw.pc, arrival.writer
        );
        assert_eq!(
            arrival.stores_before, draw.page_before,
            "store {index}: the session placed it after {} page stores where the machine \
             had taken {}",
            arrival.stores_before, draw.page_before
        );
        let low = draw.pc != BURST_RNG_HI_SITE;
        let stored = if low {
            arrival.rng_after as u8
        } else {
            (arrival.rng_after >> 8) as u8
        };
        assert_eq!(
            stored, draw.val,
            "store {index}: the session left {stored:#04X} where the machine stored {:#04X}",
            draw.val
        );
    }

    // The order the comments in `updates.rs` claim, now read off the board rather than
    // asserted from the disassembly: the burst first, the score's XOR **last** — and
    // the XOR sits ahead of the 42 digit stores its own `IncreaseScore` call makes
    // (【P195a】's reading, here on the kill tail instead of a bare call), which is why
    // the two ends of this chain share one `page_before`.
    let xor_at = bus
        .iter()
        .position(|d| d.pc == SCORE_XOR_SITE)
        .expect("the XOR store, counted above");
    assert_eq!(
        stamps[xor_at].writer,
        RngWriter::IncreaseScoreXor,
        "the session's XOR is not the last of the chain either"
    );
    assert_eq!(
        xor_at,
        bus.len() - 1,
        "the score's XOR is not the tail of the kill chain: {} stores followed it",
        bus.len() - 1 - xor_at
    );
    assert_eq!(
        bus[xor_at].page_before, bus[0].page_before,
        "the kill's XOR no longer shares the burst's position: it moved behind some page work"
    );
    assert_eq!(
        bus[0].page_before, 1,
        "the kill fired on a page the pass had not merged onto: this case is meant to kill on          the byte whose merge made the contact, one store in"
    );
    // ★The whole store stream, not just the three dated sites: the pass merges the
    // killing byte, the tail spends the word and repaints the scoreboard, and only then
    // does the loop merge the sprite's remaining seven bytes. Nothing but the order the
    // board itself took.
    assert_eq!(
        r.page_stream(),
        domain.page_store_stream(),
        "the frame's gross page store stream no longer matches store for store"
    );
    assert_eq!(
        r.page_stores(),
        domain.page_store_count(),
        "the frame's page stores no longer agree on the far side of the chain"
    );
}
