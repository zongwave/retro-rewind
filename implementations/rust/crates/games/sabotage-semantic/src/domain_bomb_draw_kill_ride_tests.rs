//! 【P210a】the first **real-frame** witness that the bomb's own draw pass retires a live
//! record through `$6B06 STA $6B51,X`.
//!
//! 【P159a】/【P160a】 rode four seeds and answered with a name the ledger had never heard
//! in a real frame: outside a hand-built fixture, every bomb retirement the rides produced
//! came from the shell pass' clash tail (`$6010`) or the gun-reach store (`$6A6F`) — never
//! from the draw pass' kill store. Their "not proven" was that no ride anywhere hits the
//! draw kill, and this file says **why a natural ride structurally cannot**, then builds the
//! one boundary shape where it must:
//!
//! * the shell pass runs **before** the bomb pass and tests the bomb's **old** geometry
//!   ([`sabotage_domain::shell_hits_bomb`] reads `old_x_hi`/`old_y`);
//! * so a shell that overlaps the **live** pair but not the old pair — the column the bomb
//!   *gained* on its last motion (`x_hi == old_x_hi + 1`, the right sprite byte at
//!   `x_hi + 1`, a `dcol` of exactly 2 against `old_x_hi`) — is invisible to the shell pass
//!   and visible to the mid-draw scan, which reads the draw leg's own `$77`/`$7B`/`$7C`
//!   scratch against the live triple;
//! * the scan's record side is the shell table walked at **5-byte stride** while records are
//!   9 bytes, so scan slot 0 is shell 0's own record read at offsets 0/1/3 — `active` as the
//!   status, `x.hi` as the *pixel* and `y.hi` as the *row* ([`sabotage_domain::shell_record_bytes`]
//!   order: active, x.hi, x.lo, y.hi, y.lo, …). The scan compares the **whole** bytes; and
//!   because `$6A9C inc $77` steps the row *before* the page store, the row it compares is
//!   one past the row being merged ([`Screen`]'s contact carries that as `row_after`).
//!
//! That last law is the whole difficulty, and it is the machine-level explanation of
//! 【P160a】's读数: a shell sitting **on** the sprite byte carries `y.hi == merged row`, which
//! can never equal `merged row + 1`, so every slot died at `$6AE7 cpy $77` — the row gate is
//! not merely strict, it sits **one row below** the geometry that clashes. A kill needs a
//! record whose whole row is one row under the byte the bomb merged, in the same byte column,
//! with a pixel bit that byte also carries.
//!
//! The frame itself stays real: a `p156_ride_to_boundary` board parks on the boundary, the
//! witness pokes only shell 0's nine RAM bytes, rebuilds [`Game`] from the poked snapshot,
//! traces the one frame defused until [`MAIN`], and the standing contract — `diff_fields`
//! empty, whole 8,192-byte page byte-equal — runs on that frame and the two frames after it
//! (the killed record owes its next frame an erase pass at the position its own post-kill
//! motion left it at; the shell-clash witness pinned the *other* mirror order for a shell-leg
//! kill, and the draw-kill order is the one under test here).

use crate::domain_bomb_frame_tests::scan_window_from_machine;
use crate::domain_export;
use crate::domain_field_face_tests::exported_fields;
use crate::domain_ground_band_tests::page_of;
use crate::domain_opening_tests::booted_machine_seeded;
use crate::domain_opening_tests::domain_opening_seeded;
use crate::domain_paddle_band_tests::{
    p156_bombs_first_hand, p156_dense_trigger, p156_ride_to_boundary, p156_trace_from,
    p159_watched_bytes, ride_life_frame_fused, steer_zigzag_port, HandView, P156Write, TriggerView,
    LATE_ENTRY, STEER_KEY,
};
use crate::domain_state_family_naming_tests::listing;
use crate::domain_survival_bot_tests::{
    aim_at_the_lowest_bomb, aim_at_the_lowest_bomb_and_fire_only_when_aimed,
    aim_at_the_lowest_bomb_and_fire_only_when_aimed_odd_parity,
    aim_at_the_lowest_bomb_and_fire_only_when_aimed_with_surgical_block, bot_ride_frame, decide,
    hold_gun_angle_and_fire, hold_gun_angle_and_fire_via_paddle, set_hold_gun_angle,
    set_surgical_block_frame, start_a_bot_ride, BotHistory, BotLaw, BotView, Knobs, Latch, NoTap,
    STEER_KEY_STEP,
};
use crate::domain_tick_frame_tests::{boot_quiet_game, diff_fields, quiet_input};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::machine_shape::{GunInput, MachineShape};
use sabotage_domain::{
    add_score, aimable_angles, flight_vector, hires_line, is_hires_address, line_address_raw,
    muzzle_at, promote_high_score, read_paddle_count_in_window, shrapnel_draw_leg, update_shells,
    x_pixel_mask, x_pixel_to_column, Bcd16, BombScanWindow, DomainSnapshot, Fixed8x8, Flier, Game,
    PageWriter, Para, Screen, Shell, Shrapnel, Sighting, BOMB_CONTACT_FLOOR, BOMB_GUN_FLOOR,
    BOMB_SLOTS, FLIER_SLOTS, GROUND_COLUMNS, GUN_ANGLE_MAX, GUN_ANGLE_MIN, HIRES_PAGE_BASE,
    HIRES_PAGE_SIZE, HIRES_ROWS, PARA_SLOTS, SHELL_DELTA_TABLE, SHELL_SLOTS, SHRAPNEL_SLOTS,
};

use std::collections::{BTreeMap, BTreeSet};

/// The nine bytes of shell slot 0 at `$42F5`: active, then `x`/`y`/`dx`/`dy` as lo/hi pairs.
const SHELL_RECORD_0: u16 = 0x42f5;

/// One boundary shape that the probe judged able to show the draw-pass kill.
#[derive(Debug)]
struct Candidate {
    /// the boundary the ride must park on
    frame: u32,
    /// which bomb slot the draw pass will retire
    slot: usize,
    /// the live bomb triple the draw leg merges at
    y: u8,
    x_hi: u8,
    x_lo: u8,
    status: u8,
    old_x_hi: u8,
    /// which sprite row of the live image carries a killable byte
    row_off: u8,
    sprite_byte: u8,
    /// the byte the scan must name: `$77`/`$7B` at the merge
    row_after: u8,
    column: u8,
    /// the pixel value the scan reads out of the record's `x.hi`
    scan_pixel: u8,
}

/// The frame's shell-motion law at this boundary: the 16-bit per-step delta and the step
/// budget, exactly as `shell_motion_latch` latches it — `is_steerable == 0` flies the record's
/// stored vector over twelve steps, anything else flies [`SHELL_DELTA_TABLE`] at
/// `gun_angle * 4` over eight. Warm init leaves `$60AD` incremented, so in real play the
/// steered arm is the one a ride actually uses.
fn p210_motion_law(snap: &DomainSnapshot) -> (u16, u16, u16) {
    if snap.is_steerable != 0 {
        let index = snap.current_gun_angle as usize * 4;
        let dx = (u16::from(SHELL_DELTA_TABLE[index + 3]) << 8)
            | u16::from(SHELL_DELTA_TABLE[index + 2]);
        let dy =
            (u16::from(SHELL_DELTA_TABLE[index + 1]) << 8) | u16::from(SHELL_DELTA_TABLE[index]);
        (dx, dy, 8)
    } else {
        (0, 256, 12)
    }
}

/// The poked shell 0 record for a candidate: the **final** integer position is pinned to the
/// byte the scan must name (the ink draws there), the fractional bytes are what the scan
/// compares, and the start is reverse-solved from the frame's own motion law so the twelve- or
/// eight-step leg ends exactly on target.
fn p210_poked_shell(c: &Candidate, snap: &DomainSnapshot) -> Shell {
    // The scan compares whole bytes at record offsets 1 and 3, so the row the record must
    // *carry* is `row_after` — one row below the page byte the bomb's leg merged. Solving for
    // the drawn row instead is what made this batch's first dry run die silently on
    // `$6AE7 cpy $77` with every other gate satisfied.
    let x_target = (u16::from(c.scan_pixel) << 8) | u16::from(c.scan_pixel);
    let y_target = (u16::from(c.row_after) << 8) | u16::from(c.row_after);
    let (dx, dy, steps) = p210_motion_law(snap);
    Shell {
        active: 0x01,
        x: Fixed8x8::from_raw(x_target.wrapping_sub(dx.wrapping_mul(steps))),
        y: Fixed8x8::from_raw(y_target.wrapping_add(dy.wrapping_mul(steps))),
        dx: Fixed8x8::from_raw(dx),
        dy: Fixed8x8::from_raw(dy),
    }
}

/// Domain-side dry run of the constructed boundary: rebuild the world from the machine's
/// boundary state with only shell 0 replaced, run **one** domain tick, and report whether it
/// is the kill this batch is hunting — and nothing else's.
///
/// This is a *pre-filter* only: it never touches the machine, and the witness re-derives
/// everything on the board. What it buys is the right to spend a 5,000-frame ride on the few
/// boundaries where the domain already says the scan fires. It also refuses a frame with any
/// side story: the score must move by exactly the kill's `+$19`, so a frame that also clips a
/// para or a flier on the way through is not this witness's frame.
fn p210_domain_preview(m: &SemanticMachine, c: &Candidate, pressed: bool) -> bool {
    let board = m.domain_snapshot();
    let other_before = board.bombs[1 - c.slot].status;
    let score_before = board.score;
    let mut snapshot = board;
    snapshot.shells[0] = p210_poked_shell(c, &snapshot);
    let page = Screen::from_page(&page_of(m)).expect("the board's own page is 8,192 bytes");
    let mut game = Game::new(snapshot, page);
    // the dry run does not re-derive the paddle count; the kill path reads neither the
    // count nor the angle beyond what the latch already latched.
    game.tick(0, [pressed, pressed]);
    let after = game.snapshot();
    let mut reasons: Vec<&'static str> = Vec::new();
    if after.bombs[c.slot].status != 0 {
        reasons.push("the record survived the frame");
    }
    // The kill parks the bomb effect on its first step: `$6B22`/`$6B29` write 6 and 0.
    // The **second** byte is fair game for whatever sound site runs after the bomb pass
    // in the same frame (the first real candidate, f4964, left `[6, 1]`), so the kill's
    // own claim is the first byte; the witness pins the pair against the board.
    if after.sound_pair[0] != 6 {
        reasons.push("the bomb effect was not parked at 6");
    }
    // A shell-pass clash retires the shell with the bomb ($5FBF) — the whole point is that
    // it cannot reach this shape, so the shell paying for it would mean the wrong tail ran.
    if after.shells[0].active == 0 {
        reasons.push("the shell retired too, so the clash tail ran");
    }
    if after.bombs[1 - c.slot].status != other_before {
        reasons.push("the other bomb moved too");
    }
    if after.score != add_score(score_before, Bcd16::new(0x19, 0)) {
        reasons.push("the score moved by something other than the kill's +$19");
    }
    if std::env::var("P210_TRACE").is_ok() && !reasons.is_empty() {
        println!(
            "    [why-not] {reasons:?} sound {:?} score {}",
            after.sound_pair,
            after.score.value()
        );
    }
    reasons.is_empty()
}

/// One merge address of one bomb pass, as the leg saw it.
#[derive(Clone, Copy, Debug)]
struct MergeByte {
    /// Which of the sprite's four rows (the leg steps `$77` once per row).
    row_off: u8,
    /// `0` = left byte, `1` = right byte.
    side: u8,
    /// What the leg was about to merge there.
    sprite: u8,
    /// What the page held a moment before — non-zero is the contact condition.
    lit_before: u8,
}

/// All eight merge addresses of `slot`'s **draw** pass in the frame this boundary is about to
/// run, read off a **neutral** dry run: shell 0 zeroed so the record this batch is about to
/// poke paints nothing, every other field exactly as the board holds it.
///
/// The neutrality is the point, and it is the self-correction this batch had to earn. A
/// contact is reported by the merge exactly when the page byte was non-zero before the XOR
/// (`merged != bit`), so the ink under the byte has to come from somewhere. It cannot come
/// from the killer shell itself: its ink lands on the row its record *carries*, while the row
/// the scan compares sits one **below** the merged byte (`$6A9C inc $77` steps before the
/// store). A shell that lights byte (R, C) therefore carries R and dies on `$6AE7 cpy $77` —
/// 【P160a】's "every slot dies at the row gate" is not bad luck, it is this off-by-one. The
/// witness needs a boundary where the rest of the world already lit the byte.
#[must_use]
fn p210_merge_time_bytes(
    m: &SemanticMachine,
    snap: &DomainSnapshot,
    slot: usize,
) -> Vec<MergeByte> {
    let bomb = snap.bombs[slot];
    let mut neutral = snap.clone();
    neutral.shells[0] = Shell::default();
    let mut page = Screen::from_page(&page_of(m)).expect("the board's own page is 8,192 bytes");
    page.arm_bomb_draw_log();
    let mut game = Game::new(neutral, page);
    game.tick(0, [false, false]);
    game.page()
        .bomb_draw_log()
        .arrivals()
        .iter()
        .filter(|arrival| arrival.arm && arrival.row == bomb.y && arrival.col == bomb.x_hi)
        .flat_map(|arrival| {
            (0..8).filter_map(move |index| {
                (arrival.sprite[index] != 0).then_some(MergeByte {
                    row_off: (index / 2) as u8,
                    side: (index % 2) as u8,
                    sprite: arrival.sprite[index],
                    lit_before: arrival.page_before[index],
                })
            })
        })
        .collect()
}

/// 【P210a】probe: ride seed `$0000` with the bombs-first hand and the dense trigger to its
/// death, and print every boundary whose live bomb **gained a byte column** on its last
/// motion — the only shape where the mid-draw scan can see a contact the shell pass cannot.
#[test]
#[ignore = "P210a probe"]
fn p210_probe_boundaries_that_can_show_the_draw_kill() {
    let mut m = booted_machine_seeded(0, 0);
    m.set_paddle(0, 0.0);
    m.set_paddle(1, steer_zigzag_port(0));
    m.key_down(STEER_KEY);
    assert!(m.run_until(|pc| pc == LATE_ENTRY, 100_000).is_ok());

    let mut view = TriggerView {
        gun_under_paddle_control: false,
        shells_in_flight: 0,
    };
    let mut hand_view = HandView {
        frame: 0,
        sight: Sighting::new(GUN_ANGLE_MIN),
    };
    let mut frame = 0u32;
    let mut hits = 0usize;
    let mut contacts = 0usize;
    let mut contacts_on_a_gained_column = 0usize;
    let mut census = [0u32; 8];
    loop {
        let pressed = p156_dense_trigger(view);
        m.button_down(0, pressed);
        m.button_down(1, pressed);
        let command = p156_bombs_first_hand(&hand_view);
        let pc = ride_life_frame_fused(&mut m, command.port);
        if pc == KEYLOOP {
            println!("the ride died at frame {frame}");
            break;
        }
        let snap = m.domain_snapshot();
        let shells_live = snap.shells.iter().filter(|s| s.active != 0).count();
        // ★The census this batch actually needed: which merge addresses of a live record's
        // draw pass are already lit. A contact is what the scan can be handed, and a shell
        // cannot light one for itself (see [`p210_merge_time_bytes`]), so this count is the
        // supply of drawable kills the world hands the draw pass — nine in a 5,282-frame life,
        // and not one of them under a record that gained its byte column.
        for (slot, bomb) in snap.bombs.iter().enumerate() {
            if bomb.status == 0 || bomb.old_status == 0 {
                continue;
            }
            for merge in p210_merge_time_bytes(&m, &snap, slot) {
                if merge.lit_before != 0 {
                    contacts += 1;
                    if bomb.x_hi == bomb.old_x_hi.wrapping_add(1) {
                        contacts_on_a_gained_column += 1;
                    }
                    println!(
                        "[contact f{frame} s{slot}] y {} x_hi {} row_off {} side {} sprite \
                         {:#04x} lit {:#04x} gained {}",
                        bomb.y,
                        bomb.x_hi,
                        merge.row_off,
                        merge.side,
                        merge.sprite,
                        merge.lit_before,
                        bomb.x_hi == bomb.old_x_hi.wrapping_add(1),
                    );
                }
            }
        }
        for (slot, bomb) in snap.bombs.iter().enumerate() {
            // a live, rightward-falling record that gained its byte column on the last
            // motion: `status` bit 7 clear is the right leg, and the gained column is
            // `x_hi + 1`, two tiles from `old_x_hi` — a `dcol` of exactly 2, which
            // `shell_hits_bomb` refuses at `dcol >= 2`.
            if bomb.status == 0 || bomb.old_status == 0 {
                continue;
            }
            census[0] += 1;
            if bomb.status & 0x80 != 0 {
                continue;
            }
            census[1] += 1;
            // The gained column is the shape the batch set out to build, but the census is
            // what decides: a contact whose byte sits under the *left* half can also reach
            // the scan, as long as the shell pass still refuses the clash (its `dy >= 4`
            // gate, not only `dcol >= 2`). So count the gained shape and judge every one.
            let column_gained = bomb.x_hi == bomb.old_x_hi.wrapping_add(1);
            if column_gained {
                census[2] += 1;
            }
            if bomb.y >= BOMB_CONTACT_FLOOR {
                census[5] += 1;
                continue;
            }
            census[3] += 1;
            // Prefer a boundary with no other shell flying: then the only live record in the
            // scan window is the one this batch pokes, so nobody else can take the match.
            let clean = shells_live == 0;
            if !clean {
                census[6] += 1;
            }
            for merge in p210_merge_time_bytes(&m, &snap, slot) {
                if merge.lit_before == 0 || merge.sprite & 0x7f == 0 {
                    continue;
                }
                let row_off = merge.row_off;
                let byte = merge.sprite;
                let bit = (byte & 0x7f).trailing_zeros() as u8;
                let gained = u16::from(bomb.x_hi) + u16::from(merge.side);
                let scan_pixel = gained * 7 - 7 + u16::from(bit);
                if scan_pixel > 255 {
                    continue;
                }
                let row_after = bomb.y + row_off + 1;
                let c = Candidate {
                    frame,
                    slot,
                    y: bomb.y,
                    x_hi: bomb.x_hi,
                    x_lo: bomb.x_lo,
                    status: bomb.status,
                    old_x_hi: bomb.old_x_hi,
                    row_off,
                    sprite_byte: byte,
                    row_after,
                    column: gained as u8,
                    scan_pixel: scan_pixel as u8,
                };
                let preview = p210_domain_preview(&m, &c, pressed);
                census[4] += 1;
                if preview {
                    hits += 1;
                    println!(
                        "frame {} slot {} clean {clean} gained {column_gained} bomb (y {}, \
                         x_hi {}, x_lo {}, status {:#04x}, old_x_hi {}) row_off {} side {} \
                         image byte {:#04x} lit {:#04x} -> contact row {} column {} scan \
                         pixel {}: PREVIEW KILLS",
                        c.frame,
                        c.slot,
                        c.y,
                        c.x_hi,
                        c.x_lo,
                        c.status,
                        c.old_x_hi,
                        c.row_off,
                        merge.side,
                        merge.sprite,
                        merge.lit_before,
                        c.row_after,
                        c.column,
                        c.scan_pixel
                    );
                }
            }
        }
        let board = m.domain_snapshot();
        view = TriggerView {
            gun_under_paddle_control: board.paddle_sel_flag != 0,
            shells_in_flight: board.shells.iter().filter(|s| s.active != 0).count(),
        };
        hand_view = HandView {
            frame: frame + 1,
            sight: board.boundary_sighting(),
        };
        frame += 1;
        assert!(
            frame < 12_000,
            "the probe outrode a whole life plus a restart"
        );
    }
    println!(
        "census: live {} rightward {} gained-col {} clean {} byte-cases {} | lost: low {} shells {} steer {}",
        census[0], census[1], census[2], census[3], census[4], census[5], census[6], census[7]
    );
    println!(
        "contacts the draw pass could be handed this life: {contacts}, on a gained column: \
         {contacts_on_a_gained_column}"
    );
    println!("probe done: {hits} boundaries whose domain preview kills");
}

/// The boundary 【P210a】 pins: word `$0000`, the bombs-first hand, the dense trigger, frame
/// 4,965 in `p156_ride_to_boundary`'s numbering — the first frame in a real ride where the
/// bomb's **own draw pass** retires a live record. It is also exactly the frame before
/// 【P156a】's natural `$6010` retirement at 4,966: the same falling record, one frame earlier,
/// killed by the pass that was drawing it.
const P210_FRAME: u32 = 4_965;
/// Which bomb record the leg was drawing.
const P210_SLOT: usize = 1;
/// That record at the boundary: `(status, old_status, y, x_hi, x_lo, old_x_hi, old_y,
/// velocity_index)`. The ride parks here or the witness is about a different frame.
const P210_BOMB_BEFORE: (u8, u8, u8, u8, u8, u8, u8, u8) = (3, 3, 132, 20, 2, 20, 127, 42);
/// Shell 0's nine bytes at `$42F5` as the witness leaves them: `active`, then `x`/`y`/`dx`/`dy`
/// whole-then-fraction ([`sabotage_domain::shell_record_bytes`] order). The whole bytes are the
/// ones the scan compares — row 134, the pixel in the byte column the leg merges — and the
/// fractions only say where the frame's own motion legs start.
const P210_POKED_SHELL: [u8; 9] = [0x01, 0x87, 0xb1, 0x8e, 0x4e, 0x00, 0x3b, 0x00, 0xf9];
/// The `pc` 【P159a】's name list had no real frame for: `$6B06 STA $6B51,X`, inside the draw
/// leg, after the byte has already been merged.
const P210_DRAW_KILL_STORE: u16 = 0x6b06;

/// 【P210a】the first **real-frame** witness for the fifth retirement store.
///
/// The frame is the board's: a `p156_ride_to_boundary` ride parks on it, the frame runs
/// defused from `MAIN` to `MAIN` with the machine's own routines, and the standing contract —
/// `diff_fields` empty and the whole 8,192-byte page byte-equal — is checked on it by
/// [`p156_trace_from`] itself. What the witness adds is the one record the rides never put a
/// `pc` on.
///
/// What is constructed is the **shell**, not the frame: nine RAM bytes move a shell record to
/// the row the scan compares and the column the leg merges. Everything the kill then touches —
/// the merge, the contact, the scan, the twin store, the burst, the score — is the board's.
#[test]
fn p210_a_real_frame_the_bomb_draw_pass_retires_its_own_record() {
    let (mut m, _ride, command, pressed, input, frame) =
        p156_ride_to_boundary(0, P210_FRAME, p156_bombs_first_hand, p156_dense_trigger);
    assert_eq!(frame, P210_FRAME, "the ride stopped somewhere else");

    let board = m.domain_snapshot();
    let bomb = board.bombs[P210_SLOT];
    assert_eq!(
        (
            bomb.status,
            bomb.old_status,
            bomb.y,
            bomb.x_hi,
            bomb.x_lo,
            bomb.old_x_hi,
            bomb.old_y,
            bomb.velocity_index
        ),
        P210_BOMB_BEFORE,
        "the ride no longer parks on the boundary 【P210a】 measured"
    );
    let score_before = board.score.value();
    let exploding_before = board.exploding_gun_counter;

    // The record the probe solved for, re-derived from the board's own motion latch, then
    // pinned: a moved latch moves this witness rather than silently re-pointing it.
    let candidate = Candidate {
        frame: P210_FRAME,
        slot: P210_SLOT,
        y: 132,
        x_hi: 20,
        x_lo: 2,
        status: 3,
        old_x_hi: 20,
        row_off: 1,
        sprite_byte: 0xf0,
        row_after: 134,
        column: 20,
        scan_pixel: 137,
    };
    // The contacted address is the leg's own merge address, and the byte it carries comes out
    // of the image table the record indexes — pinned here so a moved table cannot silently
    // move the contact under the witness.
    let side = candidate.column - bomb.x_hi;
    assert_eq!(
        sabotage_domain::rules::BOMB_IMAGES[usize::from(bomb.x_lo)]
            [usize::from(candidate.row_off) * 2 + usize::from(side)],
        candidate.sprite_byte,
        "the byte the leg merged at the contacted address is no longer the pinned one"
    );
    assert_eq!(
        usize::from(candidate.row_after),
        usize::from(bomb.y) + usize::from(candidate.row_off) + 1,
        "the contacted row is no longer the row the leg stepped to"
    );

    let poked = p210_poked_shell(&candidate, &board);
    let bytes = sabotage_domain::shell_record_bytes(&poked);
    assert_eq!(
        bytes, P210_POKED_SHELL,
        "the constructed record is no longer the nine bytes 【P210a】 pinned"
    );
    for (offset, byte) in bytes.iter().enumerate() {
        m.poke(SHELL_RECORD_0 + offset as u16, *byte);
    }

    let page = Screen::from_page(&page_of(&m)).expect("the board's own page is 8,192 bytes");
    let game = Game::new(m.domain_snapshot(), page);
    assert!(
        diff_fields(game.snapshot(), &m.domain_snapshot()).is_empty(),
        "the world rebuilt around the poked record disagrees with the board before the frame runs"
    );

    let (trace, mut m, mut game) = p156_trace_from(
        m,
        game,
        command,
        pressed,
        input,
        p159_watched_bytes,
        &mut |_, _, _| {},
    );
    if std::env::var("P210_TRACE").is_ok() {
        for write in &trace.writes {
            println!("  [write] {}", write.describe());
        }
    }

    // ★ The claim: one bomb record went to zero, and it went there inside the draw leg.
    let retirements: Vec<&P156Write> = trace
        .writes
        .iter()
        .filter(|w| w.at.record == "bomb" && w.at.field == "status" && w.new == 0)
        .collect();
    assert_eq!(
        retirements.len(),
        1,
        "expected exactly one bomb record retired, saw [{}]",
        trace.show(&retirements)
    );
    assert_eq!(
        retirements[0].pc, P210_DRAW_KILL_STORE,
        "the retirement came from {:04X}, not the draw leg's {}",
        retirements[0].pc, P210_DRAW_KILL_STORE
    );
    assert_eq!(retirements[0].at.slot, P210_SLOT);
    assert_eq!(retirements[0].old, 0x03);

    // The two stores the rides used to own are both absent, so this is not one of them wearing
    // a different label: the shell pass' clash tail and the gun-reach store.
    for pc in [0x6010u16, 0x6A6F, 0x6A79] {
        assert!(
            !trace.writes.iter().any(|w| w.pc == pc),
            "pc {pc:04X} wrote a record this frame — that is a different tail: [{}]",
            trace.show(
                &trace
                    .writes
                    .iter()
                    .filter(|w| w.pc == pc)
                    .collect::<Vec<_>>()
            )
        );
    }

    // The scan's own store, one byte earlier in the same leg: `$6B01 STA $431D,X` zeroes the
    // matched record's twin byte. Whether it moves a byte depends on what the shell's own
    // motion left there, so the witness pins the count it measured, not a story.
    let twins: Vec<&P156Write> = trace.writes.iter().filter(|w| w.pc == 0x6b01).collect();
    assert_eq!(twins.len(), 1, "the twin store ran {} times", twins.len());
    assert_eq!(twins[0].new, 0);
    // ★Which record the machine matched, read off its own index register. The store is
    // `$6B01 sta $431D,X` with `X = 5 * scan_slot`, and the byte it moved is the one the
    // 5-byte walk puts at `$431D` — inside shell 4's `y` pair, because the scan's stride and
    // the record's stride disagree on purpose. `shell[4].y_hi` therefore says `X == 0`: the
    // matched record is scan slot 0, which is the record this witness poked.
    assert_eq!(
        (twins[0].at.record, twins[0].at.slot, twins[0].at.field),
        ("shell", 4, "y_hi"),
        "the twin store moved {}, which is not the byte `$431D,X` names with X = 0 — the scan \
         matched somebody else's record",
        twins[0].at
    );

    // What the kill paid, in the order the tail runs it.
    assert_eq!(
        trace.bomb_status_after[P210_SLOT],
        (P210_SLOT, 0, 0x03),
        "a draw-leg kill leaves the pre-kill status in the mirror, so the next frame owes an          erase pass at where the record's own post-kill motion left it"
    );
    assert_eq!(
        trace.score_after - trace.score_before,
        19,
        "the kill pays +$19 as packed BCD"
    );
    let after = game.snapshot();
    assert_eq!(
        after.sound_pair,
        [6, 1],
        "the kill parks the bomb effect at 6"
    );
    assert_eq!(
        after.exploding_gun_counter, exploding_before,
        "a shot-down bomb does not arm the gun-destroy timer — only the floor does"
    );
    assert_eq!(after.score.value(), score_before + 19);
    assert_ne!(
        after.shells[0].active, 0,
        "the shell that paid with the clash tail is a different tail"
    );

    // And the frame the kill leaves behind is a frame: two more boundaries under the same
    // contract, with the erase debt the mirror order created being paid on the first of them.
    let mut frame = P210_FRAME;
    for _ in 0..2 {
        frame += 1;
        let board = game.snapshot();
        let pressed = p156_dense_trigger(TriggerView {
            gun_under_paddle_control: board.paddle_sel_flag != 0,
            shells_in_flight: board.shells.iter().filter(|s| s.active != 0).count(),
        });
        let command = p156_bombs_first_hand(&HandView {
            frame,
            sight: board.boundary_sighting(),
        });
        let port = if board.paddle_num == 1 {
            command.port
        } else {
            0.0
        };
        let count =
            read_paddle_count_in_window((port * apple2_machine::bus::PADDLE_SCALE).floor() as u32);
        let input = GunInput {
            paddle_count: count,
            paddle_buttons: [pressed, pressed],
            ..quiet_input()
        };
        m.button_down(0, pressed);
        m.button_down(1, pressed);
        let (next, kept, played) = p156_trace_from(
            m,
            game,
            command,
            pressed,
            input,
            p159_watched_bytes,
            &mut |_, _, _| {},
        );
        m = kept;
        game = played;
        assert_eq!(
            next.bomb_status_after[P210_SLOT],
            (P210_SLOT, 0, 0),
            "frame {frame}: the dead record's mirror is still standing, so its erase pass never ran"
        );
    }
    assert_eq!(frame, P210_FRAME + 2);
}

// —— 【P213a】 the natural-supply census on the densest firing life the board has ——

/// Shape test for one frame of the world's **own** state (no pokes, no
/// construction): does this boundary's next domain tick retire a live bomb
/// record the way only the draw pass retires one?
///
/// The discriminator is a remainder — of the retirement writers the rides own,
/// this shape is what is left after the others are excluded:
///
/// * a clash tail (`$6010`) retires the clashing **shell** in the same frame
///   (【P156a】's `$5FBF` self-retirement), so any live shell going dead excludes
///   the shape;
/// * the gun-reach / detonation tails arm the gun timer (【P157a】's `$6A79` →
///   `$41F9` → `$41FC` chain), so a moved `exploding_gun_counter` excludes it —
///   and the low floor that gates those tails is checked directly too;
/// * the kill pays exactly `+$19` and parks the bomb effect at `6`, so a frame
///   that also clips a para or a flier is not this shape either.
///
/// What survives is the fifth store: `$6B06`, inside the draw leg, killed by the
/// pass that was drawing the record. `Some(slot)` is a claim about the DOMAIN's
/// answer on the world's own bytes — the probe then reads the machine's shell
/// table to show which of the eight scan views handed it.
fn p213a_draw_kill_shape(before: &DomainSnapshot, after: &DomainSnapshot) -> Option<usize> {
    if after.score != add_score(before.score, Bcd16::new(0x19, 0)) {
        return None;
    }
    if after.sound_pair[0] != 6 {
        return None;
    }
    if after.exploding_gun_counter != before.exploding_gun_counter {
        return None;
    }
    if before
        .shells
        .iter()
        .zip(after.shells.iter())
        .any(|(b, a)| b.active != 0 && a.active == 0)
    {
        return None;
    }
    let retired: Vec<usize> = (0..before.bombs.len())
        .filter(|&s| before.bombs[s].status != 0 && after.bombs[s].status == 0)
        .collect();
    if retired.len() != 1 {
        return None;
    }
    (before.bombs[retired[0]].y < BOMB_CONTACT_FLOOR).then_some(retired[0])
}

/// 【P213a】 the firing roster, read to the end: **the densest firing life the board
/// has hands the draw pass nothing.**
///
/// 【P210a】 could only prove the `$6B06` leg by *constructing* the boundary (nine poked
/// shell bytes) and said so; the half it left open was whether the world ever produces
/// that shape by itself. 【P159a】 had read one roster — the P210a-shaped life, four
/// retirements, no draw kill — but that life sprayed little. This witness rides the
/// densest firing shape the board has, the same `decide` law 【P207a】 rode 95 payments
/// and 90,704 bus effects on, and reads *every* retirement of it:
///
/// * before each frame it runs the world's own next frame on a throwaway session
///   (the session's key strobe is replayed in, because a strobe on this boundary buys
///   a fire request inside the frame body) and asks [`p213a_draw_kill_shape`] — the
///   remainder after the clash tail, the gun-reach / detonation tails and any shared
///   score story are excluded. A hit is a frame where only `$6B06` can have written;
///   the roster holds none, so the print branch below never fires on the pinned ride
///   (`P213A_TRACE=1` keeps it readable for the next stimulus);
/// * the life ends at frame 5,128 with exactly two bomb retirements, and both went
///   through the clash tail — a live shell died with the bomb, 【P156a】's `$5FBF`
///   signature. The world never even reached the gun-reach tail this life;
/// * the page is compared against the board every frame, so the roster is a statement
///   about the board's deaths, not just the domain's.
///
/// With this the census covers three rides (P159a's four retirements, 【P210a】's
/// 41 gained-column boundaries with zero lit contacts, and this 5,128-frame spray):
/// a natural `$6B06` has never been observed. That is a statement about the stimuli
/// ridden, not a proof of unreachability — but it makes 【P210a】's constructed frame
/// the law's only witness *by measurement*, not by convenience, and it is what the
/// ledger's "别再横向扫" was asking to be settled.
#[test]
fn p213a_the_densest_firing_life_hands_the_draw_pass_nothing() {
    let mut m = boot_quiet_game(0x8ACE);
    let snapshot = domain_export::snapshot(&m.bus);
    let page = Screen::from_page(&page_of(&m)).expect("the board's page is a page");
    let mut game = Game::new(snapshot, page);
    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    let mut frame = 0u32;
    let mut kills = 0usize;
    let mut clash_kills = 0usize;
    let mut other_kills = 0usize;
    let mut candidates: Vec<u32> = Vec::new();
    loop {
        let view = BotView::from_snapshot(game.snapshot());
        let key = decide(&view, &mut history, latch.frame);
        if let Some(key) = key {
            m.key_down(key);
            latch.issue(key);
            game.press_key(key);
        }
        let buttons = [m.bus.button[0], m.bus.button[1]];
        let before = game.snapshot().clone();
        let strobed = game.keyboard().is_strobed();
        let code = game.keyboard().code();
        let probe_page = Screen::from_page(&page_of(&m)).expect("the board's page is a page");
        let mut probe = Game::new(before.clone(), probe_page);
        if strobed {
            probe.press_key(code);
        }
        probe.tick(0, buttons);
        let looked = probe.snapshot().clone();
        if let Some(slot) = p213a_draw_kill_shape(&before, &looked) {
            candidates.push(frame);
            let bomb = before.bombs[slot];
            let _ = &bomb;
            if std::env::var("P213A_TRACE").is_ok() {
                println!(
                "[candidate f{frame}] slot {slot} bomb (y {}, x_hi {}, x_lo {}, status {:#04x}, \
                 old_x_hi {}, old_y {}) score {}",
                bomb.y,
                bomb.x_hi,
                bomb.x_lo,
                bomb.status,
                bomb.old_x_hi,
                bomb.old_y,
                before.score.value()
            );
                let mut table = [0u8; 40];
                for (i, byte) in table.iter_mut().enumerate() {
                    *byte = m.peek(0x42f5 + i as u16);
                }
                for s in 0..2 {
                    if before.bombs[s].status == 0 || before.bombs[s].old_status == 0 {
                        continue;
                    }
                    for merge in p210_merge_time_bytes(&m, &before, s) {
                        if merge.lit_before == 0 || merge.sprite & 0x7f == 0 {
                            continue;
                        }
                        let bit = (merge.sprite & 0x7f).trailing_zeros() as u8;
                        let gained = u16::from(before.bombs[s].x_hi) + u16::from(merge.side);
                        let scan_pixel = gained * 7 - 7 + u16::from(bit);
                        let row_after = before.bombs[s].y + merge.row_off + 1;
                        let matched: Vec<usize> = (0..8)
                            .filter(|&k| {
                                scan_pixel <= 255
                                    && table[k * 5] != 0
                                    && table[k * 5 + 1] == scan_pixel as u8
                                    && table[k * 5 + 3] == row_after
                            })
                            .collect();
                        println!(
                        "  [supply f{frame} s{s}] y {} x_hi {} row_off {} side {} sprite {:#04x} \
                         lit {:#04x} -> row {row_after} col {gained} pixel {scan_pixel} views {matched:?}",
                        before.bombs[s].y,
                        before.bombs[s].x_hi,
                        merge.row_off,
                        merge.side,
                        merge.sprite,
                        merge.lit_before,
                    );
                    }
                }
            }
        }
        let _ = game.tick(0, buttons);
        latch.advance();
        let pc = m.run_frame(400_000);
        m.key_up();
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "frame {frame}: left MAIN to {pc:#06X}");
            break;
        }
        assert_eq!(
            game.page().page().as_slice(),
            page_of(&m).as_slice(),
            "frame {frame}: the page drifted — the roster below would no longer be the board's"
        );
        let after = game.snapshot();
        for s in 0..2 {
            if before.bombs[s].status != 0 && after.bombs[s].status == 0 {
                kills += 1;
                let clash = before
                    .shells
                    .iter()
                    .zip(after.shells.iter())
                    .any(|(b, a)| b.active != 0 && a.active == 0);
                if clash {
                    clash_kills += 1;
                } else {
                    other_kills += 1;
                }
            }
        }
        frame += 1;
        assert!(frame < 12_000, "the probe outrode a life plus a restart");
    }
    if std::env::var("P213A_TRACE").is_ok() {
        println!(
            "roster: {kills} bomb retirements in {frame} frames — clash {clash_kills}, other \
             {other_kills}; draw-kill-shaped frames: {candidates:?}"
        );
    }
    assert_eq!(frame, 5_128, "the firing life changed shape");
    assert_eq!(
        (kills, clash_kills, other_kills),
        (2, 2, 0),
        "the retirement roster changed: {kills} kills, {clash_kills} with a shell, \
         {other_kills} without"
    );
    assert!(
        candidates.is_empty(),
        "the world handed the draw pass a kill-shaped frame: {candidates:?} — the census \
         that made 【P210a】's construction necessary no longer holds; re-run P210_TRACE and \
         re-derive the constructed witness against this ride instead"
    );
}

// ── 【P251a】★收回【P250a】那条「口径改正」：闸门在**调用点**，不在扫描体内 ──────

/// 【P251a】The machine's **entry** condition for the mid-draw scan, which 【P250a】 walked past:
///
/// ```text
/// $6AA0 lda $6BCE,X     ; the sprite byte this leg merges (left byte; $6AB0 for the right one)
/// $6AA3 eor ($7D),Y     ; XOR it with the page
/// $6AA5 sta ($7D),Y     ; store the merge
/// $6AA7 cmp $6BCE,X     ; merged == sprite  ⇔  the page byte held $00 before
/// $6AAA beq $6AAF       ; ★dark → the scan is never called for this byte
/// $6AAC jsr $6AC9       ; ★lit  → enter the scan with $7C = the sprite byte
/// ```
///
/// So the scan body (`$6AE2`..`$6B0F`) indeed reads no page byte — 【P250a】 was right about
/// *that*, and wrong about what followed: `lit_before != 0` is the machine's own gate, one
/// instruction *outside* the body. A merge byte the page had not already lit never walks the
/// window at all, so counting its eight views measures comparisons the machine never makes.
const P251_DARK_ENTRY_PC: u16 = 0x6AAA;
/// The `jsr` the lit branch takes; `$6AAA`'s own target `$6AAF` is the skip.
const P251_SCAN_CALL_PC: u16 = 0x6AAC;

/// One ride's funnel, in the machine's own gate order.
///
/// `merge_bytes` counts sprite bytes the **armed** (draw) pass was about to paint;
/// `scan_entries` is the subset whose page byte was already lit, i.e. the times the machine
/// would really `jsr $6AC9`/`jsr $6ACF`; `views` counts `(scan entry, window slot)` pairs;
/// then `status_live`/`row_pass`/`column_pass`/`mask_pass` are how far each view got through
/// `$6AE5 beq` / `$6AEA cpy $77` / `$6AF2 cmp $7B` / `$6AFB and $7C`. A `mask_pass` **is** the
/// machine's kill condition, so `candidates` lists the frames that reached it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct P251Funnel {
    frames: u32,
    live_bomb_frames: u32,
    gained_frames: u32,
    merge_bytes: u32,
    scan_entries: u32,
    views: u32,
    status_live: u32,
    row_pass: u32,
    column_pass: u32,
    mask_pass: u32,
    /// smallest |record.row − `row_after`| over live-window views
    closest_row_gap: Option<u16>,
    /// smallest |`x_pixel_to_column(record.pixel)` − the merge byte's page column| over
    /// row-passing views
    closest_column_gap: Option<u16>,
    candidates: Vec<u32>,
}

/// The eight merge bytes of one slot's **armed** pass, page feed exactly as the board holds it.
///
/// 【P210a】's [`p210_merge_time_bytes`] zeroes shell 0 first because that batch was about to
/// poke it; for a funnel that asks *"was this byte already lit"* that bias is the wrong
/// direction — shell 0's own ink is one of the things that could have lit it. The geometry
/// (which addresses, which sprite bytes) does not depend on the shells at all, so this is the
/// same eight bytes with the ink left in.
#[must_use]
fn p251_merge_time_bytes(
    m: &SemanticMachine,
    snap: &DomainSnapshot,
    slot: usize,
) -> Vec<MergeByte> {
    let bomb = snap.bombs[slot];
    let mut page = Screen::from_page(&page_of(m)).expect("the board's own page is 8,192 bytes");
    page.arm_bomb_draw_log();
    let mut game = Game::new(snap.clone(), page);
    game.tick(0, [false, false]);
    game.page()
        .bomb_draw_log()
        .arrivals()
        .iter()
        .filter(|arrival| arrival.arm && arrival.row == bomb.y && arrival.col == bomb.x_hi)
        .flat_map(|arrival| {
            (0..8).filter_map(move |index| {
                (arrival.sprite[index] != 0).then_some(MergeByte {
                    row_off: (index / 2) as u8,
                    side: (index % 2) as u8,
                    sprite: arrival.sprite[index],
                    lit_before: arrival.page_before[index],
                })
            })
        })
        .collect()
}

/// Walk one scan entry over the window [`sabotage_domain::BombScanWindow`] and count how far
/// each view gets. The gates are [`sabotage_domain`]'s own resolvers
/// (`x_pixel_to_column`/`x_pixel_mask`, i.e. `$4EDE`/`$4FF6`), so this is the machine's
/// comparison, not 【P250a】's synthetic "record pixel == the sprite's lowest set bit's pixel".
fn p251_walk(
    entry: &MergeByte,
    row_after: u8,
    column: u8,
    window: &BombScanWindow,
    frame: u32,
    into: &mut P251Funnel,
) {
    for record in &window.slots {
        into.views += 1;
        if record.status == 0 {
            continue;
        }
        into.status_live += 1;
        let row_gap = i32::from(record.row) - i32::from(row_after);
        let row_gap = row_gap.unsigned_abs() as u16;
        if into.closest_row_gap.is_none_or(|best| row_gap < best) {
            into.closest_row_gap = Some(row_gap);
        }
        if record.row != row_after {
            continue;
        }
        into.row_pass += 1;
        let gap = i32::from(x_pixel_to_column(u16::from(record.pixel))) - i32::from(column);
        let gap = gap.unsigned_abs() as u16;
        if into.closest_column_gap.is_none_or(|best| gap < best) {
            into.closest_column_gap = Some(gap);
        }
        if x_pixel_to_column(u16::from(record.pixel)) != column {
            continue;
        }
        into.column_pass += 1;
        if x_pixel_mask(u16::from(record.pixel)) & entry.sprite == 0 {
            continue;
        }
        into.mask_pass += 1;
        if !into.candidates.contains(&frame) {
            into.candidates.push(frame);
        }
    }
}

/// Ride one seed on 【P213a】's hand and fill **two** funnels: `every` (every armed bomb draw
/// pass of a live record) and `gained` (only the passes where the record gained a byte column,
/// the shape 【P160a】 identified as the only one where the shell pass cannot have eaten the
/// overlap one pass earlier). Zero pokes, zero construction; the page is still compared against
/// the board every frame, so both funnels describe the board's own deaths.
fn p251_funnel_seeded(rng_seed: u32) -> (P251Funnel, P251Funnel) {
    let mut m = boot_quiet_game(rng_seed);
    let snapshot = domain_export::snapshot(&m.bus);
    let page = Screen::from_page(&page_of(&m)).expect("the board's page is a page");
    let mut game = Game::new(snapshot, page);
    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    let mut every = P251Funnel::default();
    let mut gained = P251Funnel::default();
    loop {
        let view = BotView::from_snapshot(game.snapshot());
        let key = decide(&view, &mut history, latch.frame);
        if let Some(key) = key {
            m.key_down(key);
            latch.issue(key);
            game.press_key(key);
        }
        let buttons = [m.bus.button[0], m.bus.button[1]];
        let before = game.snapshot().clone();
        let frame = every.frames;

        let live: Vec<usize> = (0..before.bombs.len())
            .filter(|&s| before.bombs[s].status != 0 && before.bombs[s].y < BOMB_CONTACT_FLOOR)
            .collect();
        if !live.is_empty() {
            every.live_bomb_frames += 1;
            gained.live_bomb_frames += 1;
            let window = scan_window_from_machine(&m);
            for slot in &live {
                let bomb = before.bombs[*slot];
                let is_gained = u16::from(bomb.x_hi) == u16::from(bomb.old_x_hi) + 1;
                if is_gained {
                    every.gained_frames += 1;
                    gained.gained_frames += 1;
                }
                for entry in p251_merge_time_bytes(&m, &before, *slot) {
                    let row_after = bomb.y + entry.row_off + 1;
                    let column = bomb.x_hi + entry.side;
                    for (funnel, count) in [(&mut every, true), (&mut gained, is_gained)] {
                        if !count {
                            continue;
                        }
                        funnel.merge_bytes += 1;
                        if entry.lit_before == 0 {
                            continue;
                        }
                        funnel.scan_entries += 1;
                        p251_walk(&entry, row_after, column, &window, frame, funnel);
                    }
                }
            }
        }

        let _ = game.tick(0, buttons);
        latch.advance();
        let pc = m.run_frame(400_000);
        m.key_up();
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "frame {frame}: left MAIN to {pc:#06X}");
            break;
        }
        assert_eq!(
            game.page().page().as_slice(),
            page_of(&m).as_slice(),
            "frame {frame}: the page drifted — the funnel below would no longer be the board's"
        );
        every.frames += 1;
        gained.frames += 1;
    }
    (every, gained)
}

/// 【P251a】the funnel, counted at the machine's gates — and the retraction of 【P250a】.
///
/// 【P250a】 read the scan body correctly (it touches no page byte) and then drew the wrong
/// conclusion from it, writing that `lit_before` is only the domain model's supply condition.
/// It is not: `$6AA7 cmp $6BCE,X` / `$6AAA beq` / `$6AAC jsr $6AC9` put that test on the **call
/// site**, so a dark merge byte never enters the window. Re-counted with the entry gate back in
/// place and with the domain's own resolvers for the other two gates, the densest firing life
/// (seed `$8ACE`, 5,128 frames, the same ride 【P213a】 pins) says:
///
/// * [`P251Funnel::merge_bytes`] sprite bytes were about to be painted by an armed pass, and
///   [`P251Funnel::scan_entries`] of them were already lit ⇒ **that many** calls into the scan;
/// * the views walked got as far as `status_live` → `row_pass` → `column_pass` → `mask_pass`,
///   and `mask_pass == 0`: no frame of this life reaches `$6AFF`/`$6B01`/`$6B06`;
/// * the closest approaches (`closest_row_gap` on the row gate, `closest_column_gap` on the
///   page-column gate, both on the machine's own tables) say by how much the world missed it.
///
/// **What the densest firing life actually measures** (pinned by the asserts below, not printed
/// as prose): 608 painted bytes, **one** lit among them ⇒ the machine called the scan **once** in
/// 5,128 frames. That call walked all eight window slots, six held a live record, and **none**
/// passed `$6AEA cpy $77` — the closest sat **one row** away, which is exactly 【P210a】's
/// off-by-one (`$6A9C inc $77` steps the row before the store). So the story this life tells is
/// not "the spray missed the column": it is that the byte under a falling bomb is essentially
/// never inked, so the scan is barely ever entered — and in the ten gained-column passes, where
/// only the draw pass could have seen the contact, it is entered **zero** times.
///
/// What it does **not** prove: that no legal stimulus reaches the kill — one bot law, one seed,
/// and the window is read at the frame boundary rather than at scan time. And the retraction is
/// not a free pass for 【P210a】 either: its "the witness needs a boundary where the rest of the
/// world already lit the byte" is now *restated as the machine's own entry gate* — a stronger
/// claim than the one 【P250a】 printed, and still weaker than "unreachable". The next question
/// is who could ink a byte under a falling bomb (the other bomb's own trail, a para, the
/// ground, a shell's own residue), not how to aim at a column.
#[test]
fn p251a_the_scan_entry_gate_counts_a_whole_life() {
    let (every, gained) = p251_funnel_seeded(0x8ACE);
    if std::env::var("P251A_TRACE").is_ok() {
        println!("every  {every:?}");
        println!("gained {gained:?}");
    }
    assert_eq!(every.frames, 5_128, "the firing life changed shape");
    assert_eq!(
        (
            every.merge_bytes,
            every.scan_entries,
            every.views,
            every.status_live,
            every.row_pass,
            every.column_pass,
            every.mask_pass
        ),
        (608, 1, 8, 6, 0, 0, 0),
        "the funnel moved — painted bytes / scan entries / views / live / row / column / mask: \
         {every:?}"
    );
    assert_eq!(
        every.closest_row_gap,
        Some(1),
        "the one scan entry of this life no longer misses the row gate by exactly the off-by-one \
         【P210a】 names: {every:?}"
    );
    assert_eq!(
        (gained.merge_bytes, gained.scan_entries, gained.views),
        (80, 0, 0),
        "the gained-column subset moved — the shape 【P160a】 identified no longer behaves: \
         {gained:?}"
    );
    assert_eq!(
        every.mask_pass, 0,
        "a frame reached the machine's kill condition: {every:?} — 【P210a】's construction is no \
         longer the only witness, re-run it against this ride"
    );
    assert_eq!(
        every.candidates, gained.candidates,
        "the two funnels disagree"
    );
    assert!(
        gained.scan_entries <= gained.merge_bytes && every.scan_entries <= every.merge_bytes,
        "scan entries cannot exceed the bytes that could call them: {every:?} / {gained:?}"
    );
    assert!(
        every.views >= every.status_live
            && every.status_live >= every.row_pass
            && every.row_pass >= every.column_pass
            && every.column_pass >= every.mask_pass,
        "the gate ladder is not monotone — a gate is being counted out of order: {every:?}"
    );
}

/// 【P251a】probe: the same two funnels over more lives.
#[test]
#[ignore = "P251a probe"]
fn p251a_probe_funnel_across_seeds() {
    for seed in [0x8ACEu32, 0x0000, 0x291B, 0x1234] {
        let started = std::time::Instant::now();
        let (every, gained) = p251_funnel_seeded(seed);
        println!(
            "seed {seed:#06x}  frames {:5}  live {:5}  gained {:5}  |  every: bytes {:5} entries \
             {:4} views {:6} live {:5} row {:4} col {:4} mask {:3}  rowgap {:?} colgap {:?}  \
             cand {:?}  |  gained: bytes {:4} entries {:3} views {:5} mask {:3}  {:.1}s",
            every.frames,
            every.live_bomb_frames,
            every.gained_frames,
            every.merge_bytes,
            every.scan_entries,
            every.views,
            every.status_live,
            every.row_pass,
            every.column_pass,
            every.mask_pass,
            every.closest_row_gap,
            every.closest_column_gap,
            every.candidates,
            gained.merge_bytes,
            gained.scan_entries,
            gained.views,
            gained.mask_pass,
            started.elapsed().as_secs_f64(),
        );
    }
}

/// 【P285b】排队①角度维持篇——持角律骑乘：ask 钉在座角（实测 settled 到格点邻角），弹壳会不会在合并帧坐到合并格上？
///
/// 【P285a】给了持管几何图：W2 `$3064`（行 132×列 20）的座角 [24,25,26]、座帧 f2（发射后
/// 第 3 个运动切片）；W1 `$2F3C` 持管族不可共位（行 115 离格 41≠7a+8b）。【P285a】排队的
/// 下一岔＝持角律＋合并帧对齐时机（原话：「座帧 f2 ⇒ 需 fire+2==合并帧；发射帧轴
/// P284a/P284b 判混沌——时机是硬问题」）。本批把 ask 钉在座角上骑一条命：
///
/// ★持角律（行 30）＝行 22 的开火闸身体＋ask 钉死在 [`HOLD_GUN_ANGLE`]：枪管不再追炸弹，
/// 转向座角、坐上后按节奏开火。键只动 desired（±6 格、夹 4..=52），current 每帧向 desired
/// 收敛 ≤4（[`sabotage_domain::gun_turn_step`]）——★键格约束（本批实测结论）：desired 的
/// ±6 格点锚在骑乘起始角（seed $0015 实测 4：{4,10,16,22,28,34,40,46,52}），座角 24/25/26
/// 都不在格点上，半键距容差 3 下 ask 24 settled 到 22、ask 25/26 settled 到 28——键驱动
/// 持角律被键距挡在座角之外。三个 ask（24/25/26）各骑一条 W2 命（词 `$0015`），问：
/// settled 在格点上的枪管放出的壳，会不会在合并帧坐到合并格上？
///
/// ★量测（每条持角律命）：①枪角／desired 逐帧账（settled 实证＋键格约束直证：desired
/// 全程只走 ±6 格点、从不碰 24/25/26）；②槽 0 占用账（发射／退休帧号——发射节奏）；
/// ③`$3064` 写流（[`PageWriter`] 点名：BombDraw＝合并帧、ShellPixel＝座帧）；④对齐＝
/// BombDraw 帧 ∩ ShellPixel 帧（合并帧上有没有壳墨）；⑤座帧命中＝post[launch+2] 坐行
/// 132×列 20（【P285a】座帧 f2 几何的活世界尺）。对照锚一条：W2 对照骑（行 22、词
/// `$0015`）复确认【P283g】/【P284b】pin（死 10,231、绿帧 f4,964、写流 116 笔）。
///
/// ★读数即答案：键格约束在枪角层已决（settled 断言钉死 22/28/28、desired 账直证格点）；
/// 活世界读数（对齐／合并／座帧命中）复确认普查——壳从 22/28 出发坐不上 `$3064`（【P285a】：
/// 角 22 最近 2、角 28 最近 1，皆非严共位）。下一岔＝非键持角机制（paddle 直驱 desired 或
/// 快照直注——game.rs 无 poke seam 已核）以真持座角，或转向扫瞄族共位时刻表。
#[test]
#[ignore = "P285b 探针：持角律世界骑乘（3 持角×W2＋对照 pin），约 3~5 分钟"]
fn p285b_the_hold_angle_law_asks_whether_a_pinned_barrel_seats_the_merge_frame() {
    /// 帧上限——最长寿的对照命 10,231 帧，上限只是防空转。
    const CAP: u32 = 20_000;
    /// W2 合并格：【P283f】/【P283g】台账钉住的 `$3064`。
    const WATCH_W2: u16 = 12_388;
    /// W2 对照骑的死亡帧（【P283g】原读数，【P284b】复测）。
    const W2_DEATH: u32 = 10_231;
    /// W2 三闸同帧全绿那一帧（【P283g】原读数）。
    const W2_GREEN_FRAME: u32 = 4_964;
    /// W2 对照骑 `$3064` 写流总笔数 pin（【P284b】钉过 116）。
    const W2_WATCH_TOTAL: usize = 116;
    /// 持角律的三个 ask——【P285a】普查的 W2 座角。
    const HOLDS: [u8; 3] = [24, 25, 26];
    /// `PageWriter` 槽号（【P252a】口径）。
    const SLOT_BOMB_DRAW: usize = 2;
    const SLOT_SHELL_PIXEL: usize = 11;
    /// W2 合并格的行×列（【P285a】① 格定位）。
    const W2_SEAT_ROW: u8 = 132;
    const W2_SEAT_COL: u8 = 20;

    /// 持角律世界的骑乘账：逐帧枪角／desired（tick 前口径＝律看见的角）＋槽 0 占用后账
    /// （【P283c】模式）＋watched 格写流（【P280a】模式）。
    struct HoldRide {
        gun_angles: Vec<u8>,
        gun_desired: Vec<u8>,
        post: Vec<Shell>,
        launches: Vec<u32>,
        watch_writes: Vec<(u32, u8, u8, usize)>,
        death: u32,
    }

    /// 持角律骑乘：行 30 律＋watch `$3064`，逐帧记枪角／槽 0／写流，骑到机器自宣退休。
    fn hold_world_ride(seed: u16, law: BotLaw, watch: u16, label: &str) -> HoldRide {
        let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(seed);
        state.law = Some(law);
        game.arm_page_change_log();
        let mut gun_angles: Vec<u8> = Vec::new();
        let mut gun_desired: Vec<u8> = Vec::new();
        let mut pre: Vec<Shell> = Vec::new();
        let mut post: Vec<Shell> = Vec::new();
        let mut watch_writes: Vec<(u32, u8, u8, usize)> = Vec::new();
        let mut frame: u32 = 0;
        let death = loop {
            let (angle, desired, shell_before) = {
                let snap = game.snapshot();
                (
                    snap.current_gun_angle,
                    snap.desired_gun_angle,
                    snap.shells[0],
                )
            };
            gun_angles.push(angle);
            gun_desired.push(desired);
            pre.push(shell_before);
            let out = bot_ride_frame(
                &mut m,
                &mut game,
                &mut latch,
                &mut history,
                &mut state,
                frame,
                &mut NoTap,
            );
            post.push(game.snapshot().shells[0]);
            for change in game.page().page_changes() {
                if change.addr == watch {
                    watch_writes.push((
                        frame,
                        change.before,
                        change.after,
                        p252_slot(change.writer),
                    ));
                }
            }
            match out {
                Some(pc) => {
                    assert_eq!(
                        pc, KEYLOOP,
                        "★{label}：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                    );
                    break frame;
                }
                None => {
                    frame += 1;
                    assert!(frame < CAP, "★{label}：这条命在 {CAP} 帧内没死");
                }
            }
        };
        // 结构自证（【P283c】占用账同款）：两本账每帧一条、含死亡帧；pre 帧间连续。
        assert_eq!(
            pre.len(),
            death as usize + 1,
            "★{label}：tick 前账应每帧一条、含死亡帧"
        );
        assert_eq!(post.len(), pre.len(), "★{label}：tick 后账应每帧一条");
        for i in 0..pre.len() - 1 {
            assert_eq!(
                pre[i + 1],
                post[i],
                "★{label}：f{i} tick 前与上一帧 tick 后不连续——占用账漏了一笔"
            );
        }
        let launches: Vec<u32> = (0..pre.len())
            .filter(|&i| !pre[i].is_active() && post[i].is_active())
            .map(|i| i as u32)
            .collect();
        let retires: Vec<u32> = (0..pre.len())
            .filter(|&i| pre[i].is_active() && !post[i].is_active())
            .map(|i| i as u32)
            .collect();
        assert!(
            launches.len().abs_diff(retires.len()) <= 1,
            "★{label}：槽 0 应占用／退休交替：{} 发、{} 退",
            launches.len(),
            retires.len()
        );
        HoldRide {
            gun_angles,
            gun_desired,
            post,
            launches,
            watch_writes,
            death,
        }
    }

    // —— ② 世界锚：W2 对照骑（行 22、词 $0015）pin 复确认（【P283g】/【P284b】模式）——
    let control = p263_ride_joint(
        0x0015,
        aim_at_the_lowest_bomb_and_fire_only_when_aimed,
        CAP,
        Some(WATCH_W2),
    );
    assert_eq!(
        control.death, W2_DEATH,
        "★W2 对照骑的死亡帧必须仍是 {W2_DEATH}——漏斗漂了，本批读数失去参照"
    );
    assert_eq!(
        control.joint.geometry_green,
        vec![(W2_GREEN_FRAME, WATCH_W2, 0, false)],
        "★W2 三闸同帧全绿必须仍是 (f{W2_GREEN_FRAME}, $3064, 0, 暗)"
    );
    assert_eq!(
        control.watch_writes.len(),
        W2_WATCH_TOTAL,
        "★W2 对照骑 $3064 写流必须仍是 {W2_WATCH_TOTAL} 笔——漏斗漂了"
    );
    println!(
        "P285b ② 世界锚：W2 对照骑（行 22、词 $0015）pin 全复现——死 {}／绿帧 f{} $3064 槽 0 暗／写流 {} 笔",
        control.death,
        W2_GREEN_FRAME,
        control.watch_writes.len()
    );

    // —— ①③④ 持角律世界：三个 ask 各骑一条 W2 命 ——
    let mut verdicts: Vec<String> = Vec::new();
    let mut any_aligned = false;
    let mut any_merge = false;
    for &hold in &HOLDS {
        set_hold_gun_angle(hold);
        let ride = hold_world_ride(
            0x0015,
            hold_gun_angle_and_fire,
            WATCH_W2,
            &format!("持角 {hold}"),
        );
        set_hold_gun_angle(u8::MAX);

        // ① 枪角 settled 实证（★键格约束，本批结论）：键只走 ±6 格点（锚在起始角），座角
        //    24/25/26 都不在格点上——半键距容差 3 下实测 settled：24→22、25→28、26→28。
        let expected_settle: u8 = if hold == 24 { 22 } else { 28 };
        assert_eq!(
            ride.gun_angles[10], expected_settle,
            "★持角 {hold}：第 10 帧枪角应 settled 到 {expected_settle}（键格约束），实为 {}",
            ride.gun_angles[10]
        );
        assert_eq!(
            ride.gun_angles[50], expected_settle,
            "★持角 {hold}：第 50 帧枪角应仍在 {expected_settle}（settled 稳定），实为 {}",
            ride.gun_angles[50]
        );
        // ★键格约束直证：desired 全程只走锚在起始角的 ±6 格点，从不碰座角 24/25/26。
        let lattice_base = ride.gun_desired[0];
        for (i, &d) in ride.gun_desired.iter().enumerate() {
            assert_eq!(
                d.abs_diff(lattice_base) % STEER_KEY_STEP,
                0,
                "★持角 {hold}：f{i} desired={d} 不在 ±{STEER_KEY_STEP} 格点上——键格约束被破坏"
            );
            assert!(
                !HOLDS.contains(&d),
                "★持角 {hold}：f{i} desired={d} 竟是座角——键格约束不该被触碰"
            );
        }
        assert!(
            !HOLDS.contains(&expected_settle),
            "★持角 {hold}：settled 角 {expected_settle} 不该是座角"
        );
        let mut histogram: BTreeMap<u8, u32> = BTreeMap::new();
        for &angle in &ride.gun_angles {
            *histogram.entry(angle).or_insert(0) += 1;
        }
        let mut top: Vec<(u8, u32)> = histogram.into_iter().collect();
        top.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        top.truncate(3);

        // ③ $3064 写流：BombDraw（合并帧）／ShellPixel（座帧）／其余。
        let bomb_draw_frames: Vec<u32> = ride
            .watch_writes
            .iter()
            .filter(|w| w.3 == SLOT_BOMB_DRAW)
            .map(|w| w.0)
            .collect();
        let shell_pixel_frames: Vec<u32> = ride
            .watch_writes
            .iter()
            .filter(|w| w.3 == SLOT_SHELL_PIXEL)
            .map(|w| w.0)
            .collect();
        let other_writes =
            ride.watch_writes.len() - bomb_draw_frames.len() - shell_pixel_frames.len();

        // ④ 对齐：BombDraw 帧 ∩ ShellPixel 帧（合并帧上有没有壳墨）。
        let aligned: Vec<u32> = bomb_draw_frames
            .iter()
            .filter(|f| shell_pixel_frames.contains(f))
            .copied()
            .collect();

        // 座帧 vs 发射帧+2：槽 0 每发 L，post[L+2] 是否恰坐 $3064（行 132×列 20）——
        // 【P285a】普查几何（座帧 f2）在活世界的复现尺。
        let mut seat_hits = 0usize;
        let mut seat_checked = 0usize;
        for &launch in &ride.launches {
            let seat_frame = launch + 2;
            if (seat_frame as usize) < ride.post.len() {
                seat_checked += 1;
                let shell = ride.post[seat_frame as usize];
                if shell.is_active()
                    && shell.y.hi == W2_SEAT_ROW
                    && x_pixel_to_column(u16::from(shell.x.hi)) == W2_SEAT_COL
                {
                    seat_hits += 1;
                }
            }
        }

        println!(
            "P285b ①③ 持角 {hold}：settled {expected_settle}（键格锚 {lattice_base}、desired 全程 ±{STEER_KEY_STEP} 格点不碰座角）／死 {}／槽 0 发射 {}（首 {:?}、末 {:?}）／枪角 top {top:?}／\
             $3064 写流 {} 笔＝BombDraw {} 帧＋ShellPixel {} 帧＋其余 {other_writes}／\
             座帧命中 {seat_hits}/{seat_checked}（发射帧+2 坐 $3064）",
            ride.death,
            ride.launches.len(),
            ride.launches.first(),
            ride.launches.last(),
            ride.watch_writes.len(),
            bomb_draw_frames.len(),
            shell_pixel_frames.len(),
        );
        println!(
            "P285b ④ 持角 {hold} 对齐：BombDraw 帧 ∩ ShellPixel 帧＝{} 帧 {:?}（合并帧上{}壳墨）",
            aligned.len(),
            aligned,
            if aligned.is_empty() { "没有" } else { "有" },
        );
        any_aligned |= !aligned.is_empty();
        any_merge |= !bomb_draw_frames.is_empty();
        verdicts.push(format!(
            "持角 {hold}：settled {expected_settle}、死 {}、合并帧 {}、座帧 {}、对齐 {} 帧、座帧命中 {seat_hits}/{seat_checked}",
            ride.death,
            bomb_draw_frames.len(),
            shell_pixel_frames.len(),
            aligned.len()
        ));
    }

    println!(
        "★P285b 判定：键格约束把键驱动持角律挡在座角之外——ask 钉座角 24/25/26，枪管实际 \
         settled 到 ±6 格点上（逐条读数含 settled 实证）；desired 全程只走格点、从不碰座角 \
         （直证）；活世界：{}——{}；下一岔＝非键持角机制（paddle 直驱 desired 或快照直注——\
         game.rs 无 poke seam 已核）以真持座角 24/25/26，或转向扫瞄族共位时刻表",
        verdicts.join("｜"),
        if any_aligned {
            "时机维非空：持角律世界合并帧与座帧撞上——下一岔＝把这条对齐钉成证人"
        } else if any_merge {
            "时机维空但合并帧在：座帧错过合并帧（与 P284a/P284b 帧轴混沌一致）"
        } else {
            "持角律世界不合并 $3064：合并搬走（世界分岔的又一种形态）"
        }
    );
}

/// 【P285c】排队①角度维兑现（正·机制）——paddle 持角律骑乘：模拟通道绕过键格约束，desired 直接钉在座角上，弹壳会不会在合并帧坐到合并格上？
///
/// 【P285b】把键驱动持角律判了负：键只走 ±6 格点（锚在起始角 4），座角 24/25/26 都不在格点上，
/// ask 钉座角实测 settled 到 22/28/28——键格约束把键驱动持角律挡在座角之外。【P285b】排队的
/// 下一岔＝非键持角机制（原话：「paddle 直驱 desired 或快照直注——game.rs 无 poke seam 已核」）。
/// 本批兑现前一条：paddle 是模拟通道，[`sabotage_domain::machine_shape::turret_input_step`] 的
/// paddle 段把 reading **绝对写入** desired（首帧 real move、之后 diff=0 静默持住）——固定 port
/// 的 reading 就是座角本身，键格约束在这条通道上不成立。
///
/// ★机制（读码＋【P162b】反推链）：port 位置 → [`sabotage_domain::paddle_window_for_count`] →
/// count → [`sabotage_domain::read_paddle_value`] → reading＝座角（round-trip 本批每条命骑前断言）。
/// 座角 24/25/26 → count 146/142/138（带 144-147/140-143/136-139——read_paddle_value 在带内恒等，
/// ±1 浮点漂不出带）。
///
/// ★挂法（零生产码改动）：[`start_a_bot_ride`](crate::domain_survival_bot_tests::start_a_bot_ride)
/// `(0x0015)`（AtRest 开局，与对照同一条命）→ 骑前 `m.set_paddle(0/1, port)` 双 port 同挂＋
/// `state.knobs = Knobs::Parked([port, port])`（板读自己的 `$42DE` port、会话 `tick_positions` 读
/// 自己的 `$42DE`——两侧答同一个 count，逐帧契约不变）＋行 31 律
/// ([`hold_gun_angle_and_fire_via_paddle`])：steer=false——键 0xC4/0xC6 永不踩 desired（免得 ±6
/// 格点把持角踩回格点），律只开火不转向。
///
/// ★量测（每条持角律命）：①枪角／desired 逐帧账——★键格约束反转直证：desired 自首帧起恒等于
/// 座角（【P285b】是「desired 全程只走格点从不碰座角」，本批反过来）；②槽 0 占用账（发射／退休帧号）；
/// ③`$3064` 写流（BombDraw＝合并帧、ShellPixel＝座帧）；④对齐＝BombDraw 帧 ∩ ShellPixel 帧；
/// ⑤座帧命中＝post[launch+2] 坐行 132×列 20（【P285a】座帧 f2 几何的活世界尺）；⑥★合并帧记录在场
/// ＝BombDraw 帧 f 上 post[f] 坐合并格（contact∧match 代理——kill 链坐在真记录上，扫描体读的就是
/// 这条记录）。对照锚一条：W2 对照骑（行 22、词 `$0015`）复确认【P283g】/【P284b】pin（死 10,231、
/// 绿帧 f4,964、写流 116 笔）。
///
/// ★读数即答案：settled==座角＋desired 账直证＝paddle 持角机制成立（键格约束的解）；活世界读数
/// （对齐／合并／座帧命中／合并帧记录在场）问：真持座角的枪管放出的壳，会不会在合并帧坐到合并格上
/// ——【P285a】普查说座角 24/25/26 严共位（f2 穿格），键格约束拿走了这个验证机会，本批把机会拿回来。
/// 无论哪支都是有名字的边界读数。
#[test]
#[ignore = "P285c 探针：paddle 持角律世界骑乘（3 座角×W2＋对照 pin），约 3~5 分钟"]
fn p285c_the_paddle_hold_asks_whether_a_true_seat_angle_seats_the_merge_frame() {
    /// 帧上限——最长寿的对照命 10,231 帧，上限只是防空转。
    const CAP: u32 = 20_000;
    /// W2 合并格：【P283f】/【P283g】台账钉住的 `$3064`。
    const WATCH_W2: u16 = 12_388;
    /// W2 对照骑的死亡帧（【P283g】原读数，【P284b】复测）。
    const W2_DEATH: u32 = 10_231;
    /// W2 三闸同帧全绿那一帧（【P283g】原读数）。
    const W2_GREEN_FRAME: u32 = 4_964;
    /// W2 对照骑 `$3064` 写流总笔数 pin（【P284b】钉过 116）。
    const W2_WATCH_TOTAL: usize = 116;
    /// paddle 持角律的三个 ask——【P285a】普查的 W2 座角。
    const HOLDS: [u8; 3] = [24, 25, 26];
    /// `PageWriter` 槽号（【P252a】口径）。
    const SLOT_BOMB_DRAW: usize = 2;
    const SLOT_SHELL_PIXEL: usize = 11;
    /// W2 合并格的行×列（【P285a】① 格定位）。
    const W2_SEAT_ROW: u8 = 132;
    const W2_SEAT_COL: u8 = 20;

    /// 【P162b】同款反推链（local copy——原件是 [`domain_paddle_band_tests`] 的私有 fn）：
    /// 座角 → count → 窗口 → port 位置。
    fn port_for_angle(angle: u8) -> f64 {
        let count = sabotage_domain::paddle_count_for_angle(angle)
            .expect("the aiming laws only ask for angles inside the fan");
        f64::from(sabotage_domain::paddle_window_for_count(count))
            / apple2_machine::bus::PADDLE_SCALE
    }

    /// paddle 持角律世界的骑乘账：逐帧枪角／desired（tick 前口径＝律看见的角）＋槽 0 占用后账
    /// （【P283c】模式）＋watched 格写流（【P280a】模式）。
    struct HoldRide {
        gun_angles: Vec<u8>,
        gun_desired: Vec<u8>,
        post: Vec<Shell>,
        launches: Vec<u32>,
        watch_writes: Vec<(u32, u8, u8, usize)>,
        death: u32,
    }

    /// paddle 持角律骑乘：行 31 律＋watch `$3064`＋双 port 挂在 `port`，逐帧记枪角／槽 0／写流，
    /// 骑到机器自宣退休。
    fn hold_world_ride(seed: u16, law: BotLaw, watch: u16, label: &str, port: f64) -> HoldRide {
        let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(seed);
        state.law = Some(law);
        // ★P285c：paddle 持角挂板——双 port 同挂一个位置＋Knobs::Parked 同挂（板读自己的
        // `$42DE` port、会话 tick_positions 读自己的 `$42DE`——两侧答同一个 count）。
        m.set_paddle(0, port);
        m.set_paddle(1, port);
        state.knobs = Knobs::Parked([port, port]);
        game.arm_page_change_log();
        let mut gun_angles: Vec<u8> = Vec::new();
        let mut gun_desired: Vec<u8> = Vec::new();
        let mut pre: Vec<Shell> = Vec::new();
        let mut post: Vec<Shell> = Vec::new();
        let mut watch_writes: Vec<(u32, u8, u8, usize)> = Vec::new();
        let mut frame: u32 = 0;
        let death = loop {
            let (angle, desired, shell_before) = {
                let snap = game.snapshot();
                (
                    snap.current_gun_angle,
                    snap.desired_gun_angle,
                    snap.shells[0],
                )
            };
            gun_angles.push(angle);
            gun_desired.push(desired);
            pre.push(shell_before);
            let out = bot_ride_frame(
                &mut m,
                &mut game,
                &mut latch,
                &mut history,
                &mut state,
                frame,
                &mut NoTap,
            );
            post.push(game.snapshot().shells[0]);
            for change in game.page().page_changes() {
                if change.addr == watch {
                    watch_writes.push((
                        frame,
                        change.before,
                        change.after,
                        p252_slot(change.writer),
                    ));
                }
            }
            match out {
                Some(pc) => {
                    assert_eq!(
                        pc, KEYLOOP,
                        "★{label}：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                    );
                    break frame;
                }
                None => {
                    frame += 1;
                    assert!(frame < CAP, "★{label}：这条命在 {CAP} 帧内没死");
                }
            }
        };
        // 结构自证（【P283c】占用账同款）：两本账每帧一条、含死亡帧；pre 帧间连续。
        assert_eq!(
            pre.len(),
            death as usize + 1,
            "★{label}：tick 前账应每帧一条、含死亡帧"
        );
        assert_eq!(post.len(), pre.len(), "★{label}：tick 后账应每帧一条");
        for i in 0..pre.len() - 1 {
            assert_eq!(
                pre[i + 1],
                post[i],
                "★{label}：f{i} tick 前与上一帧 tick 后不连续——占用账漏了一笔"
            );
        }
        let launches: Vec<u32> = (0..pre.len())
            .filter(|&i| !pre[i].is_active() && post[i].is_active())
            .map(|i| i as u32)
            .collect();
        let retires: Vec<u32> = (0..pre.len())
            .filter(|&i| pre[i].is_active() && !post[i].is_active())
            .map(|i| i as u32)
            .collect();
        assert!(
            launches.len().abs_diff(retires.len()) <= 1,
            "★{label}：槽 0 应占用／退休交替：{} 发、{} 退",
            launches.len(),
            retires.len()
        );
        HoldRide {
            gun_angles,
            gun_desired,
            post,
            launches,
            watch_writes,
            death,
        }
    }

    // —— ② 世界锚：W2 对照骑（行 22、词 $0015）pin 复确认（【P283g】/【P284b】模式）——
    let control = p263_ride_joint(
        0x0015,
        aim_at_the_lowest_bomb_and_fire_only_when_aimed,
        CAP,
        Some(WATCH_W2),
    );
    assert_eq!(
        control.death, W2_DEATH,
        "★W2 对照骑的死亡帧必须仍是 {W2_DEATH}——漏斗漂了，本批读数失去参照"
    );
    assert_eq!(
        control.joint.geometry_green,
        vec![(W2_GREEN_FRAME, WATCH_W2, 0, false)],
        "★W2 三闸同帧全绿必须仍是 (f{W2_GREEN_FRAME}, $3064, 0, 暗)"
    );
    assert_eq!(
        control.watch_writes.len(),
        W2_WATCH_TOTAL,
        "★W2 对照骑 $3064 写流必须仍是 {W2_WATCH_TOTAL} 笔——漏斗漂了"
    );
    println!(
        "P285c ② 世界锚：W2 对照骑（行 22、词 $0015）pin 全复现——死 {}／绿帧 f{} $3064 槽 0 暗／写流 {} 笔",
        control.death, W2_GREEN_FRAME, control.watch_writes.len()
    );

    // —— ①③④⑤⑥ paddle 持角律世界：三个座角各骑一条 W2 命 ——
    let mut verdicts: Vec<String> = Vec::new();
    let mut any_merge_present = false;
    let mut any_merge = false;
    for &hold in &HOLDS {
        set_hold_gun_angle(hold);
        let port = port_for_angle(hold);
        // round-trip 守卫：port → count → reading 必须恰是座角本身（【P162b】反推链的活世界复认）。
        let count = sabotage_domain::paddle_count_for_position(port);
        assert_eq!(
            count,
            sabotage_domain::paddle_count_for_angle(hold).expect("座角在扇面内"),
            "★paddle 持角 {hold}：port {port} 反推出的 count {count} 不是座角的 count——反推链断了"
        );
        assert_eq!(
            sabotage_domain::read_paddle_value(count),
            hold,
            "★paddle 持角 {hold}：count {count} 的 reading 不是座角——paddle 直驱的源头断了"
        );
        let ride = hold_world_ride(
            0x0015,
            hold_gun_angle_and_fire_via_paddle,
            WATCH_W2,
            &format!("paddle 持角 {hold}"),
            port,
        );
        set_hold_gun_angle(u8::MAX);

        // ① 枪角 settled 实证（★键格约束反转，本批结论）：paddle 把座角绝对写入 desired，
        //    current 每帧向 desired 收敛 ≤4——第 10／50 帧都应恰坐在座角上。
        assert_eq!(
            ride.gun_angles[10], hold,
            "★paddle 持角 {hold}：第 10 帧枪角应 settled 到座角 {hold}（paddle 直驱），实为 {}",
            ride.gun_angles[10]
        );
        assert_eq!(
            ride.gun_angles[50], hold,
            "★paddle 持角 {hold}：第 50 帧枪角应仍在座角 {hold}（settled 稳定），实为 {}",
            ride.gun_angles[50]
        );
        // ★键格约束反转直证：desired 自首帧起恒等于座角——paddle 是模拟通道，键格约束在这条
        //   通道上不成立（【P285b】键驱动是「desired 全程只走格点从不碰座角」，本批反过来）。
        for (i, &d) in ride.gun_desired.iter().enumerate().skip(1) {
            assert_eq!(
                d, hold,
                "★paddle 持角 {hold}：f{i} desired={d} 不是座角——paddle 直驱断了"
            );
        }

        // 枪角直方图 top-3（settled 之后的驻留角分布）。
        let mut histogram: BTreeMap<u8, u32> = BTreeMap::new();
        for &angle in &ride.gun_angles {
            *histogram.entry(angle).or_insert(0) += 1;
        }
        let mut top: Vec<(u8, u32)> = histogram.into_iter().collect();
        top.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        top.truncate(3);

        // ③ $3064 写流：BombDraw（合并帧）／ShellPixel（座帧）／其余。
        let bomb_draw_frames: Vec<u32> = ride
            .watch_writes
            .iter()
            .filter(|w| w.3 == SLOT_BOMB_DRAW)
            .map(|w| w.0)
            .collect();
        let shell_pixel_frames: Vec<u32> = ride
            .watch_writes
            .iter()
            .filter(|w| w.3 == SLOT_SHELL_PIXEL)
            .map(|w| w.0)
            .collect();
        let other_writes =
            ride.watch_writes.len() - bomb_draw_frames.len() - shell_pixel_frames.len();

        // ④ 对齐：BombDraw 帧 ∩ ShellPixel 帧（合并帧上有没有壳墨）。
        let aligned: Vec<u32> = bomb_draw_frames
            .iter()
            .filter(|f| shell_pixel_frames.contains(f))
            .copied()
            .collect();

        // ⑤ 座帧 vs 发射帧+2：槽 0 每发 L，post[L+2] 是否恰坐 $3064（行 132×列 20）——
        //    【P285a】普查几何（座帧 f2）在活世界的复现尺。
        let mut seat_hits = 0usize;
        let mut seat_checked = 0usize;
        for &launch in &ride.launches {
            let seat_frame = launch + 2;
            if (seat_frame as usize) < ride.post.len() {
                seat_checked += 1;
                let shell = ride.post[seat_frame as usize];
                if shell.is_active()
                    && shell.y.hi == W2_SEAT_ROW
                    && x_pixel_to_column(u16::from(shell.x.hi)) == W2_SEAT_COL
                {
                    seat_hits += 1;
                }
            }
        }

        // ⑥ ★合并帧记录在场：BombDraw 帧 f 上 post[f] 是否恰坐合并格（行 132×列 20）——
        //    contact∧match 代理（kill 链坐在真记录上，扫描体读的就是这条记录）。
        let mut merge_present = 0usize;
        for &f in &bomb_draw_frames {
            let shell = ride.post[f as usize];
            if shell.is_active()
                && shell.y.hi == W2_SEAT_ROW
                && x_pixel_to_column(u16::from(shell.x.hi)) == W2_SEAT_COL
            {
                merge_present += 1;
            }
        }

        println!(
            "P285c ①③ paddle 持角 {hold}：settled {hold}（paddle 直驱、desired 自首帧恒等于座角）／死 {}／槽 0 发射 {}（首 {:?}、末 {:?}）／枪角 top {top:?}／\
             $3064 写流 {} 笔＝BombDraw {} 帧＋ShellPixel {} 帧＋其余 {other_writes}／\
             座帧命中 {seat_hits}/{seat_checked}（发射帧+2 坐 $3064）／合并帧记录在场 {merge_present}/{}",
            ride.death,
            ride.launches.len(),
            ride.launches.first(),
            ride.launches.last(),
            ride.watch_writes.len(),
            bomb_draw_frames.len(),
            shell_pixel_frames.len(),
            bomb_draw_frames.len(),
        );
        println!(
            "P285c ④⑥ paddle 持角 {hold}：BombDraw∩ShellPixel＝{} 帧 {:?}（合并帧上{}壳墨）／合并帧记录在场 {merge_present}/{}（contact∧match 代理）",
            aligned.len(),
            aligned,
            if aligned.is_empty() { "没有" } else { "有" },
            bomb_draw_frames.len(),
        );
        any_merge_present |= merge_present > 0;
        any_merge |= !bomb_draw_frames.is_empty();
        verdicts.push(format!(
            "paddle 持角 {hold}：settled {hold}、死 {}、合并帧 {}、座帧 {}、对齐 {} 帧、座帧命中 {seat_hits}/{seat_checked}、合并帧在场 {merge_present}",
            ride.death,
            bomb_draw_frames.len(),
            shell_pixel_frames.len(),
            aligned.len(),
        ));
    }

    let finding = if any_merge_present {
        "出现合并帧记录在场＝首次自然接触∧匹配候选"
    } else if any_merge {
        "合并帧在但座帧错过（与 P284a/P284b 帧轴混沌一致）"
    } else {
        "持角律世界不合并 $3064：合并搬走（世界分岔的又一种形态）"
    };
    let next_fork = if any_merge_present {
        "把合并帧记录在场钉成机器侧证人（$6B06 退役＋$6B09 JSR $6B1D pc 迹，需 defuse_routines(true) 级 pc-watch）"
    } else {
        "扫瞄族共位时刻表（对照世界枪角日程×合并帧×壳轨迹）"
    };
    println!(
        "★P285c 判定：paddle 持角机制成立——键格约束（【P285b】）是键驱动族的硬边界，paddle 模拟通道把 \
         desired 直接钉在座角 24/25/26（settled 实证＋desired 账直证）；活世界：{}——{}；下一岔＝{}",
        verdicts.join("｜"),
        finding,
        next_fork
    );
}

/// 【P285c】排队①(a)——扫瞄族共位时刻表：对照世界枪角日程×合并帧×壳轨迹，
/// 解【P285a】普查 vs 活世界座帧命中 0 的校准点。
///
/// 【P285c】留下的问题：paddle 座角世界座帧命中全 0（post[发射+2] 不坐 132×20），
/// 但 ShellPixel 墨到访 `$3064`（632/880/772 帧）——【P285a】普查「座帧 f2 严共位」
/// 是理想化积分器轨迹读数，活世界发射帧+2 的记录位不坐合并格。本批在对照世界
/// （行 22、词 `$0015`、死 10,231）把三列同时钉上一张时刻表——枪角日程（逐帧）×
/// 合并帧（BombDraw 账）×壳轨迹（槽 0 占用账的逐发落点）——再骑一条 paddle 座角 24
/// 校准命（【P285c】最富样本：40 发），用三把尺（严＝行 132∧列 20【P254a】；
/// 绿＝行 133∧列 20【P210a】行闸认 L+1；近失窗＝行距≤4×列距≤2【P159a】）问：
/// 活世界的记录到底坐在哪。
///
/// ★口径：时刻表骑乘＝【P285c】hold_world_ride 同款逐帧账（tick 前枪角／desired＋
/// 槽 0 占用 pre/post＋`$3064` 写流），对照世界与 [`p263_ride_joint`] 锚的写流逐字节
/// 对钉（同种同律两骑写流必须同一——不同即时刻表骑乘自身先红）；最近 approach＝
/// 一发飞行全程（发射帧+1 起到退休）里 |行−132|＋|列−20| 最小的那一帧（k*）；
/// 壳到访帧 k＝该帧之前最近一次发射的帧差；any-k 坐格＝飞行全程任一帧记录坐格。
///
/// ★两种读数都是答案：活世界记录最近 approach 坐绿几何（133×20）⇒ 校准点＝行闸口径
/// （严共位是持管理想化读数、扫描行闸认 L+1、座帧命中 0 是口径差不是几何否定）；
/// 最近 approach 仍离两几何都远 ⇒ 校准点＝轨迹差（发射位置／枪角日程离开普查参照）。
/// 对照世界时刻表同时回答扫瞄族墨级共位结构：合并帧枪角在不在座角集 [24,25,26]、
/// 发射角集合、壳墨距合并帧（【P283g】106/55 帧与破片 8 帧口径的重算）。
#[test]
#[ignore = "P285d 探针：扫瞄族共位时刻表（对照世界时刻表＋paddle 座角 24 校准骑），约 1~2 分钟"]
fn p285d_the_scan_family_timetable_asks_where_the_living_world_record_really_sits() {
    /// 帧上限——最长寿的对照命 10,231 帧，上限只是防空转。
    const CAP: u32 = 20_000;
    /// W2 合并格：【P283f】/【P283g】台账钉住的 `$3064`。
    const WATCH_W2: u16 = 12_388;
    /// W2 对照骑的死亡帧（【P283g】原读数，【P284b】复测）。
    const W2_DEATH: u32 = 10_231;
    /// W2 三闸同帧全绿那一帧＝第一次合并帧（【P283g】原读数）。
    const W2_GREEN_FRAME: u32 = 4_964;
    /// W2 第二次合并帧（【P283g】：f10,022 $00->$C0）。
    const W2_SECOND_MERGE: u32 = 10_022;
    /// W2 对照骑 `$3064` 写流总笔数 pin（【P284b】钉过 116）。
    const W2_WATCH_TOTAL: usize = 116;
    /// `PageWriter` 槽号（【P252a】口径）。
    const SLOT_BOMB_DRAW: usize = 2;
    const SLOT_SHELL_PIXEL: usize = 11;
    /// W2 合并格的行×列（【P285a】① 格定位。严＝合并格本身；绿＝合并行+1【P210a】）。
    const W2_SEAT_ROW: u8 = 132;
    const W2_SEAT_COL: u8 = 20;
    /// 【P283g】ShellPixel 10 帧段（runs 口径）——时刻表参照系 pin。
    const P283G_SHELL_SEGMENTS: [(u32, u32); 10] = [
        (460, 461),
        (1042, 1043),
        (2396, 2397),
        (3043, 3044),
        (4328, 4329),
        (4857, 4858),
        (5669, 5670),
        (6854, 6859),
        (9137, 9140),
        (9964, 9967),
    ];
    /// 一发飞行跟踪上限（防空转）——一发飞行至多数十帧。
    const FLIGHT_CAP: usize = 64;

    /// 【P162b】同款反推链（local copy——原件是 [`domain_paddle_band_tests`] 的私有 fn）：
    /// 座角 → count → 窗口 → port 位置。
    fn port_for_angle(angle: u8) -> f64 {
        let count = sabotage_domain::paddle_count_for_angle(angle)
            .expect("the aiming laws only ask for angles inside the fan");
        f64::from(sabotage_domain::paddle_window_for_count(count))
            / apple2_machine::bus::PADDLE_SCALE
    }

    /// 记录对合并格的三把尺现场：(严行差, 严列差, 绿行差, 绿列差)——绿几何＝合并行+1
    /// （【P210a】行闸认 L+1）。调用方保证记录活跃时才问。
    fn seat_gaps(shell: &Shell) -> (i32, i32, i32, i32) {
        let row = i32::from(shell.y.hi);
        let col = i32::from(x_pixel_to_column(u16::from(shell.x.hi)));
        (
            row - i32::from(W2_SEAT_ROW),
            col - i32::from(W2_SEAT_COL),
            row - i32::from(W2_SEAT_ROW) - 1,
            col - i32::from(W2_SEAT_COL),
        )
    }

    /// 帧距（绝对值）。
    fn frame_dist(a: u32, b: u32) -> u32 {
        a.abs_diff(b)
    }

    /// f 之前（含 f）最近一次发射的帧号。
    fn last_launch_before(ride: &TimetableRide, f: u32) -> Option<u32> {
        let mut launch: Option<u32> = None;
        for &l in &ride.launches {
            if l > f {
                break;
            }
            launch = Some(l);
        }
        launch
    }

    /// 时刻表骑乘账（【P285c】HoldRide 同款＋pre 账）：逐帧枪角／desired（tick 前口径）
    /// ＋槽 0 占用 pre/post（【P283c】模式）＋watched 格写流（【P280a】模式）。
    struct TimetableRide {
        gun_angles: Vec<u8>,
        gun_desired: Vec<u8>,
        post: Vec<Shell>,
        launches: Vec<u32>,
        watch_writes: Vec<(u32, u8, u8, usize)>,
        death: u32,
    }

    /// 一发的飞行账（flight_of 的返回）。
    struct FlightAccount {
        angle: u8,
        strict_hits: Vec<u32>,
        green_hits: Vec<u32>,
        best: Option<(u32, i32, i32)>,
    }

    /// 时刻表骑乘：对照世界（paddle=None，行 22 律）或 paddle 座角挂板（Some(port)），
    /// 同一种子逐帧记枪角／槽 0／写流，骑到机器自宣退休。
    fn timetable_ride(
        seed: u16,
        law: BotLaw,
        watch: u16,
        label: &str,
        paddle: Option<f64>,
    ) -> TimetableRide {
        let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(seed);
        state.law = Some(law);
        if let Some(port) = paddle {
            // ★P285c 同款挂板：双 port 同挂一个位置＋Knobs::Parked 同挂（板读自己的
            // `$42DE` port、会话 tick_positions 读自己的 `$42DE`——两侧答同一个 count）。
            m.set_paddle(0, port);
            m.set_paddle(1, port);
            state.knobs = Knobs::Parked([port, port]);
        }
        game.arm_page_change_log();
        let mut gun_angles: Vec<u8> = Vec::new();
        let mut gun_desired: Vec<u8> = Vec::new();
        let mut pre: Vec<Shell> = Vec::new();
        let mut post: Vec<Shell> = Vec::new();
        let mut watch_writes: Vec<(u32, u8, u8, usize)> = Vec::new();
        let mut frame: u32 = 0;
        let death = loop {
            let (angle, desired, shell_before) = {
                let snap = game.snapshot();
                (
                    snap.current_gun_angle,
                    snap.desired_gun_angle,
                    snap.shells[0],
                )
            };
            gun_angles.push(angle);
            gun_desired.push(desired);
            pre.push(shell_before);
            let out = bot_ride_frame(
                &mut m,
                &mut game,
                &mut latch,
                &mut history,
                &mut state,
                frame,
                &mut NoTap,
            );
            post.push(game.snapshot().shells[0]);
            for change in game.page().page_changes() {
                if change.addr == watch {
                    watch_writes.push((
                        frame,
                        change.before,
                        change.after,
                        p252_slot(change.writer),
                    ));
                }
            }
            match out {
                Some(pc) => {
                    assert_eq!(
                        pc, KEYLOOP,
                        "★{label}：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                    );
                    break frame;
                }
                None => {
                    frame += 1;
                    assert!(frame < CAP, "★{label}：这条命在 {CAP} 帧内没死");
                }
            }
        };
        // 结构自证（【P283c】占用账同款）：两本账每帧一条、含死亡帧；pre 帧间连续。
        assert_eq!(
            pre.len(),
            death as usize + 1,
            "★{label}：tick 前账应每帧一条、含死亡帧"
        );
        assert_eq!(post.len(), pre.len(), "★{label}：tick 后账应每帧一条");
        for i in 0..pre.len() - 1 {
            assert_eq!(
                pre[i + 1],
                post[i],
                "★{label}：f{i} tick 前与上一帧 tick 后不连续——占用账漏了一笔"
            );
        }
        let launches: Vec<u32> = (0..pre.len())
            .filter(|&i| !pre[i].is_active() && post[i].is_active())
            .map(|i| i as u32)
            .collect();
        let retires: Vec<u32> = (0..pre.len())
            .filter(|&i| pre[i].is_active() && !post[i].is_active())
            .map(|i| i as u32)
            .collect();
        let n_launches = launches.len();
        let n_retires = retires.len();
        assert!(
            n_launches.abs_diff(n_retires) <= 1,
            "★{label}：槽 0 应占用／退休交替：{n_launches} 发、{n_retires} 退"
        );
        TimetableRide {
            gun_angles,
            gun_desired,
            post,
            launches,
            watch_writes,
            death,
        }
    }

    /// 一发的飞行账：从发射帧+1 起跟踪到退休（或 FLIGHT_CAP），返回
    /// (发射角, 严 any-k 命中帧号, 绿 any-k 命中帧号, 最近 approach (k*, 严行差, 严列差))。
    /// 一发即退（发射+1 已不活跃）⇒ 最近 approach 为 None——单独计数，不进分布。
    fn flight_of(ride: &TimetableRide, launch: u32) -> FlightAccount {
        let angle = ride.gun_angles[launch as usize];
        let mut strict_hits: Vec<u32> = Vec::new();
        let mut green_hits: Vec<u32> = Vec::new();
        let mut best: Option<(u32, i32, i32)> = None;
        let start = launch as usize + 1;
        let end = (start + FLIGHT_CAP).min(ride.post.len());
        for (offset, shell) in ride.post[start..end].iter().enumerate() {
            if !shell.is_active() {
                break;
            }
            let (sr, sc, gr, gc) = seat_gaps(shell);
            let k = (start + offset - launch as usize) as u32;
            if sr == 0 && sc == 0 {
                strict_hits.push(k);
            }
            if gr == 0 && gc == 0 {
                green_hits.push(k);
            }
            let dist = sr.abs() + sc.abs();
            let better = match best {
                Some((_, bsr, bsc)) => dist < bsr.abs() + bsc.abs(),
                None => true,
            };
            if better {
                best = Some((k, sr, sc));
            }
        }
        FlightAccount {
            angle,
            strict_hits,
            green_hits,
            best,
        }
    }

    // —— ① 世界锚：W2 对照骑（行 22、词 $0015）pin 复确认（【P283g】/【P284b】/【P285c】模式）——
    let control = p263_ride_joint(
        0x0015,
        aim_at_the_lowest_bomb_and_fire_only_when_aimed,
        CAP,
        Some(WATCH_W2),
    );
    assert_eq!(
        control.death, W2_DEATH,
        "★W2 对照骑的死亡帧必须仍是 {W2_DEATH}——漏斗漂了，本批读数失去参照"
    );
    assert_eq!(
        control.joint.geometry_green,
        vec![(W2_GREEN_FRAME, WATCH_W2, 0, false)],
        "★W2 三闸同帧全绿必须仍是 (f{W2_GREEN_FRAME}, $3064, 0, 暗)"
    );
    assert_eq!(
        control.watch_writes.len(),
        W2_WATCH_TOTAL,
        "★W2 对照骑 $3064 写流必须仍是 {W2_WATCH_TOTAL} 笔——漏斗漂了"
    );
    let control_writes = control.watch_writes.len();
    println!(
        "P285d ① 世界锚：W2 对照骑（行 22、词 $0015）pin 全复现——死 {W2_DEATH}／绿帧 f{W2_GREEN_FRAME} $3064 槽 0 暗／写流 {control_writes} 笔"
    );

    // —— ② 对照世界时刻表：同种同律再骑一趟，写流与①锚逐字节对钉 ——
    let ride = timetable_ride(
        0x0015,
        aim_at_the_lowest_bomb_and_fire_only_when_aimed,
        WATCH_W2,
        "对照时刻表",
        None,
    );
    assert_eq!(
        ride.death, W2_DEATH,
        "★对照时刻表骑乘的死亡帧必须仍是 {W2_DEATH}——漏斗漂了"
    );
    assert_eq!(
        ride.watch_writes, control.watch_writes,
        "★时刻表骑乘的写流必须与①锚逐字节相同——同种同律两骑不同＝时刻表骑乘自身先红"
    );

    // ②a 写流参照系 pin（【P283g】四槽账）：BombDraw 帧＋after 值＋ShellPixel 笔数/段。
    let bomb_draws: Vec<(u32, u8, u8, usize)> = ride
        .watch_writes
        .iter()
        .copied()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .collect();
    let bomb_frames: Vec<u32> = bomb_draws.iter().map(|w| w.0).collect();
    assert_eq!(
        bomb_frames,
        vec![W2_GREEN_FRAME, W2_SECOND_MERGE],
        "★BombDraw 帧必须仍是 [f{W2_GREEN_FRAME}, f{W2_SECOND_MERGE}]（【P283g】）——时刻表参照系漂了"
    );
    assert_eq!(
        bomb_draws[0].2, 0xE0,
        "★第一次合并 after 必须仍是 $E0（【P283g】）"
    );
    assert_eq!(
        bomb_draws[1].2, 0xC0,
        "★第二次合并 after 必须仍是 $C0（【P283g】）"
    );
    let shell_pixel_writes: Vec<(u32, u8, u8, usize)> = ride
        .watch_writes
        .iter()
        .copied()
        .filter(|w| w.3 == SLOT_SHELL_PIXEL)
        .collect();
    let mut shell_frames: Vec<u32> = shell_pixel_writes.iter().map(|w| w.0).collect();
    shell_frames.sort_unstable();
    shell_frames.dedup();
    let mut shell_segments: Vec<(u32, u32)> = Vec::new();
    for &f in &shell_frames {
        match shell_segments.last_mut() {
            Some(last) if f == last.1 + 1 => last.1 = f,
            _ => shell_segments.push((f, f)),
        }
    }
    let n_shell_writes = shell_pixel_writes.len();
    let n_shell_segments = shell_segments.len();
    assert_eq!(
        n_shell_writes, 28,
        "★ShellPixel 必须仍是 28 笔（【P283g】）——时刻表参照系漂了"
    );
    assert_eq!(
        shell_segments,
        P283G_SHELL_SEGMENTS.to_vec(),
        "★ShellPixel 10 帧段必须仍是【P283g】原表——时刻表参照系漂了"
    );
    // 其余写者槽账（【P283g】：BombErase 2＋Shrapnel 84、其余写者 0）。
    let mut slot_ledger: BTreeMap<usize, Vec<u32>> = BTreeMap::new();
    for w in &ride.watch_writes {
        if w.3 != SLOT_BOMB_DRAW && w.3 != SLOT_SHELL_PIXEL {
            slot_ledger.entry(w.3).or_default().push(w.0);
        }
    }
    let slot_summary: Vec<String> = slot_ledger
        .iter()
        .map(|(slot, frames)| {
            let count = frames.len();
            let first = frames[0];
            let last = frames[frames.len() - 1];
            format!("槽 {slot}：{count} 笔（首 f{first}、末 f{last}）")
        })
        .collect();
    let other_total: usize = slot_ledger.values().map(|v| v.len()).sum();
    assert_eq!(
        other_total,
        W2_WATCH_TOTAL - bomb_draws.len() - shell_pixel_writes.len(),
        "★其余写者笔数对不上总账——写流分解漏了一槽"
    );

    // ②b 枪角日程。
    let mut histogram: BTreeMap<u8, u32> = BTreeMap::new();
    for &angle in &ride.gun_angles {
        *histogram.entry(angle).or_insert(0) += 1;
    }
    let distinct_angles = histogram.len();
    let mut top: Vec<(u8, u32)> = histogram.into_iter().collect();
    top.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    top.truncate(5);
    let gun_at_merge1 = ride.gun_angles[W2_GREEN_FRAME as usize];
    let gun_at_merge2 = ride.gun_angles[W2_SECOND_MERGE as usize];
    let desired_at_merge1 = ride.gun_desired[W2_GREEN_FRAME as usize];
    let desired_at_merge2 = ride.gun_desired[W2_SECOND_MERGE as usize];

    // ②c 发射账×壳轨迹：发射角集合＋三把尺最近 approach＋any-k 坐格。
    let mut launch_angles: BTreeMap<u8, u32> = BTreeMap::new();
    let mut control_strict_any_k = 0usize;
    let mut control_green_any_k = 0usize;
    let mut best_k_histogram: BTreeMap<u32, u32> = BTreeMap::new();
    let mut closest_row_gaps: BTreeMap<i32, u32> = BTreeMap::new();
    let mut zero_flights = 0usize;
    let mut global_best: Option<(u32, u32, i32, i32)> = None;
    for &launch in &ride.launches {
        let flight = flight_of(&ride, launch);
        *launch_angles.entry(flight.angle).or_insert(0) += 1;
        control_strict_any_k += flight.strict_hits.len();
        control_green_any_k += flight.green_hits.len();
        if let Some((k_star, row_gap, col_gap)) = flight.best {
            *best_k_histogram.entry(k_star).or_insert(0) += 1;
            *closest_row_gaps.entry(row_gap).or_insert(0) += 1;
            let better = match global_best {
                Some((_, _, bd_r, bd_c)) => row_gap.abs() + col_gap.abs() < bd_r.abs() + bd_c.abs(),
                None => true,
            };
            if better {
                global_best = Some((launch, k_star, row_gap, col_gap));
            }
        } else {
            zero_flights += 1;
        }
    }
    let launch_angle_list: Vec<u8> = launch_angles.keys().copied().collect();
    let n_launches_control = ride.launches.len();
    let n_launch_angles = launch_angle_list.len();

    // ②d 壳到访帧结构：每个 ShellPixel 帧距最近发射的 k＋当帧记录位。
    let mut visit_k_histogram: BTreeMap<u32, u32> = BTreeMap::new();
    let mut visit_record_rows: BTreeMap<u8, u32> = BTreeMap::new();
    let mut visit_on_cell = 0usize;
    for &f in &shell_frames {
        if let Some(l) = last_launch_before(&ride, f) {
            *visit_k_histogram.entry(f - l).or_insert(0) += 1;
        }
        let shell = &ride.post[f as usize];
        if shell.is_active() {
            let row = shell.y.hi;
            *visit_record_rows.entry(row).or_insert(0) += 1;
            let col = x_pixel_to_column(u16::from(shell.x.hi));
            if row == W2_SEAT_ROW && col == W2_SEAT_COL {
                visit_on_cell += 1;
            }
        }
    }

    // ②e 合并帧现场：记录活跃性＋三把尺＋距最近发射＋壳墨最近段距离重算（【P283g】106/55）。
    let f1 = W2_GREEN_FRAME as usize;
    let f2 = W2_SECOND_MERGE as usize;
    let active_m1 = ride.post[f1].is_active();
    let active_m2 = ride.post[f2].is_active();
    let gaps_m1: Option<(i32, i32, i32, i32)> = active_m1.then(|| seat_gaps(&ride.post[f1]));
    let gaps_m2: Option<(i32, i32, i32, i32)> = active_m2.then(|| seat_gaps(&ride.post[f2]));
    let ll_m1 = last_launch_before(&ride, W2_GREEN_FRAME);
    let ll_m2 = last_launch_before(&ride, W2_SECOND_MERGE);
    let nearest_seg_m1 = shell_segments
        .iter()
        .map(|seg| frame_dist(seg.0, W2_GREEN_FRAME).min(frame_dist(seg.1, W2_GREEN_FRAME)))
        .min()
        .expect("壳墨段非空");
    let nearest_seg_m2 = shell_segments
        .iter()
        .map(|seg| frame_dist(seg.0, W2_SECOND_MERGE).min(frame_dist(seg.1, W2_SECOND_MERGE)))
        .min()
        .expect("壳墨段非空");
    let shrapnel_slot = slot_ledger
        .iter()
        .max_by_key(|(_, frames)| frames.len())
        .map(|(slot, _)| *slot);
    let shrapnel_near_m1 = shrapnel_slot
        .map(|slot| {
            slot_ledger[&slot]
                .iter()
                .map(|&f| frame_dist(f, W2_GREEN_FRAME))
                .min()
                .expect("槽账非空")
        })
        .unwrap_or(u32::MAX);

    println!(
        "P285d ②a 写流参照系：BombDraw f{W2_GREEN_FRAME}($E0)·f{W2_SECOND_MERGE}($C0)／ShellPixel {n_shell_writes} 笔 {n_shell_segments} 段 pin 全复现／其余写者 {other_total} 笔 {slot_summary:?}"
    );
    println!(
        "P285d ②b 枪角日程：占 {distinct_angles} 角、top {top:?}／合并帧 f{W2_GREEN_FRAME} 枪角 {gun_at_merge1}、desired {desired_at_merge1}／f{W2_SECOND_MERGE} 枪角 {gun_at_merge2}、desired {desired_at_merge2}"
    );
    println!(
        "P285d ②c 发射账×壳轨迹：发射 {n_launches_control} 发（一发即退 {zero_flights}）／发射角 {n_launch_angles} 种 {launch_angle_list:?}／最近 approach 的 k* 分布 {best_k_histogram:?}／最近 approach 行差分布 {closest_row_gaps:?}／严 any-k {control_strict_any_k} 帧、绿 any-k {control_green_any_k} 帧／全局最近（发射、k*、严行差、严列差）{global_best:?}"
    );
    println!(
        "P285d ②d 壳到访帧：k 分布 {visit_k_histogram:?}／到访帧记录行分布 {visit_record_rows:?}／到访帧记录坐严格 {visit_on_cell} 帧"
    );
    println!(
        "P285d ②e 合并帧现场：f{W2_GREEN_FRAME} 记录活跃 {active_m1}、三把尺 {gaps_m1:?}、距最近发射 {ll_m1:?}／f{W2_SECOND_MERGE} 记录活跃 {active_m2}、三把尺 {gaps_m2:?}、距最近发射 {ll_m2:?}／壳墨最近段距 f{W2_GREEN_FRAME}＝{nearest_seg_m1} 帧、f{W2_SECOND_MERGE}＝{nearest_seg_m2} 帧（【P283g】106/55 重算）／破片最近写距 f{W2_GREEN_FRAME}＝{shrapnel_near_m1} 帧（【P283g】8 帧口径重算）"
    );

    // —— ③ 校准骑：paddle 座角 24（【P285c】最富样本：40 发）——座帧命中 0 的校准点在这条命上解 ——
    set_hold_gun_angle(24);
    let port = port_for_angle(24);
    let count = sabotage_domain::paddle_count_for_position(port);
    assert_eq!(
        count,
        sabotage_domain::paddle_count_for_angle(24).expect("座角在扇面内"),
        "★paddle 座角 24：port {port} 反推出的 count {count} 不是座角的 count——反推链断了"
    );
    assert_eq!(
        sabotage_domain::read_paddle_value(count),
        24,
        "★paddle 座角 24：count {count} 的 reading 不是座角——paddle 直驱的源头断了"
    );
    let hold = timetable_ride(
        0x0015,
        hold_gun_angle_and_fire_via_paddle,
        WATCH_W2,
        "paddle 座角 24 校准",
        Some(port),
    );
    set_hold_gun_angle(u8::MAX);

    // ③a settled 复认（【P285c】两点）＋座帧校准：any-k 严/绿坐格＋最近 approach＋发射行分布。
    let hold_angle_10 = hold.gun_angles[10];
    let hold_angle_50 = hold.gun_angles[50];
    assert_eq!(
        hold_angle_10, 24,
        "★paddle 座角 24：第 10 帧枪角应 settled 到 24，实为 {hold_angle_10}"
    );
    assert_eq!(
        hold_angle_50, 24,
        "★paddle 座角 24：第 50 帧枪角应仍在 24，实为 {hold_angle_50}"
    );
    let mut hold_strict_any_k = 0usize;
    let mut hold_green_any_k = 0usize;
    let mut hold_strict_at_k2 = 0usize;
    let mut hold_strict_ks: Vec<u32> = Vec::new();
    let mut hold_best_k_histogram: BTreeMap<u32, u32> = BTreeMap::new();
    let mut hold_zero_flights = 0usize;
    let mut hold_launch_rows: BTreeMap<u8, u32> = BTreeMap::new();
    let mut hold_best: Option<(u32, u32, i32, i32)> = None;
    for &launch in &hold.launches {
        let flight = flight_of(&hold, launch);
        hold_strict_any_k += flight.strict_hits.len();
        hold_green_any_k += flight.green_hits.len();
        hold_strict_ks.extend(flight.strict_hits.iter().copied());
        if flight.strict_hits.contains(&2) {
            hold_strict_at_k2 += 1;
        }
        let launch_row = hold.post[launch as usize].y.hi;
        *hold_launch_rows.entry(launch_row).or_insert(0) += 1;
        if let Some((k_star, row_gap, col_gap)) = flight.best {
            *hold_best_k_histogram.entry(k_star).or_insert(0) += 1;
            let better = match hold_best {
                Some((_, _, bd_r, bd_c)) => row_gap.abs() + col_gap.abs() < bd_r.abs() + bd_c.abs(),
                None => true,
            };
            if better {
                hold_best = Some((launch, k_star, row_gap, col_gap));
            }
        } else {
            hold_zero_flights += 1;
        }
    }

    // ③b 壳到访帧：k 分布＋到访帧上记录位分布（墨到访≠记录坐格？）。
    let mut hold_shell_frames: Vec<u32> = hold
        .watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHELL_PIXEL)
        .map(|w| w.0)
        .collect();
    hold_shell_frames.sort_unstable();
    hold_shell_frames.dedup();
    let mut hold_visit_k: BTreeMap<u32, u32> = BTreeMap::new();
    let mut hold_visit_rows: BTreeMap<u8, u32> = BTreeMap::new();
    let mut hold_visit_on_cell = 0usize;
    for &f in &hold_shell_frames {
        if let Some(l) = last_launch_before(&hold, f) {
            *hold_visit_k.entry(f - l).or_insert(0) += 1;
        }
        let shell = &hold.post[f as usize];
        if shell.is_active() {
            let row = shell.y.hi;
            *hold_visit_rows.entry(row).or_insert(0) += 1;
            let col = x_pixel_to_column(u16::from(shell.x.hi));
            if row == W2_SEAT_ROW && col == W2_SEAT_COL {
                hold_visit_on_cell += 1;
            }
        }
    }
    let hold_death = hold.death;
    let n_hold_launches = hold.launches.len();
    println!(
        "P285d ③ 校准骑（paddle 座角 24）：settled 24（f10/f50 两点）／死 {hold_death}／发射 {n_hold_launches} 发（一发即退 {hold_zero_flights}）／发射行分布 {hold_launch_rows:?}／any-k 严 {hold_strict_any_k} 帧、绿 {hold_green_any_k} 帧、发射+2 严 {hold_strict_at_k2} 发、严 k 分布 {hold_strict_ks:?}／最近 approach（发射、k*、严行差、严列差）{hold_best:?}／k* 分布 {hold_best_k_histogram:?}"
    );
    println!(
        "P285d ③b 壳到访帧：k 分布 {hold_visit_k:?}／到访帧记录行分布 {hold_visit_rows:?}／到访帧记录坐严格 {hold_visit_on_cell} 帧"
    );

    // —— ④ 判定装配：校准点三分支＋对照世界墨级共位结构 ——
    let seat_angle_hit = hold_strict_any_k > 0;
    let green_hit = hold_green_any_k > 0;
    let (gb_launch, gb_k, gb_row, gb_col) =
        hold_best.unwrap_or((u32::MAX, u32::MAX, i32::MAX, i32::MAX));
    let calibration = if seat_angle_hit {
        format!(
            "校准点＝帧偏移：活世界记录确实坐严合并格（any-k {hold_strict_any_k} 帧、其中发射+2 口径 {hold_strict_at_k2} 发、k 分布 {hold_strict_ks:?}），但不恰在发射+2——【P285a】f2 是普查索引口径、活世界走 k 分布"
        )
    } else if green_hit {
        format!(
            "校准点＝行闸口径：活世界记录只坐绿几何（133×20，any-k {hold_green_any_k} 帧）、从不坐严格（132×20）——座帧命中 0 是口径差不是几何否定；扫描行闸认 L+1（【P210a】），活世界共位要按绿几何读"
        )
    } else {
        format!(
            "校准点＝轨迹差：活世界记录最近 approach 合并格＝行差 {gb_row}×列差 {gb_col}（发射 {gb_launch} 的 k*＝{gb_k}），严/绿皆未坐——发射位置／枪角日程离开【P285a】普查参照，座帧命中 0 是轨迹读数"
        )
    };
    let merge_gun_is_seat = gun_at_merge1 == 24
        || gun_at_merge1 == 25
        || gun_at_merge1 == 26
        || gun_at_merge2 == 24
        || gun_at_merge2 == 25
        || gun_at_merge2 == 26;
    let control_verdict = format!(
        "合并帧 f{W2_GREEN_FRAME}/f{W2_SECOND_MERGE} 枪角 {gun_at_merge1}/{gun_at_merge2}（在座角集 [24,25,26] 内：{merge_gun_is_seat}）、发射角 {n_launch_angles} 种、严 any-k {control_strict_any_k} 帧、绿 any-k {control_green_any_k} 帧、壳墨最近段距合并帧 {nearest_seg_m1}/{nearest_seg_m2} 帧、破片最近写距 f{W2_GREEN_FRAME} {shrapnel_near_m1} 帧——墨级共位窗口为空（【P283g】时间签名的时刻表级复确认）"
    );
    let next_fork = if seat_angle_hit || green_hit {
        "把坐格帧钉成机器侧证人（$6B06 退役＋$6B09 JSR $6B1D pc 迹，需 defuse_routines(true) 级 pc-watch——P283e 口径融合层 pc-watch 是假阴性）"
    } else {
        "发射帧延迟轴（备查，P281a 已判「至此为止」）或转向 W1 侧结论"
    };
    println!(
        "★P285d 判定：扫瞄族共位时刻表——对照世界：{control_verdict}；校准（paddle 座角 24）：{calibration}；下一岔＝{next_fork}"
    );
}

/// ★【P285d】排队①(a) 兑现——合并帧的机器侧 pc 迹：kill 链到底在不在那里执行？
///
/// 【P285d】留下的开口：f4,964 记录恰坐绿几何 (133×20，三把尺 (1,0,0,0))——【P262a】
/// 三闸同帧全绿第一真实候选的记录位直证，但「记录位坐闸认的行」只是击杀的必要条件：
/// kill 链执不执行（记录会不会被扫描读到、炸弹 status 会不会退役、`bomb_shot_fx` 的
/// JSR 会不会落地）要 pc 迹回答。而【P166a】钉死了仪器纪律：融合骑行上的 pc-watch 不是
/// 证人——融合层把整段 ROM 例程换成手写等价物，例程内的 pc 永远不会成为机器的 pc
/// （P283e 口径融合层 pc-watch 是假阴性）；迹必须跑在 defused 机器上
/// （`defuse_routines(true)`，【P167a】同款仪器）。
///
/// 本批把仪器钉到 W2 对照世界（种子 `$0015`、行 22 律）：同种同律同逐帧契约（【P285d】①
/// 锚同款 pin），只是机器 defused、帧体步进额外停在八枚 kill 链 pc 上（【P285e】新的
/// `watch_pcs` 门——[`crate::domain_survival_bot_tests`] 的骑乘契约一字未改，只是多了一扇
/// 观察窗）。融合等价不假设、双测：defused 骑必须死在同一帧（10,231），且 `$3064` 写流
/// 必须与融合锚 116 笔逐字节相同。
///
/// 看哪八枚（反汇编名，`docs/DISASSEMBLY.md`）：
///
/// * `$6ADA` `STA $81`——`DrawBomb_CheckComm` 头、接触闩：绘制遍在自己画的精灵下摸到
///   页面墨（【P159a】/【P160a】的「扫描跑了」信号）；
/// * `$6B01` `STA $431D,X`——绘制遍碰撞支把扫到的壳槽归零（孪生字节）；
/// * `$6B06` `STA $6B51,X`——绘制遍退役炸弹（门槛①点名的那枚 store）；
/// * `$6B09` `JSR $6B1D`——绘制遍 call `bomb_shot_fx`；
/// * `$6010` `STA $6B51,X`——壳段遍（`test_bomb_shot` 的 Clash 尾）退役炸弹；
/// * `$6013` `JSR $6B1D`——壳段遍 call `bomb_shot_fx`；
/// * `$6A6F` `STA $6B51,X`——引爆路退役炸弹（【P159a】名册的不付分死法：直接 call
///   `add_bomb_shrapnel`，不走 `bomb_shot_fx`）；
/// * `$6B1D`——`bomb_shot_fx` 入口：两个 JSR caller 共用的落地处。
///
/// 读数回答三问：① 这个世界 kill 链的 pc 到底跑不跑、跑在哪几帧；② 两枚合并帧
/// （f4,964／f10,022）及其邻域里有没有任何一枚落地；③ 这个世界的击杀归哪条退役路
/// （壳段遍／绘制遍／引爆路）。★仪器证人不是击杀证人：本批先交读数，判定进台账。
#[test]
#[ignore = "P285e 探针：defused 整命 pc 迹（八枚 kill 链 pc×10,231 帧），分钟级"]
fn p285e_the_defused_pc_trace_asks_whether_the_merge_frames_are_where_the_kill_chain_executes() {
    /// 帧上限——最长寿的对照命 10,231 帧，上限只是防空转。
    const CAP: u32 = 20_000;
    /// W2 合并格：【P283f】/【P283g】台账钉住的 `$3064`。
    const WATCH_W2: u16 = 12_388;
    /// W2 对照骑的死亡帧（【P283g】原读数，【P284b】/【P285d】复测）。
    const W2_DEATH: u32 = 10_231;
    /// W2 三闸同帧全绿那一帧＝第一次合并帧（【P283g】原读数）。
    const W2_GREEN_FRAME: u32 = 4_964;
    /// W2 第二次合并帧（【P283g】：f10,022 $00->$C0）。
    const W2_SECOND_MERGE: u32 = 10_022;
    /// W2 对照骑 `$3064` 写流总笔数 pin（【P284b】钉过 116）。
    const W2_WATCH_TOTAL: usize = 116;
    /// `PageWriter` 槽号（【P252a】口径）。
    const SLOT_BOMB_DRAW: usize = 2;
    /// 合并帧邻域窗（±帧）——kill 链落地落进窗口才算「在合并帧上」；窗宽是读数口径
    /// 不是几何声称。
    const MERGE_WINDOW: u32 = 8;

    // —— 八枚 kill 链 pc（全是指令边界，名目见 doc 头）——
    const P_SCAN_LATCH: u16 = 0x6ADA;
    const P_DRAW_TWIN: u16 = 0x6B01;
    const P_DRAW_KILL: u16 = 0x6B06;
    const P_DRAW_FX: u16 = 0x6B09;
    const P_SHELL_KILL: u16 = 0x6010;
    const P_SHELL_FX: u16 = 0x6013;
    const P_DETONATE_KILL: u16 = 0x6A6F;
    const P_FX_ENTRY: u16 = 0x6B1D;
    const WATCH_SET: [u16; 8] = [
        P_SCAN_LATCH,
        P_DRAW_TWIN,
        P_DRAW_KILL,
        P_DRAW_FX,
        P_SHELL_KILL,
        P_SHELL_FX,
        P_DETONATE_KILL,
        P_FX_ENTRY,
    ];

    /// 退役 store 的 X＝炸弹槽号（`STA $6B51,X`）；壳归零的 X＝壳槽号。
    fn slots_of(hits: &[(u32, u16, u8)], pc: u16) -> Vec<u8> {
        hits.iter().filter(|h| h.1 == pc).map(|h| h.2).collect()
    }

    /// 一窗落点的逐笔 dump（帧号×pc×X）。
    fn dump_window(center: u32, whits: &[(u32, u16, u8)]) {
        let body = if whits.is_empty() {
            "（空）".to_string()
        } else {
            whits
                .iter()
                .map(|(f, pc, x)| format!("f{f} {pc:#06X} X={x}"))
                .collect::<Vec<_>>()
                .join(" / ")
        };
        let n = whits.len();
        println!("  - f{center}±{MERGE_WINDOW} 邻域 {n} 笔：{body}");
    }

    // —— ① 世界锚（融合，复确认）：【P285d】① 同款 pin ——
    let control = p263_ride_joint(
        0x0015,
        aim_at_the_lowest_bomb_and_fire_only_when_aimed,
        CAP,
        Some(WATCH_W2),
    );
    assert_eq!(
        control.death, W2_DEATH,
        "★W2 对照骑的死亡帧必须仍是 {W2_DEATH}——漏斗漂了，本批读数失去参照"
    );
    assert_eq!(
        control.joint.geometry_green,
        vec![(W2_GREEN_FRAME, WATCH_W2, 0, false)],
        "★W2 三闸同帧全绿必须仍是 (f{W2_GREEN_FRAME}, $3064, 0, 暗)"
    );
    assert_eq!(
        control.watch_writes.len(),
        W2_WATCH_TOTAL,
        "★W2 对照骑 $3064 写流必须仍是 {W2_WATCH_TOTAL} 笔——漏斗漂了"
    );
    let control_writes = control.watch_writes.len();
    println!(
        "P285e ① 世界锚（融合）：死 {W2_DEATH}／绿帧 f{W2_GREEN_FRAME}／写流 {control_writes} 笔——pin 全复现"
    );

    // —— ② defused pc-watch 骑：同种同律，机器 defused，帧体停在八枚 pc 上 ——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0015);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    state.watch_pcs = WATCH_SET.to_vec();
    // ★本批全部意义所在的开关（【P166a】）：defused，被看的 pc 才可能真的被坐上去；
    // 融合层会把它们吞掉，迹就成了假阴性。
    m.defuse_routines(true);
    game.arm_page_change_log();
    let mut watch_writes: Vec<(u32, u8, u8, usize)> = Vec::new();
    let mut frame = 0u32;
    let death = loop {
        let out = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        );
        for change in game.page().page_changes() {
            if change.addr == WATCH_W2 {
                watch_writes.push((frame, change.before, change.after, p252_slot(change.writer)));
            }
        }
        match out {
            Some(pc) => {
                assert_eq!(
                    pc, KEYLOOP,
                    "★defused 骑：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                );
                break frame;
            }
            None => {
                frame += 1;
                assert!(frame < CAP, "★defused 骑：这条命在 {CAP} 帧内没死");
            }
        }
    };
    // ★融合等价，双测——下面每一个 pc 迹读数「说的是台账那个对照世界」的许可证。
    assert_eq!(
        death, W2_DEATH,
        "★defused 骑死在 f{death} 不是 {W2_DEATH}——融合等价在这条命上破了，\
         下面的 pc 迹读数说的就是另一个世界"
    );
    assert_eq!(
        watch_writes, control.watch_writes,
        "★defused 骑的 $3064 写流与融合锚不同——两侧不再是同一个世界"
    );
    let defused_writes = watch_writes.len();
    println!(
        "P285e ② defused 骑：死 {death}／写流 {defused_writes} 笔与融合锚逐字节同——融合等价成立"
    );

    // —— ③ kill 链 pc 迹读数 ——
    let hits = &state.watch_hits;
    let total_stops = hits.len();
    println!("P285e ③ kill 链 pc 迹（整命 {death} 帧，共 {total_stops} 停）：");
    let roster: [(u16, &str); 8] = [
        (P_SCAN_LATCH, "$6ADA 扫描闩（绘制遍摸墨）"),
        (P_DRAW_TWIN, "$6B01 绘制遍壳归零"),
        (P_DRAW_KILL, "$6B06 绘制遍退役"),
        (P_DRAW_FX, "$6B09 绘制遍 JSR $6B1D"),
        (P_SHELL_KILL, "$6010 壳段遍退役"),
        (P_SHELL_FX, "$6013 壳段遍 JSR $6B1D"),
        (P_DETONATE_KILL, "$6A6F 引爆退役"),
        (P_FX_ENTRY, "$6B1D fx 落地"),
    ];
    for (pc, name) in roster {
        let pc_hits: Vec<(u32, u8)> = hits
            .iter()
            .filter(|h| h.1 == pc)
            .map(|h| (h.0, h.2))
            .collect();
        let runs = pc_hits.len();
        let mut frames: Vec<u32> = pc_hits.iter().map(|h| h.0).collect();
        frames.dedup();
        let n_frames = frames.len();
        let tail = if frames.is_empty() {
            String::new()
        } else {
            let first = frames[0];
            let last = frames[frames.len() - 1];
            format!("首 f{first} 末 f{last}")
        };
        println!("  - {name}：{runs} 笔／{n_frames} 帧 {tail}");
    }
    for (pc, name) in [
        (P_SHELL_KILL, "$6010 壳段遍"),
        (P_DRAW_KILL, "$6B06 绘制遍"),
        (P_DETONATE_KILL, "$6A6F 引爆路"),
    ] {
        let slots = slots_of(hits, pc);
        let total = slots.len();
        let n0 = slots.iter().filter(|s| **s == 0).count();
        let n1 = slots.iter().filter(|s| **s == 1).count();
        println!("  - {name} 退役的炸弹槽（X）：0×{n0}、1×{n1}（共 {total} 笔）");
    }
    // fx 落地归因：$6B1D 每一停的前一停点名 caller（JSR 落地无中间指令，两停相邻）。
    let mut shell_landings = 0usize;
    let mut draw_landings = 0usize;
    let mut other_landings: Vec<(u32, u16)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_FX_ENTRY {
            continue;
        }
        let caller = if i == 0 { None } else { Some(hits[i - 1].1) };
        match caller {
            Some(P_SHELL_FX) => shell_landings += 1,
            Some(P_DRAW_FX) => draw_landings += 1,
            _ => other_landings.push((hit.0, caller.unwrap_or(0))),
        }
    }
    let other_n = other_landings.len();
    let detail = if other_landings.is_empty() {
        String::new()
    } else {
        format!("（{other_landings:?}）")
    };
    println!(
        "  - fx 落地归因：壳段遍 {shell_landings} 笔、绘制遍 {draw_landings} 笔、其他 {other_n} 笔{detail}"
    );
    let w1: Vec<(u32, u16, u8)> = hits
        .iter()
        .copied()
        .filter(|h| h.0.abs_diff(W2_GREEN_FRAME) <= MERGE_WINDOW)
        .collect();
    let w2: Vec<(u32, u16, u8)> = hits
        .iter()
        .copied()
        .filter(|h| h.0.abs_diff(W2_SECOND_MERGE) <= MERGE_WINDOW)
        .collect();
    dump_window(W2_GREEN_FRAME, &w1);
    dump_window(W2_SECOND_MERGE, &w2);
    let bomb_draw_frames: Vec<u32> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .map(|w| w.0)
        .collect();
    println!("  - 写流 BombDraw 帧：{bomb_draw_frames:?}（应＝合并帧对）");
    let is_kill_pc = |pc: u16| {
        pc == P_FX_ENTRY || pc == P_SHELL_KILL || pc == P_DRAW_KILL || pc == P_DETONATE_KILL
    };
    let merge1_kill = w1.iter().any(|h| is_kill_pc(h.1));
    let merge2_kill = w2.iter().any(|h| is_kill_pc(h.1));
    let fx_total = shell_landings + draw_landings + other_n;
    let verdict = if fx_total == 0 {
        "整命零 fx 落地——bomb_shot_fx 在这条命从未执行，破片墨若在场必来自引爆路（读 $6A6F 账）"
    } else if merge1_kill || merge2_kill {
        "合并帧邻域有 kill 链落地——绿几何共位帧与击杀同帧（或邻域），记录位直证升级为机器侧事实"
    } else {
        "kill 链跑了但不在合并帧邻域——合并帧不是击杀帧，归属另判"
    };
    println!(
        "★P285e 判定：fx 落地共 {fx_total} 笔（壳段 {shell_landings}／绘制 {draw_landings}／其他 {other_n}）；f{W2_GREEN_FRAME} 邻域 kill {merge1_kill}、f{W2_SECOND_MERGE} 邻域 kill {merge2_kill}——{verdict}"
    );
}

/// 【P285f】排队①(b)兑现——六枚击杀帧全清单×写流破片 84 笔的破片来源对账：哪次击杀产的哪段破片墨。
///
/// 【P285e】给了门槛①实质机器侧 pc 迹（壳段遍退役炸弹、`$6B1D` 落地 6 次、两枚合并帧被下一帧
/// 击杀继起、击杀帧＝写流 BombErase 帧）。它排队①(b)＝**六枚击杀帧全清单×写流破片 84 笔的
/// 对应**——本批兑现。
///
/// ★ROM 级权威（DISASSEMBLY.md）：`add_shrapnel`（`$510E`，破片分配的唯一入口）在 ROM 里
/// **恰好 7 个 JSR caller**——`$6B45`（add_bomb_shrapnel 内部；后者自己
/// 又只有两个 caller：`$6A74` 引爆路、`$6B1D` bomb_shot_fx 入口）＋六个**非炸弹**caller：
/// `$4D46`（explode_para 伞兵爆炸）、`$553B`/`$5628`（TestShrpHitPara 破片打伞兵链的两遍）、
/// `$6089`（TestParaShot 伞兵被击）、`$690F`（TestFlierShot 飞行器被击）、`$6C2D`
/// （ExplodeGun 枪炸）。所以页面上每一笔破片墨都 trace 到一个 add 事件——本批把 `$510E`
/// 放进停止集（十二 pc：kill 链五枚＋`$510E`＋六 caller），逐笔 add 事件对 caller 归因
/// （前一停点名：`$6B2F`→炸弹、六 caller 之一→具名非炸弹来源），再把写流 84 笔 Shrapnel
/// 按 add 事件帧**窗划分**——每一笔归给它之前（含同帧）最近的 add 事件。孤笔（首个 add 事件
/// 之前的笔）在此仪器下应为 **0**：有笔无 add＝仪器或名册错了，红是发现。
///
/// ★仪器演进（照登不遮）：本批首跑用五 pc 观察集（kill 链＋`$6B2F`），窗划分读出 **26 笔孤笔**
/// ——首个炸弹 add（f4,833）之前 `$3064` 上已有破片墨（f427 起），证明 `$3064` 的破片墨有
/// 非炸弹来源；ROM 名册随即给出六个非炸弹 caller，本批扩到十二 pc 把每一笔归到具名来源。
/// 首跑读数是扩集的动机，逐笔归因是终态。
///
/// ★口径边界：窗划分是归因口径、不是粒子级证明——来源 k 生的破片可能在来源 k+1 到达时还活着，
/// 那一段的笔会归给 k+1；长命破片的笔被归到后一个来源是已知读数限制，本批不追粒子寿命。
/// 骑乘止于死亡帧（f10,231），死亡时还在飞的破片不进账——84 笔 pin 的口径是「到死亡帧为止」。
///
/// ★本批读什么：①六枚击杀帧全清单（不只首末——【P285e】只读了首末＋两枚合并继起帧）；
/// ②炸弹 add 事件（`$6B2F`，壳杀/引爆归因）＋非炸弹 add 事件（`$510E` 前一停≠`$6B2F`，
/// 六 caller 具名）；③四槽账复 pin（BombDraw 2＋ShellPixel 28＋BombErase 2＋Shrapnel 84＝116，
/// 四槽必须加满总笔数——第五个写者出现即红）；④窗划分（逐来源笔数＋帧段＋首笔迟滞、
/// 逐 caller 墨账、炸弹/非炸弹两侧总笔数）；⑤BombErase 帧⊆击杀帧互证。排队①(c)（f10,132
/// 引爆笔与死亡 f10,231 的因果）本批只作来源登记、不追因果。
#[test]
#[ignore = "P285f 探针：破片来源对账（defused 整命骑＋$510E 全名册 watch＋84 笔窗划分，约 67 s）"]
fn p285f_the_shrapnel_source_reconciliation_asks_which_kill_paid_which_ink_segment() {
    /// 帧上限——最长寿的对照命 10,231 帧，上限只是防空转。
    const CAP: u32 = 20_000;
    /// W2 合并格：【P283f】/【P283g】台账钉住的 `$3064`。
    const WATCH_W2: u16 = 12_388;
    /// W2 对照骑的死亡帧（【P283g】原读数，【P284b】/【P285d】/【P285e】复测）。
    const W2_DEATH: u32 = 10_231;
    /// W2 三闸同帧全绿那一帧＝第一次合并帧（【P283g】原读数）。
    const W2_GREEN_FRAME: u32 = 4_964;
    /// W2 第二次合并帧（【P283g】：f10,022 $00->$C0）。
    const W2_SECOND_MERGE: u32 = 10_022;
    /// 写流 BombErase 的两帧＝两枚合并杀帧（【P283g】/【P285e】）。
    const W2_ERASE_FRAMES: [u32; 2] = [4_965, 10_023];
    /// W2 对照骑 `$3064` 写流总笔数 pin（【P284b】钉过 116）。
    const W2_WATCH_TOTAL: usize = 116;
    /// 四槽账 pin（【P283g】四槽账，【P285d】复测）：`$3064` 上只有这四个写者。
    const SLOT_BOMB_ERASE: usize = 1;
    const SLOT_BOMB_DRAW: usize = 2;
    const SLOT_SHRAPNEL: usize = 3;
    const SLOT_SHELL_PIXEL: usize = 11;
    const N_BOMB_DRAW: usize = 2;
    const N_SHELL_PIXEL: usize = 28;
    const N_BOMB_ERASE: usize = 2;
    const N_SHRAPNEL: usize = 84;
    /// kill 链五枚 pc（指令边界，名目见【P285e】）。
    const P_SHELL_KILL: u16 = 0x6010;
    const P_SHELL_FX: u16 = 0x6013;
    const P_FX_ENTRY: u16 = 0x6B1D;
    const P_DETONATE_KILL: u16 = 0x6A6F;
    const P_BOMB_SHRAPNEL: u16 = 0x6B2F;
    /// `add_shrapnel` 入口与六个非炸弹 caller（ROM 名册全量，见 doc 头）。
    const P_SHRAPNEL_ALLOC: u16 = 0x510E;
    const P_CALL_EXPLODE_PARA: u16 = 0x4D46;
    const P_CALL_SHRP_HIT_PARA_A: u16 = 0x553B;
    const P_CALL_SHRP_HIT_PARA_B: u16 = 0x5628;
    const P_CALL_PARA_SHOT: u16 = 0x6089;
    const P_CALL_FLIER_HIT: u16 = 0x690F;
    const P_CALL_EXPLODE_GUN: u16 = 0x6C2D;
    const WATCH_SET: [u16; 12] = [
        P_SHELL_KILL,
        P_SHELL_FX,
        P_FX_ENTRY,
        P_DETONATE_KILL,
        P_BOMB_SHRAPNEL,
        P_SHRAPNEL_ALLOC,
        P_CALL_EXPLODE_PARA,
        P_CALL_SHRP_HIT_PARA_A,
        P_CALL_SHRP_HIT_PARA_B,
        P_CALL_PARA_SHOT,
        P_CALL_FLIER_HIT,
        P_CALL_EXPLODE_GUN,
    ];
    /// 【P285e】的首末击杀帧与引爆帧（跨批一致性守卫）。
    const P285E_FIRST_KILL: u32 = 4_833;
    const P285E_LAST_KILL: u32 = 10_023;
    const P285E_DETONATE: u32 = 10_132;

    /// 帧序列（升序）的连续帧切分——「一段破片墨」的形状。
    fn frame_runs(frames: &[u32]) -> Vec<(u32, u32)> {
        let mut runs: Vec<(u32, u32)> = Vec::new();
        for &f in frames {
            match runs.last_mut() {
                Some(last) if f == last.1 + 1 => last.1 = f,
                _ => runs.push((f, f)),
            }
        }
        runs
    }

    // —— ① 世界锚（融合，复确认）：【P285e】① 同款 pin ——
    let control = p263_ride_joint(
        0x0015,
        aim_at_the_lowest_bomb_and_fire_only_when_aimed,
        CAP,
        Some(WATCH_W2),
    );
    assert_eq!(
        control.death, W2_DEATH,
        "★W2 对照骑的死亡帧必须仍是 {W2_DEATH}——漏斗漂了，本批读数失去参照"
    );
    assert_eq!(
        control.joint.geometry_green,
        vec![(W2_GREEN_FRAME, WATCH_W2, 0, false)],
        "★W2 三闸同帧全绿必须仍是 (f{W2_GREEN_FRAME}, $3064, 0, 暗)"
    );
    assert_eq!(
        control.watch_writes.len(),
        W2_WATCH_TOTAL,
        "★W2 对照骑 $3064 写流必须仍是 {W2_WATCH_TOTAL} 笔——漏斗漂了"
    );
    let control_writes = control.watch_writes.len();
    println!(
        "P285f ① 世界锚（融合）：死 {W2_DEATH}／绿帧 f{W2_GREEN_FRAME}／写流 {control_writes} 笔——pin 全复现"
    );

    // —— ② defused 骑：同种同律，机器 defused，帧体停在十二枚 pc 上 ——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0015);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    state.watch_pcs = WATCH_SET.to_vec();
    // ★本批全部意义所在的开关（【P166a】）：defused，被看的 pc 才可能真的被坐上去；
    // 融合层会把它们吞掉，迹就成了假阴性。
    m.defuse_routines(true);
    game.arm_page_change_log();
    let mut watch_writes: Vec<(u32, u8, u8, usize)> = Vec::new();
    let mut frame = 0u32;
    let death = loop {
        let out = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        );
        for change in game.page().page_changes() {
            if change.addr == WATCH_W2 {
                watch_writes.push((frame, change.before, change.after, p252_slot(change.writer)));
            }
        }
        match out {
            Some(pc) => {
                assert_eq!(
                    pc, KEYLOOP,
                    "★defused 骑：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                );
                break frame;
            }
            None => {
                frame += 1;
                assert!(frame < CAP, "★defused 骑：这条命在 {CAP} 帧内没死");
            }
        }
    };
    // ★融合等价，双测——下面每个读数「说的是台账那个对照世界」的许可证。
    assert_eq!(
        death, W2_DEATH,
        "★defused 骑死在 f{death} 不是 {W2_DEATH}——融合等价在这条命上破了，\
         下面的读数说的就是另一个世界"
    );
    assert_eq!(
        watch_writes, control.watch_writes,
        "★defused 骑的 $3064 写流与融合锚不同——两侧不再是同一个世界"
    );
    let defused_writes = watch_writes.len();
    println!(
        "P285f ② defused 骑：死 {death}／写流 {defused_writes} 笔与融合锚逐字节同——融合等价成立"
    );

    // —— ③a 六枚击杀全清单（不只首末）——
    let hits = &state.watch_hits;
    let kill_list: Vec<(u32, u8)> = hits
        .iter()
        .filter(|h| h.1 == P_SHELL_KILL)
        .map(|h| (h.0, h.2))
        .collect();
    let fx_frames: Vec<u32> = hits
        .iter()
        .filter(|h| h.1 == P_FX_ENTRY)
        .map(|h| h.0)
        .collect();
    let det_hits: Vec<(u32, u8)> = hits
        .iter()
        .filter(|h| h.1 == P_DETONATE_KILL)
        .map(|h| (h.0, h.2))
        .collect();
    assert_eq!(
        kill_list.len(),
        6,
        "★壳段遍退役必须仍是 6 笔——【P285e】6/6 复测量，世界漂了"
    );
    let kill_frames: Vec<u32> = kill_list.iter().map(|k| k.0).collect();
    assert_eq!(
        kill_list[0].0, P285E_FIRST_KILL,
        "★首枚击杀帧必须仍是 f{P285E_FIRST_KILL}（【P285e】）"
    );
    assert_eq!(
        kill_list[kill_list.len() - 1].0,
        P285E_LAST_KILL,
        "★末枚击杀帧必须仍是 f{P285E_LAST_KILL}（【P285e】）"
    );
    assert_eq!(
        fx_frames, kill_frames,
        "★每枚击杀必须同帧恰一笔 fx 落地——【P285e】6/6 复测量"
    );
    assert_eq!(det_hits.len(), 1, "★引爆笔必须仍是 1 笔（【P285e】）");
    assert_eq!(
        det_hits[0],
        (P285E_DETONATE, 1),
        "★引爆笔必须仍是 (f{P285E_DETONATE}、槽 1)——【P285e】"
    );
    let slot0 = kill_list.iter().filter(|k| k.1 == 0).count();
    let slot1 = kill_list.iter().filter(|k| k.1 == 1).count();
    println!(
        "P285f ③a 六枚击杀全清单：{kill_list:?}——槽 0×{slot0}／1×{slot1}（【P285e】：0×1／1×5）；引爆笔 (f{P285E_DETONATE}、槽 1) 只登记"
    );

    // —— ③b 炸弹 add 事件（$6B2F）与 caller 归因（壳杀/引爆）——
    let mut bomb_sources: Vec<(u32, u8, &'static str)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_BOMB_SHRAPNEL {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let kind: &'static str = if caller_pc == P_FX_ENTRY {
            "壳杀"
        } else if caller_pc == P_DETONATE_KILL {
            "引爆"
        } else {
            "其他"
        };
        bomb_sources.push((hit.0, hit.2, kind));
    }
    let n_bomb_sources = bomb_sources.len();
    let shell_adds = bomb_sources.iter().filter(|s| s.2 == "壳杀").count();
    let det_adds = bomb_sources.iter().filter(|s| s.2 == "引爆").count();
    let bomb_other = n_bomb_sources - shell_adds - det_adds;
    assert_eq!(
        bomb_other, 0,
        "★每笔 $6B2F 都必须有观察集内的 caller（前一停 $6B1D 或 $6A6F）——\
         出现「其他」＝ROM 外来源或归因失败，照实记再判"
    );
    assert_eq!(
        n_bomb_sources, 7,
        "★炸弹 add 事件应恰 7 笔（【P285e】6 笔 $6B1D＋1 笔 $6A6F、各 JSR $6B2F 恰一次；\
         ROM 里 add_bomb_shrapnel 只有这两个 caller）——多或少＝ROM 模型或【P285e】读数错了"
    );
    assert_eq!(
        shell_adds, 6,
        "★壳杀来源必须仍是 6 笔（【P285e】fx 落地 6/6）"
    );
    assert_eq!(det_adds, 1, "★引爆来源必须仍是 1 笔（【P285e】）");
    let bomb_source_frames: Vec<u32> = bomb_sources.iter().map(|s| s.0).collect();
    let bomb_source_xs: Vec<u8> = bomb_sources.iter().map(|s| s.1).collect();
    println!(
        "P285f ③b 炸弹 add 事件（$6B2F）：{n_bomb_sources} 笔——壳杀 {shell_adds}／引爆 {det_adds}／其他 0；帧 {bomb_source_frames:?}（X={bomb_source_xs:?}）"
    );

    // —— ③b′ 非炸弹 add 事件（$510E 前一停≠$6B2F，六 caller 具名）——
    /// 前一停点名成来源名（`$6B2F` 之后＝炸弹；六 caller 之一＝具名非炸弹；其余＝其他）。
    fn caller_name(pc: u16) -> &'static str {
        match pc {
            p if p == P_BOMB_SHRAPNEL => "炸弹",
            p if p == P_CALL_EXPLODE_PARA => "伞兵爆炸",
            p if p == P_CALL_SHRP_HIT_PARA_A => "破片打伞兵A",
            p if p == P_CALL_SHRP_HIT_PARA_B => "破片打伞兵B",
            p if p == P_CALL_PARA_SHOT => "伞兵被击",
            p if p == P_CALL_FLIER_HIT => "飞行器被击",
            p if p == P_CALL_EXPLODE_GUN => "枪炸",
            _ => "其他",
        }
    }
    let mut alloc_sources: Vec<(u32, &'static str)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_SHRAPNEL_ALLOC {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        alloc_sources.push((hit.0, caller_name(caller_pc)));
    }
    let n_alloc = alloc_sources.len();
    let bomb_allocs = alloc_sources.iter().filter(|s| s.1 == "炸弹").count();
    let nonbomb_allocs = n_alloc - bomb_allocs;
    let alloc_other = alloc_sources.iter().filter(|s| s.1 == "其他").count();
    assert_eq!(
        alloc_other, 0,
        "★每笔 $510E 都必须有 ROM 名册内的 caller（$6B2F 或六 caller 之一）——\
         出现「其他」＝名册不完备或有未登记的调用路径"
    );
    assert_eq!(
        bomb_allocs, n_bomb_sources,
        "★炸弹 add 的 $510E 停数必须等于 $6B2F 停数（{n_bomb_sources}）——\
         add_bomb_shrapnel 每次调用恰经 $510E 分配一次"
    );
    println!(
        "P285f ③b′ 破片分配全账（$510E）：{n_alloc} 笔＝炸弹 {bomb_allocs}＋非炸弹 {nonbomb_allocs}／其他 0"
    );
    let caller_census: Vec<(&str, usize, Vec<u32>)> = {
        let mut names: Vec<&str> = vec![
            "伞兵爆炸",
            "破片打伞兵A",
            "破片打伞兵B",
            "伞兵被击",
            "飞行器被击",
            "枪炸",
        ];
        names.sort();
        names
            .into_iter()
            .map(|name| {
                let frames: Vec<u32> = alloc_sources
                    .iter()
                    .filter(|s| s.1 == name)
                    .map(|s| s.0)
                    .collect();
                let n = frames.len();
                (name, n, frames)
            })
            .collect()
    };
    for (name, n, frames) in &caller_census {
        println!("  - {name}：{n} 笔 add，帧 {frames:?}");
    }

    // —— ③c 四槽账复 pin（【P283g】四槽账）——
    let bomb_draws: Vec<(u32, u8, u8)> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .map(|w| (w.0, w.1, w.2))
        .collect();
    let bomb_draw_frames: Vec<u32> = bomb_draws.iter().map(|w| w.0).collect();
    let n_bomb_draw = bomb_draw_frames.len();
    assert_eq!(
        n_bomb_draw, N_BOMB_DRAW,
        "★BombDraw 必须仍是 {N_BOMB_DRAW} 笔（【P283g】）"
    );
    assert_eq!(
        bomb_draw_frames,
        vec![W2_GREEN_FRAME, W2_SECOND_MERGE],
        "★BombDraw 帧必须仍是 [f{W2_GREEN_FRAME}, f{W2_SECOND_MERGE}]（【P283g】）"
    );
    assert_eq!(
        bomb_draws[0].2, 0xE0,
        "★第一次合并 after 必须仍是 $E0（【P283g】）"
    );
    assert_eq!(
        bomb_draws[1].2, 0xC0,
        "★第二次合并 after 必须仍是 $C0（【P283g】）"
    );
    let n_shell_pixel = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHELL_PIXEL)
        .count();
    assert_eq!(
        n_shell_pixel, N_SHELL_PIXEL,
        "★ShellPixel 必须仍是 {N_SHELL_PIXEL} 笔（【P283g】/【P285d】）"
    );
    let erase_frames: Vec<u32> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_ERASE)
        .map(|w| w.0)
        .collect();
    let n_bomb_erase = erase_frames.len();
    assert_eq!(
        n_bomb_erase, N_BOMB_ERASE,
        "★BombErase 必须仍是 {N_BOMB_ERASE} 笔（【P283g】）"
    );
    assert_eq!(
        erase_frames,
        W2_ERASE_FRAMES.to_vec(),
        "★BombErase 帧必须仍是 [f4965, f10023]（【P283g】/【P285e】击杀帧）"
    );
    let n_shrapnel = watch_writes.iter().filter(|w| w.3 == SLOT_SHRAPNEL).count();
    assert_eq!(
        n_shrapnel, N_SHRAPNEL,
        "★Shrapnel 必须仍是 {N_SHRAPNEL} 笔（【P283g】/【P285d】）——本批对账对象漂了"
    );
    let ledger_sum = n_bomb_draw + n_shell_pixel + n_bomb_erase + n_shrapnel;
    assert_eq!(
        ledger_sum,
        watch_writes.len(),
        "★四槽账加不满总笔数——$3064 上出现第五个写者是发现（【P283g】：其余写者 0）"
    );
    println!(
        "P285f ③c 四槽账：BombDraw {n_bomb_draw}（帧 {bomb_draw_frames:?}、after $E0/$C0）＋ShellPixel {n_shell_pixel}＋BombErase {n_bomb_erase}（帧 {erase_frames:?}）＋Shrapnel {n_shrapnel}＝{ledger_sum} 笔"
    );

    // —— ③d ★窗划分：84 笔破片墨各归哪次 add 事件（$510E 全名册）——
    let shrap_writes: Vec<(u32, u8, u8)> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHRAPNEL)
        .map(|w| (w.0, w.1, w.2))
        .collect();
    let mut per_source: Vec<Vec<u32>> = vec![Vec::new(); n_alloc];
    let mut orphan_frames: Vec<u32> = Vec::new();
    for w in &shrap_writes {
        let mut owner: Option<usize> = None;
        for (si, src) in alloc_sources.iter().enumerate() {
            if src.0 <= w.0 {
                owner = Some(si);
            } else {
                break;
            }
        }
        match owner {
            Some(si) => per_source[si].push(w.0),
            None => orphan_frames.push(w.0),
        }
    }
    let n_orphans = orphan_frames.len();
    assert_eq!(
        n_orphans, 0,
        "★每笔破片墨都必须落在某个 add_shrapnel 事件的窗内（每枚破片 trace 到一个 add 事件；\
         有笔无 add＝仪器或 ROM 名册错了）——孤笔 {n_orphans} 笔：{orphan_frames:?}"
    );
    let bomb_kind_by_frame: Vec<(u32, &'static str)> =
        bomb_sources.iter().map(|s| (s.0, s.2)).collect();
    let bomb_strokes = per_source
        .iter()
        .zip(alloc_sources.iter())
        .filter(|(_, src)| src.1 == "炸弹")
        .map(|(strokes, _)| strokes.len())
        .sum::<usize>();
    let nonbomb_strokes = n_shrapnel - bomb_strokes;
    let paid_sources = per_source.iter().filter(|v| !v.is_empty()).count();
    println!(
        "P285f ③d 窗划分（{n_shrapnel} 笔→各归之前最近的 add 事件）：孤笔 {n_orphans}；炸弹侧 {bomb_strokes} 笔／非炸弹侧 {nonbomb_strokes} 笔；{n_alloc} 个 add 事件中 {paid_sources} 个留过墨"
    );
    for (si, (src_frame, name)) in alloc_sources.iter().enumerate() {
        let strokes = &per_source[si];
        let n = strokes.len();
        let label = if *name == "炸弹" {
            match bomb_kind_by_frame.iter().find(|(f, _)| f == src_frame) {
                Some((_, kind)) => format!("炸弹·{kind}"),
                None => "炸弹".to_string(),
            }
        } else {
            (*name).to_string()
        };
        if n == 0 {
            println!("  - add#{si} f{src_frame}（{label}）：0 笔——它的破片这条命没在 $3064 留过墨");
            continue;
        }
        let first = strokes[0];
        let last = strokes[n - 1];
        let lag = first - src_frame;
        let mut uniq = strokes.clone();
        uniq.dedup();
        let runs = frame_runs(&uniq);
        println!(
            "  - add#{si} f{src_frame}（{label}）：{n} 笔、首 f{first} 末 f{last}、首笔迟滞 {lag} 帧、帧段 {runs:?}"
        );
    }
    let dump: Vec<String> = shrap_writes
        .iter()
        .map(|(f, b, a)| format!("f{f}:{b:#04x}->{a:#04x}"))
        .collect();
    println!("P285f ③d′ 破片 {n_shrapnel} 笔全清单：{}", dump.join(" "));

    // —— ③e BombErase 帧×击杀帧互证 ——
    let erase_all_in_kills = erase_frames.iter().all(|f| kill_frames.contains(f));
    let erase_rel = if erase_all_in_kills { "⊆" } else { "不⊆" };
    println!(
        "P285f ③e BombErase 帧×击杀帧：{erase_frames:?} {erase_rel} 击杀帧——只有合并杀在 $3064 留过擦除墨（其余击杀发生在页面别处，擦除墨不落本格）"
    );

    // —— 判定 ——
    let closed = bomb_other == 0
        && alloc_other == 0
        && bomb_allocs == n_bomb_sources
        && n_orphans == 0
        && erase_all_in_kills;
    let verdict = if closed {
        "破片来源对账闭合：$510E 全名册下每笔 add 事件可归因（炸弹 7＝壳杀 6＋引爆 1、非炸弹具名）、84 笔破片墨全部落在某个 add 事件的窗内（孤笔 0）、BombErase 帧⊆击杀帧——墨账与击杀账在同一台机器上闭合"
    } else {
        "对账不闭——孤笔/其他/停数对不上见上，照实记"
    };
    println!(
        "★P285f 判定：add 全账 {n_alloc}（炸弹 {bomb_allocs}／非炸弹 {nonbomb_allocs}／其他 {alloc_other}）；$3064 墨 炸弹侧 {bomb_strokes} 笔／非炸弹侧 {nonbomb_strokes} 笔；孤笔 {n_orphans}；BombErase⊆击杀 {erase_all_in_kills}——{verdict}"
    );
}

/// 【P285g】排队①(b)——非炸弹侧交战账：这条命 330 个 add 里炸弹 7＋非炸弹 323，哪些交战
/// 在 `$3064` 留了墨、哪些没有——伞兵／飞行器轨迹对 `$3064` 的几何账，与破片打伞兵链 A 11＋
/// B 9、伞兵被击 150 的墨级对应（【P285f】排队原话）。
///
/// ★口径：【P285f】的窗划分是归因口径（每笔墨归它之前最近的 add），不是粒子级证明。本批降
/// 一层：同一台 defused 整命骑（seed 0x0015、同律、十二 pc 观察集）上，把每帧 14 槽的两条腿
/// （擦腿＝`shrapnel_draw_leg(old_view)`，与机器 `$52F2` 擦遍逐字节等价；画腿＝
/// `shrapnel_draw_leg(pre)`）在一张全零草页上重放，用 **XOR 指纹**（一笔的 `before^after`——
/// 状态无关：草页初值是什么，同一写者的 mask 都是它）预测每帧哪个槽的哪条腿能写到 `$3064`，
/// 再与实际写流逐笔对账。
///
/// ★本批读什么：①pin 复测（死／写流／四槽账／BombDraw／BombErase）；②add 全账＋家族计数
/// 复测（330＝7＋323，八家族计数与【P285f】逐字节同）；③窗划分复测＋两枚 FNV-1a 64 校验和
/// （seq＝add 账字节串、dump＝84 笔全清单串——相等＝跨批确定性证人）；④格 `$3064` 的三行
/// 别名分解；⑤草页腿重放预测；⑥预测×实际逐帧对账（同帧爆发＝已知漏源、18/add 上限守卫）；
/// ⑦写事件三类（激活／过后覆盖／过前覆盖）；⑧笔→写事件→add 的粒子级归因＋家族窗／粒子
/// 并排表；⑨逐 add 轨迹×格覆盖的几何账；⑩`$510E` X 寄存器普查。
///
/// ★口径边界：不追粒子寿命（长命破片的笔归给后一个 add 是已知读数限制，同【P285f】）；
/// f10,132 双 add（炸弹·引爆＋枪炸）与死亡 f10,231 的因果不追（排队①(c)）；零生产码改动。
#[test]
#[ignore = "P285g probe：非炸弹侧交战账（defused 整命骑＋草页腿重放＋XOR 指纹归因，约 90 s）"]
fn p285g_the_nonbomb_engagement_ledger_asks_which_trajectories_paid_which_ink_on_the_cell() {
    /// 帧上限——最长寿的对照命 10,231 帧，上限只是防空转。
    const CAP: u32 = 20_000;
    /// W2 合并格：【P283f】/【P283g】台账钉住的 `$3064`。
    const WATCH_W2: u16 = 12_388;
    /// W2 对照骑的死亡帧（【P283g】原读数，【P284b】/【P285d】/【P285e】/【P285f】复测）。
    const W2_DEATH: u32 = 10_231;
    /// W2 三闸同帧全绿那一帧＝第一次合并帧（【P283g】）。
    const W2_GREEN_FRAME: u32 = 4_964;
    /// W2 第二次合并帧（【P283g】：f10,022 $00->$C0）。
    const W2_SECOND_MERGE: u32 = 10_022;
    /// 写流 BombErase 的两帧＝两枚合并杀帧（【P283g】/【P285e】）。
    const W2_ERASE_FRAMES: [u32; 2] = [4_965, 10_023];
    /// W2 对照骑 `$3064` 写流总笔数 pin（【P284b】钉过 116）。
    const W2_WATCH_TOTAL: usize = 116;
    /// 四槽账 pin（【P283g】四槽账，【P285d】/【P285f】复测）：`$3064` 上只有这四个写者。
    const SLOT_BOMB_ERASE: usize = 1;
    const SLOT_BOMB_DRAW: usize = 2;
    const SLOT_SHRAPNEL: usize = 3;
    const SLOT_SHELL_PIXEL: usize = 11;
    const N_BOMB_DRAW: usize = 2;
    const N_SHELL_PIXEL: usize = 28;
    const N_BOMB_ERASE: usize = 2;
    const N_SHRAPNEL: usize = 84;
    /// 十二 pc 观察集（【P285f】ROM 名册全量：kill 链五枚＋`$510E`＋六非炸弹 caller）。
    const P_SHELL_KILL: u16 = 0x6010;
    const P_SHELL_FX: u16 = 0x6013;
    const P_FX_ENTRY: u16 = 0x6B1D;
    const P_DETONATE_KILL: u16 = 0x6A6F;
    const P_BOMB_SHRAPNEL: u16 = 0x6B2F;
    const P_SHRAPNEL_ALLOC: u16 = 0x510E;
    const P_CALL_EXPLODE_PARA: u16 = 0x4D46;
    const P_CALL_SHRP_HIT_PARA_A: u16 = 0x553B;
    const P_CALL_SHRP_HIT_PARA_B: u16 = 0x5628;
    const P_CALL_PARA_SHOT: u16 = 0x6089;
    const P_CALL_FLIER_HIT: u16 = 0x690F;
    const P_CALL_EXPLODE_GUN: u16 = 0x6C2D;
    const WATCH_SET: [u16; 12] = [
        P_SHELL_KILL,
        P_SHELL_FX,
        P_FX_ENTRY,
        P_DETONATE_KILL,
        P_BOMB_SHRAPNEL,
        P_SHRAPNEL_ALLOC,
        P_CALL_EXPLODE_PARA,
        P_CALL_SHRP_HIT_PARA_A,
        P_CALL_SHRP_HIT_PARA_B,
        P_CALL_PARA_SHOT,
        P_CALL_FLIER_HIT,
        P_CALL_EXPLODE_GUN,
    ];
    /// 【P285f】读数复测 pin：炸弹侧逐 add 墨／非炸弹侧总墨／paid add 数。
    const P285F_BOMB_PER_ADD: [usize; 7] = [14, 0, 2, 4, 0, 0, 0];
    const P285F_NONBOMB_STROKES: usize = 64;
    const P285F_PAID_ADDS: usize = 31;
    /// 【P285f】原始读数的两枚 FNV-1a 64 校验和（seq＝add 账字节串、dump＝84 笔全清单串）。
    const P285F_SEQ_FNV: u64 = 0xa268c41a855406aa;
    const P285F_DUMP_FNV: u64 = 0x41bfd8e768021ea4;
    /// 【P285a】合并格行／字节列（W2 `$3064`＝行 132×列 20）。
    const P285A_CELL_ROW: u8 = 132;
    const P285A_CELL_COL: u8 = 20;
    /// 单次 add 的破片数上限（`(rng_lo&3)+COUNT_TAB[kind]+(rng_hi&1)`，COUNT_TAB 最大 0x0E）。
    const MAX_FRAGS_PER_ADD: usize = 18;

    /// FNV-1a 64——跨批校验和的尺（与算【P285f】原始读数的那把同尺）。
    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    /// 前一停点名成来源名（【P285f】`caller_name` 同映射）。
    fn caller_name(pc: u16) -> &'static str {
        match pc {
            p if p == P_BOMB_SHRAPNEL => "炸弹",
            p if p == P_CALL_EXPLODE_PARA => "伞兵爆炸",
            p if p == P_CALL_SHRP_HIT_PARA_A => "破片打伞兵A",
            p if p == P_CALL_SHRP_HIT_PARA_B => "破片打伞兵B",
            p if p == P_CALL_PARA_SHOT => "伞兵被击",
            p if p == P_CALL_FLIER_HIT => "飞行器被击",
            p if p == P_CALL_EXPLODE_GUN => "枪炸",
            _ => "其他",
        }
    }

    /// 每帧 pre/post 的破片／伞兵／飞行器记录＋pre-tick 游标——重放与写事件检测的原料。
    struct FrameRec {
        pre_shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
        post_shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
        pre_paras: [Para; PARA_SLOTS],
        pre_fliers: [Flier; FLIER_SLOTS],
        pre_cursor: u8,
    }

    // —— 骑乘：seed 0x0015、同律、defused、十二 pc 观察集（【P285f】②同款；融合等价【P285f】②已证，本批直接 pin 常量）——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0015);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    state.watch_pcs = WATCH_SET.to_vec();
    m.defuse_routines(true);
    game.arm_page_change_log();
    let mut watch_writes: Vec<(u32, u8, u8, usize)> = Vec::new();
    let mut frames: Vec<FrameRec> = Vec::new();
    let mut frame = 0u32;
    let death = loop {
        let pre_shrapnel = game.snapshot().shrapnel;
        let pre_paras = game.snapshot().paras;
        let pre_fliers = game.snapshot().fliers;
        let pre_cursor = game.snapshot().shrapnel_cursor;
        let out = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        );
        for change in game.page().page_changes() {
            if change.addr == WATCH_W2 {
                watch_writes.push((frame, change.before, change.after, p252_slot(change.writer)));
            }
        }
        let post_shrapnel = game.snapshot().shrapnel;
        frames.push(FrameRec {
            pre_shrapnel,
            post_shrapnel,
            pre_paras,
            pre_fliers,
            pre_cursor,
        });
        match out {
            Some(pc) => {
                assert_eq!(
                    pc, KEYLOOP,
                    "★defused 骑：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                );
                break frame;
            }
            None => {
                frame += 1;
                assert!(frame < CAP, "★defused 骑：这条命在 {CAP} 帧内没死");
            }
        }
    };

    // —— ① pin 复测：死帧／写流／四槽账／BombDraw／BombErase ——
    assert_eq!(
        death, W2_DEATH,
        "★defused 骑死在 f{death} 不是 {W2_DEATH}——漏斗漂了，本批读数失去参照"
    );
    assert_eq!(
        frames.len(),
        (death + 1) as usize,
        "★帧账必须是 death+1（0..={death} 帧）——实际 {}",
        frames.len()
    );
    assert_eq!(
        watch_writes.len(),
        W2_WATCH_TOTAL,
        "★W2 对照骑 $3064 写流必须仍是 {W2_WATCH_TOTAL} 笔——漏斗漂了"
    );
    let n_bomb_draw = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .count();
    let n_shell_pixel = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHELL_PIXEL)
        .count();
    let n_bomb_erase = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_ERASE)
        .count();
    let shrap_writes: Vec<(u32, u8, u8)> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHRAPNEL)
        .map(|w| (w.0, w.1, w.2))
        .collect();
    let n_shrapnel = shrap_writes.len();
    assert_eq!(
        n_bomb_draw, N_BOMB_DRAW,
        "★BombDraw 必须仍是 {N_BOMB_DRAW} 笔"
    );
    assert_eq!(
        n_shell_pixel, N_SHELL_PIXEL,
        "★ShellPixel 必须仍是 {N_SHELL_PIXEL} 笔"
    );
    assert_eq!(
        n_bomb_erase, N_BOMB_ERASE,
        "★BombErase 必须仍是 {N_BOMB_ERASE} 笔"
    );
    assert_eq!(
        n_shrapnel, N_SHRAPNEL,
        "★Shrapnel 必须仍是 {N_SHRAPNEL} 笔——本批对账对象漂了"
    );
    assert_eq!(
        n_bomb_draw + n_shell_pixel + n_bomb_erase + n_shrapnel,
        watch_writes.len(),
        "★四槽账加不满总笔数——$3064 上出现第五个写者是发现"
    );
    let bomb_draw_frames: Vec<u32> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .map(|w| w.0)
        .collect();
    let bomb_draw_afters: Vec<u8> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .map(|w| w.2)
        .collect();
    assert_eq!(
        bomb_draw_frames,
        vec![W2_GREEN_FRAME, W2_SECOND_MERGE],
        "★BombDraw 帧必须仍是 [f{W2_GREEN_FRAME}, f{W2_SECOND_MERGE}]（【P283g】）"
    );
    assert_eq!(
        bomb_draw_afters,
        vec![0xE0, 0xC0],
        "★合并 after 必须仍是 $E0/$C0"
    );
    let erase_frames: Vec<u32> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_ERASE)
        .map(|w| w.0)
        .collect();
    assert_eq!(
        erase_frames, W2_ERASE_FRAMES,
        "★BombErase 帧必须仍是 {W2_ERASE_FRAMES:?}"
    );
    println!(
        "P285g ① pin 复测：死 {death}／写流 {W2_WATCH_TOTAL} 笔＝BombDraw {n_bomb_draw}＋ShellPixel {n_shell_pixel}＋BombErase {n_bomb_erase}＋Shrapnel {n_shrapnel}（BombErase 帧 {erase_frames:?}）——融合等价【P285f】②已证，本批 pin 常量"
    );

    // —— ② add 全账复测：$6B2F 炸弹停＋$510E 全名册、八家族计数 pin ——
    let hits = &state.watch_hits;
    let mut bomb_sources: Vec<(u32, u8, &'static str)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_BOMB_SHRAPNEL {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let kind: &'static str = if caller_pc == P_FX_ENTRY {
            "壳杀"
        } else if caller_pc == P_DETONATE_KILL {
            "引爆"
        } else {
            "其他"
        };
        bomb_sources.push((hit.0, hit.2, kind));
    }
    let bomb_other = bomb_sources.iter().filter(|s| s.2 == "其他").count();
    assert_eq!(
        bomb_other, 0,
        "★每笔 $6B2F 都必须有观察集内的 caller（前一停 $6B1D 或 $6A6F）"
    );
    assert_eq!(
        bomb_sources.len(),
        7,
        "★炸弹 add 事件应恰 7 笔（壳杀 6＋引爆 1）——【P285e】/【P285f】读数漂了"
    );
    // (帧, 终标签, X 寄存器)——炸弹 add 带终标签（炸弹·壳杀／炸弹·引爆），与【P285f】逐 add 输出同口径。
    let mut alloc_sources: Vec<(u32, String, u8)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_SHRAPNEL_ALLOC {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let name = caller_name(caller_pc);
        if name == "炸弹" {
            let kind = bomb_sources
                .iter()
                .find(|s| s.0 == hit.0)
                .map(|s| s.2)
                .unwrap_or("其他");
            alloc_sources.push((hit.0, format!("炸弹·{kind}"), hit.2));
        } else {
            alloc_sources.push((hit.0, name.to_string(), hit.2));
        }
    }
    let n_alloc = alloc_sources.len();
    let alloc_other = alloc_sources.iter().filter(|s| s.1 == "其他").count();
    assert_eq!(
        alloc_other, 0,
        "★每笔 $510E 都必须有 ROM 名册内的 caller——「其他」＝名册不完备"
    );
    assert_eq!(
        n_alloc, 330,
        "★add 全账必须仍是 330 笔（【P285f】）——实际 {n_alloc}"
    );
    let mut family_counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, label, _) in &alloc_sources {
        *family_counts.entry(label.as_str()).or_insert(0) += 1;
    }
    let expected_family: BTreeMap<&str, usize> = BTreeMap::from([
        ("伞兵爆炸", 1),
        ("伞兵被击", 150),
        ("枪炸", 1),
        ("炸弹·壳杀", 6),
        ("炸弹·引爆", 1),
        ("破片打伞兵A", 11),
        ("破片打伞兵B", 9),
        ("飞行器被击", 151),
    ]);
    assert_eq!(
        family_counts, expected_family,
        "★家族计数漂了——【P285f】读数失去参照（实际 {family_counts:?}）"
    );
    println!(
        "P285g ② add 全账：{n_alloc} 笔＝炸弹 7（壳杀 6＋引爆 1）＋非炸弹 323；八家族计数 {expected_family:?} 复测同"
    );

    // —— ③ 窗划分复测＋两枚 FNV 校验和（【P285f】③d 同口径；相等＝跨批确定性证人）——
    let mut per_source: Vec<Vec<u32>> = vec![Vec::new(); n_alloc];
    let mut orphan_frames: Vec<u32> = Vec::new();
    for w in &shrap_writes {
        let mut owner: Option<usize> = None;
        for (si, src) in alloc_sources.iter().enumerate() {
            if src.0 <= w.0 {
                owner = Some(si);
            } else {
                break;
            }
        }
        match owner {
            Some(si) => per_source[si].push(w.0),
            None => orphan_frames.push(w.0),
        }
    }
    assert_eq!(
        orphan_frames.len(),
        0,
        "★每笔破片墨都必须落在某个 add 事件的窗内——孤笔 {orphan_frames:?}"
    );
    let bomb_per_add: Vec<usize> = alloc_sources
        .iter()
        .enumerate()
        .filter(|(_, s)| s.1.starts_with("炸弹"))
        .map(|(ai, _)| per_source[ai].len())
        .collect();
    assert_eq!(
        bomb_per_add, P285F_BOMB_PER_ADD,
        "★炸弹侧逐 add 墨漂了（【P285f】[14,0,2,4,0,0,0]）——实际 {bomb_per_add:?}"
    );
    let bomb_strokes: usize = bomb_per_add.iter().sum();
    let nonbomb_strokes = n_shrapnel - bomb_strokes;
    assert_eq!(
        nonbomb_strokes, P285F_NONBOMB_STROKES,
        "★非炸弹侧 {nonbomb_strokes} 笔≠【P285f】的 {P285F_NONBOMB_STROKES} 笔"
    );
    let paid_sources = per_source.iter().filter(|v| !v.is_empty()).count();
    assert_eq!(
        paid_sources, P285F_PAID_ADDS,
        "★paid add 数漂了（【P285f】31 个）"
    );
    let mut seq: Vec<u8> = Vec::new();
    for ((src_frame, label, _), strokes) in alloc_sources.iter().zip(per_source.iter()) {
        seq.extend_from_slice(&src_frame.to_le_bytes());
        seq.extend_from_slice(label.as_bytes());
        seq.extend_from_slice(&(strokes.len() as u16).to_le_bytes());
    }
    let seq_fnv = fnv1a64(&seq);
    assert_eq!(
        seq_fnv, P285F_SEQ_FNV,
        "★add 账校验和与【P285f】原始读数不同（0x{seq_fnv:016x}）——本批不是同一个世界"
    );
    let dump: Vec<String> = shrap_writes
        .iter()
        .map(|(f, b, a)| format!("f{f}:{b:#04x}->{a:#04x}"))
        .collect();
    let dump_fnv = fnv1a64(dump.join(" ").as_bytes());
    assert_eq!(
        dump_fnv, P285F_DUMP_FNV,
        "★84 笔全清单校验和与【P285f】原始读数不同（0x{dump_fnv:016x}）"
    );
    println!(
        "P285g ③ 窗划分：孤笔 0；炸弹侧 {bomb_strokes}／非炸弹侧 {nonbomb_strokes}；{n_alloc} 个 add 中 {paid_sources} 个留过墨；校验和 seq 0x{seq_fnv:016x}／dump 0x{dump_fnv:016x} 均与【P285f】等——跨批确定性成立"
    );

    // —— ④ 格分解：$3064 由哪些（行, 字节列）别名而成 ——
    let mut decomp: Vec<(u8, u8)> = Vec::new();
    for r in 0..HIRES_ROWS {
        let base = line_address_raw(r as u8);
        for c in 0u16..=40 {
            let addr = base.wrapping_add(c);
            if addr == WATCH_W2 && is_hires_address(addr) {
                decomp.push((r as u8, c as u8));
            }
        }
    }
    assert!(
        decomp.contains(&(P285A_CELL_ROW, P285A_CELL_COL)),
        "★$3064 的分解必须含【P285a】的格（行 {P285A_CELL_ROW}、列 {P285A_CELL_COL}）——实际 {decomp:?}"
    );
    println!("P285g ④ 格分解：$3064 = {decomp:?}——单别名点（全库扫描 192 行×0..40 列只此一点；行 4/68 也别名的公式猜测不成立）");

    // —— ⑤ 草页腿重放：每帧每槽两腿，XOR 指纹预测 $3064 写者 ——
    let mut scratch = Screen::from_page(&[0u8; HIRES_PAGE_SIZE]).expect("全零页应可构造");
    scratch.arm_page_change_log();
    let mut predicted: Vec<Vec<(usize, u8, u8)>> = vec![Vec::new(); frames.len()];
    for (f, rec) in frames.iter().enumerate() {
        for (i, pre) in rec.pre_shrapnel.iter().enumerate() {
            let old_view = Shrapnel {
                x_pixel_x8: pre.old_x_pixel_x8,
                x_column: pre.old_x_column,
                y: pre.old_y,
                status: pre.old_status,
                color: pre.old_color,
                ..Shrapnel::default()
            };
            let n0 = scratch.page_changes().len();
            shrapnel_draw_leg(&mut scratch, &old_view);
            for ch in &scratch.page_changes()[n0..] {
                if ch.addr == WATCH_W2 {
                    predicted[f].push((i, b'e', ch.before ^ ch.after));
                }
            }
            let n1 = scratch.page_changes().len();
            shrapnel_draw_leg(&mut scratch, pre);
            for ch in &scratch.page_changes()[n1..] {
                if ch.addr == WATCH_W2 {
                    predicted[f].push((i, b'd', ch.before ^ ch.after));
                }
            }
        }
    }
    let total_pred: usize = predicted.iter().map(|v| v.len()).sum();
    println!(
        "P285g ⑤ 草页腿重放：{} 帧×14 槽×2 腿——预测 {total_pred} 笔（XOR 指纹，状态无关）",
        frames.len()
    );

    // —— ⑥ 预测×实际逐帧对账（同帧爆发＝已知漏源；18/add 上限守卫）——
    let mut strokes_by_frame: BTreeMap<u32, usize> = BTreeMap::new();
    for w in &shrap_writes {
        *strokes_by_frame.entry(w.0).or_insert(0) += 1;
    }
    let mut adds_by_frame: BTreeMap<u32, usize> = BTreeMap::new();
    for (af, _, _) in &alloc_sources {
        *adds_by_frame.entry(*af).or_insert(0) += 1;
    }
    let mut exact_frames = 0usize;
    let mut residual_frames: Vec<(u32, usize, usize)> = Vec::new();
    for (f, pred_row) in predicted.iter().enumerate() {
        let pred = pred_row.len();
        let actual = strokes_by_frame.get(&(f as u32)).copied().unwrap_or(0);
        let adds = adds_by_frame.get(&(f as u32)).copied().unwrap_or(0);
        assert!(
            actual <= pred + MAX_FRAGS_PER_ADD * adds,
            "★f{f}：实际 {actual} 笔 > 预测 {pred} + {MAX_FRAGS_PER_ADD}×{adds}——同帧爆发也兜不住，模型漏写者是发现"
        );
        if actual == pred {
            exact_frames += 1;
        } else {
            residual_frames.push((f as u32, pred, actual));
        }
    }
    let residual_total = residual_frames.len();
    for (rf, pred, actual) in residual_frames.iter().take(24) {
        println!("  - 残差帧 f{rf}：预测 {pred}／实际 {actual}");
    }
    println!(
        "P285g ⑥ 对账：预测 {total_pred}／实际 {n_shrapnel}；恰帧 {exact_frames}、残差帧 {residual_total}（列 ≤24）——残差源＝同帧爆发（爆发链落在未访问槽、当帧从出生态画出，重放用的是 pre-tick 态）"
    );

    // —— ⑦ 写事件：激活(a)／过后覆盖(b)／过前覆盖(c)（pre/post 差分启发式）——
    let mut write_events: Vec<(u32, usize, u8)> = Vec::new();
    for (f, rec) in frames.iter().enumerate() {
        for i in 0..SHRAPNEL_SLOTS {
            let pre = &rec.pre_shrapnel[i];
            let post = &rec.post_shrapnel[i];
            if pre.status < 3 && post.status >= 3 {
                write_events.push((f as u32, i, b'a'));
            } else if pre.status >= 3 && post.status >= 3 {
                let mirror_synced = (post.old_x_column, post.old_y) == (pre.x_column, pre.y);
                let mirror_frozen =
                    (post.old_x_column, post.old_y) == (pre.old_x_column, pre.old_y);
                let new_moved = (post.x_column, post.y) != (pre.x_column, pre.y);
                if !mirror_synced && mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'b'));
                } else if !mirror_synced && !mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'c'));
                }
            }
        }
    }
    let n_activate = write_events.iter().filter(|e| e.2 == b'a').count();
    let n_pass_after = write_events.iter().filter(|e| e.2 == b'b').count();
    let n_pass_before = write_events.iter().filter(|e| e.2 == b'c').count();
    println!(
        "P285g ⑦ 写事件：激活(a) {n_activate}／过后覆盖(b) {n_pass_after}／过前覆盖(c) {n_pass_before}——启发式口径：移动槽上 add-after-pass 会误读成运动，照实登记"
    );

    // —— ⑧ 笔→写事件→add 的粒子级归因 ——
    /// 这帧之前（含本帧）最近的 add。
    fn write_to_add(alloc_frames: &[u32], frame: u32) -> Option<usize> {
        let mut owner: Option<usize> = None;
        for (ai, &af) in alloc_frames.iter().enumerate() {
            if af <= frame {
                owner = Some(ai);
            } else {
                break;
            }
        }
        owner
    }
    /// 这个槽在 frame 之前（含）最后一次写事件的帧。
    fn latest_write_frame(events: &[(u32, usize, u8)], slot: usize, frame: u32) -> Option<u32> {
        let mut best: Option<u32> = None;
        for &(wf, ws, _) in events {
            if ws == slot && wf <= frame {
                best = Some(wf);
            }
        }
        best
    }
    let alloc_frames: Vec<u32> = alloc_sources.iter().map(|s| s.0).collect();
    let mut part_per_add: Vec<usize> = vec![0; n_alloc];
    let mut n_attr = 0usize;
    let mut n_residual = 0usize;
    let mut n_ambiguous = 0usize;
    let mut n_add_ambig = 0usize;
    let mut n_no_add = 0usize;
    let mut residual_strokes: Vec<(u32, u8, u8)> = Vec::new();
    for w in &shrap_writes {
        let wf = w.0;
        let masked = w.1 ^ w.2;
        let mut cands: Vec<(usize, u8)> = Vec::new();
        for &(slot, leg, m) in &predicted[wf as usize] {
            if m == masked {
                cands.push((slot, leg));
            }
        }
        cands.sort();
        cands.dedup();
        if cands.is_empty() {
            let adds_here = adds_by_frame.get(&wf).copied().unwrap_or(0);
            assert!(
                adds_here > 0,
                "★f{wf}：一笔 $3064 破片墨（mask {masked:#04x}）模型里没有任何写者能产出它，且本帧没有 add 事件——模型漏写者"
            );
            n_residual += 1;
            residual_strokes.push((wf, w.1, w.2));
            continue;
        }
        if cands.len() > 1 {
            n_ambiguous += 1;
        }
        let mut add_set: BTreeSet<usize> = BTreeSet::new();
        for &(slot, _leg) in &cands {
            if let Some(last_wf) = latest_write_frame(&write_events, slot, wf) {
                if let Some(ai) = write_to_add(&alloc_frames, last_wf) {
                    add_set.insert(ai);
                }
            }
        }
        if add_set.is_empty() {
            n_no_add += 1;
            continue;
        }
        if add_set.len() > 1 {
            n_add_ambig += 1;
        }
        if let Some(&canonical) = add_set.iter().min() {
            part_per_add[canonical] += 1;
            n_attr += 1;
        }
    }
    for (rf, b, a) in residual_strokes.iter().take(12) {
        println!("  - 残差笔 f{rf}：{b:#04x}->{a:#04x}（同帧爆发等，预测里没有）");
    }
    let mut fam_window: BTreeMap<&str, usize> = BTreeMap::new();
    let mut fam_particle: BTreeMap<&str, usize> = BTreeMap::new();
    for (ai, (_, label, _)) in alloc_sources.iter().enumerate() {
        *fam_window.entry(label.as_str()).or_insert(0) += per_source[ai].len();
        *fam_particle.entry(label.as_str()).or_insert(0) += part_per_add[ai];
    }
    for (label, w_count) in &fam_window {
        let p_count = fam_particle.get(label).copied().unwrap_or(0);
        println!("  - 家族 {label}：窗 {w_count} 笔／粒子 {p_count} 笔");
    }
    println!(
        "P285g ⑧ 归因：{n_attr}/{n_shrapnel} 笔可归因；残差 {n_residual}；槽歧义 {n_ambiguous}／add 歧义 {n_add_ambig}；有候选写者但无可归因 add {n_no_add}——窗／粒子之差＝窗误归＋同帧残差（这就是读数）"
    );

    // —— ⑨ 逐 add 轨迹×格覆盖的几何账 ——
    let covers = |y: u8, col: u8| -> bool {
        decomp
            .iter()
            .any(|&(r, c)| r.wrapping_sub(y) <= 4 && c.wrapping_sub(col) <= 1)
    };
    #[derive(Clone)]
    struct AddGeom {
        covered: bool,
        nearest: Option<(i16, i16)>,
        col_lo: u8,
        col_hi: u8,
        row_lo: u8,
        row_hi: u8,
    }
    let mut add_writes: BTreeMap<usize, Vec<(u32, usize, u8)>> = BTreeMap::new();
    for &(wf, slot, _kind) in &write_events {
        if let Some(ai) = write_to_add(&alloc_frames, wf) {
            add_writes.entry(ai).or_default().push((wf, slot, _kind));
        }
    }
    let mut named: BTreeSet<usize> = BTreeSet::new();
    for (ai, (_, label, _)) in alloc_sources.iter().enumerate() {
        if !per_source[ai].is_empty() || label.starts_with("破片打伞兵") {
            named.insert(ai);
        }
    }
    let mut geoms: Vec<Option<AddGeom>> = vec![None; n_alloc];
    for (ai, geom_slot) in geoms.iter_mut().enumerate() {
        let events = match add_writes.get(&ai) {
            Some(events) => events,
            None => continue,
        };
        let mut geom = AddGeom {
            covered: false,
            nearest: None,
            col_lo: u8::MAX,
            col_hi: 0,
            row_lo: u8::MAX,
            row_hi: 0,
        };
        for &(wf, slot, _kind) in events {
            let post = frames[wf as usize].post_shrapnel[slot];
            geom.col_lo = geom.col_lo.min(post.x_column);
            geom.col_hi = geom.col_hi.max(post.x_column);
            geom.row_lo = geom.row_lo.min(post.y);
            geom.row_hi = geom.row_hi.max(post.y);
            let next_wf = write_events
                .iter()
                .find(|&&(f2, s2, _)| s2 == slot && f2 > wf)
                .map(|e| e.0)
                .unwrap_or(frames.len() as u32);
            let mut f = wf;
            while f < next_wf {
                let pos = frames[f as usize].post_shrapnel[slot];
                if covers(pos.y, pos.x_column) {
                    geom.covered = true;
                }
                for &(r, c) in decomp.iter() {
                    let dr = r as i16 - pos.y as i16;
                    let dc = c as i16 - pos.x_column as i16;
                    let better = match geom.nearest {
                        Some((br, bc)) => dr.abs() + dc.abs() < br.abs() + bc.abs(),
                        None => true,
                    };
                    if better {
                        geom.nearest = Some((dr, dc));
                    }
                }
                f += 1;
            }
        }
        *geom_slot = Some(geom);
    }
    let mut covered_no_ink = 0usize;
    let mut never_covered = 0usize;
    let mut no_write_event = 0usize;
    let mut bucket_0_2 = 0usize;
    let mut bucket_3_8 = 0usize;
    let mut bucket_9_plus = 0usize;
    for ai in 0..n_alloc {
        let ink = !per_source[ai].is_empty();
        if named.contains(&ai) {
            let (src_frame, label, add_x) = &alloc_sources[ai];
            match &geoms[ai] {
                Some(g) => {
                    let (nr, nc) = g.nearest.unwrap_or((0, 0));
                    println!(
                        "  - add#{ai} f{src_frame}（{label}、X={add_x}）：窗 {win} 笔／粒子 {part} 笔；covered {covered}；最近 Δ({nr}, {nc})；cluster 列 [{col_lo}, {col_hi}] 行 [{row_lo}, {row_hi}]",
                        win = per_source[ai].len(),
                        part = part_per_add[ai],
                        covered = g.covered,
                        col_lo = g.col_lo,
                        col_hi = g.col_hi,
                        row_lo = g.row_lo,
                        row_hi = g.row_hi,
                    );
                }
                None => println!(
                    "  - add#{ai} f{src_frame}（{label}、X={add_x}）：无写事件（⑦ 启发式盲区：覆盖写或同帧退役，成因未追），窗 {win} 笔",
                    win = per_source[ai].len(),
                ),
            }
        }
        if ink {
            continue;
        }
        match &geoms[ai] {
            None => no_write_event += 1,
            Some(g) => {
                if g.covered {
                    covered_no_ink += 1;
                } else {
                    never_covered += 1;
                }
                if let Some((_, dc)) = g.nearest {
                    let d = dc.unsigned_abs();
                    if d <= 2 {
                        bucket_0_2 += 1;
                    } else if d <= 8 {
                        bucket_3_8 += 1;
                    } else {
                        bucket_9_plus += 1;
                    }
                }
            }
        }
    }
    let non_ink_analyzed = covered_no_ink + never_covered;
    println!(
        "P285g ⑨ 几何账：具名 add（窗墨∪破片打伞兵）{named_count} 条逐条列出；非墨 add 可析 {non_ink_analyzed}：covered-no-ink {covered_no_ink}（精灵像素型在格位 mask 为零）／never-covered {never_covered}；无写事件 {no_write_event}；|Δcol| 桶 0-2: {bucket_0_2}／3-8: {bucket_3_8}／9+: {bucket_9_plus}",
        named_count = named.len(),
    );

    // —— ⑩ $510E X 寄存器普查（只报告，不断言）——
    let mut x_hist: BTreeMap<u8, usize> = BTreeMap::new();
    let mut cursor_match = 0usize;
    for hit in hits.iter().filter(|h| h.1 == P_SHRAPNEL_ALLOC) {
        *x_hist.entry(hit.2).or_insert(0) += 1;
        if hit.2 == frames[hit.0 as usize].pre_cursor {
            cursor_match += 1;
        }
    }
    println!("P285g ⑩ $510E X 普查：X hist {x_hist:?}——X 聚在 5 的倍数（伞兵侧）／10 的倍数（飞行器侧）⇒ 实体表字节偏移假说（伞兵步长 5、飞行器步长 10，X÷步长＝槽号）；X==pre_cursor {cursor_match}/{n_alloc} 笔——游标假说不成立（只 X=0 巧遇）");
    let para_callers = [
        P_CALL_EXPLODE_PARA,
        P_CALL_SHRP_HIT_PARA_A,
        P_CALL_SHRP_HIT_PARA_B,
        P_CALL_PARA_SHOT,
        P_CALL_FLIER_HIT,
        P_CALL_EXPLODE_GUN,
    ];
    for &caller in para_callers.iter() {
        let mut hist: BTreeMap<u8, usize> = BTreeMap::new();
        let mut active = 0usize;
        let mut total = 0usize;
        for (i, hit) in hits.iter().enumerate() {
            if hit.1 != P_SHRAPNEL_ALLOC || i == 0 || hits[i - 1].1 != caller {
                continue;
            }
            *hist.entry(hit.2).or_insert(0) += 1;
            total += 1;
            let x = hit.2;
            let live = if caller == P_CALL_FLIER_HIT {
                x % 10 == 0
                    && ((x / 10) as usize) < FLIER_SLOTS
                    && frames[hit.0 as usize].pre_fliers[(x / 10) as usize].status != 0
            } else if caller == P_CALL_EXPLODE_GUN {
                false
            } else {
                x % 5 == 0
                    && ((x / 5) as usize) < PARA_SLOTS
                    && frames[hit.0 as usize].pre_paras[(x / 5) as usize].status != 0
            };
            if live {
                active += 1;
            }
        }
        let name = caller_name(caller);
        println!(
            "  - caller {name}（{caller:#06X}）：{total} 笔，X hist {hist:?}，X 按步长解码后目标 pre-tick 活 {active}/{total}"
        );
    }

    // —— 判定 ——
    println!(
        "★P285g 判定：预测 {total_pred}／实际 {n_shrapnel} 笔；恰帧 {exact_frames}／残差帧 {residual_total}；可归因 {n_attr}（残差 {n_residual}、槽歧义 {n_ambiguous}、add 歧义 {n_add_ambig}）；格分解 {decomp:?}；非墨可析 {non_ink_analyzed}：covered-no-ink {covered_no_ink}／never-covered {never_covered}"
    );
}

/// 【P286a】排队①★新——⑦ 写事件盲区机理：这墨到底是谁的破片付的？
///
/// 【P285g】⑧ 的粒子级归因走：笔→（XOR 指纹）→槽→（⑦ 写事件）→add。⑦ 三类事件只认状态迁移：
/// 激活(a) 要 pre.status<3 ∧ post.status≥3；b/c 要 pre≥3∧post≥3 且镜像未同步且动了。两种写入落在
/// 盲区：① type 1/2 破片（FRAG_TYPE_TABLE `$526C` 值 1..=6，其中 1/2 恒 <3）落空槽时 status 全程 <3，
/// 'a' 不响；② 活动槽被原址覆盖——add 写在运动段之后时 old_* 镜像帧内已同步，mirror_synced 压掉
/// b/c，pre≥3∧post≥3 又不响 'a'。【P285g】⑧ 的 add#124（炸弹·壳杀 f4,833、窗 14 笔）正是无写事件
/// 样本：它那 14 笔墨被 ⑧ 归给了更早的飞行器激活——flier＝80 的可信度打折就折在这里。
///
/// ★本批的尺：运动段从不改写 x_velocity（[`shrapnel_motion_slot`] 只读它；碰撞段从不写破片记录；
/// 退役只清 status）——**槽上 x_velocity 一变 ⟺ 有 add 写过这个槽**。用这把物理指纹重新归因全部
/// 84 笔墨：笔→（XOR 指纹）→槽→（最近一次 x_velocity 写帧）→add，与 ⑦ 事件链归因逐笔对照，
/// 翻转数自己说话。
///
/// ★本批读什么：①②pin 复测（【P285f】/【P285g】同款常量与校验和）；③写足迹账（x_velocity 变帧×槽）
/// ＋⑦ 事件复算＋足迹×事件交叉；④add#124 个案（f4,833 写足迹、前住户、槽迹 f4,830-4,845、14 笔的
/// 重放槽——付不付）；⑤全账归因（事件链 vs 指纹：翻转清单＋修正家族表）；⑥无写事件 add 普查
/// （静默写 vs 丢片、类型构成）；⑦判定。
///
/// ★口径边界：指纹尺的盲区＝同速重写（x_velocity 未变、status 未变——与前一破片不可分，照实登记）；
/// 同帧多 add（f10,132 双 add）足迹分不到 add；粒子寿命不追（同【P285g】）；零生产码改动。
#[test]
#[ignore = "P286a probe：写事件盲区机理（defused 整命骑＋草页腿重放＋x_velocity 写指纹，约 90 s）"]
fn p286a_the_write_event_blind_spot_asks_whose_fragment_the_ink_really_belongs_to() {
    const CAP: u32 = 20_000;
    const WATCH_W2: u16 = 12_388;
    const W2_DEATH: u32 = 10_231;
    const W2_GREEN_FRAME: u32 = 4_964;
    const W2_SECOND_MERGE: u32 = 10_022;
    const W2_ERASE_FRAMES: [u32; 2] = [4_965, 10_023];
    const W2_WATCH_TOTAL: usize = 116;
    const SLOT_BOMB_ERASE: usize = 1;
    const SLOT_BOMB_DRAW: usize = 2;
    const SLOT_SHRAPNEL: usize = 3;
    const SLOT_SHELL_PIXEL: usize = 11;
    const N_BOMB_DRAW: usize = 2;
    const N_SHELL_PIXEL: usize = 28;
    const N_BOMB_ERASE: usize = 2;
    const N_SHRAPNEL: usize = 84;
    const P_SHELL_KILL: u16 = 0x6010;
    const P_SHELL_FX: u16 = 0x6013;
    const P_FX_ENTRY: u16 = 0x6B1D;
    const P_DETONATE_KILL: u16 = 0x6A6F;
    const P_BOMB_SHRAPNEL: u16 = 0x6B2F;
    const P_SHRAPNEL_ALLOC: u16 = 0x510E;
    const P_CALL_EXPLODE_PARA: u16 = 0x4D46;
    const P_CALL_SHRP_HIT_PARA_A: u16 = 0x553B;
    const P_CALL_SHRP_HIT_PARA_B: u16 = 0x5628;
    const P_CALL_PARA_SHOT: u16 = 0x6089;
    const P_CALL_FLIER_HIT: u16 = 0x690F;
    const P_CALL_EXPLODE_GUN: u16 = 0x6C2D;
    const WATCH_SET: [u16; 12] = [
        P_SHELL_KILL,
        P_SHELL_FX,
        P_FX_ENTRY,
        P_DETONATE_KILL,
        P_BOMB_SHRAPNEL,
        P_SHRAPNEL_ALLOC,
        P_CALL_EXPLODE_PARA,
        P_CALL_SHRP_HIT_PARA_A,
        P_CALL_SHRP_HIT_PARA_B,
        P_CALL_PARA_SHOT,
        P_CALL_FLIER_HIT,
        P_CALL_EXPLODE_GUN,
    ];
    /// 【P285f】原始读数的两枚 FNV-1a 64 校验和（seq＝add 账字节串、dump＝84 笔全清单串）。
    const P285F_SEQ_FNV: u64 = 0xa268c41a855406aa;
    const P285F_DUMP_FNV: u64 = 0x41bfd8e768021ea4;
    /// 【P285g】⑧/⑨ 读数 pin：事件链归因 82、槽歧义 17、add 歧义 7、无可归因 add 2、非墨无写事件 152、
    /// 粒子表飞行器 80——本批事件链复算必须逐数复现（不复现＝本批代码与【P285g】分叉）。
    const P285G_ATTRIBUTED: usize = 82;
    const P285G_SLOT_AMBIG: usize = 17;
    const P285G_ADD_AMBIG: usize = 7;
    const P285G_NO_ADD: usize = 2;
    const P285G_NO_EVENT_NONINK: usize = 152;
    const P285G_FLIER_PART: usize = 80;
    /// add#124 个案锚（【P285f】壳杀帧 f4,833／【P285g】⑧ 无写事件样本、窗 14 笔 f4,834-4,840）。
    const A124_FRAME: u32 = 4_833;
    const A124_STROKES: [u32; 7] = [4_834, 4_835, 4_836, 4_837, 4_838, 4_839, 4_840];

    /// FNV-1a 64——跨批校验和的尺（与算【P285f】原始读数的那把同尺）。
    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    /// 前一停点名成来源名（【P285f】`caller_name` 同映射）。
    fn caller_name(pc: u16) -> &'static str {
        match pc {
            p if p == P_BOMB_SHRAPNEL => "炸弹",
            p if p == P_CALL_EXPLODE_PARA => "伞兵爆炸",
            p if p == P_CALL_SHRP_HIT_PARA_A => "破片打伞兵A",
            p if p == P_CALL_SHRP_HIT_PARA_B => "破片打伞兵B",
            p if p == P_CALL_PARA_SHOT => "伞兵被击",
            p if p == P_CALL_FLIER_HIT => "飞行器被击",
            p if p == P_CALL_EXPLODE_GUN => "枪炸",
            _ => "其他",
        }
    }

    /// 每帧 pre/post 的破片记录——写足迹与草页腿重放的原料。
    struct FrameRec {
        pre_shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
        post_shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
    }

    // —— 骑乘：seed 0x0015、同律、defused、十二 pc 观察集（【P285f】②／【P285g】①同款；融合等价已证，本批直接 pin 常量）——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0015);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    state.watch_pcs = WATCH_SET.to_vec();
    m.defuse_routines(true);
    game.arm_page_change_log();
    let mut watch_writes: Vec<(u32, u8, u8, usize)> = Vec::new();
    let mut frames: Vec<FrameRec> = Vec::new();
    let mut frame = 0u32;
    let death = loop {
        let pre_shrapnel = game.snapshot().shrapnel;
        let out = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        );
        for change in game.page().page_changes() {
            if change.addr == WATCH_W2 {
                watch_writes.push((frame, change.before, change.after, p252_slot(change.writer)));
            }
        }
        let post_shrapnel = game.snapshot().shrapnel;
        frames.push(FrameRec {
            pre_shrapnel,
            post_shrapnel,
        });
        match out {
            Some(pc) => {
                assert_eq!(
                    pc, KEYLOOP,
                    "★defused 骑：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                );
                break frame;
            }
            None => {
                frame += 1;
                assert!(frame < CAP, "★defused 骑：这条命在 {CAP} 帧内没死");
            }
        }
    };

    // —— ① pin 复测：死帧／写流／四槽账／BombDraw／BombErase（【P285g】①同款）——
    assert_eq!(
        death, W2_DEATH,
        "★defused 骑死在 f{death} 不是 {W2_DEATH}——漏斗漂了，本批读数失去参照"
    );
    assert_eq!(
        frames.len(),
        (death + 1) as usize,
        "★帧账必须是 death+1（0..={death} 帧）——实际 {}",
        frames.len()
    );
    assert_eq!(
        watch_writes.len(),
        W2_WATCH_TOTAL,
        "★W2 对照骑 $3064 写流必须仍是 {W2_WATCH_TOTAL} 笔——漏斗漂了"
    );
    let n_bomb_draw = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .count();
    let n_shell_pixel = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHELL_PIXEL)
        .count();
    let n_bomb_erase = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_ERASE)
        .count();
    let shrap_writes: Vec<(u32, u8, u8)> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHRAPNEL)
        .map(|w| (w.0, w.1, w.2))
        .collect();
    let n_shrapnel = shrap_writes.len();
    assert_eq!(
        n_bomb_draw, N_BOMB_DRAW,
        "★BombDraw 必须仍是 {N_BOMB_DRAW} 笔"
    );
    assert_eq!(
        n_shell_pixel, N_SHELL_PIXEL,
        "★ShellPixel 必须仍是 {N_SHELL_PIXEL} 笔"
    );
    assert_eq!(
        n_bomb_erase, N_BOMB_ERASE,
        "★BombErase 必须仍是 {N_BOMB_ERASE} 笔"
    );
    assert_eq!(
        n_shrapnel, N_SHRAPNEL,
        "★Shrapnel 必须仍是 {N_SHRAPNEL} 笔——本批对账对象漂了"
    );
    assert_eq!(
        n_bomb_draw + n_shell_pixel + n_bomb_erase + n_shrapnel,
        watch_writes.len(),
        "★四槽账加不满总笔数——$3064 上出现第五个写者是发现"
    );
    let bomb_draw_frames: Vec<u32> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .map(|w| w.0)
        .collect();
    let bomb_draw_afters: Vec<u8> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .map(|w| w.2)
        .collect();
    assert_eq!(
        bomb_draw_frames,
        vec![W2_GREEN_FRAME, W2_SECOND_MERGE],
        "★BombDraw 帧必须仍是 [f{W2_GREEN_FRAME}, f{W2_SECOND_MERGE}]（【P283g】）"
    );
    assert_eq!(
        bomb_draw_afters,
        vec![0xE0, 0xC0],
        "★合并 after 必须仍是 $E0/$C0"
    );
    let erase_frames: Vec<u32> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_ERASE)
        .map(|w| w.0)
        .collect();
    assert_eq!(
        erase_frames, W2_ERASE_FRAMES,
        "★BombErase 帧必须仍是 {W2_ERASE_FRAMES:?}"
    );
    println!(
        "P286a ① pin 复测：死 {death}／写流 {W2_WATCH_TOTAL} 笔＝BombDraw {n_bomb_draw}＋ShellPixel {n_shell_pixel}＋BombErase {n_bomb_erase}＋Shrapnel {n_shrapnel}——与【P285f】／【P285g】同一世界"
    );

    // —— ② add 全账复测：$6B2F 炸弹停＋$510E 全名册、八家族计数 pin（【P285g】②同款）——
    let hits = &state.watch_hits;
    let mut bomb_sources: Vec<(u32, u8, &'static str)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_BOMB_SHRAPNEL {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let kind: &'static str = if caller_pc == P_FX_ENTRY {
            "壳杀"
        } else if caller_pc == P_DETONATE_KILL {
            "引爆"
        } else {
            "其他"
        };
        bomb_sources.push((hit.0, hit.2, kind));
    }
    let bomb_other = bomb_sources.iter().filter(|s| s.2 == "其他").count();
    assert_eq!(
        bomb_other, 0,
        "★每笔 $6B2F 都必须有观察集内的 caller（前一停 $6B1D 或 $6A6F）"
    );
    assert_eq!(
        bomb_sources.len(),
        7,
        "★炸弹 add 事件应恰 7 笔（壳杀 6＋引爆 1）——【P285e】／【P285f】读数漂了"
    );
    let mut alloc_sources: Vec<(u32, String, u8)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_SHRAPNEL_ALLOC {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let name = caller_name(caller_pc);
        if name == "炸弹" {
            let kind = bomb_sources
                .iter()
                .find(|s| s.0 == hit.0)
                .map(|s| s.2)
                .unwrap_or("其他");
            alloc_sources.push((hit.0, format!("炸弹·{kind}"), hit.2));
        } else {
            alloc_sources.push((hit.0, name.to_string(), hit.2));
        }
    }
    let n_alloc = alloc_sources.len();
    let alloc_other = alloc_sources.iter().filter(|s| s.1 == "其他").count();
    assert_eq!(
        alloc_other, 0,
        "★每笔 $510E 都必须有 ROM 名册内的 caller——「其他」＝名册不完备"
    );
    assert_eq!(
        n_alloc, 330,
        "★add 全账必须仍是 330 笔（【P285f】）——实际 {n_alloc}"
    );
    let mut family_counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, label, _) in &alloc_sources {
        *family_counts.entry(label.as_str()).or_insert(0) += 1;
    }
    let expected_family: BTreeMap<&str, usize> = BTreeMap::from([
        ("伞兵爆炸", 1),
        ("伞兵被击", 150),
        ("枪炸", 1),
        ("炸弹·壳杀", 6),
        ("炸弹·引爆", 1),
        ("破片打伞兵A", 11),
        ("破片打伞兵B", 9),
        ("飞行器被击", 151),
    ]);
    assert_eq!(
        family_counts, expected_family,
        "★家族计数漂了——【P285f】读数失去参照（实际 {family_counts:?}）"
    );

    // —— 窗划分（【P285f】③d 同口径：笔→最近的前置 add）＋两枚 FNV 校验和（跨批确定性证人）——
    let mut per_source: Vec<Vec<u32>> = vec![Vec::new(); n_alloc];
    let mut orphan_frames: Vec<u32> = Vec::new();
    for w in &shrap_writes {
        let mut owner: Option<usize> = None;
        for (si, src) in alloc_sources.iter().enumerate() {
            if src.0 <= w.0 {
                owner = Some(si);
            } else {
                break;
            }
        }
        match owner {
            Some(si) => per_source[si].push(w.0),
            None => orphan_frames.push(w.0),
        }
    }
    assert_eq!(
        orphan_frames.len(),
        0,
        "★每笔破片墨都必须落在某个 add 事件的窗内——孤笔 {orphan_frames:?}"
    );
    let bomb_strokes: usize = alloc_sources
        .iter()
        .enumerate()
        .filter(|(_, s)| s.1.starts_with("炸弹"))
        .map(|(ai, _)| per_source[ai].len())
        .sum();
    let nonbomb_strokes = n_shrapnel - bomb_strokes;
    let paid_sources = per_source.iter().filter(|v| !v.is_empty()).count();
    let mut seq: Vec<u8> = Vec::new();
    for ((src_frame, label, _), strokes) in alloc_sources.iter().zip(per_source.iter()) {
        seq.extend_from_slice(&src_frame.to_le_bytes());
        seq.extend_from_slice(label.as_bytes());
        seq.extend_from_slice(&(strokes.len() as u16).to_le_bytes());
    }
    let seq_fnv = fnv1a64(&seq);
    assert_eq!(
        seq_fnv, P285F_SEQ_FNV,
        "★add 账校验和与【P285f】原始读数不同（0x{seq_fnv:016x}）——本批不是同一个世界"
    );
    let dump: Vec<String> = shrap_writes
        .iter()
        .map(|(f, b, a)| format!("f{f}:{b:#04x}->{a:#04x}"))
        .collect();
    let dump_fnv = fnv1a64(dump.join(" ").as_bytes());
    assert_eq!(
        dump_fnv, P285F_DUMP_FNV,
        "★84 笔全清单校验和与【P285f】原始读数不同（0x{dump_fnv:016x}）"
    );
    println!(
        "P286a ② add 全账＋窗划分：{n_alloc} 笔＝炸弹 7（壳杀 6＋引爆 1）＋非炸弹 323；炸弹侧 {bomb_strokes}／非炸弹侧 {nonbomb_strokes}；{paid_sources} 个 add 留过墨；校验和 seq 0x{seq_fnv:016x}／dump 0x{dump_fnv:016x} 与【P285f】等——跨批确定性成立"
    );

    // —— 归因工具：add 窗／最近写事件帧／最近写足迹帧／归属标签 ——
    let alloc_frames: Vec<u32> = alloc_sources.iter().map(|s| s.0).collect();
    /// 这帧之前（含本帧）最近的 add。
    fn write_to_add(alloc_frames: &[u32], frame: u32) -> Option<usize> {
        let mut owner: Option<usize> = None;
        for (ai, &af) in alloc_frames.iter().enumerate() {
            if af <= frame {
                owner = Some(ai);
            } else {
                break;
            }
        }
        owner
    }
    /// 这个槽在 frame 之前（含）最后一次写事件的帧。
    fn latest_write_frame(events: &[(u32, usize, u8)], slot: usize, frame: u32) -> Option<u32> {
        let mut best: Option<u32> = None;
        for &(wf, ws, _) in events {
            if ws == slot && wf <= frame {
                best = Some(wf);
            }
        }
        best
    }
    /// 这个槽在 frame 之前（含）最后一次 x_velocity 写足迹的帧。
    fn latest_fp_frame(fp_by_slot: &[Vec<u32>], slot: usize, frame: u32) -> Option<u32> {
        fp_by_slot[slot]
            .iter()
            .copied()
            .take_while(|&f| f <= frame)
            .last()
    }
    let owner_label = |ai: Option<usize>| -> String {
        match ai {
            Some(ai) => format!("#{ai} {}", alloc_sources[ai].1),
            None => "无".to_string(),
        }
    };

    // —— ③ 写事件：激活(a)／过后覆盖(b)／过前覆盖(c)（pre/post 差分启发式，与【P285g】⑦逐字同款）——
    let mut write_events: Vec<(u32, usize, u8)> = Vec::new();
    for (f, rec) in frames.iter().enumerate() {
        for i in 0..SHRAPNEL_SLOTS {
            let pre = &rec.pre_shrapnel[i];
            let post = &rec.post_shrapnel[i];
            if pre.status < 3 && post.status >= 3 {
                write_events.push((f as u32, i, b'a'));
            } else if pre.status >= 3 && post.status >= 3 {
                let mirror_synced = (post.old_x_column, post.old_y) == (pre.x_column, pre.y);
                let mirror_frozen =
                    (post.old_x_column, post.old_y) == (pre.old_x_column, pre.old_y);
                let new_moved = (post.x_column, post.y) != (pre.x_column, pre.y);
                if !mirror_synced && mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'b'));
                } else if !mirror_synced && !mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'c'));
                }
            }
        }
    }
    let n_activate = write_events.iter().filter(|e| e.2 == b'a').count();
    let n_pass_after = write_events.iter().filter(|e| e.2 == b'b').count();
    let n_pass_before = write_events.iter().filter(|e| e.2 == b'c').count();

    // —— 写足迹：槽上 x_velocity 在 pre/post 之间一变 ⟺ 有 add 写过这个槽
    // （运动段只读速度、碰撞段不写破片记录、退役只清 status——物理指纹的全部前提）——
    /// 一条写足迹：本帧 x_velocity 变过的槽，与前后速度、前后状态。
    #[derive(Clone, Copy)]
    struct FpEntry {
        slot: usize,
        pre_vel: u8,
        post_vel: u8,
        pre_status: u8,
        post_status: u8,
    }
    let mut fp: Vec<Vec<FpEntry>> = vec![Vec::new(); frames.len()];
    for (f, rec) in frames.iter().enumerate() {
        for (i, (pre, post)) in rec
            .pre_shrapnel
            .iter()
            .zip(rec.post_shrapnel.iter())
            .enumerate()
        {
            if pre.x_velocity != post.x_velocity {
                fp[f].push(FpEntry {
                    slot: i,
                    pre_vel: pre.x_velocity,
                    post_vel: post.x_velocity,
                    pre_status: pre.status,
                    post_status: post.status,
                });
            }
        }
    }
    let mut fp_by_slot: Vec<Vec<u32>> = vec![Vec::new(); SHRAPNEL_SLOTS];
    for (f, row) in fp.iter().enumerate() {
        for entry in row {
            fp_by_slot[entry.slot].push(f as u32);
        }
    }
    let n_fp: usize = fp.iter().map(|row| row.len()).sum();
    let ev_set: BTreeSet<(u32, usize)> = write_events.iter().map(|&(f, s, _)| (f, s)).collect();
    let fp_set: BTreeSet<(u32, usize)> = fp
        .iter()
        .enumerate()
        .flat_map(|(f, row)| row.iter().map(move |e| (f as u32, e.slot)))
        .collect();
    let ev_with_fp = ev_set.iter().filter(|k| fp_set.contains(k)).count();
    let ev_without_fp = ev_set.len() - ev_with_fp;
    let fp_without_ev = fp_set.len() - ev_with_fp;
    println!(
        "P286a ③ 写足迹×写事件：⑦ 事件 {}（a {n_activate}／b {n_pass_after}／c {n_pass_before}）× x_velocity 足迹 {n_fp} 条；交叉：两者 {ev_with_fp}、仅事件 {ev_without_fp}（运动误读）、仅足迹 {fp_without_ev}（盲区写入——type 1/2 落空槽或镜像压掉的覆盖写）",
        write_events.len(),
    );

    // —— 草页腿重放（限笔帧）：非笔帧对 $3064 零值变交互（【P285g】⑥ 恰帧闭合已证）、
    // 同值写不改页态 ⇒ 跳过非笔帧安全，笔帧上的预测与全帧重放逐字节同 ——
    let mut strokes_by_frame: BTreeMap<u32, Vec<(u8, u8)>> = BTreeMap::new();
    for w in &shrap_writes {
        strokes_by_frame.entry(w.0).or_default().push((w.1, w.2));
    }
    let mut scratch = Screen::from_page(&[0u8; HIRES_PAGE_SIZE]).expect("全零页应可构造");
    scratch.arm_page_change_log();
    let mut predicted: BTreeMap<u32, Vec<(usize, u8, u8)>> = BTreeMap::new();
    for &wf in strokes_by_frame.keys() {
        let rec = &frames[wf as usize];
        let mut row: Vec<(usize, u8, u8)> = Vec::new();
        for (i, pre) in rec.pre_shrapnel.iter().enumerate() {
            let old_view = Shrapnel {
                x_pixel_x8: pre.old_x_pixel_x8,
                x_column: pre.old_x_column,
                y: pre.old_y,
                status: pre.old_status,
                color: pre.old_color,
                ..Shrapnel::default()
            };
            let n0 = scratch.page_changes().len();
            shrapnel_draw_leg(&mut scratch, &old_view);
            for ch in &scratch.page_changes()[n0..] {
                if ch.addr == WATCH_W2 {
                    row.push((i, b'e', ch.before ^ ch.after));
                }
            }
            let n1 = scratch.page_changes().len();
            shrapnel_draw_leg(&mut scratch, pre);
            for ch in &scratch.page_changes()[n1..] {
                if ch.addr == WATCH_W2 {
                    row.push((i, b'd', ch.before ^ ch.after));
                }
            }
        }
        predicted.insert(wf, row);
    }
    let total_pred: usize = predicted.values().map(|v| v.len()).sum();
    assert_eq!(
        total_pred, N_SHRAPNEL,
        "★限笔帧重放预测必须 {N_SHRAPNEL} 笔（【P285g】⑥ 格级闭合同款）——实际 {total_pred}"
    );
    println!(
        "P286a ③b 草页腿重放（限笔帧）：{} 个笔帧×14 槽×2 腿——预测 {total_pred} 笔＝实际 {n_shrapnel}（XOR 指纹，状态无关）",
        strokes_by_frame.len()
    );

    // —— ④ add#124 个案：f4,833 炸弹·壳杀，【P285g】⑧ 的无写事件样本、窗 14 笔 ——
    let ai124 = alloc_sources
        .iter()
        .position(|(f, l, _)| *f == A124_FRAME && l == "炸弹·壳杀")
        .expect("★add#124 锚：f4,833 的炸弹·壳杀 add 必须在账上");
    let fp124 = &fp[A124_FRAME as usize];
    let fp124_slots: BTreeSet<usize> = fp124.iter().map(|e| e.slot).collect();
    println!(
        "P286a ④ add#124 锚：账上第 {ai124} 个 add＝f{A124_FRAME} 炸弹·壳杀；本帧写足迹 {} 条（槽 {:?}）",
        fp124.len(),
        fp124_slots
    );
    for &entry in fp124 {
        let prev_fp = latest_fp_frame(&fp_by_slot, entry.slot, A124_FRAME - 1);
        let prev_ev = latest_write_frame(&write_events, entry.slot, A124_FRAME - 1);
        println!(
            "  - slot {}：vel {}→{}／status {}→{}；前一足迹帧 {}（{}）；前一写事件 {}（{}）",
            entry.slot,
            entry.pre_vel,
            entry.post_vel,
            entry.pre_status,
            entry.post_status,
            prev_fp.map_or_else(|| "无".to_string(), |f| format!("f{f}")),
            owner_label(prev_fp.and_then(|f| write_to_add(&alloc_frames, f))),
            prev_ev.map_or_else(|| "无".to_string(), |f| format!("f{f}")),
            owner_label(prev_ev.and_then(|f| write_to_add(&alloc_frames, f))),
        );
    }
    let a124_strokes: Vec<(u32, u8, u8)> = shrap_writes
        .iter()
        .filter(|w| A124_STROKES.contains(&w.0))
        .copied()
        .collect();
    assert_eq!(
        a124_strokes.len(),
        14,
        "★add#124 窗内破片墨必须仍是 14 笔（【P285f】f4,834-4,840）——实际 {}",
        a124_strokes.len()
    );
    let mut stroke_slots: BTreeSet<usize> = BTreeSet::new();
    for &(wf, b, a) in &a124_strokes {
        let masked = b ^ a;
        for &(slot, _leg, m) in &predicted[&wf] {
            if m == masked {
                stroke_slots.insert(slot);
            }
        }
    }
    let pays = !stroke_slots.is_empty() && stroke_slots.iter().all(|s| fp124_slots.contains(s));
    let pays_word = if pays { "YES" } else { "NO" };
    let pays_verdict = if pays {
        "成立——这 14 笔正是 add#124 的破片付的；⑦ 盲区实锤（【P285g】⑧ 把它们误归给更早的激活）"
    } else {
        "不成立——窗划分误归，【P285f】／【P285g】读数要勘正"
    };
    println!(
        "P286a ④ add#124 判定：14 笔的重放槽 {stroke_slots:?} ⊆ f{A124_FRAME} 写足迹槽 {fp124_slots:?} ⇒ 付墨{pays_verdict}"
    );
    for f in 4_830u32..=4_845 {
        let rec = &frames[f as usize];
        let cells: Vec<String> = stroke_slots
            .iter()
            .map(|&slot| {
                let pre = rec.pre_shrapnel[slot];
                let post = rec.post_shrapnel[slot];
                format!(
                    "s{slot} pre(col {}/y {}/v {}/st {}) → post(col {}/y {}/v {}/st {})/old({},{})",
                    pre.x_column,
                    pre.y,
                    pre.x_velocity,
                    pre.status,
                    post.x_column,
                    post.y,
                    post.x_velocity,
                    post.status,
                    post.old_x_column,
                    post.old_y
                )
            })
            .collect();
        println!("  - 槽迹 f{f}：{}", cells.join("；"));
    }
    let mut steal: BTreeMap<usize, usize> = BTreeMap::new();
    for &(wf, b, a) in &a124_strokes {
        let masked = b ^ a;
        for &(slot, _leg, m) in &predicted[&wf] {
            if m == masked {
                if let Some(lwf) = latest_write_frame(&write_events, slot, wf) {
                    if let Some(ai) = write_to_add(&alloc_frames, lwf) {
                        *steal.entry(ai).or_insert(0) += 1;
                    }
                }
            }
        }
    }
    let steal_total: usize = steal.values().sum();
    for (ai, n) in steal.iter().take(8) {
        println!(
            "  - 候选口径偷账：{n} 笔归 add#{ai}（{}，f{}）",
            alloc_sources[*ai].1, alloc_sources[*ai].0
        );
    }
    println!(
        "P286a ④ 偷账普查：事件链把 add#124 的候选笔归给 {} 个更早的 add（计 {steal_total} 笔次；候选口径——多槽歧义笔每槽各计一次）",
        steal.len()
    );

    // —— ⑤ 全账归因：笔→（XOR 指纹）→槽→事件链 vs 写足迹链，逐笔对照 ——
    let mut adds_by_frame: BTreeMap<u32, usize> = BTreeMap::new();
    for (af, _, _) in &alloc_sources {
        *adds_by_frame.entry(*af).or_insert(0) += 1;
    }
    let mut part_event: Vec<usize> = vec![0; n_alloc];
    let mut part_fp: Vec<usize> = vec![0; n_alloc];
    let mut n_attr_e = 0usize;
    let mut n_attr_f = 0usize;
    let mut n_residual = 0usize;
    let mut n_slot_ambig = 0usize;
    let mut n_no_add_e = 0usize;
    let mut n_add_ambig_e = 0usize;
    let mut n_no_add_f = 0usize;
    /// 一条归因翻转：事件链与写足迹对这笔归到了不同的 add。
    #[derive(Clone, Copy)]
    struct Flip {
        frame: u32,
        before: u8,
        after: u8,
        by_event: Option<usize>,
        by_fp: Option<usize>,
    }
    let mut flips: Vec<Flip> = Vec::new();
    for &(wf, b, a) in &shrap_writes {
        let masked = b ^ a;
        let mut cands: Vec<(usize, u8)> = Vec::new();
        for &(slot, leg, m) in &predicted[&wf] {
            if m == masked {
                cands.push((slot, leg));
            }
        }
        cands.sort();
        cands.dedup();
        if cands.is_empty() {
            let adds_here = adds_by_frame.get(&wf).copied().unwrap_or(0);
            assert!(
                adds_here > 0,
                "★f{wf}：一笔 $3064 破片墨（mask {masked:#04x}）模型里没有任何写者能产出它，且本帧没有 add 事件——模型漏写者"
            );
            n_residual += 1;
            continue;
        }
        if cands.len() > 1 {
            n_slot_ambig += 1;
        }
        let mut set_e: BTreeSet<usize> = BTreeSet::new();
        let mut set_f: BTreeSet<usize> = BTreeSet::new();
        for &(slot, _leg) in &cands {
            if let Some(lwf) = latest_write_frame(&write_events, slot, wf) {
                if let Some(ai) = write_to_add(&alloc_frames, lwf) {
                    set_e.insert(ai);
                }
            }
            if let Some(lff) = latest_fp_frame(&fp_by_slot, slot, wf) {
                if let Some(ai) = write_to_add(&alloc_frames, lff) {
                    set_f.insert(ai);
                }
            }
        }
        if set_e.is_empty() {
            n_no_add_e += 1;
        } else if set_e.len() > 1 {
            n_add_ambig_e += 1;
        }
        if set_f.is_empty() {
            n_no_add_f += 1;
        }
        let ce = set_e.iter().min().copied();
        let cf = set_f.iter().min().copied();
        if let Some(c) = ce {
            part_event[c] += 1;
            n_attr_e += 1;
        }
        if let Some(c) = cf {
            part_fp[c] += 1;
            n_attr_f += 1;
        }
        if ce != cf {
            flips.push(Flip {
                frame: wf,
                before: b,
                after: a,
                by_event: ce,
                by_fp: cf,
            });
        }
    }
    assert_eq!(
        n_residual, 0,
        "★残差必须 0（【P285g】⑥ 格级闭合）——实际 {n_residual}"
    );
    assert_eq!(
        n_slot_ambig, P285G_SLOT_AMBIG,
        "★槽歧义笔必须仍是 {P285G_SLOT_AMBIG}（【P285g】⑧）——实际 {n_slot_ambig}"
    );
    assert_eq!(
        n_no_add_e, P285G_NO_ADD,
        "★无可归因 add 笔必须仍是 {P285G_NO_ADD}（【P285g】⑧）——实际 {n_no_add_e}"
    );
    assert_eq!(
        n_add_ambig_e, P285G_ADD_AMBIG,
        "★add 歧义笔必须仍是 {P285G_ADD_AMBIG}（【P285g】⑧）——实际 {n_add_ambig_e}"
    );
    assert_eq!(
        n_attr_e, P285G_ATTRIBUTED,
        "★事件链归因必须仍复现 {P285G_ATTRIBUTED}/84（【P285g】⑧）——实际 {n_attr_e}"
    );
    let mut fam_window: BTreeMap<&str, usize> = BTreeMap::new();
    let mut fam_e: BTreeMap<&str, usize> = BTreeMap::new();
    let mut fam_f: BTreeMap<&str, usize> = BTreeMap::new();
    for (ai, (_, label, _)) in alloc_sources.iter().enumerate() {
        *fam_window.entry(label.as_str()).or_insert(0) += per_source[ai].len();
        *fam_e.entry(label.as_str()).or_insert(0) += part_event[ai];
        *fam_f.entry(label.as_str()).or_insert(0) += part_fp[ai];
    }
    let fam_flier_e = fam_e.get("飞行器被击").copied().unwrap_or(0);
    assert_eq!(
        fam_flier_e, P285G_FLIER_PART,
        "★事件链飞行器粒子必须仍是 {P285G_FLIER_PART}（【P285g】⑧）——实际 {fam_flier_e}"
    );
    let fam_flier_f = fam_f.get("飞行器被击").copied().unwrap_or(0);
    let fam_labels: BTreeSet<&str> = fam_window
        .keys()
        .chain(fam_e.keys())
        .chain(fam_f.keys())
        .copied()
        .collect();
    for label in &fam_labels {
        println!(
            "  - 家族 {label}：窗 {} 笔／事件链 {} 笔／写足迹 {} 笔",
            fam_window.get(*label).copied().unwrap_or(0),
            fam_e.get(*label).copied().unwrap_or(0),
            fam_f.get(*label).copied().unwrap_or(0),
        );
    }
    for flip in flips.iter().take(24) {
        println!(
            "  - 翻转 f{}：{:#04x}->{:#04x}——事件链→{}／写足迹→{}",
            flip.frame,
            flip.before,
            flip.after,
            owner_label(flip.by_event),
            owner_label(flip.by_fp),
        );
    }
    println!(
        "P286a ⑤ 全账归因：事件链 {n_attr_e}/{n_shrapnel}（残差 {n_residual}／槽歧义 {n_slot_ambig}／add 歧义 {n_add_ambig_e}／无可归因 {n_no_add_e}）vs 写足迹 {n_attr_f}/{n_shrapnel}（无可归因 {n_no_add_f}）；飞行器：事件链 {fam_flier_e}／足迹 {fam_flier_f}；翻转 {}（清单 ≤24）",
        flips.len()
    );

    // —— ⑥ 无写事件 add 普查：有墨 vs 非墨；非墨再分静默写（足迹在）vs 丢片（足迹空）——
    let mut has_event: Vec<bool> = vec![false; n_alloc];
    for &(wf, _slot, _kind) in &write_events {
        if let Some(ai) = write_to_add(&alloc_frames, wf) {
            has_event[ai] = true;
        }
    }
    let mut ink_no_event: Vec<usize> = Vec::new();
    let mut nonink_no_event: Vec<usize> = Vec::new();
    for ai in 0..n_alloc {
        if has_event[ai] {
            continue;
        }
        if per_source[ai].is_empty() {
            nonink_no_event.push(ai);
        } else {
            ink_no_event.push(ai);
        }
    }
    assert_eq!(
        nonink_no_event.len(),
        P285G_NO_EVENT_NONINK,
        "★非墨无写事件 add 必须仍是 {P285G_NO_EVENT_NONINK}（【P285g】⑨）——实际 {}",
        nonink_no_event.len()
    );
    let mut lost = 0usize;
    let mut silent = 0usize;
    let mut type_mix: BTreeMap<u8, usize> = BTreeMap::new();
    let mut overwrite = 0usize;
    let mut lost_examples: Vec<usize> = Vec::new();
    let mut silent_examples: Vec<usize> = Vec::new();
    for &ai in &nonink_no_event {
        let af = alloc_sources[ai].0;
        if fp[af as usize].is_empty() {
            lost += 1;
            if lost_examples.len() < 6 {
                lost_examples.push(ai);
            }
        } else {
            silent += 1;
            if silent_examples.len() < 6 {
                silent_examples.push(ai);
            }
            for entry in &fp[af as usize] {
                *type_mix.entry(entry.post_status).or_insert(0) += 1;
                if entry.pre_status >= 3 {
                    overwrite += 1;
                }
            }
        }
    }
    for &ai in &ink_no_event {
        let (af, label, x) = &alloc_sources[ai];
        let fp_n = fp[*af as usize].len();
        let class = if fp_n > 0 {
            "静默写（足迹在、⑦ 事件不在）"
        } else {
            "同速重写（足迹盲区，成因未追）"
        };
        println!(
            "  - 有墨无写事件 add#{ai} f{af}（{label}、X={x}）：窗 {} 笔／写足迹 {fp_n} 条 ⇒ {class}",
            per_source[ai].len()
        );
    }
    println!(
        "P286a ⑥ 普查：无写事件 add {} 个＝有墨 {} ＋非墨 {}；非墨再分＝静默写 {silent}（足迹在）＋丢片 {lost}（预算用尽 type<3、槽没写）",
        ink_no_event.len() + nonink_no_event.len(),
        ink_no_event.len(),
        nonink_no_event.len()
    );
    println!(
        "  - 静默写类型构成（足迹 post.status 直方）：{type_mix:?}；其中覆盖写（pre.status≥3）{overwrite} 条；盲区边界照登：同速重写足迹不可见、会被归进丢片"
    );
    for &ai in lost_examples.iter().take(6) {
        let (af, label, _) = &alloc_sources[ai];
        println!("  - 丢片例 add#{ai} f{af}（{label}）");
    }
    for &ai in silent_examples.iter().take(6) {
        let (af, label, _) = &alloc_sources[ai];
        println!("  - 静默写例 add#{ai} f{af}（{label}）");
    }

    // —— ⑦ 判定 ——
    let flip_n = flips.len();
    let ink_ne = ink_no_event.len();
    let nonink_ne = nonink_no_event.len();
    let no_event_total = ink_ne + nonink_ne;
    println!(
        "★P286a 判定：事件链 {n_attr_e}/{n_shrapnel}（飞行器 {fam_flier_e}）vs 写足迹 {n_attr_f}/{n_shrapnel}（飞行器 {fam_flier_f}）；翻转 {flip_n}／{n_shrapnel}；add#124 付墨 {pays_word}；无写事件 add {no_event_total}＝有墨 {ink_ne}＋非墨 {nonink_ne}（非墨＝静默 {silent}＋丢片 {lost}）——⑦ 盲区＝type 1/2 落空槽与镜像压掉的覆盖写，写指纹把墨账还给真写者"
    );
}

/// 【P286b】排队①新兑现——13 条「仅事件无足迹」的全字段指纹归类＋X 步长契约强测试：
/// ⑦ 看见而 x_velocity 没变的墨到底是谁写的？X 到底指什么？
///
/// 上一批排队的两条尾巴：
/// ① 【P286a】③ 交叉：⑦ 事件 1214 × x_velocity 足迹 2874、两者 1201、仅事件 13——留作
///    「同速重写或运动误读、未追」。本批用全 12 字段指纹＋同帧 add 普查逐条定案：'a'
///    (pre<3→post≥3)——status ≥3 只有 add 写得出来（运动段对 status 只清 0：三条退役路径
///    都是 `status = 0`；镜像段只写 old_*；碰撞段不写破片记录——【P286a】指纹前提已在
///    x_velocity 侧证明），'a' 事件必有同帧 add；x_velocity 没变＝那次 add 写了同速
///    （单 add 巧合或多 add 抵消，快照不可分——照实登记）。'c'(!mirror_synced ∧
///    !mirror_frozen ∧ new_moved)——add 没动槽的话，镜像同步会把 old_* 推回 pre 位置、
///    压掉 'c'，所以 'c' 事件必有同帧 add 动过槽；足迹缺＝同速重写。'b' 同理（本世界
///    0 条）。唯一的逃生口是「运动误读」（⑦ 启发式假阳性）：仅事件而无同帧 add——出现
///    一条即机械前提塌方，本批当场红。
/// ② 【P285g】⑩ 弱测试（X÷步长→槽、pre 活）留两条尾巴：B 族 2/9（7 笔解码槽不活）、
///    枪炸 X=168 不整除步长。本批先读 ROM 静态定案两条：
///    $5628 是 TestShrpHitPara 的飞行器腿——$560F STA $4349,X(flier_status) 清 0、
///    $5615-$5624 推 $4346/$4347/$4348/$434D（飞行器 old_y/old_x_hi/old_x_lo/x_vel）、
///    X=$88 在飞行器腿按 +10 步进（$55FD-$5602，CPX #$28 止）——台账「破片打伞兵B」是
///    误名（B 腿＝飞行器腿），弱测试按伞兵步长 5 解 B，7 笔「不活」是解码错误不是语义；
///    枪炸 X=168=$A8=draw_gun_base 循环出口残值——$6C31 LDX #$AE，台座 6 行每行 DEX，
///    CPX #$A9/BCS 不成立退出，X 停在 $A8=168（只在 init 后首炸走这条路，$6C5B 旗为 0
///    才画台座——本世界枪炸恰 1 笔，互证）。
///    强测试：每个非炸弹家族按正确步长解码槽，测解码实体「pre 活 → post 本帧死/掉伞」
///    （【P285g】⑩ 只测了 pre 活）：伞兵被击 $6096 无条件写 post∈{0 体行击杀, $FF 伞行
///    掉伞}；飞行器被击 $68E6 无条件清 0；A 族伞行 $FF/体行清 0（$550C/$551B）；B 族
///    $560F 无条件清 0；伞兵爆炸 落地→0（$4B12 清记录）/ check_fall_hit→$FF（$4D1D 标记，
///    单例全字段 dump）。
///
/// ★本批读什么：①②pin 复测（【P285f】/【P285g】/【P286a】同款常量与校验和）；③ ⑦ 事件×
/// 足迹复算（pin【P286a】③ 数字）＋13 条仅事件逐条归类；④ X 步长契约：弱测试复钉＋B 族
/// 步长勘正＋枪炸残值＋强测试死亡普查；⑤ 判定。
///
/// ★口径边界：同速重写＝净速度未变（单 add 巧合或多 add 抵消，不可分照实登记）；同帧实体
/// 回收是第三状态、按回收签名登记（见 ⑤b：飞行器被击的 5 笔同帧回收——受害者被命中清掉、
/// 镜像同步 old_status←0、create 同帧生成新记录；签名 old_status==0∧status≠0 由写者论证
/// 封死：create 是唯一非零 status 写者且不写 old_*、镜像是唯一 old_status←status 写者）——
/// post 住户不是受害者，但受害者的死由命中本身（$68E6）＋签名见证；零生产码改动。
#[test]
#[ignore = "P286b probe：13 条仅事件无足迹归类＋X 步长契约强测试（defused 整命骑，约 90 s）"]
fn p286b_the_thirteen_event_only_writes_and_the_x_offset_contract() {
    const CAP: u32 = 20_000;
    const WATCH_W2: u16 = 12_388;
    const W2_DEATH: u32 = 10_231;
    const W2_GREEN_FRAME: u32 = 4_964;
    const W2_SECOND_MERGE: u32 = 10_022;
    const W2_ERASE_FRAMES: [u32; 2] = [4_965, 10_023];
    const W2_WATCH_TOTAL: usize = 116;
    const SLOT_BOMB_ERASE: usize = 1;
    const SLOT_BOMB_DRAW: usize = 2;
    const SLOT_SHRAPNEL: usize = 3;
    const SLOT_SHELL_PIXEL: usize = 11;
    const N_BOMB_DRAW: usize = 2;
    const N_SHELL_PIXEL: usize = 28;
    const N_BOMB_ERASE: usize = 2;
    const N_SHRAPNEL: usize = 84;
    const P_SHELL_KILL: u16 = 0x6010;
    const P_SHELL_FX: u16 = 0x6013;
    const P_FX_ENTRY: u16 = 0x6B1D;
    const P_DETONATE_KILL: u16 = 0x6A6F;
    const P_BOMB_SHRAPNEL: u16 = 0x6B2F;
    const P_SHRAPNEL_ALLOC: u16 = 0x510E;
    const P_CALL_EXPLODE_PARA: u16 = 0x4D46;
    const P_CALL_SHRP_HIT_PARA_A: u16 = 0x553B;
    const P_CALL_SHRP_HIT_PARA_B: u16 = 0x5628;
    const P_CALL_PARA_SHOT: u16 = 0x6089;
    const P_CALL_FLIER_HIT: u16 = 0x690F;
    const P_CALL_EXPLODE_GUN: u16 = 0x6C2D;
    const WATCH_SET: [u16; 12] = [
        P_SHELL_KILL,
        P_SHELL_FX,
        P_FX_ENTRY,
        P_DETONATE_KILL,
        P_BOMB_SHRAPNEL,
        P_SHRAPNEL_ALLOC,
        P_CALL_EXPLODE_PARA,
        P_CALL_SHRP_HIT_PARA_A,
        P_CALL_SHRP_HIT_PARA_B,
        P_CALL_PARA_SHOT,
        P_CALL_FLIER_HIT,
        P_CALL_EXPLODE_GUN,
    ];
    /// 【P285f】原始读数的两枚 FNV-1a 64 校验和（seq＝add 账字节串、dump＝84 笔全清单串）。
    const P285F_SEQ_FNV: u64 = 0xa268c41a855406aa;
    const P285F_DUMP_FNV: u64 = 0x41bfd8e768021ea4;
    /// 【P286a】③ 交叉 pin：事件/足迹/两者/仅事件/仅足迹＋a/b/c 构成——本批复算必须逐数复现。
    const P286A_EVENT_TOTAL: usize = 1_214;
    const P286A_ACTIVATE: usize = 1_149;
    const P286A_PASS_AFTER: usize = 0;
    const P286A_PASS_BEFORE: usize = 65;
    const P286A_FP_TOTAL: usize = 2_874;
    const P286A_BOTH: usize = 1_201;
    const P286A_EV_ONLY: usize = 13;
    const P286A_FP_ONLY: usize = 1_673;
    /// 枪炸 X＝draw_gun_base 循环出口残值 $A8=168（$6C31 LDX #$AE 起、DEX 至 CPX #$A9 不成立）。
    const GUN_RESIDUE_X: u8 = 168;

    /// FNV-1a 64——跨批校验和的尺（与算【P285f】原始读数的那把同尺）。
    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    /// 前一停点名成来源名（【P285f】`caller_name` 同映射）。
    fn caller_name(pc: u16) -> &'static str {
        match pc {
            p if p == P_BOMB_SHRAPNEL => "炸弹",
            p if p == P_CALL_EXPLODE_PARA => "伞兵爆炸",
            p if p == P_CALL_SHRP_HIT_PARA_A => "破片打伞兵A",
            p if p == P_CALL_SHRP_HIT_PARA_B => "破片打伞兵B",
            p if p == P_CALL_PARA_SHOT => "伞兵被击",
            p if p == P_CALL_FLIER_HIT => "飞行器被击",
            p if p == P_CALL_EXPLODE_GUN => "枪炸",
            _ => "其他",
        }
    }

    /// 一条破片记录 12 字段的前后对照（仅事件样本的现场 dump 用）。
    fn field_diff(pre: &Shrapnel, post: &Shrapnel) -> String {
        let mut parts: Vec<&'static str> = Vec::new();
        if pre.status != post.status {
            parts.push("status");
        }
        if pre.old_status != post.old_status {
            parts.push("old_status");
        }
        if pre.x_pixel_x8 != post.x_pixel_x8 {
            parts.push("x_pixel_x8");
        }
        if pre.old_x_pixel_x8 != post.old_x_pixel_x8 {
            parts.push("old_x_pixel_x8");
        }
        if pre.x_column != post.x_column {
            parts.push("x_column");
        }
        if pre.old_x_column != post.old_x_column {
            parts.push("old_x_column");
        }
        if pre.x_velocity != post.x_velocity {
            parts.push("x_velocity");
        }
        if pre.y != post.y {
            parts.push("y");
        }
        if pre.old_y != post.old_y {
            parts.push("old_y");
        }
        if pre.y_velocity != post.y_velocity {
            parts.push("y_velocity");
        }
        if pre.color != post.color {
            parts.push("color");
        }
        if pre.old_color != post.old_color {
            parts.push("old_color");
        }
        if parts.is_empty() {
            "（全字段同）".to_string()
        } else {
            parts.join("、")
        }
    }

    /// 每帧 pre/post 的破片／伞兵／飞行器记录——写事件、足迹与强测试的原料。
    struct FrameRec {
        pre_shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
        post_shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
        pre_paras: [Para; PARA_SLOTS],
        post_paras: [Para; PARA_SLOTS],
        pre_fliers: [Flier; FLIER_SLOTS],
        post_fliers: [Flier; FLIER_SLOTS],
    }

    // —— 骑乘：seed 0x0015、同律、defused、十二 pc 观察集（【P285f】②／【P286a】同款）——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0015);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    state.watch_pcs = WATCH_SET.to_vec();
    m.defuse_routines(true);
    game.arm_page_change_log();
    let mut watch_writes: Vec<(u32, u8, u8, usize)> = Vec::new();
    let mut frames: Vec<FrameRec> = Vec::new();
    let mut frame = 0u32;
    let death = loop {
        let (pre_shrapnel, pre_paras, pre_fliers) = {
            let snap = game.snapshot();
            (snap.shrapnel, snap.paras, snap.fliers)
        };
        let out = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        );
        for change in game.page().page_changes() {
            if change.addr == WATCH_W2 {
                watch_writes.push((frame, change.before, change.after, p252_slot(change.writer)));
            }
        }
        let (post_shrapnel, post_paras, post_fliers) = {
            let snap = game.snapshot();
            (snap.shrapnel, snap.paras, snap.fliers)
        };
        frames.push(FrameRec {
            pre_shrapnel,
            post_shrapnel,
            pre_paras,
            post_paras,
            pre_fliers,
            post_fliers,
        });
        match out {
            Some(pc) => {
                assert_eq!(
                    pc, KEYLOOP,
                    "★defused 骑：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                );
                break frame;
            }
            None => {
                frame += 1;
                assert!(frame < CAP, "★defused 骑：这条命在 {CAP} 帧内没死");
            }
        }
    };

    // —— ① pin 复测：死帧／写流／四槽账／BombDraw／BombErase（【P285g】①／【P286a】①同款）——
    assert_eq!(
        death, W2_DEATH,
        "★defused 骑死在 f{death} 不是 {W2_DEATH}——漏斗漂了，本批读数失去参照"
    );
    assert_eq!(
        frames.len(),
        (death + 1) as usize,
        "★帧账必须是 death+1（0..={death} 帧）——实际 {}",
        frames.len()
    );
    assert_eq!(
        watch_writes.len(),
        W2_WATCH_TOTAL,
        "★W2 对照骑 $3064 写流必须仍是 {W2_WATCH_TOTAL} 笔——漏斗漂了"
    );
    let n_bomb_draw = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .count();
    let n_shell_pixel = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHELL_PIXEL)
        .count();
    let n_bomb_erase = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_ERASE)
        .count();
    let shrap_writes: Vec<(u32, u8, u8)> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHRAPNEL)
        .map(|w| (w.0, w.1, w.2))
        .collect();
    let n_shrapnel = shrap_writes.len();
    assert_eq!(
        n_bomb_draw, N_BOMB_DRAW,
        "★BombDraw 必须仍是 {N_BOMB_DRAW} 笔"
    );
    assert_eq!(
        n_shell_pixel, N_SHELL_PIXEL,
        "★ShellPixel 必须仍是 {N_SHELL_PIXEL} 笔"
    );
    assert_eq!(
        n_bomb_erase, N_BOMB_ERASE,
        "★BombErase 必须仍是 {N_BOMB_ERASE} 笔"
    );
    assert_eq!(
        n_shrapnel, N_SHRAPNEL,
        "★Shrapnel 必须仍是 {N_SHRAPNEL} 笔——本批对账对象漂了"
    );
    assert_eq!(
        n_bomb_draw + n_shell_pixel + n_bomb_erase + n_shrapnel,
        watch_writes.len(),
        "★四槽账加不满总笔数——$3064 上出现第五个写者是发现"
    );
    let bomb_draw_frames: Vec<u32> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .map(|w| w.0)
        .collect();
    let bomb_draw_afters: Vec<u8> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .map(|w| w.2)
        .collect();
    assert_eq!(
        bomb_draw_frames,
        vec![W2_GREEN_FRAME, W2_SECOND_MERGE],
        "★BombDraw 帧必须仍是 [f{W2_GREEN_FRAME}, f{W2_SECOND_MERGE}]（【P283g】）"
    );
    assert_eq!(
        bomb_draw_afters,
        vec![0xE0, 0xC0],
        "★合并 after 必须仍是 $E0/$C0"
    );
    let erase_frames: Vec<u32> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_ERASE)
        .map(|w| w.0)
        .collect();
    assert_eq!(
        erase_frames, W2_ERASE_FRAMES,
        "★BombErase 帧必须仍是 {W2_ERASE_FRAMES:?}"
    );
    println!(
        "P286b ① pin 复测：死 {death}／写流 {W2_WATCH_TOTAL} 笔＝BombDraw {n_bomb_draw}＋ShellPixel {n_shell_pixel}＋BombErase {n_bomb_erase}＋Shrapnel {n_shrapnel}——与【P285f】／【P286a】同一世界"
    );

    // —— ② add 全账复测：$6B2F 炸弹停＋$510E 全名册、八家族计数 pin（【P285f】②同款）——
    let hits = &state.watch_hits;
    let mut bomb_sources: Vec<(u32, u8, &'static str)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_BOMB_SHRAPNEL {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let kind: &'static str = if caller_pc == P_FX_ENTRY {
            "壳杀"
        } else if caller_pc == P_DETONATE_KILL {
            "引爆"
        } else {
            "其他"
        };
        bomb_sources.push((hit.0, hit.2, kind));
    }
    let bomb_other = bomb_sources.iter().filter(|s| s.2 == "其他").count();
    assert_eq!(
        bomb_other, 0,
        "★每笔 $6B2F 都必须有观察集内的 caller（前一停 $6B1D 或 $6A6F）"
    );
    assert_eq!(
        bomb_sources.len(),
        7,
        "★炸弹 add 事件应恰 7 笔（壳杀 6＋引爆 1）——【P285e】／【P285f】读数漂了"
    );
    let mut alloc_sources: Vec<(u32, String, u8)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_SHRAPNEL_ALLOC {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let name = caller_name(caller_pc);
        if name == "炸弹" {
            let kind = bomb_sources
                .iter()
                .find(|s| s.0 == hit.0)
                .map(|s| s.2)
                .unwrap_or("其他");
            alloc_sources.push((hit.0, format!("炸弹·{kind}"), hit.2));
        } else {
            alloc_sources.push((hit.0, name.to_string(), hit.2));
        }
    }
    let n_alloc = alloc_sources.len();
    let alloc_other = alloc_sources.iter().filter(|s| s.1 == "其他").count();
    assert_eq!(
        alloc_other, 0,
        "★每笔 $510E 都必须有 ROM 名册内的 caller——「其他」＝名册不完备"
    );
    assert_eq!(
        n_alloc, 330,
        "★add 全账必须仍是 330 笔（【P285f】）——实际 {n_alloc}"
    );
    let mut family_counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, label, _) in &alloc_sources {
        *family_counts.entry(label.as_str()).or_insert(0) += 1;
    }
    let expected_family: BTreeMap<&str, usize> = BTreeMap::from([
        ("伞兵爆炸", 1),
        ("伞兵被击", 150),
        ("枪炸", 1),
        ("炸弹·壳杀", 6),
        ("炸弹·引爆", 1),
        ("破片打伞兵A", 11),
        ("破片打伞兵B", 9),
        ("飞行器被击", 151),
    ]);
    assert_eq!(
        family_counts, expected_family,
        "★家族计数漂了——【P285f】读数失去参照（实际 {family_counts:?}）"
    );

    // —— 窗划分（【P285f】③d 同口径：笔→最近的前置 add）＋两枚 FNV 校验和（跨批确定性证人）——
    let mut per_source: Vec<Vec<u32>> = vec![Vec::new(); n_alloc];
    let mut orphan_frames: Vec<u32> = Vec::new();
    for w in &shrap_writes {
        let mut owner: Option<usize> = None;
        for (si, src) in alloc_sources.iter().enumerate() {
            if src.0 <= w.0 {
                owner = Some(si);
            } else {
                break;
            }
        }
        match owner {
            Some(si) => per_source[si].push(w.0),
            None => orphan_frames.push(w.0),
        }
    }
    assert_eq!(
        orphan_frames.len(),
        0,
        "★每笔破片墨都必须落在某个 add 事件的窗内——孤笔 {orphan_frames:?}"
    );
    let bomb_strokes: usize = alloc_sources
        .iter()
        .enumerate()
        .filter(|(_, s)| s.1.starts_with("炸弹"))
        .map(|(ai, _)| per_source[ai].len())
        .sum();
    let nonbomb_strokes = n_shrapnel - bomb_strokes;
    let paid_sources = per_source.iter().filter(|v| !v.is_empty()).count();
    let mut seq: Vec<u8> = Vec::new();
    for ((src_frame, label, _), strokes) in alloc_sources.iter().zip(per_source.iter()) {
        seq.extend_from_slice(&src_frame.to_le_bytes());
        seq.extend_from_slice(label.as_bytes());
        seq.extend_from_slice(&(strokes.len() as u16).to_le_bytes());
    }
    let seq_fnv = fnv1a64(&seq);
    assert_eq!(
        seq_fnv, P285F_SEQ_FNV,
        "★add 账校验和与【P285f】原始读数不同（0x{seq_fnv:016x}）——本批不是同一个世界"
    );
    let dump: Vec<String> = shrap_writes
        .iter()
        .map(|(f, b, a)| format!("f{f}:{b:#04x}->{a:#04x}"))
        .collect();
    let dump_fnv = fnv1a64(dump.join(" ").as_bytes());
    assert_eq!(
        dump_fnv, P285F_DUMP_FNV,
        "★84 笔全清单校验和与【P285f】原始读数不同（0x{dump_fnv:016x}）"
    );
    println!(
        "P286b ② add 全账＋窗划分：{n_alloc} 笔＝炸弹 7（壳杀 6＋引爆 1）＋非炸弹 323；炸弹侧 {bomb_strokes}／非炸弹侧 {nonbomb_strokes}；{paid_sources} 个 add 留过墨；校验和 seq 0x{seq_fnv:016x}／dump 0x{dump_fnv:016x} 与【P285f】等——跨批确定性成立"
    );

    // —— ③ 写事件：激活(a)／过后覆盖(b)／过前覆盖(c)（pre/post 差分启发式，与【P285g】⑦／【P286a】③逐字同款）——
    let mut write_events: Vec<(u32, usize, u8)> = Vec::new();
    for (f, rec) in frames.iter().enumerate() {
        for i in 0..SHRAPNEL_SLOTS {
            let pre = &rec.pre_shrapnel[i];
            let post = &rec.post_shrapnel[i];
            if pre.status < 3 && post.status >= 3 {
                write_events.push((f as u32, i, b'a'));
            } else if pre.status >= 3 && post.status >= 3 {
                let mirror_synced = (post.old_x_column, post.old_y) == (pre.x_column, pre.y);
                let mirror_frozen =
                    (post.old_x_column, post.old_y) == (pre.old_x_column, pre.old_y);
                let new_moved = (post.x_column, post.y) != (pre.x_column, pre.y);
                if !mirror_synced && mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'b'));
                } else if !mirror_synced && !mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'c'));
                }
            }
        }
    }
    let n_activate = write_events.iter().filter(|e| e.2 == b'a').count();
    let n_pass_after = write_events.iter().filter(|e| e.2 == b'b').count();
    let n_pass_before = write_events.iter().filter(|e| e.2 == b'c').count();

    // —— 写足迹：槽上 x_velocity 在 pre/post 之间一变 ⟺ 有 add 写过这个槽
    // （运动段只读速度、碰撞段不写破片记录、退役只清 status——【P286a】物理指纹的全部前提）——
    // 本批只关心足迹的（帧, 槽）对，速度/状态细节不进足迹表。
    let mut fp: Vec<Vec<usize>> = vec![Vec::new(); frames.len()];
    for (f, rec) in frames.iter().enumerate() {
        for (i, (pre, post)) in rec
            .pre_shrapnel
            .iter()
            .zip(rec.post_shrapnel.iter())
            .enumerate()
        {
            if pre.x_velocity != post.x_velocity {
                fp[f].push(i);
            }
        }
    }
    let n_fp: usize = fp.iter().map(|row| row.len()).sum();
    let ev_set: BTreeSet<(u32, usize)> = write_events.iter().map(|&(f, s, _)| (f, s)).collect();
    let fp_set: BTreeSet<(u32, usize)> = fp
        .iter()
        .enumerate()
        .flat_map(|(f, row)| row.iter().map(move |&slot| (f as u32, slot)))
        .collect();
    let ev_with_fp = ev_set.iter().filter(|k| fp_set.contains(k)).count();
    let ev_without_fp = ev_set.len() - ev_with_fp;
    let fp_without_ev = fp_set.len() - ev_with_fp;
    assert_eq!(
        write_events.len(),
        P286A_EVENT_TOTAL,
        "★⑦ 事件总数必须复现【P286a】③ 的 {P286A_EVENT_TOTAL}——实际 {}",
        write_events.len()
    );
    assert_eq!(
        (n_activate, n_pass_after, n_pass_before),
        (P286A_ACTIVATE, P286A_PASS_AFTER, P286A_PASS_BEFORE),
        "★a/b/c 构成必须复现【P286a】③（{P286A_ACTIVATE}/{P286A_PASS_AFTER}/{P286A_PASS_BEFORE}）——实际 {n_activate}/{n_pass_after}/{n_pass_before}"
    );
    assert_eq!(
        n_fp, P286A_FP_TOTAL,
        "★写足迹必须复现【P286a】③ 的 {P286A_FP_TOTAL}——实际 {n_fp}"
    );
    assert_eq!(
        ev_with_fp, P286A_BOTH,
        "★「两者」必须复现【P286a】③ 的 {P286A_BOTH}——实际 {ev_with_fp}"
    );
    assert_eq!(
        ev_without_fp, P286A_EV_ONLY,
        "★「仅事件」必须复现【P286a】③ 的 {P286A_EV_ONLY}——实际 {ev_without_fp}"
    );
    assert_eq!(
        fp_without_ev, P286A_FP_ONLY,
        "★「仅足迹」必须复现【P286a】③ 的 {P286A_FP_ONLY}——实际 {fp_without_ev}"
    );
    println!(
        "P286b ③ 写足迹×写事件复算：⑦ 事件 {}（a {n_activate}／b {n_pass_after}／c {n_pass_before}）× x_velocity 足迹 {n_fp} 条；交叉：两者 {ev_with_fp}、仅事件 {ev_without_fp}、仅足迹 {fp_without_ev}——与【P286a】③ 逐数同，本批接着追那 {ev_without_fp} 条仅事件",
        write_events.len(),
    );

    // —— ④ 仅事件无足迹逐条归类：全 12 字段指纹＋同帧 add 普查——
    // 机械前提（本批的尺）：'a' 要 status 抬到 ≥3、'b'/'c' 要 !mirror_synced——三类都只有
    // add 做得到（运动段 status 只清 0、镜像段只写 old_*、碰撞段不写破片记录）。所以
    // 「仅事件」必有同帧 add；x_velocity 没变＝那次 add 写了同速。无同帧 add 的仅事件＝
    // 运动误读＝机械前提塌方，当场红。
    let ev_only: Vec<(u32, usize)> = ev_set
        .iter()
        .filter(|k| !fp_set.contains(k))
        .copied()
        .collect();
    assert_eq!(
        ev_only.len(),
        P286A_EV_ONLY,
        "★仅事件样本必须 {P286A_EV_ONLY} 条——实际 {}",
        ev_only.len()
    );
    let mut n_rewrite = 0usize;
    let mut n_misread = 0usize;
    let mut kind_hist: BTreeMap<char, usize> = BTreeMap::new();
    for &(f, slot) in &ev_only {
        let mut kinds: Vec<u8> = write_events
            .iter()
            .filter(|e| e.0 == f && e.1 == slot)
            .map(|e| e.2)
            .collect();
        kinds.sort();
        kinds.dedup();
        let kinds_word = String::from_utf8(kinds.clone()).unwrap_or_else(|_| "?".to_string());
        for &k in &kinds {
            *kind_hist.entry(k as char).or_insert(0) += 1;
        }
        let adds_here: Vec<String> = alloc_sources
            .iter()
            .filter(|a| a.0 == f)
            .map(|a| format!("{}(X={})", a.1, a.2))
            .collect();
        let pre = frames[f as usize].pre_shrapnel[slot];
        let post = frames[f as usize].post_shrapnel[slot];
        let kind_word = if kinds.contains(&b'a') {
            "'a'——status ≥3 只有 add 写得出来 ⇒ 同速重写（机械）"
        } else if kinds.contains(&b'c') {
            "'c'——!mirror_synced 需 add 帧内动过槽 ⇒ 同速重写（机械）"
        } else {
            "'b'——镜像冻结型，【P286a】读数为 0，出现即单列"
        };
        if adds_here.is_empty() {
            n_misread += 1;
            println!(
                "  - ★仅事件无同帧 add：f{f} 槽 {slot} kind {kinds_word} vel {}：变字段［{}］——机械前提塌方候选",
                pre.x_velocity,
                field_diff(&pre, &post),
            );
        } else {
            n_rewrite += 1;
            println!(
                "  - 仅事件 f{f} 槽 {slot} kind {kinds_word}：vel {} 未变；变字段［{}］；同帧 add {} 笔（{}）⇒ {kind_word}",
                pre.x_velocity,
                field_diff(&pre, &post),
                adds_here.len(),
                adds_here.join("、"),
            );
        }
    }
    assert_eq!(
        n_misread, 0,
        "★运动误读必须 0 条——仅事件而无同帧 add 出现 {n_misread} 条：⑦ 的机械前提（三类 kind 都只有 add 做得到）塌方，这是发现不是噪声"
    );
    println!(
        "P286b ④ 仅事件归类：{n_rewrite} 条同速重写＋{n_misread} 条运动误读（kind 构成 {kind_hist:?}）——⑦ 的盲区是「写了但速度没变」，不是「没写却响了」"
    );

    // —— ⑤a 弱测试复钉（【P285g】⑩ 同款解码：B 族仍按伞兵步长 5——解码错误本身是读数）——
    let mut weak_alive: BTreeMap<&str, usize> = BTreeMap::new();
    let mut weak_total: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_SHRAPNEL_ALLOC || i == 0 {
            continue;
        }
        let caller = hits[i - 1].1;
        if caller == P_BOMB_SHRAPNEL {
            continue;
        }
        let name = caller_name(caller);
        let x = hit.2;
        let live = if caller == P_CALL_FLIER_HIT {
            x % 10 == 0
                && ((x / 10) as usize) < FLIER_SLOTS
                && frames[hit.0 as usize].pre_fliers[(x / 10) as usize].status != 0
        } else if caller == P_CALL_EXPLODE_GUN {
            false
        } else {
            x % 5 == 0
                && ((x / 5) as usize) < PARA_SLOTS
                && frames[hit.0 as usize].pre_paras[(x / 5) as usize].status != 0
        };
        *weak_total.entry(name).or_insert(0) += 1;
        if live {
            *weak_alive.entry(name).or_insert(0) += 1;
        }
    }
    let weak_expected: [(&str, usize, usize); 6] = [
        ("伞兵被击", 150, 150),
        ("飞行器被击", 151, 151),
        ("破片打伞兵A", 11, 11),
        ("破片打伞兵B", 2, 9),
        ("伞兵爆炸", 1, 1),
        ("枪炸", 0, 1),
    ];
    for (name, alive, total) in weak_expected {
        assert_eq!(
            (
                weak_alive.get(name).copied().unwrap_or(0),
                weak_total.get(name).copied().unwrap_or(0)
            ),
            (alive, total),
            "★弱测试复钉漂了：{name} 必须 {alive}/{total}（【P285g】⑩）——实际 {:?}",
            (
                weak_alive.get(name).copied().unwrap_or(0),
                weak_total.get(name).copied().unwrap_or(0)
            )
        );
    }
    println!(
        "P286b ⑤a 弱测试复钉：被击 150/150／飞行器 151/151／A 11/11／爆炸 1/1／B 2/9／枪炸 0/1——与【P285g】⑩ 逐字同（B 族仍按伞兵步长 5 解，解码错误照钉）"
    );

    // —— ⑤b X 步长契约强测试：实体家族按正确步长解码（B 族勘正为飞行器腿、步长 10），
    // 测解码实体「pre 活 → post 本帧死/掉伞」。契约＝实体表字节偏移：X%步长==0 ∧ 槽在表内——
    // ROM 静态直证（伞兵表 $436D+5i／飞行器表 $4345+10i，各 caller 的 X 都是 $88/$78/$7F 偏移）。
    /// 死亡普查计数（按家族）。
    #[derive(Clone, Copy, Default)]
    struct DeathCensus {
        total: usize,
        killed: usize,
        chute_off: usize,
        chute_gone: usize,
        respawned: usize,
        exception: usize,
    }
    /// 一条同帧回收：受害者被命中清掉后，槽在帧内被 create 的新记录复用。
    #[derive(Clone, Copy)]
    struct RespawnRec {
        family: &'static str,
        frame: u32,
        x: u8,
        slot: usize,
        pre_status: u8,
        post: Flier,
    }
    /// 一条例外：解码实体 post 不在死亡/掉伞集合里（同帧回收候选）。
    #[derive(Clone, Copy)]
    struct ExcRec {
        family: &'static str,
        frame: u32,
        x: u8,
        slot: usize,
        pre_status: u8,
        post_status: u8,
        pre_old_status: u8,
        post_old_status: u8,
    }
    let mut censuses: BTreeMap<&'static str, DeathCensus> = BTreeMap::new();
    let mut exceptions: Vec<ExcRec> = Vec::new();
    let mut respawns: Vec<RespawnRec> = Vec::new();
    let mut b_x_hist: BTreeMap<u8, usize> = BTreeMap::new();
    let mut b_total = 0usize;
    let mut b_stride10_alive = 0usize;
    let mut n_entity = 0usize;
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_SHRAPNEL_ALLOC || i == 0 {
            continue;
        }
        let caller = hits[i - 1].1;
        let x = hit.2;
        let f = hit.0;
        if caller == P_BOMB_SHRAPNEL {
            continue;
        }
        if caller == P_CALL_EXPLODE_GUN {
            assert_eq!(
                x, GUN_RESIDUE_X,
                "★枪炸 X 必须＝draw_gun_base 循环出口残值 $A8=168（$6C31 LDX #$AE 起、台座 6 行 DEX 至 CPX #$A9 不成立）——实际 {x}"
            );
            continue;
        }
        let name: &'static str = caller_name(caller);
        let (stride, is_flier): (usize, bool) =
            if caller == P_CALL_FLIER_HIT || caller == P_CALL_SHRP_HIT_PARA_B {
                (10, true)
            } else {
                (5, false)
            };
        assert_eq!(
            x as usize % stride,
            0,
            "★{name} X={x} 必须按步长 {stride} 整除（实体表偏移契约）"
        );
        let slot = (x as usize) / stride;
        if is_flier {
            assert!(
                slot < FLIER_SLOTS,
                "★{name} X={x} 解码槽 {slot} 越出飞行器表（{FLIER_SLOTS} 槽）"
            );
        } else {
            assert!(
                slot < PARA_SLOTS,
                "★{name} X={x} 解码槽 {slot} 越出伞兵表（{PARA_SLOTS} 槽）"
            );
        }
        n_entity += 1;
        if caller == P_CALL_SHRP_HIT_PARA_B {
            *b_x_hist.entry(x).or_insert(0) += 1;
            b_total += 1;
            let pre_flier = frames[f as usize].pre_fliers[slot];
            if pre_flier.status != 0 {
                b_stride10_alive += 1;
            }
        }
        let (pre_status, post_status, pre_old, post_old) = if is_flier {
            let pre = frames[f as usize].pre_fliers[slot];
            let post = frames[f as usize].post_fliers[slot];
            (pre.status, post.status, pre.old_status, post.old_status)
        } else {
            let pre = frames[f as usize].pre_paras[slot];
            let post = frames[f as usize].post_paras[slot];
            (pre.status, post.status, pre.old_status, post.old_status)
        };
        let cen = censuses.entry(name).or_default();
        cen.total += 1;
        let ok = if is_flier {
            if post_status == 0 {
                cen.killed += 1;
                true
            } else if post_old == 0 && post_status != 0 {
                // 同帧回收：镜像同步过 old_status←0（命中先于镜像）、create 同帧写了
                // 非零 status（唯一非零写者、不写 old_*）——post 住户是新记录，受害者的
                // 死由命中（$68E6/$560F）＋签名见证。
                cen.respawned += 1;
                respawns.push(RespawnRec {
                    family: name,
                    frame: f,
                    x,
                    slot,
                    pre_status,
                    post: frames[f as usize].post_fliers[slot],
                });
                true
            } else {
                false
            }
        } else if post_status == 0 {
            cen.killed += 1;
            true
        } else if post_status == 0xff && pre_status != 0xff {
            cen.chute_off += 1;
            true
        } else if post_status == 0xff && pre_status == 0xff {
            cen.chute_gone += 1;
            true
        } else {
            false
        };
        if !ok {
            exceptions.push(ExcRec {
                family: name,
                frame: f,
                x,
                slot,
                pre_status,
                post_status,
                pre_old_status: pre_old,
                post_old_status: post_old,
            });
        }
    }

    // 炸弹家族：X＝炸弹表偏移（0/1，九条平行数组 stride 1）——实体契约之外的第三支。
    let mut bomb_x_hist: BTreeMap<u8, usize> = BTreeMap::new();
    let mut n_bomb = 0usize;
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_SHRAPNEL_ALLOC || i == 0 || hits[i - 1].1 != P_BOMB_SHRAPNEL {
            continue;
        }
        assert!(
            hit.2 < 2,
            "★炸弹 add X={} 必须＝炸弹表偏移（0/1）——实体契约外但也在表内",
            hit.2
        );
        *bomb_x_hist.entry(hit.2).or_insert(0) += 1;
        n_bomb += 1;
    }
    assert_eq!(
        n_bomb, 7,
        "★炸弹 add 必须 7 笔（壳杀 6＋引爆 1）——实际 {n_bomb}"
    );
    assert_eq!(
        n_entity + n_bomb + 1,
        n_alloc,
        "★X 契约三分账加不满：实体 {n_entity}＋炸弹 {n_bomb}＋枪炸 1 ≠ {n_alloc}"
    );

    // 伞兵爆炸单例：全字段 dump＋路径判定（落地→0／check_fall_hit→$FF）。
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_SHRAPNEL_ALLOC || i == 0 || hits[i - 1].1 != P_CALL_EXPLODE_PARA {
            continue;
        }
        let slot = (hit.2 as usize) / 5;
        let pre = frames[hit.0 as usize].pre_paras[slot];
        let post = frames[hit.0 as usize].post_paras[slot];
        let path = if post.status == 0 {
            "落地路径（$4B12 清记录，kind 0 burst）"
        } else if post.status == 0xff {
            "check_fall_hit 路径（$4D1D 标记 $FF，kind 1 burst）"
        } else {
            "路径外（dump 见上）"
        };
        println!(
            "P286b ⑤c 伞兵爆炸单例：f{} X={} → 伞兵槽 {slot}；pre(status {:#04x} old_status {:#04x} x {} y {} old_y {}) → post(status {:#04x} old_status {:#04x} x {} y {} old_y {}) ⇒ {path}",
            hit.0,
            hit.2,
            pre.status,
            pre.old_status,
            pre.x,
            pre.y,
            pre.old_y,
            post.status,
            post.old_status,
            post.x,
            post.y,
            post.old_y,
        );
    }

    // B 族步长勘正读数：X 全部按 10 整除＋按飞行器槽解码后 pre 活。
    assert_eq!(
        b_stride10_alive, b_total,
        "★B 族按飞行器步长 10 解码后 pre 活必须 {b_total}/{b_total}（$5562/$5567 门禁读 old_status∧status 双非零，命中时 status 必非零）——实际 {b_stride10_alive}/{b_total}"
    );
    println!(
        "P286b ⑤d B 族勘正：X hist {b_x_hist:?} 全部按 10 整除；按飞行器槽解码 pre 活 {b_stride10_alive}/{b_total}——【P285g】⑩ 的 2/9 是按伞兵步长 5 误读的解码错误，不是语义；「破片打伞兵B」正名＝破片打飞行器（TestShrpHitPara 的 $560B-$5628 飞行器腿）"
    );

    for label in [
        "伞兵被击",
        "飞行器被击",
        "破片打伞兵A",
        "破片打伞兵B",
        "伞兵爆炸",
    ] {
        let cen = censuses.get(label).copied().unwrap_or_default();
        println!(
            "  - 强测试 {label}：{}/{}——击杀(post==0) {k}／掉伞(post==$FF∧pre≠$FF) {c1}／伞已掉(post==$FF∧pre==$FF) {c2}／同帧回收(old_status==0∧status≠0) {r}／例外 {e}",
            cen.killed + cen.chute_off + cen.chute_gone + cen.respawned + cen.exception,
            cen.total,
            k = cen.killed,
            c1 = cen.chute_off,
            c2 = cen.chute_gone,
            r = cen.respawned,
            e = cen.exception,
        );
    }
    for rp in &respawns {
        println!(
            "  - 同帧回收 {} f{} X={} 槽 {}：victim pre status {:#04x}；post 住户 status {:#04x}／old_status {:#04x}／y {}／x_col {}／x_vel {}／y_vel {}／x_pix {}——create 生成签名（$6223：old_* 留 stale 字节）",
            rp.family,
            rp.frame,
            rp.x,
            rp.slot,
            rp.pre_status,
            rp.post.status,
            rp.post.old_status,
            rp.post.y,
            rp.post.x_column,
            rp.post.x_velocity,
            rp.post.y_velocity,
            rp.post.x_pixel,
        );
    }
    for exc in &exceptions {
        println!(
            "  - ★例外 {} f{} X={} 槽 {}：status {:#04x}→{:#04x}／old_status {:#04x}→{:#04x}",
            exc.family,
            exc.frame,
            exc.x,
            exc.slot,
            exc.pre_status,
            exc.post_status,
            exc.pre_old_status,
            exc.post_old_status,
        );
    }
    assert_eq!(
        exceptions.len(),
        0,
        "★强测试例外必须 0——解码实体 post 不在死亡/掉伞集合出现 {} 条：同帧回收或其他第三状态，逐条见 dump（不弱化守卫）",
        exceptions.len()
    );

    // —— ⑥ 判定 ——
    let n_respawn: usize = censuses.values().map(|c| c.respawned).sum();
    let n_exc = exceptions.len();
    let n_died = n_entity - n_respawn - n_exc;
    println!(
        "★P286b 判定：仅事件 {n_rewrite}＋运动误读 {n_misread}（kind 构成 {kind_hist:?}）——⑦ 三类 kind 都机械地要求同帧 add，13 条仅事件全是同速重写、0 条误读，⑦ 的盲区是「写了但速度没变」不是「没写却响了」；X 契约 {n_alloc}/{n_alloc} 可解＝实体 {n_entity}（伞兵步长 5／飞行器步长 10，B 族勘正）＋炸弹 {n_bomb}（表偏移 0/1）＋枪炸残值 1（$A8=168=draw_gun_base 出口）；强测试 {n_entity} 笔实体 add 的解码槽全是本帧受害者——死/掉伞 {n_died}＋同帧回收 {n_respawn}（签名 old_status==0∧status≠0，写者论证封死）＋例外 {n_exc}——「X＝受害者实体表字节偏移」从弱测试（pre 活）升级为强测试（本帧死/掉伞/回收签名）"
    );
}

/// 【P286c】排队①(c)兑现——f10,132 引爆笔与 f10,231 死亡的因果：枪定时器 `$42E8` 整命轨迹的
/// 唯一武装源＝f10,132 炸弹引爆尾（`$6A61-$6A7C`：status 清＋type-3 破片（add `$6B2F`、
/// caller `$6A6F`）＋`$42E8←$FF`），同帧枪定时器尾 `$41E8-$4204` 读 `$FF` 边→`explode_gun`
/// （`$6C06-$6C30`：管角归零 `$6C06`＋旧角锁存 `$6C0B`＋6×PHA 枪炸破片（add `$510E`、
/// caller `$6C2D`、X=`$A8`=168=draw_gun_base 循环出口残值）＋基座 XOR 吃 `$6C5B` 一次性
/// 标志 `$6C0E-$6C18`）＋reload `$64`＋同帧 DEC→`$63`=99；此后连续 99 帧单调 DEC，恰在
/// f10,231 DEC→0→warm_init（`$400E`：`promote_high_score` 复制＋`$402C` 重印 claim）→
/// KEYLOOP 死帧。排队①(c)的「死前 99 帧」＝这段倒计时长度（$63=99=231−132）。
///
/// ★口径边界：本批证「唯一武装源＋单调倒计时＋同帧爆炸边＋落地帧＝死帧」，不是「游戏设计
/// 意图死亡由引爆造成」——tick 不能离帧，warm_init 以 flag＋重印 claim 到达，板复位是
/// restart transition 的事（探针死于死帧为止）；倒计时窗内管角不受 `$42E8` 门控
/// （`gun_turn_step` 纯环绕算术），bot 持管律仍可动管，只钉爆炸边归零、轨迹作读数登记；
/// 接触引爆路（`$9B`＋`$81`）与枪地板路（`$AC`）按退役炸弹 post.y 读数登记不作钉；
/// 零生产码改动。
#[test]
#[ignore = "P286c probe：引爆↔死亡因果——$42E8 整命轨迹＋99 帧倒计时落地（defused 整命骑，约 90 s）"]
fn p286c_the_detonation_arms_the_gun_timer_whose_ninety_nine_decs_land_on_the_death_frame() {
    const CAP: u32 = 20_000;
    const WATCH_W2: u16 = 12_388;
    const W2_DEATH: u32 = 10_231;
    const DETONATION_FRAME: u32 = 10_132;
    const W2_WATCH_TOTAL: usize = 116;
    const SLOT_BOMB_ERASE: usize = 1;
    const SLOT_BOMB_DRAW: usize = 2;
    const SLOT_SHRAPNEL: usize = 3;
    const SLOT_SHELL_PIXEL: usize = 11;
    const N_BOMB_DRAW: usize = 2;
    const N_SHELL_PIXEL: usize = 28;
    const N_BOMB_ERASE: usize = 2;
    const N_SHRAPNEL: usize = 84;
    const P_SHELL_KILL: u16 = 0x6010;
    const P_SHELL_FX: u16 = 0x6013;
    const P_FX_ENTRY: u16 = 0x6B1D;
    const P_DETONATE_KILL: u16 = 0x6A6F;
    const P_BOMB_SHRAPNEL: u16 = 0x6B2F;
    const P_SHRAPNEL_ALLOC: u16 = 0x510E;
    const P_CALL_EXPLODE_PARA: u16 = 0x4D46;
    const P_CALL_SHRP_HIT_PARA_A: u16 = 0x553B;
    const P_CALL_SHRP_HIT_PARA_B: u16 = 0x5628;
    const P_CALL_PARA_SHOT: u16 = 0x6089;
    const P_CALL_FLIER_HIT: u16 = 0x690F;
    const P_CALL_EXPLODE_GUN: u16 = 0x6C2D;
    const WATCH_SET: [u16; 12] = [
        P_SHELL_KILL,
        P_SHELL_FX,
        P_FX_ENTRY,
        P_DETONATE_KILL,
        P_BOMB_SHRAPNEL,
        P_SHRAPNEL_ALLOC,
        P_CALL_EXPLODE_PARA,
        P_CALL_SHRP_HIT_PARA_A,
        P_CALL_SHRP_HIT_PARA_B,
        P_CALL_PARA_SHOT,
        P_CALL_FLIER_HIT,
        P_CALL_EXPLODE_GUN,
    ];
    /// 【P285f】原始读数的两枚 FNV-1a 64 校验和（seq＝add 账字节串、dump＝84 笔全清单串）。
    const P285F_SEQ_FNV: u64 = 0xa268c41a855406aa;
    const P285F_DUMP_FNV: u64 = 0x41bfd8e768021ea4;
    /// 枪炸 X＝draw_gun_base 循环出口残值 $A8=168（$6C31 LDX #$AE 起、DEX 至 CPX #$A9 不成立）。
    const GUN_RESIDUE_X: u8 = 168;
    /// explode 边 reload $64；同帧 DEC 后 $63=99；99＝231−132＝倒计时长度。
    const TIMER_RELOAD: u8 = 0x64;
    /// 【P285f】六枚壳杀帧——整命炸弹退役普查的其余六帧。
    const KILL_FRAMES: [u32; 6] = [4_833, 4_848, 4_858, 4_965, 9_971, 10_023];

    /// FNV-1a 64——跨批校验和的尺（与算【P285f】原始读数的那把同尺）。
    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    /// 前一停点名成来源名（【P285f】`caller_name` 同映射）。
    fn caller_name(pc: u16) -> &'static str {
        match pc {
            p if p == P_BOMB_SHRAPNEL => "炸弹",
            p if p == P_CALL_EXPLODE_PARA => "伞兵爆炸",
            p if p == P_CALL_SHRP_HIT_PARA_A => "破片打伞兵A",
            p if p == P_CALL_SHRP_HIT_PARA_B => "破片打伞兵B",
            p if p == P_CALL_PARA_SHOT => "伞兵被击",
            p if p == P_CALL_FLIER_HIT => "飞行器被击",
            p if p == P_CALL_EXPLODE_GUN => "枪炸",
            _ => "其他",
        }
    }

    /// 每帧枪定时器侧字段＋炸弹记录 (slot,status,y)——因果链原料（pre/post 两份）。
    #[derive(Clone, Copy)]
    struct GunTick {
        counter: u8,
        angle: u8,
        old_angle: u8,
        gun_base_drawn: bool,
        awaits_key: bool,
        score: Bcd16,
        high_score: Bcd16,
        bombs: [(u8, u8, u8); BOMB_SLOTS],
    }

    // —— 骑乘：seed 0x0015、同律、defused、十二 pc 观察集（【P285f】②／【P286a】／【P286b】同款）——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0015);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    state.watch_pcs = WATCH_SET.to_vec();
    m.defuse_routines(true);
    game.arm_page_change_log();
    let mut watch_writes: Vec<(u32, u8, u8, usize)> = Vec::new();
    let mut pre_ticks: Vec<GunTick> = Vec::new();
    let mut post_ticks: Vec<GunTick> = Vec::new();
    let mut frame = 0u32;
    let death = loop {
        let pre = {
            let snap = game.snapshot();
            GunTick {
                counter: snap.exploding_gun_counter,
                angle: snap.current_gun_angle,
                old_angle: snap.old_gun_angle,
                gun_base_drawn: snap.gun_base_drawn,
                awaits_key: snap.awaits_key,
                score: snap.score,
                high_score: snap.high_score,
                bombs: std::array::from_fn(|i| (i as u8, snap.bombs[i].status, snap.bombs[i].y)),
            }
        };
        let out = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        );
        for change in game.page().page_changes() {
            if change.addr == WATCH_W2 {
                watch_writes.push((frame, change.before, change.after, p252_slot(change.writer)));
            }
        }
        let post = {
            let snap = game.snapshot();
            GunTick {
                counter: snap.exploding_gun_counter,
                angle: snap.current_gun_angle,
                old_angle: snap.old_gun_angle,
                gun_base_drawn: snap.gun_base_drawn,
                awaits_key: snap.awaits_key,
                score: snap.score,
                high_score: snap.high_score,
                bombs: std::array::from_fn(|i| (i as u8, snap.bombs[i].status, snap.bombs[i].y)),
            }
        };
        pre_ticks.push(pre);
        post_ticks.push(post);
        match out {
            Some(pc) => {
                assert_eq!(
                    pc, KEYLOOP,
                    "★defused 骑：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                );
                break frame;
            }
            None => {
                frame += 1;
                assert!(frame < CAP, "★defused 骑：这条命在 {CAP} 帧内没死");
            }
        }
    };

    // —— ① pin 复测：死帧／帧账／写流四槽账（【P286b】①同款）——
    assert_eq!(
        death, W2_DEATH,
        "★defused 骑死在 f{death} 不是 {W2_DEATH}——漏斗漂了，本批读数失去参照"
    );
    assert_eq!(
        pre_ticks.len(),
        (death + 1) as usize,
        "★帧账必须是 death+1（0..={death} 帧）——实际 {}",
        pre_ticks.len()
    );
    assert_eq!(
        watch_writes.len(),
        W2_WATCH_TOTAL,
        "★W2 对照骑 $3064 写流必须仍是 {W2_WATCH_TOTAL} 笔——漏斗漂了"
    );
    let n_bomb_draw = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .count();
    let n_shell_pixel = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHELL_PIXEL)
        .count();
    let n_bomb_erase = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_ERASE)
        .count();
    let shrap_writes: Vec<(u32, u8, u8)> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHRAPNEL)
        .map(|w| (w.0, w.1, w.2))
        .collect();
    let n_shrapnel = shrap_writes.len();
    assert_eq!(
        n_bomb_draw, N_BOMB_DRAW,
        "★BombDraw 必须仍是 {N_BOMB_DRAW} 笔"
    );
    assert_eq!(
        n_shell_pixel, N_SHELL_PIXEL,
        "★ShellPixel 必须仍是 {N_SHELL_PIXEL} 笔"
    );
    assert_eq!(
        n_bomb_erase, N_BOMB_ERASE,
        "★BombErase 必须仍是 {N_BOMB_ERASE} 笔"
    );
    assert_eq!(
        n_shrapnel, N_SHRAPNEL,
        "★Shrapnel 必须仍是 {N_SHRAPNEL} 笔——本批对账对象漂了"
    );
    assert_eq!(
        n_bomb_draw + n_shell_pixel + n_bomb_erase + n_shrapnel,
        watch_writes.len(),
        "★四槽账加不满总笔数——$3064 上出现第五个写者是发现"
    );
    println!(
        "P286c ① pin 复测：死 {death}／写流 {W2_WATCH_TOTAL} 笔＝BombDraw {n_bomb_draw}＋ShellPixel {n_shell_pixel}＋BombErase {n_bomb_erase}＋Shrapnel {n_shrapnel}——与【P285f】／【P286a】／【P286b】同一世界"
    );

    // —— ② add 全账复测＋seq/dump 校验和（【P286b】②同款）＋本批双 add pin——
    let hits = &state.watch_hits;
    let mut bomb_sources: Vec<(u32, u8, &'static str)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_BOMB_SHRAPNEL {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let kind: &'static str = if caller_pc == P_FX_ENTRY {
            "壳杀"
        } else if caller_pc == P_DETONATE_KILL {
            "引爆"
        } else {
            "其他"
        };
        bomb_sources.push((hit.0, hit.2, kind));
    }
    let bomb_other = bomb_sources.iter().filter(|s| s.2 == "其他").count();
    assert_eq!(
        bomb_other, 0,
        "★每笔 $6B2F 都必须有观察集内的 caller（前一停 $6B1D 或 $6A6F）"
    );
    assert_eq!(
        bomb_sources.len(),
        7,
        "★炸弹 add 事件应恰 7 笔（壳杀 6＋引爆 1）——【P285e】／【P285f】读数漂了"
    );
    let mut alloc_sources: Vec<(u32, String, u8)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_SHRAPNEL_ALLOC {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let name = caller_name(caller_pc);
        if name == "炸弹" {
            let kind = bomb_sources
                .iter()
                .find(|s| s.0 == hit.0)
                .map(|s| s.2)
                .unwrap_or("其他");
            alloc_sources.push((hit.0, format!("炸弹·{kind}"), hit.2));
        } else {
            alloc_sources.push((hit.0, name.to_string(), hit.2));
        }
    }
    let n_alloc = alloc_sources.len();
    let alloc_other = alloc_sources.iter().filter(|s| s.1 == "其他").count();
    assert_eq!(
        alloc_other, 0,
        "★每笔 $510E 都必须有 ROM 名册内的 caller——「其他」＝名册不完备"
    );
    assert_eq!(
        n_alloc, 330,
        "★add 全账必须仍是 330 笔（【P285f】）——实际 {n_alloc}"
    );
    let mut family_counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, label, _) in &alloc_sources {
        *family_counts.entry(label.as_str()).or_insert(0) += 1;
    }
    let expected_family: BTreeMap<&str, usize> = BTreeMap::from([
        ("伞兵爆炸", 1),
        ("伞兵被击", 150),
        ("枪炸", 1),
        ("炸弹·壳杀", 6),
        ("炸弹·引爆", 1),
        ("破片打伞兵A", 11),
        ("破片打伞兵B", 9),
        ("飞行器被击", 151),
    ]);
    assert_eq!(
        family_counts, expected_family,
        "★家族计数漂了——【P285f】读数失去参照（实际 {family_counts:?}）"
    );
    // 本批新钉：引爆恰 1 笔 @ f10,132＋枪炸恰 1 笔 @ f10,132（X=$A8 残值）——同帧双 add 结构。
    let detonation_frames: Vec<u32> = bomb_sources
        .iter()
        .filter(|s| s.2 == "引爆")
        .map(|s| s.0)
        .collect();
    assert_eq!(
        detonation_frames,
        vec![DETONATION_FRAME],
        "★引爆必须恰 1 笔且落在 f{DETONATION_FRAME}——实际 {detonation_frames:?}"
    );
    let gun_alloc: Vec<&(u32, String, u8)> =
        alloc_sources.iter().filter(|s| s.1 == "枪炸").collect();
    assert_eq!(gun_alloc.len(), 1, "★枪炸必须仍恰 1 笔");
    assert_eq!(
        gun_alloc[0].0, DETONATION_FRAME,
        "★枪炸帧必须＝f{DETONATION_FRAME}（与引爆同帧）——实际 f{}",
        gun_alloc[0].0
    );
    assert_eq!(
        gun_alloc[0].2, GUN_RESIDUE_X,
        "★枪炸 X 必须＝$A8=168＝draw_gun_base 循环出口残值——实际 {}",
        gun_alloc[0].2
    );
    // 窗划分＋两枚 FNV 校验和（【P286b】②同口径：笔→最近的前置 add）。
    let mut per_source: Vec<Vec<u32>> = vec![Vec::new(); n_alloc];
    let mut orphan_frames: Vec<u32> = Vec::new();
    for w in &shrap_writes {
        let mut owner: Option<usize> = None;
        for (si, src) in alloc_sources.iter().enumerate() {
            if src.0 <= w.0 {
                owner = Some(si);
            } else {
                break;
            }
        }
        match owner {
            Some(si) => per_source[si].push(w.0),
            None => orphan_frames.push(w.0),
        }
    }
    assert_eq!(
        orphan_frames.len(),
        0,
        "★每笔破片墨都必须落在某个 add 事件的窗内——孤笔 {orphan_frames:?}"
    );
    let mut seq: Vec<u8> = Vec::new();
    for ((src_frame, label, _), strokes) in alloc_sources.iter().zip(per_source.iter()) {
        seq.extend_from_slice(&src_frame.to_le_bytes());
        seq.extend_from_slice(label.as_bytes());
        seq.extend_from_slice(&(strokes.len() as u16).to_le_bytes());
    }
    let seq_fnv = fnv1a64(&seq);
    assert_eq!(
        seq_fnv, P285F_SEQ_FNV,
        "★add 账校验和与【P285f】原始读数不同（0x{seq_fnv:016x}）——本批不是同一个世界"
    );
    let dump: Vec<String> = shrap_writes
        .iter()
        .map(|(f, b, a)| format!("f{f}:{b:#04x}->{a:#04x}"))
        .collect();
    let dump_fnv = fnv1a64(dump.join(" ").as_bytes());
    assert_eq!(
        dump_fnv, P285F_DUMP_FNV,
        "★84 笔全清单校验和与【P285f】原始读数不同（0x{dump_fnv:016x}）"
    );
    println!(
        "P286c ② 双 add pin：引爆 1 笔 @ f{DETONATION_FRAME}＋枪炸 1 笔 @ f{DETONATION_FRAME}（X={GUN_RESIDUE_X}=$A8 残值）；add 全账 {n_alloc}、家族计数八族同【P285f】；校验和 seq 0x{seq_fnv:016x}／dump 0x{dump_fnv:016x} 与【P285f】逐字同——跨批确定性成立"
    );

    // —— ③ $42E8 整命轨迹：唯一武装源＋单调 DEC＋窗口闭合——
    for f in 0..DETONATION_FRAME {
        assert_eq!(
            post_ticks[f as usize].counter, 0,
            "★f{f} $42E8 非零——出现第二个武装源，因果不再唯一"
        );
    }
    for f in DETONATION_FRAME..=death {
        let want = TIMER_RELOAD - 1 - (f - DETONATION_FRAME) as u8;
        assert_eq!(
            post_ticks[f as usize].counter, want,
            "★f{f} $42E8 末帧值必须＝${want:02X}（f{DETONATION_FRAME} 爆炸边 reload $64＋同帧 DEC→$63，此后单调 DEC 不再武装）——实际 ${:02X}",
            post_ticks[f as usize].counter
        );
    }
    assert_eq!(
        post_ticks[death as usize].counter, 0,
        "★f{death} 末帧 $42E8 必须＝0（DEC→0→warm_init）"
    );
    // 管角：爆炸边归零＋旧角锁存（窗口轨迹只读数——gun_turn_step 不受 $42E8 门控）。
    assert_eq!(
        post_ticks[DETONATION_FRAME as usize].angle, 0,
        "★爆炸边必须把管角归零（$6C06 STX $42EA）"
    );
    assert_eq!(
        post_ticks[DETONATION_FRAME as usize].old_angle, 0,
        "★爆炸边 redraw_gun 必须把旧角锁到零（$6C0B 尾 LDA $42EA; STA $42E9）"
    );
    let window_count = (death - DETONATION_FRAME + 1) as usize;
    let window_angles: Vec<u8> = (DETONATION_FRAME..=death)
        .map(|f| post_ticks[f as usize].angle)
        .collect();
    let angle_min = *window_angles.iter().min().unwrap();
    let angle_max = *window_angles.iter().max().unwrap();
    // $6C5B 一次性标志：窗前恒 false→首炸吃标志→窗内恒 true。
    for f in 0..DETONATION_FRAME {
        assert!(
            !post_ticks[f as usize].gun_base_drawn,
            "★f{f} $6C5B 已为 true——基座 XOR 提前跑过，首炸不再唯一"
        );
    }
    assert!(
        post_ticks[DETONATION_FRAME as usize].gun_base_drawn,
        "★f{DETONATION_FRAME} 首炸必须吃 $6C5B 一次性标志（$6C18 store 1）"
    );
    for f in DETONATION_FRAME..=death {
        assert!(
            post_ticks[f as usize].gun_base_drawn,
            "★f{f} $6C5B 落回 false——标志被改写，explode_gun 跑了第二次"
        );
    }
    println!(
        "P286c ③ 轨迹：$42E8 唯一武装源＝f{DETONATION_FRAME}（窗前 {DETONATION_FRAME} 帧恒 0），末帧 $63＝reload $64＋同帧 DEC，此后 99 帧单调 DEC 恰落地 f{death} 的 0；管角爆炸边归零＋旧角锁零（窗内轨迹 [{angle_min},{angle_max}] 只读数——gun_turn_step 不受门控）；$6C5B false×{DETONATION_FRAME}→true×{window_count}"
    );

    // —— ④ f10,132 个案：炸弹退役普查＋awaits_key 单抬＋high_score promote 复制——
    let mut retire_census: Vec<(u32, usize, u8)> = Vec::new();
    for f in 0..=death {
        for slot in 0..BOMB_SLOTS {
            let (_, pre_status, _) = pre_ticks[f as usize].bombs[slot];
            let (_, post_status, post_y) = post_ticks[f as usize].bombs[slot];
            if pre_status != 0 && post_status == 0 {
                retire_census.push((f, slot, post_y));
            }
        }
    }
    let detonation_retires: Vec<&(u32, usize, u8)> = retire_census
        .iter()
        .filter(|r| r.0 == DETONATION_FRAME)
        .collect();
    assert_eq!(
        detonation_retires.len(),
        1,
        "★f{DETONATION_FRAME} 必须恰退役一枚炸弹——实际 {detonation_retires:?}"
    );
    let &(det_frame, det_slot, det_y) = detonation_retires[0];
    assert!(
        det_y >= BOMB_CONTACT_FLOOR,
        "★f{det_frame} 退役炸弹 post.y 必须到达接触地板 $9B——实际 ${det_y:02X}"
    );
    let retire_frames: Vec<u32> = retire_census.iter().map(|r| r.0).collect();
    let mut expected_retire_frames: Vec<u32> = KILL_FRAMES.to_vec();
    expected_retire_frames.push(DETONATION_FRAME);
    assert_eq!(
        retire_frames, expected_retire_frames,
        "★整命炸弹退役普查必须＝六壳杀帧＋引爆帧——实际 {retire_frames:?}"
    );
    // awaits_key 单抬：窗前恒 false（pre/post 双账），仅 f{death} 帧内抬起。
    for f in 0..death {
        assert!(
            !post_ticks[f as usize].awaits_key,
            "★f{f} awaits_key 已抬——早死路径，因果不再唯一"
        );
        assert!(
            !pre_ticks[f as usize].awaits_key,
            "★f{f} pre awaits_key 已抬"
        );
    }
    assert!(
        !pre_ticks[death as usize].awaits_key,
        "★f{death} pre awaits_key 必须 false（帧内才抬）"
    );
    assert!(
        post_ticks[death as usize].awaits_key,
        "★f{death} awaits_key 必须抬起（DEC→0→warm_init→KEYLOOP）"
    );
    // high_score promote 复制：warm_init 的第一确定性动作（clock.rs Restart 支）。
    let death_pre = pre_ticks[death as usize];
    let death_post = post_ticks[death as usize];
    assert_eq!(
        death_post.high_score,
        promote_high_score(death_post.score, death_pre.high_score),
        "★f{death} high_score 必须＝promote_high_score(score, 旧 high)——warm_init 复制"
    );
    let det_path = if det_y >= BOMB_GUN_FLOOR {
        "枪地板路（y≥$AC）"
    } else {
        "接触路（y≥$9B∧$81）"
    };
    println!(
        "P286c ④ 个案：f{det_frame} 退役炸弹一枚（槽 {det_slot}、post.y=${det_y:02X}、{det_path}——读数登记）；整命退役普查 {retire_frames:?}＝六壳杀＋引爆；awaits_key 唯一抬起 @ f{death}；high_score promote 复制成立（score {} → high {}）",
        death_post.score.value(),
        death_post.high_score.value()
    );

    // —— ⑤ 算术闭合＋判定——
    assert_eq!(
        death - DETONATION_FRAME,
        99,
        "★f{DETONATION_FRAME}→f{death} 间隔必须＝99 帧（＝$63 倒计时长度）"
    );
    assert_eq!(TIMER_RELOAD - 1, 99, "★$63 必须＝99");
    println!(
        "★P286c 判定：①(c) 因果成立——$42E8 唯一武装源＝f{DETONATION_FRAME} 炸弹引爆尾（$FF），同帧 $41E8 尾读边炸枪（管角 0＋枪炸 add X=168＋$6C5B 标志吃＋reload $64＋DEC→$63=99），99 帧单调 DEC 恰落地 f{death} 的 DEC→0→warm_init/KEYLOOP 死帧；无第二武装源、无再武装、无早死路径——「死前 99 帧」＝$63 倒计时长度，f10,132 双 add 即死亡链的机器侧起点"
    );
}

/// 【P286d】排队①★新——粒子寿命追踪：那 16 笔「窗归伞兵被击、指纹归更早 add」的分歧，真是长命飞行器破片付的吗？
///
/// 【P286a】⑤ 家族表：伞兵被击 窗 36／事件链 0／写指纹 20。窗划分口径是「笔→最近的前置 add」
/// （无视槽位与速度写史），把 16 笔交给了伞兵被击 add；写指纹口径是「笔→（XOR）→槽→槽上最近
/// x_velocity 写帧→add」，把这 16 笔交给更早的 add（多为飞行器被击）。但【P286a】只证了两口径
/// 分歧，没证指纹口径对——缺口：指纹归到的那条记录在墨帧可能根本不在场（同槽复用／同速重写），
/// 那指纹也只是猜。
///
/// ★本批的尺：运动段从不写 status（三条退役路径都是 status=0——【P286b】机械前提），add 段是唯一
/// 抬 status 的写者（0→≠0＝记录出生），退役是唯一清 status 的写者（≠0→0＝记录死亡）。用这把
/// 尺给 14 槽各建一条「生卒时间线」，再对每笔分歧笔问三句：①墨坐的记录何时出生（最近 0→≠0
/// ≤墨帧）？②从出生到墨帧是否连续在场（中间无退役）？③窗归属的那个 add（中间的伞兵被击）在
/// 这槽留过速度足迹吗？三句都是「更早 add 出生／连续在场／窗 add 无速度足迹」⇒ 16 笔＝长命
/// 破片、窗误归实锤；任何一笔不成立 ⇒ 指纹口径降级，照实登记。
///
/// ★本批读什么：①②③ pin 复测（【P285f】/【P285g】/【P286a】同款常量与校验和）；④生卒时间线
/// 普查；⑤ 三链归因＋家族表复现（【P286a】⑤ 同数）＋分歧笔识别；⑥ 分歧笔寿命个案（出生帧／
/// 连续在场／年龄／窗 add 速度足迹）；⑦ 判定。
///
/// ★口径边界：同速重写（status 与速度都没变）对时间线与指纹都不可见——窗 add 若在本槽做了同速
/// 重写，「窗 add 没碰这槽」只在速度足迹侧成立，同速盲区照实登记（同【P286a】）；槽歧义（多候选
/// 槽笔）按候选槽各计一次（同【P286a】⑤）；零生产码改动。
#[test]
#[ignore = "P286d probe：粒子寿命追踪（defused 整命骑＋草页腿重放＋status 生卒时间线，约 90 s）"]
fn p286d_the_fragment_lifetime_asks_whose_long_lived_record_paid_the_sixteen_window_strokes() {
    const CAP: u32 = 20_000;
    const WATCH_W2: u16 = 12_388;
    const W2_DEATH: u32 = 10_231;
    const W2_GREEN_FRAME: u32 = 4_964;
    const W2_SECOND_MERGE: u32 = 10_022;
    const W2_ERASE_FRAMES: [u32; 2] = [4_965, 10_023];
    const W2_WATCH_TOTAL: usize = 116;
    const SLOT_BOMB_ERASE: usize = 1;
    const SLOT_BOMB_DRAW: usize = 2;
    const SLOT_SHRAPNEL: usize = 3;
    const SLOT_SHELL_PIXEL: usize = 11;
    const N_BOMB_DRAW: usize = 2;
    const N_SHELL_PIXEL: usize = 28;
    const N_BOMB_ERASE: usize = 2;
    const N_SHRAPNEL: usize = 84;
    const P_SHELL_KILL: u16 = 0x6010;
    const P_SHELL_FX: u16 = 0x6013;
    const P_FX_ENTRY: u16 = 0x6B1D;
    const P_DETONATE_KILL: u16 = 0x6A6F;
    const P_BOMB_SHRAPNEL: u16 = 0x6B2F;
    const P_SHRAPNEL_ALLOC: u16 = 0x510E;
    const P_CALL_EXPLODE_PARA: u16 = 0x4D46;
    const P_CALL_SHRP_HIT_PARA_A: u16 = 0x553B;
    const P_CALL_SHRP_HIT_PARA_B: u16 = 0x5628;
    const P_CALL_PARA_SHOT: u16 = 0x6089;
    const P_CALL_FLIER_HIT: u16 = 0x690F;
    const P_CALL_EXPLODE_GUN: u16 = 0x6C2D;
    const WATCH_SET: [u16; 12] = [
        P_SHELL_KILL,
        P_SHELL_FX,
        P_FX_ENTRY,
        P_DETONATE_KILL,
        P_BOMB_SHRAPNEL,
        P_SHRAPNEL_ALLOC,
        P_CALL_EXPLODE_PARA,
        P_CALL_SHRP_HIT_PARA_A,
        P_CALL_SHRP_HIT_PARA_B,
        P_CALL_PARA_SHOT,
        P_CALL_FLIER_HIT,
        P_CALL_EXPLODE_GUN,
    ];
    /// 【P285f】原始读数的两枚 FNV-1a 64 校验和（seq＝add 账字节串、dump＝84 笔全清单串）。
    const P285F_SEQ_FNV: u64 = 0xa268c41a855406aa;
    const P285F_DUMP_FNV: u64 = 0x41bfd8e768021ea4;
    /// 【P285g】⑧/⑨ 读数 pin：事件链归因 82、槽歧义 17、无可归因 add 2、粒子表飞行器 80——
    /// 本批事件链复算必须逐数复现（不复现＝本批代码与【P285g】分叉）。
    const P285G_ATTRIBUTED: usize = 82;
    const P285G_SLOT_AMBIG: usize = 17;
    const P285G_NO_ADD: usize = 2;
    const P285G_FLIER_PART: usize = 80;

    /// FNV-1a 64——跨批校验和的尺（与算【P285f】原始读数的那把同尺）。
    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    /// 前一停点名成来源名（【P285f】`caller_name` 同映射）。
    fn caller_name(pc: u16) -> &'static str {
        match pc {
            p if p == P_BOMB_SHRAPNEL => "炸弹",
            p if p == P_CALL_EXPLODE_PARA => "伞兵爆炸",
            p if p == P_CALL_SHRP_HIT_PARA_A => "破片打伞兵A",
            p if p == P_CALL_SHRP_HIT_PARA_B => "破片打伞兵B",
            p if p == P_CALL_PARA_SHOT => "伞兵被击",
            p if p == P_CALL_FLIER_HIT => "飞行器被击",
            p if p == P_CALL_EXPLODE_GUN => "枪炸",
            _ => "其他",
        }
    }

    /// 每帧 pre/post 的破片记录——写足迹与草页腿重放的原料。
    struct FrameRec {
        pre_shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
        post_shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
    }

    // —— 骑乘：seed 0x0015、同律、defused、十二 pc 观察集（【P285f】②／【P285g】①同款；融合等价已证，本批直接 pin 常量）——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0015);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    state.watch_pcs = WATCH_SET.to_vec();
    m.defuse_routines(true);
    game.arm_page_change_log();
    let mut watch_writes: Vec<(u32, u8, u8, usize)> = Vec::new();
    let mut frames: Vec<FrameRec> = Vec::new();
    let mut frame = 0u32;
    let death = loop {
        let pre_shrapnel = game.snapshot().shrapnel;
        let out = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        );
        for change in game.page().page_changes() {
            if change.addr == WATCH_W2 {
                watch_writes.push((frame, change.before, change.after, p252_slot(change.writer)));
            }
        }
        let post_shrapnel = game.snapshot().shrapnel;
        frames.push(FrameRec {
            pre_shrapnel,
            post_shrapnel,
        });
        match out {
            Some(pc) => {
                assert_eq!(
                    pc, KEYLOOP,
                    "★defused 骑：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                );
                break frame;
            }
            None => {
                frame += 1;
                assert!(frame < CAP, "★defused 骑：这条命在 {CAP} 帧内没死");
            }
        }
    };

    // —— ① pin 复测：死帧／写流／四槽账／BombDraw／BombErase（【P285g】①同款）——
    assert_eq!(
        death, W2_DEATH,
        "★defused 骑死在 f{death} 不是 {W2_DEATH}——漏斗漂了，本批读数失去参照"
    );
    assert_eq!(
        frames.len(),
        (death + 1) as usize,
        "★帧账必须是 death+1（0..={death} 帧）——实际 {}",
        frames.len()
    );
    assert_eq!(
        watch_writes.len(),
        W2_WATCH_TOTAL,
        "★W2 对照骑 $3064 写流必须仍是 {W2_WATCH_TOTAL} 笔——漏斗漂了"
    );
    let n_bomb_draw = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .count();
    let n_shell_pixel = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHELL_PIXEL)
        .count();
    let n_bomb_erase = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_ERASE)
        .count();
    let shrap_writes: Vec<(u32, u8, u8)> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHRAPNEL)
        .map(|w| (w.0, w.1, w.2))
        .collect();
    let n_shrapnel = shrap_writes.len();
    assert_eq!(
        n_bomb_draw, N_BOMB_DRAW,
        "★BombDraw 必须仍是 {N_BOMB_DRAW} 笔"
    );
    assert_eq!(
        n_shell_pixel, N_SHELL_PIXEL,
        "★ShellPixel 必须仍是 {N_SHELL_PIXEL} 笔"
    );
    assert_eq!(
        n_bomb_erase, N_BOMB_ERASE,
        "★BombErase 必须仍是 {N_BOMB_ERASE} 笔"
    );
    assert_eq!(
        n_shrapnel, N_SHRAPNEL,
        "★Shrapnel 必须仍是 {N_SHRAPNEL} 笔——本批对账对象漂了"
    );
    assert_eq!(
        n_bomb_draw + n_shell_pixel + n_bomb_erase + n_shrapnel,
        watch_writes.len(),
        "★四槽账加不满总笔数——$3064 上出现第五个写者是发现"
    );
    let bomb_draw_frames: Vec<u32> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .map(|w| w.0)
        .collect();
    let bomb_draw_afters: Vec<u8> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .map(|w| w.2)
        .collect();
    assert_eq!(
        bomb_draw_frames,
        vec![W2_GREEN_FRAME, W2_SECOND_MERGE],
        "★BombDraw 帧必须仍是 [f{W2_GREEN_FRAME}, f{W2_SECOND_MERGE}]（【P283g】）"
    );
    assert_eq!(
        bomb_draw_afters,
        vec![0xE0, 0xC0],
        "★合并 after 必须仍是 $E0/$C0"
    );
    let erase_frames: Vec<u32> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_ERASE)
        .map(|w| w.0)
        .collect();
    assert_eq!(
        erase_frames, W2_ERASE_FRAMES,
        "★BombErase 帧必须仍是 {W2_ERASE_FRAMES:?}"
    );
    println!(
        "P286d ① pin 复测：死 {death}／写流 {W2_WATCH_TOTAL} 笔＝BombDraw {n_bomb_draw}＋ShellPixel {n_shell_pixel}＋BombErase {n_bomb_erase}＋Shrapnel {n_shrapnel}——与【P285f】／【P285g】同一世界"
    );

    // —— ② add 全账复测：$6B2F 炸弹停＋$510E 全名册、八家族计数 pin（【P285g】②同款）——
    let hits = &state.watch_hits;
    let mut bomb_sources: Vec<(u32, u8, &'static str)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_BOMB_SHRAPNEL {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let kind: &'static str = if caller_pc == P_FX_ENTRY {
            "壳杀"
        } else if caller_pc == P_DETONATE_KILL {
            "引爆"
        } else {
            "其他"
        };
        bomb_sources.push((hit.0, hit.2, kind));
    }
    let bomb_other = bomb_sources.iter().filter(|s| s.2 == "其他").count();
    assert_eq!(
        bomb_other, 0,
        "★每笔 $6B2F 都必须有观察集内的 caller（前一停 $6B1D 或 $6A6F）"
    );
    assert_eq!(
        bomb_sources.len(),
        7,
        "★炸弹 add 事件应恰 7 笔（壳杀 6＋引爆 1）——【P285e】／【P285f】读数漂了"
    );
    let mut alloc_sources: Vec<(u32, String, u8)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_SHRAPNEL_ALLOC {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let name = caller_name(caller_pc);
        if name == "炸弹" {
            let kind = bomb_sources
                .iter()
                .find(|s| s.0 == hit.0)
                .map(|s| s.2)
                .unwrap_or("其他");
            alloc_sources.push((hit.0, format!("炸弹·{kind}"), hit.2));
        } else {
            alloc_sources.push((hit.0, name.to_string(), hit.2));
        }
    }
    let n_alloc = alloc_sources.len();
    let alloc_other = alloc_sources.iter().filter(|s| s.1 == "其他").count();
    assert_eq!(
        alloc_other, 0,
        "★每笔 $510E 都必须有 ROM 名册内的 caller——「其他」＝名册不完备"
    );
    assert_eq!(
        n_alloc, 330,
        "★add 全账必须仍是 330 笔（【P285f】）——实际 {n_alloc}"
    );
    let mut family_counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, label, _) in &alloc_sources {
        *family_counts.entry(label.as_str()).or_insert(0) += 1;
    }
    let expected_family: BTreeMap<&str, usize> = BTreeMap::from([
        ("伞兵爆炸", 1),
        ("伞兵被击", 150),
        ("枪炸", 1),
        ("炸弹·壳杀", 6),
        ("炸弹·引爆", 1),
        ("破片打伞兵A", 11),
        ("破片打伞兵B", 9),
        ("飞行器被击", 151),
    ]);
    assert_eq!(
        family_counts, expected_family,
        "★家族计数漂了——【P285f】读数失去参照（实际 {family_counts:?}）"
    );

    // —— 窗划分（【P285f】③d 同口径：笔→最近的前置 add）＋两枚 FNV 校验和（跨批确定性证人）——
    let mut per_source: Vec<Vec<u32>> = vec![Vec::new(); n_alloc];
    let mut orphan_frames: Vec<u32> = Vec::new();
    for w in &shrap_writes {
        let mut owner: Option<usize> = None;
        for (si, src) in alloc_sources.iter().enumerate() {
            if src.0 <= w.0 {
                owner = Some(si);
            } else {
                break;
            }
        }
        match owner {
            Some(si) => per_source[si].push(w.0),
            None => orphan_frames.push(w.0),
        }
    }
    assert_eq!(
        orphan_frames.len(),
        0,
        "★每笔破片墨都必须落在某个 add 事件的窗内——孤笔 {orphan_frames:?}"
    );
    let bomb_strokes: usize = alloc_sources
        .iter()
        .enumerate()
        .filter(|(_, s)| s.1.starts_with("炸弹"))
        .map(|(ai, _)| per_source[ai].len())
        .sum();
    let nonbomb_strokes = n_shrapnel - bomb_strokes;
    let paid_sources = per_source.iter().filter(|v| !v.is_empty()).count();
    let mut seq: Vec<u8> = Vec::new();
    for ((src_frame, label, _), strokes) in alloc_sources.iter().zip(per_source.iter()) {
        seq.extend_from_slice(&src_frame.to_le_bytes());
        seq.extend_from_slice(label.as_bytes());
        seq.extend_from_slice(&(strokes.len() as u16).to_le_bytes());
    }
    let seq_fnv = fnv1a64(&seq);
    assert_eq!(
        seq_fnv, P285F_SEQ_FNV,
        "★add 账校验和与【P285f】原始读数不同（0x{seq_fnv:016x}）——本批不是同一个世界"
    );
    let dump: Vec<String> = shrap_writes
        .iter()
        .map(|(f, b, a)| format!("f{f}:{b:#04x}->{a:#04x}"))
        .collect();
    let dump_fnv = fnv1a64(dump.join(" ").as_bytes());
    assert_eq!(
        dump_fnv, P285F_DUMP_FNV,
        "★84 笔全清单校验和与【P285f】原始读数不同（0x{dump_fnv:016x}）"
    );
    println!(
        "P286d ② add 全账＋窗划分：{n_alloc} 笔＝炸弹 7（壳杀 6＋引爆 1）＋非炸弹 323；炸弹侧 {bomb_strokes}／非炸弹侧 {nonbomb_strokes}；{paid_sources} 个 add 留过墨；校验和 seq 0x{seq_fnv:016x}／dump 0x{dump_fnv:016x} 与【P285f】等——跨批确定性成立"
    );

    // —— 归因工具：add 窗／最近写事件帧／最近写足迹帧／归属标签 ——
    let alloc_frames: Vec<u32> = alloc_sources.iter().map(|s| s.0).collect();
    /// 这帧之前（含本帧）最近的 add。
    fn write_to_add(alloc_frames: &[u32], frame: u32) -> Option<usize> {
        let mut owner: Option<usize> = None;
        for (ai, &af) in alloc_frames.iter().enumerate() {
            if af <= frame {
                owner = Some(ai);
            } else {
                break;
            }
        }
        owner
    }
    /// 这个槽在 frame 之前（含）最后一次写事件的帧。
    fn latest_write_frame(events: &[(u32, usize, u8)], slot: usize, frame: u32) -> Option<u32> {
        let mut best: Option<u32> = None;
        for &(wf, ws, _) in events {
            if ws == slot && wf <= frame {
                best = Some(wf);
            }
        }
        best
    }
    /// 这个槽在 frame 之前（含）最后一次 x_velocity 写足迹的帧。
    fn latest_fp_frame(fp_by_slot: &[Vec<u32>], slot: usize, frame: u32) -> Option<u32> {
        fp_by_slot[slot]
            .iter()
            .copied()
            .take_while(|&f| f <= frame)
            .last()
    }

    // —— ③ 写事件：激活(a)／过后覆盖(b)／过前覆盖(c)（pre/post 差分启发式，与【P285g】⑦逐字同款）——
    let mut write_events: Vec<(u32, usize, u8)> = Vec::new();
    for (f, rec) in frames.iter().enumerate() {
        for i in 0..SHRAPNEL_SLOTS {
            let pre = &rec.pre_shrapnel[i];
            let post = &rec.post_shrapnel[i];
            if pre.status < 3 && post.status >= 3 {
                write_events.push((f as u32, i, b'a'));
            } else if pre.status >= 3 && post.status >= 3 {
                let mirror_synced = (post.old_x_column, post.old_y) == (pre.x_column, pre.y);
                let mirror_frozen =
                    (post.old_x_column, post.old_y) == (pre.old_x_column, pre.old_y);
                let new_moved = (post.x_column, post.y) != (pre.x_column, pre.y);
                if !mirror_synced && mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'b'));
                } else if !mirror_synced && !mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'c'));
                }
            }
        }
    }
    let n_activate = write_events.iter().filter(|e| e.2 == b'a').count();
    let n_pass_after = write_events.iter().filter(|e| e.2 == b'b').count();
    let n_pass_before = write_events.iter().filter(|e| e.2 == b'c').count();

    // —— 写足迹：槽上 x_velocity 在 pre/post 之间一变 ⟺ 有 add 写过这个槽
    // （运动段只读速度、碰撞段不写破片记录、退役只清 status——物理指纹的全部前提）——
    /// 一条写足迹：本帧 x_velocity 变过的槽。
    #[derive(Clone, Copy)]
    struct FpEntry {
        slot: usize,
    }
    let mut fp: Vec<Vec<FpEntry>> = vec![Vec::new(); frames.len()];
    for (f, rec) in frames.iter().enumerate() {
        for (i, (pre, post)) in rec
            .pre_shrapnel
            .iter()
            .zip(rec.post_shrapnel.iter())
            .enumerate()
        {
            if pre.x_velocity != post.x_velocity {
                fp[f].push(FpEntry { slot: i });
            }
        }
    }
    let mut fp_by_slot: Vec<Vec<u32>> = vec![Vec::new(); SHRAPNEL_SLOTS];
    for (f, row) in fp.iter().enumerate() {
        for entry in row {
            fp_by_slot[entry.slot].push(f as u32);
        }
    }
    let n_fp: usize = fp.iter().map(|row| row.len()).sum();
    let ev_set: BTreeSet<(u32, usize)> = write_events.iter().map(|&(f, s, _)| (f, s)).collect();
    let fp_set: BTreeSet<(u32, usize)> = fp
        .iter()
        .enumerate()
        .flat_map(|(f, row)| row.iter().map(move |e| (f as u32, e.slot)))
        .collect();
    let ev_with_fp = ev_set.iter().filter(|k| fp_set.contains(k)).count();
    let ev_without_fp = ev_set.len() - ev_with_fp;
    let fp_without_ev = fp_set.len() - ev_with_fp;
    println!(
        "P286d ③ 写足迹×写事件：⑦ 事件 {}（a {n_activate}／b {n_pass_after}／c {n_pass_before}）× x_velocity 足迹 {n_fp} 条；交叉：两者 {ev_with_fp}、仅事件 {ev_without_fp}（同速重写——【P286b】归类）、仅足迹 {fp_without_ev}（盲区写入——机理见【P286a】、类型构成本批不复算）",
        write_events.len(),
    );

    // —— 草页腿重放（限笔帧）：非笔帧对 $3064 零值变交互（【P285g】⑥ 恰帧闭合已证）、
    // 同值写不改页态 ⇒ 跳过非笔帧安全，笔帧上的预测与全帧重放逐字节同 ——
    let mut strokes_by_frame: BTreeMap<u32, Vec<(u8, u8)>> = BTreeMap::new();
    for w in &shrap_writes {
        strokes_by_frame.entry(w.0).or_default().push((w.1, w.2));
    }
    let mut scratch = Screen::from_page(&[0u8; HIRES_PAGE_SIZE]).expect("全零页应可构造");
    scratch.arm_page_change_log();
    let mut predicted: BTreeMap<u32, Vec<(usize, u8, u8)>> = BTreeMap::new();
    for &wf in strokes_by_frame.keys() {
        let rec = &frames[wf as usize];
        let mut row: Vec<(usize, u8, u8)> = Vec::new();
        for (i, pre) in rec.pre_shrapnel.iter().enumerate() {
            let old_view = Shrapnel {
                x_pixel_x8: pre.old_x_pixel_x8,
                x_column: pre.old_x_column,
                y: pre.old_y,
                status: pre.old_status,
                color: pre.old_color,
                ..Shrapnel::default()
            };
            let n0 = scratch.page_changes().len();
            shrapnel_draw_leg(&mut scratch, &old_view);
            for ch in &scratch.page_changes()[n0..] {
                if ch.addr == WATCH_W2 {
                    row.push((i, b'e', ch.before ^ ch.after));
                }
            }
            let n1 = scratch.page_changes().len();
            shrapnel_draw_leg(&mut scratch, pre);
            for ch in &scratch.page_changes()[n1..] {
                if ch.addr == WATCH_W2 {
                    row.push((i, b'd', ch.before ^ ch.after));
                }
            }
        }
        predicted.insert(wf, row);
    }
    let total_pred: usize = predicted.values().map(|v| v.len()).sum();
    assert_eq!(
        total_pred, N_SHRAPNEL,
        "★限笔帧重放预测必须 {N_SHRAPNEL} 笔（【P285g】⑥ 格级闭合同款）——实际 {total_pred}"
    );
    println!(
        "P286d ③b 草页腿重放（限笔帧）：{} 个笔帧×14 槽×2 腿——预测 {total_pred} 笔＝实际 {n_shrapnel}（XOR 指纹，状态无关）",
        strokes_by_frame.len()
    );

    // —— ④ 粒子寿命账：每槽 出生(0→≠0)／死亡(≠0→0)／重写(≠0→≠0) 时间线 ——
    // 物理前提（【P286a】/【P286b】同款）：运动段从不写 status（三条退役路径都是 status=0）、
    // 镜像段只写 old_*、碰撞段不写破片记录、add 段是唯一抬 status 的写者。于是 0→≠0＝记录出生、
    // ≠0→0＝记录死亡、≠0→≠0＝同槽重写（歧义住户——同速重写盲区在此，照实登记）。
    let mut births: Vec<Vec<u32>> = vec![Vec::new(); SHRAPNEL_SLOTS];
    let mut deaths: Vec<Vec<u32>> = vec![Vec::new(); SHRAPNEL_SLOTS];
    let mut rewrites: Vec<Vec<u32>> = vec![Vec::new(); SHRAPNEL_SLOTS];
    for (f, rec) in frames.iter().enumerate() {
        for (i, (pre, post)) in rec
            .pre_shrapnel
            .iter()
            .zip(rec.post_shrapnel.iter())
            .enumerate()
        {
            if pre.status == 0 && post.status != 0 {
                births[i].push(f as u32);
            } else if pre.status != 0 && post.status == 0 {
                deaths[i].push(f as u32);
            } else if pre.status != 0 && post.status != 0 {
                rewrites[i].push(f as u32);
            }
        }
    }
    let n_births: usize = births.iter().map(|v| v.len()).sum();
    let n_deaths: usize = deaths.iter().map(|v| v.len()).sum();
    let n_rewrites: usize = rewrites.iter().map(|v| v.len()).sum();
    println!(
        "P286d ④ 生卒时间线：{SHRAPNEL_SLOTS} 槽×{} 帧——出生 {n_births}／死亡 {n_deaths}／重写 {n_rewrites}（歧义住户）；出生＝add 抬 status、死亡＝退役清 status、运动段两样都看不见",
        frames.len()
    );

    // —— ⑤ 三链归因＋家族表复现（【P286a】⑤ 同口径：笔→（XOR）→候选槽→窗/事件链/写足迹→add）——
    let mut part_event: Vec<usize> = vec![0; n_alloc];
    let mut part_fp: Vec<usize> = vec![0; n_alloc];
    let mut n_attr_e = 0usize;
    let mut n_no_add_e = 0usize;
    let mut n_residual = 0usize;
    let mut n_slot_ambig = 0usize;
    /// 分歧笔：窗归＝伞兵被击、写指纹归（min-add）≠伞兵被击（【P286c】排队的那 16 笔）。
    struct Divergent {
        frame: u32,
        before: u8,
        after: u8,
        window_add: usize,
        fp_add: Option<usize>,
        cands: Vec<(usize, u8)>,
    }
    let mut divergents: Vec<Divergent> = Vec::new();
    for &(wf, b, a) in &shrap_writes {
        let masked = b ^ a;
        let mut cands: Vec<(usize, u8)> = Vec::new();
        for &(slot, leg, m) in &predicted[&wf] {
            if m == masked {
                cands.push((slot, leg));
            }
        }
        cands.sort();
        cands.dedup();
        if cands.is_empty() {
            n_residual += 1;
            continue;
        }
        if cands.len() > 1 {
            n_slot_ambig += 1;
        }
        let window_add = write_to_add(&alloc_frames, wf);
        let mut set_e: BTreeSet<usize> = BTreeSet::new();
        let mut set_f: BTreeSet<usize> = BTreeSet::new();
        for &(slot, _leg) in &cands {
            if let Some(lwf) = latest_write_frame(&write_events, slot, wf) {
                if let Some(ai) = write_to_add(&alloc_frames, lwf) {
                    set_e.insert(ai);
                }
            }
            if let Some(lff) = latest_fp_frame(&fp_by_slot, slot, wf) {
                if let Some(ai) = write_to_add(&alloc_frames, lff) {
                    set_f.insert(ai);
                }
            }
        }
        let ce = set_e.iter().min().copied();
        let cf = set_f.iter().min().copied();
        if let Some(c) = ce {
            part_event[c] += 1;
            n_attr_e += 1;
        } else {
            n_no_add_e += 1;
        }
        if let Some(c) = cf {
            part_fp[c] += 1;
        }
        let win_is_para = window_add
            .map(|ai| alloc_sources[ai].1 == "伞兵被击")
            .unwrap_or(false);
        let fp_is_para = cf
            .map(|ai| alloc_sources[ai].1 == "伞兵被击")
            .unwrap_or(false);
        if win_is_para && !fp_is_para {
            divergents.push(Divergent {
                frame: wf,
                before: b,
                after: a,
                window_add: window_add.expect("win_is_para 已保证 window_add 存在"),
                fp_add: cf,
                cands,
            });
        }
    }
    assert_eq!(
        n_residual, 0,
        "★残差必须 0（【P285g】⑥ 格级闭合同款）——实际 {n_residual}"
    );
    assert_eq!(
        n_slot_ambig, P285G_SLOT_AMBIG,
        "★槽歧义笔必须仍是 {P285G_SLOT_AMBIG}（【P285g】⑧）——实际 {n_slot_ambig}"
    );
    assert_eq!(
        n_attr_e, P285G_ATTRIBUTED,
        "★事件链归因必须仍复现 {P285G_ATTRIBUTED}/84（【P285g】⑧）——实际 {n_attr_e}"
    );
    assert_eq!(
        n_no_add_e, P285G_NO_ADD,
        "★事件链无可归因笔必须仍是 {P285G_NO_ADD}（【P285g】⑧）——实际 {n_no_add_e}"
    );
    let mut fam_window: BTreeMap<&str, usize> = BTreeMap::new();
    let mut fam_e: BTreeMap<&str, usize> = BTreeMap::new();
    let mut fam_f: BTreeMap<&str, usize> = BTreeMap::new();
    for (ai, (_, label, _)) in alloc_sources.iter().enumerate() {
        *fam_window.entry(label.as_str()).or_insert(0) += per_source[ai].len();
        *fam_e.entry(label.as_str()).or_insert(0) += part_event[ai];
        *fam_f.entry(label.as_str()).or_insert(0) += part_fp[ai];
    }
    let fw_para = fam_window.get("伞兵被击").copied().unwrap_or(0);
    let fe_para = fam_e.get("伞兵被击").copied().unwrap_or(0);
    let ff_para = fam_f.get("伞兵被击").copied().unwrap_or(0);
    let fw_flier = fam_window.get("飞行器被击").copied().unwrap_or(0);
    let fe_flier = fam_e.get("飞行器被击").copied().unwrap_or(0);
    let ff_flier = fam_f.get("飞行器被击").copied().unwrap_or(0);
    assert_eq!(
        fw_para, 36,
        "★窗伞兵被击必须仍是 36（【P286a】⑤）——实际 {fw_para}"
    );
    assert_eq!(
        fe_para, 0,
        "★事件链伞兵被击必须仍是 0（【P286a】⑤）——实际 {fe_para}"
    );
    assert_eq!(
        ff_para, 20,
        "★写指纹伞兵被击必须仍是 20（【P286a】⑤）——实际 {ff_para}"
    );
    assert_eq!(
        fw_flier, 22,
        "★窗飞行器必须仍是 22（【P286a】⑤）——实际 {fw_flier}"
    );
    assert_eq!(
        fe_flier, P285G_FLIER_PART,
        "★事件链飞行器必须仍是 {P285G_FLIER_PART}（【P285g】⑧）——实际 {fe_flier}"
    );
    assert_eq!(
        ff_flier, 42,
        "★写指纹飞行器必须仍是 42（【P286a】⑤）——实际 {ff_flier}"
    );
    println!(
        "P286d ⑤ 三链归因＋家族表：伞兵被击 窗 {fw_para}／事件链 {fe_para}／写指纹 {ff_para}；飞行器 窗 {fw_flier}／事件链 {fe_flier}／写指纹 {ff_flier}；事件链归因 {n_attr_e}/84（无可归因 {n_no_add_e}、槽歧义 {n_slot_ambig}）；分歧笔（窗＝伞兵被击 ∧ 指纹≠伞兵被击）{} 笔",
        divergents.len()
    );

    // —— ⑥ 分歧笔寿命个案：出生帧／连续在场／年龄／窗 add 速度足迹 ——
    let mut n_long_lived = 0usize;
    let mut n_window_vel_touch = 0usize;
    let mut n_vel_rewrite_after_birth = 0usize;
    let mut n_same_frame_birth = 0usize;
    let mut ages: Vec<u32> = Vec::new();
    for (di, dv) in divergents.iter().enumerate() {
        let wf = dv.frame;
        let win_frame = alloc_sources[dv.window_add].0;
        let win_label = alloc_sources[dv.window_add].1.as_str();
        let fp_label = match dv.fp_add {
            Some(ai) => alloc_sources[ai].1.as_str(),
            None => "无指纹",
        };
        for &(slot, _leg) in &dv.cands {
            let birth = births[slot].iter().copied().take_while(|&f| f <= wf).last();
            let (continuous, vel_rewrite_after_birth) = match birth {
                Some(bf) => (
                    deaths[slot].iter().all(|&d| d < bf || d >= wf),
                    fp_by_slot[slot].iter().any(|&f| f > bf && f <= wf),
                ),
                None => (false, false),
            };
            let window_vel_touch = fp_by_slot[slot].contains(&win_frame);
            let long_lived = match birth {
                Some(bf) => bf < win_frame && continuous,
                None => false,
            };
            if let Some(bf) = birth {
                ages.push(wf - bf);
                if bf == win_frame {
                    n_same_frame_birth += 1;
                }
            }
            if long_lived {
                n_long_lived += 1;
            }
            if window_vel_touch {
                n_window_vel_touch += 1;
            }
            if vel_rewrite_after_birth {
                n_vel_rewrite_after_birth += 1;
            }
            println!(
                "  - 分歧#{di} f{wf}（{:#04x}->{:#04x}）槽 {slot}：窗→add#{} {win_label}@f{win_frame}／指纹→{fp_label}；出生 f{}（年龄 {} 帧）／连续在场 {continuous}／出生后速度重写 {vel_rewrite_after_birth}／窗 add 速度足迹 {}⇒ {}",
                dv.before,
                dv.after,
                dv.window_add,
                birth.unwrap_or(0),
                birth.map_or(0, |b| wf - b),
                if window_vel_touch {
                    "有（窗 add 动过这槽速度）"
                } else {
                    "无（窗 add 未碰这槽速度）"
                },
                if long_lived {
                    "长命破片成立（窗 add 之前出生、连续在场到墨帧）"
                } else {
                    "例外——照实登记"
                }
            );
        }
    }
    println!(
        "P286d ⑥ 分歧笔寿命普查：{} 分歧笔（槽歧义按候选槽各计一次）——长命成立 {n_long_lived}／窗 add 速度足迹有 {n_window_vel_touch}／出生后速度重写 {n_vel_rewrite_after_birth}／同帧出生 {n_same_frame_birth}；年龄 {}–{} 帧",
        divergents.len(),
        ages.iter().min().copied().unwrap_or(0),
        ages.iter().max().copied().unwrap_or(0)
    );

    // —— ⑦ 判定 ——
    println!(
        "★P286d 判定：{} 分歧笔（窗＝伞兵被击、指纹≠伞兵被击）中 {n_long_lived} 笔的长命破片读数成立——记录在窗 add 之前出生（年龄 {}–{} 帧）、连续在场到墨帧，窗划分（最近 add、无视槽位）的误归在寿命轴上实锤：墨坐的记录早于窗归给它的伞兵 add；【P286a】写指纹口径在寿命轴上成立。同速重写盲区（status 与速度都没变）对时间线不可见、照实登记（同【P286a】）；窗 add 速度足迹有／出生后速度重写的笔已逐笔点名",
        divergents.len(),
        ages.iter().min().copied().unwrap_or(0),
        ages.iter().max().copied().unwrap_or(0)
    );
}

/// 【P285a】排队①角度维——持管轨迹普查：49 个枪角里，有没有一条持管轨迹能把合并格放上记录位？
///
/// 【P284b】判了单发平移破坏性（挡一帧即世界混沌分岔），【P283g】判了墨侧三来源都差帧
/// 对齐，【P284b】排队的下一岔＝角度维（原话：「20 角库里换枪角」）。【P283c】的角库只有
/// 律用过的 20 种发射向量，量到严共现 0 视、最近 1（绿帧记录恰坐合并格下一行）——本批把
/// 问题拆成不依赖世界的纯几何一句：**枪管若持住一个枪角不放，那条轨迹的逐帧落点里有没有
/// 合并格？**
///
/// ★口径：持管飞行＝机器自己的 [`sabotage_domain::update_shells`]（steerable=1＋恒定枪角＝
/// 每帧从 [`sabotage_domain::SHELL_DELTA_TABLE`] 重钉、8 子步一帧——与游戏循环同一把积分
/// 器；【P261a】的重钉发现），从 [`sabotage_domain::muzzle_at`] 的枪口起跳，骑到机器自己
/// 宣布退休（x 回卷／y 穿顶）为止。49 个枪角各一条，落点逐帧记（行, 像素）。退休帧不落
/// 点——机器对退休记录跳过写回，它最后的可见位置就是上一帧的落点（不重记）。
///
/// ★持管族是扫瞄族的一个特例（真实世界枪角逐帧在动，本批不声称覆盖扫瞄族）；它给角度维
/// 一张几何参照图：整个扇面里哪些角**能**共位、哪些角连合并格的列都盖不住。三把尺全部
/// 用台账钉过的口径：严共位＝【P254a】「弹壳像素必须落在合并的那一格上」的几何（行==合并
/// 行∧列==合并列）；绿几何＝【P210a】行闸律（行==合并行+1∧列==合并列——扫描行闸认 L+1，
/// 【P283c】④ 绿帧现场 (116,20) 就是它）；近失窗＝【P159a】（行距≤4×列距≤2）。落点口径
/// ＝每帧运动切片后的记录位置，与【P283c】pre/post 账的活跃视同 ground（pre[i+1]==post[i]，
/// 发射帧 pre 不活跃不计——枪口本身不是边界视，两个合并格都离枪口行远，此差不影响读数）。
///
/// ★世界锚一条：W1 对照骑（行 22 律、词 `$0012`）复确认【P283c】全部 pin（死 5,632／槽 0
/// 发射 122（首 f0、末 f5,528）／严共现 0 视／ShellPixel 0 笔／绿帧记录 (116,20)），另加
/// 两把新尺——这条命枪管实际占过的枪角集合（49 角的世界子集），与 122 发发射向量→枪角的
/// 反查映射（【P283c】20 种的重推导；发射向量在 steerable=1 下不参与飞行【P261a】，反查
/// 只为把角库钉回 49 角坐标）。W2 侧本批不骑——普查是格几何、与世界无关；W2 对照 pin 由
/// 【P284b】复确认过，其壳墨 10 段（时间签名）是【P283g】的公开读数。
///
/// ★两种读数都是答案：持管族存在共位角 ⇒ 角度维非空，下一岔＝持角律＋合并帧对齐时机；
/// 持管族全空 ⇒ ★角度维在持管尺度为空——阈值①的壳墨路径（壳像素落在 L 行合并格）与扫描
/// 行闸（认 L+1）在持管尺度隔一行，【P283g】W2 壳墨 10 段证明扫瞄族能共位——49 角持管图
/// 从此是扫瞄族共位的几何参照系。
#[test]
#[ignore = "P285a 探针：角度维持管轨迹普查（49 角×2 格纯几何＋W1 对照骑 pin 复确认，约 20~60 s）"]
fn p285a_the_angle_dimension_census_asks_whether_any_held_barrel_seats_the_merge_cells() {
    /// W1 合并格：【P282a】/【P283c】台账钉住的 `$2F3C`。
    const WATCH_W1: u16 = 12_092;
    /// W2 合并格：【P283f】/【P283g】台账钉住的 `$3064`。
    const WATCH_W2: u16 = 12_388;
    /// W1 对照骑的死亡帧（【P282a】原读数，【P283a】/【P283c】/【P284b】复测）。
    const W1_DEATH: u32 = 5_632;
    /// W1 三闸同帧全绿那一帧（【P282a】原读数）。
    const W1_GREEN_FRAME: u32 = 5_275;
    /// W1 对照占用账的槽 0 发射数 pin（【P283c】/【P284b】钉过）。
    const W1_LAUNCHES: usize = 122;
    /// W1 发射向量 distinct 种数 pin（【P283c】：20 种）。
    const W1_LAUNCH_ANGLES: usize = 20;
    /// 近失窗（【P159a】口径）。
    const ROW_NEAR: i32 = 4;
    const COL_NEAR: i32 = 2;
    /// 单条轨迹的飞行上限帧——最浅的角也在 ~25 帧内退休，上限只是防空转。
    const FLIGHT_CAP: u32 = 128;

    /// 一个合并格：地址＋行表反推的（行, 列）。
    #[derive(Clone, Copy)]
    struct Cell {
        label: &'static str,
        addr: u16,
        row: u8,
        column: u8,
    }

    /// 一条持管轨迹：逐帧落点（帧, 行, 像素）＋逐帧 |Δy.hi|（首帧从枪口行起算）。
    struct Flight {
        angle: u8,
        points: Vec<(u32, u16, u16)>,
        steps: Vec<i32>,
    }

    /// 一条轨迹对一个合并格的三把尺。
    #[derive(Clone)]
    struct CellReading {
        /// 严共位帧（行==合并行∧列==合并列）。
        seat_frames: Vec<u32>,
        /// 绿几何帧（行==合并行+1∧列==合并列——【P210a】行闸认 L+1）。
        green_frames: Vec<u32>,
        /// 近失窗帧（【P159a】口径）。
        near_frames: Vec<u32>,
        /// 最近 max(行距, 列距) 与它的首至帧、当时的列差（带符号）。
        closest: i32,
        closest_at: u32,
        closest_col_gap: i32,
    }

    /// 行表反推（【P283c】同款）：地址落在哪个 HIRES 行、行内第几列。
    fn locate(label: &'static str, addr: u16) -> Cell {
        for row in 0..HIRES_ROWS {
            let base = hires_line(row as u8);
            if addr >= base && addr < base + 40 {
                return Cell {
                    label,
                    addr,
                    row: row as u8,
                    column: u8::try_from(addr - base).expect("行内列字节恒 < 40"),
                };
            }
        }
        panic!("{label}：{addr:#06x} 应落在某个 HIRES 行内");
    }

    /// 持管飞行：枪口起跳，steerable=1＋恒定枪角，机器自己的积分器骑到退休。
    fn held_flight(angle: u8) -> Flight {
        let muzzle = muzzle_at(angle).expect("aimable 角必有枪口");
        let vector = flight_vector(angle).expect("aimable 角必有速度向量");
        let mut shells = [Shell::default(); SHELL_SLOTS];
        shells[0] = Shell {
            active: 1,
            x: Fixed8x8::new(u8::try_from(muzzle.pixel).expect("枪口像素 < 256"), 0),
            y: Fixed8x8::new(u8::try_from(muzzle.row).expect("枪口行 < 256"), 0),
            dx: vector.dx,
            dy: vector.dy,
        };
        let mut points = Vec::new();
        let mut steps = Vec::new();
        let mut prev_row = i32::from(muzzle.row);
        let mut frame = 0u32;
        while shells[0].is_active() {
            update_shells(&mut shells, 1, angle);
            if !shells[0].is_active() {
                // 退休帧不记：机器跳过写回，最后可见位置＝上一帧落点。
                break;
            }
            let row = u16::from(shells[0].y.hi);
            points.push((frame, row, u16::from(shells[0].x.hi)));
            steps.push((i32::from(row) - prev_row).abs());
            prev_row = i32::from(row);
            frame += 1;
            assert!(
                frame < FLIGHT_CAP,
                "★角 {angle}：轨迹 {FLIGHT_CAP} 帧不退休——积分器或退休判据漂了"
            );
        }
        assert!(
            !points.is_empty(),
            "★角 {angle}：轨迹一笔不落——枪口即退休？"
        );
        Flight {
            angle,
            points,
            steps,
        }
    }

    /// 三把尺：严共位／绿几何（L+1 同列）／近失窗＋最近接近。
    fn read_flight(flight: &Flight, cell: &Cell) -> CellReading {
        let mut reading = CellReading {
            seat_frames: Vec::new(),
            green_frames: Vec::new(),
            near_frames: Vec::new(),
            closest: i32::MAX,
            closest_at: 0,
            closest_col_gap: 0,
        };
        for &(frame, row, pixel) in &flight.points {
            let row_gap = i32::from(row) - i32::from(cell.row);
            let col_gap = i32::from(x_pixel_to_column(pixel)) - i32::from(cell.column);
            let combined = row_gap.abs().max(col_gap.abs());
            if combined < reading.closest {
                reading.closest = combined;
                reading.closest_at = frame;
                reading.closest_col_gap = col_gap;
            }
            if row_gap == 0 && col_gap == 0 {
                reading.seat_frames.push(frame);
            }
            if row_gap == 1 && col_gap == 0 {
                reading.green_frames.push(frame);
            }
            if row_gap.abs() <= ROW_NEAR && col_gap.abs() <= COL_NEAR {
                reading.near_frames.push(frame);
            }
        }
        reading
    }

    /// 帧号序列 → 连续段（起, 止）——【P283e】/【P283g】同款尺。
    fn runs(frames: &[u32]) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = Vec::new();
        for &f in frames {
            match out.last_mut() {
                Some((_, last)) if *last + 1 == f => *last = f,
                _ => out.push((f, f)),
            }
        }
        out
    }

    // —— ① 格定位（行表反推，【P283c】同款）——
    let w1 = locate("W1", WATCH_W1);
    let w2 = locate("W2", WATCH_W2);
    assert_eq!(
        (w1.row, w1.column),
        (115, 20),
        "★W1 合并格应仍是行 115×列 20（【P283c】台账）——行表漂了"
    );
    assert_eq!(
        (w2.row, w2.column),
        (132, 20),
        "★W2 合并格应仍是行 132×列 20（本批首测，钉住防漂）"
    );

    // —— ② 持管轨迹普查：49 角×2 格 ——
    let flights: Vec<Flight> = aimable_angles().map(held_flight).collect();
    assert_eq!(
        flights.len(),
        usize::from(GUN_ANGLE_MAX) - usize::from(GUN_ANGLE_MIN) + 1,
        "★扇面应是 49 角（4..=52）——角库漂了"
    );
    let idx = |a: u8| usize::from(a) - usize::from(GUN_ANGLE_MIN);
    let readings_w1: Vec<CellReading> = flights.iter().map(|f| read_flight(f, &w1)).collect();
    let readings_w2: Vec<CellReading> = flights.iter().map(|f| read_flight(f, &w2)).collect();

    // 防空转：28 号角垂直 8 行/帧、x 恒 127、首帧落点 (148, 127)——bot 文件头
    // `the_flight_at_the_two_angle_extremes` 的公开读数；4 号右上、52 号左上镜像。
    let vertical = &flights[idx(28)];
    assert_eq!(
        vertical.points.first(),
        Some(&(0, 148, 127)),
        "★28 号角首帧落点应是 (148, 127)（文件头公开读数）——扇面几何漂了"
    );
    assert!(
        vertical.points.iter().all(|&(_, _, pixel)| pixel == 127),
        "★28 号角应垂直（x 恒 127）"
    );
    assert!(
        vertical.steps.iter().all(|&s| s == 8),
        "★28 号角应每帧 8 行（dy=1.0×8 子步）"
    );
    let right = flight_vector(4).expect("4 号角在库里");
    let left = flight_vector(52).expect("52 号角在库里");
    assert!(
        right.dx.as_i16() > 0 && right.dy.as_i16() > 0,
        "★4 号角应右上（dx>0, dy>0）"
    );
    assert!(
        left.dx.as_i16() < 0 && left.dy.as_i16() > 0,
        "★52 号角应左上（镜像）"
    );

    // —— ③ 世界锚：W1 对照骑（行 22 律），复确认【P283c】pin＋枪角占用新尺 ——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0012);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    game.arm_page_change_log();
    let mut pre: Vec<Shell> = Vec::new();
    let mut post: Vec<Shell> = Vec::new();
    let mut gun_angles: Vec<u8> = Vec::new();
    let mut shell_pixel_writes = 0usize;
    let mut green_record: Option<Shell> = None;
    let mut frame: u32 = 0;
    let death = loop {
        let (pre_shell, gun_angle) = {
            let snap = game.snapshot();
            (snap.shells[0], snap.current_gun_angle)
        };
        pre.push(pre_shell);
        gun_angles.push(gun_angle);
        let out = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        );
        let post_shell = game.snapshot().shells[0];
        post.push(post_shell);
        shell_pixel_writes += game
            .page()
            .page_changes()
            .iter()
            .filter(|c| c.addr == WATCH_W1 && c.writer == PageWriter::ShellPixel)
            .count();
        if frame == W1_GREEN_FRAME {
            green_record = Some(post_shell);
        }
        match out {
            Some(pc) => {
                assert_eq!(
                    pc, KEYLOOP,
                    "★W1：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                );
                assert_eq!(
                    frame, W1_DEATH,
                    "★W1：命变了——本批钉死在【P283c】台账原读数上"
                );
                break frame;
            }
            None => {
                frame += 1;
                assert!(frame < 20_000, "★W1：这条命在 20,000 帧内没死");
            }
        }
    };
    // 结构自证（【P283c】同款）：两本账每帧一条、含死亡帧；pre 帧间连续。
    assert_eq!(
        pre.len(),
        death as usize + 1,
        "★W1：tick 前账应每帧一条、含死亡帧"
    );
    assert_eq!(post.len(), pre.len(), "★W1：tick 后账应每帧一条");
    for i in 0..pre.len() - 1 {
        assert_eq!(
            pre[i + 1],
            post[i],
            "★W1：f{i} tick 前与上一帧 tick 后不连续——占用账漏了一笔"
        );
    }
    let launches: Vec<(u32, Shell)> = (0..pre.len())
        .filter(|&i| !pre[i].is_active() && post[i].is_active())
        .map(|i| (i as u32, post[i]))
        .collect();
    assert_eq!(
        launches.len(),
        W1_LAUNCHES,
        "★W1：槽 0 发射数应仍是 {W1_LAUNCHES}（【P283c】/【P284b】pin）"
    );
    assert_eq!(
        launches.first().map(|&(f, _)| f),
        Some(0),
        "★W1：首发应仍是 f0（【P284b】读数）"
    );
    assert_eq!(
        launches.last().map(|&(f, _)| f),
        Some(5_528),
        "★W1：末发应仍是 f5,528（【P284b】读数）"
    );
    // 发射向量 → 枪角反查表（49 角各一 (dx.raw, dy.raw)；steerable=1 下发射向量不参与
    // 飞行【P261a】，反查只为把【P283c】的角库钉回 49 角坐标）。
    let mut angle_of: BTreeMap<(u16, u16), Vec<u8>> = BTreeMap::new();
    for angle in aimable_angles() {
        let vector = flight_vector(angle).expect("aimable 角必有速度向量");
        angle_of
            .entry((vector.dx.raw(), vector.dy.raw()))
            .or_default()
            .push(angle);
    }
    let mut launch_tuples: BTreeMap<(u16, u16), usize> = BTreeMap::new();
    for &(_, shell) in &launches {
        let key = (shell.dx.raw(), shell.dy.raw());
        assert!(
            angle_of.contains_key(&key),
            "★W1：发射向量 {key:?} 在 49 角反查表外——表漂了"
        );
        *launch_tuples.entry(key).or_insert(0) += 1;
    }
    assert_eq!(
        launch_tuples.len(),
        W1_LAUNCH_ANGLES,
        "★W1：发射向量 distinct 种数应仍是 {W1_LAUNCH_ANGLES}（【P283c】pin）"
    );
    let launch_angles: BTreeSet<u8> = launch_tuples
        .keys()
        .flat_map(|key| angle_of[key].iter().copied())
        .collect();
    // 严共现（【P283c】口径：pre∪post、活跃、坐在合并格上）＋ShellPixel 写流 pin。
    let row_dist = |s: Shell| (i32::from(s.y.hi) - i32::from(w1.row)).abs();
    let col_dist =
        |s: Shell| (i32::from(x_pixel_to_column(u16::from(s.x.hi))) - i32::from(w1.column)).abs();
    let mut strict_views = 0usize;
    for (&p, &q) in pre.iter().zip(post.iter()) {
        if p.is_active() && row_dist(p) == 0 && col_dist(p) == 0 {
            strict_views += 1;
        }
        if q.is_active() && row_dist(q) == 0 && col_dist(q) == 0 {
            strict_views += 1;
        }
    }
    assert_eq!(
        strict_views, 0,
        "★W1：严共现应仍是 0 视（【P283c】pin）——非零就是世界漂移了"
    );
    assert_eq!(
        shell_pixel_writes, 0,
        "★W1：ShellPixel 写 $2F3C 应仍是 0 笔（【P283c】pin）"
    );
    // 绿帧现场 pin（【P283c】④）：记录恰坐合并格正下一行、同列——【P210a】行闸律。
    let green = green_record.expect("★W1：绿帧现场应已读下");
    assert!(
        green.is_active(),
        "★W1：绿帧 tick 后记录 0 应活着（【P283c】④）"
    );
    assert_eq!(
        (row_dist(green), col_dist(green)),
        (1, 0),
        "★W1：绿帧记录应仍恰坐合并格正下一行、同列（【P283c】④／【P210a】pin）"
    );
    // 枪角占用（新尺）：这条命枪管实际占过的角集合。契约含爆炸窗：explode_gun 在击毁
    // 倒计时把枪角停到 0（$6C06-$6C08——tracking writers 不拥有的唯一窗口，见
    // [`sabotage_domain::update_shells`] 契约），其余必须在 4..=52。
    let mut visited: BTreeSet<u8> = BTreeSet::new();
    visited.extend(gun_angles.iter().copied());
    let outside: Vec<u8> = visited
        .iter()
        .copied()
        .filter(|&a| a != 0 && !(4..=52).contains(&a))
        .collect();
    assert!(
        outside.is_empty(),
        "★W1：枪角占用有契约外值：{outside:?}（爆炸窗＝0，其余应 4..=52）"
    );
    let explode_frames: Vec<u32> = gun_angles
        .iter()
        .enumerate()
        .filter(|(_, &a)| a == 0)
        .map(|(i, _)| i as u32)
        .collect();
    let tracking: BTreeSet<u8> = visited
        .iter()
        .copied()
        .filter(|&a| (4..=52).contains(&a))
        .collect();

    // —— ④ 读数 ——
    println!(
        "P285a ① 格定位（行表反推，【P283c】同款）：W1 $2F3C＝行 {}×列 {}；W2 $3064＝行 {}×列 {}（两格同列 20）",
        w1.row, w1.column, w2.row, w2.column
    );
    println!(
        "P285a ② 持管轨迹普查（49 角，机器积分器 update_shells steerable=1 恒定枪角；落点＝每帧运动切片后的记录位置，退休帧不记）："
    );
    for (i, flight) in flights.iter().enumerate() {
        let muzzle = muzzle_at(flight.angle).expect("aimable 角必有枪口");
        let vector = flight_vector(flight.angle).expect("aimable 角必有速度向量");
        let mut step_set: BTreeSet<i32> = BTreeSet::new();
        step_set.extend(flight.steps.iter().copied());
        let r1 = &readings_w1[i];
        let r2 = &readings_w2[i];
        println!(
            "    角 {:2}：枪口 ({},{}) dx={:+} dy={:+}｜步距 {:?}｜飞 {} 帧｜W1 严{}绿{}近{} 最近{}｜W2 严{}绿{}近{} 最近{}",
            flight.angle,
            muzzle.pixel,
            muzzle.row,
            vector.dx.as_i16(),
            vector.dy.as_i16(),
            step_set.into_iter().collect::<Vec<_>>(),
            flight.points.len(),
            r1.seat_frames.len(),
            r1.green_frames.len(),
            r1.near_frames.len(),
            r1.closest,
            r2.seat_frames.len(),
            r2.green_frames.len(),
            r2.near_frames.len(),
            r2.closest,
        );
    }
    let seat_w1: Vec<u8> = (GUN_ANGLE_MIN..=GUN_ANGLE_MAX)
        .filter(|&a| !readings_w1[idx(a)].seat_frames.is_empty())
        .collect();
    let green_w1: Vec<u8> = (GUN_ANGLE_MIN..=GUN_ANGLE_MAX)
        .filter(|&a| !readings_w1[idx(a)].green_frames.is_empty())
        .collect();
    let near_w1: Vec<u8> = (GUN_ANGLE_MIN..=GUN_ANGLE_MAX)
        .filter(|&a| !readings_w1[idx(a)].near_frames.is_empty())
        .collect();
    let seat_w2: Vec<u8> = (GUN_ANGLE_MIN..=GUN_ANGLE_MAX)
        .filter(|&a| !readings_w2[idx(a)].seat_frames.is_empty())
        .collect();
    let green_w2: Vec<u8> = (GUN_ANGLE_MIN..=GUN_ANGLE_MAX)
        .filter(|&a| !readings_w2[idx(a)].green_frames.is_empty())
        .collect();
    let near_w2: Vec<u8> = (GUN_ANGLE_MIN..=GUN_ANGLE_MAX)
        .filter(|&a| !readings_w2[idx(a)].near_frames.is_empty())
        .collect();
    let col_w1: Vec<u8> = flights
        .iter()
        .filter(|f| {
            f.points
                .iter()
                .any(|&(_, _, pixel)| x_pixel_to_column(pixel) == w1.column)
        })
        .map(|f| f.angle)
        .collect();
    let col_w2: Vec<u8> = flights
        .iter()
        .filter(|f| {
            f.points
                .iter()
                .any(|&(_, _, pixel)| x_pixel_to_column(pixel) == w2.column)
        })
        .map(|f| f.angle)
        .collect();
    let best_w1 = (GUN_ANGLE_MIN..=GUN_ANGLE_MAX)
        .map(|a| (a, readings_w1[idx(a)].closest))
        .min_by_key(|&(_, c)| c);
    let best_w2 = (GUN_ANGLE_MIN..=GUN_ANGLE_MAX)
        .map(|a| (a, readings_w2[idx(a)].closest))
        .min_by_key(|&(_, c)| c);
    println!(
        "P285a ③ {} ${:04X}（行 {}×列 {}）持管三把尺：严共位 {} 角 {:?}；绿几何（L+1 同列）{} 角 {:?}；近失 {} 角；列 {} 覆盖 {} 角 {:?}；最近 max(行距,列距)={}（角 {:?}、首至 f{}、列差 {}）",
        w1.label,
        w1.addr,
        w1.row,
        w1.column,
        seat_w1.len(),
        seat_w1,
        green_w1.len(),
        green_w1,
        near_w1.len(),
        w1.column,
        col_w1.len(),
        col_w1,
        best_w1.map(|(_, c)| c).unwrap_or(-1),
        best_w1.map(|(a, _)| a),
        best_w1.map(|(a, _)| readings_w1[idx(a)].closest_at).unwrap_or(0),
        best_w1.map(|(a, _)| readings_w1[idx(a)].closest_col_gap).unwrap_or(0),
    );
    for &a in &green_w1 {
        println!(
            "P285a ③' W1 $2F3C 绿几何角 {a}：落点帧 {:?}（L+1 同列＝【P210a】行闸几何——扫描三闸帧的现场就是它）",
            runs(&readings_w1[idx(a)].green_frames)
        );
    }
    println!(
        "P285a ④ {} ${:04X}（行 {}×列 {}）持管三把尺：严共位 {} 角 {:?}；绿几何（L+1 同列）{} 角 {:?}；近失 {} 角；列 {} 覆盖 {} 角 {:?}；最近 max(行距,列距)={}（角 {:?}、首至 f{}、列差 {}）",
        w2.label,
        w2.addr,
        w2.row,
        w2.column,
        seat_w2.len(),
        seat_w2,
        green_w2.len(),
        green_w2,
        near_w2.len(),
        w2.column,
        col_w2.len(),
        col_w2,
        best_w2.map(|(_, c)| c).unwrap_or(-1),
        best_w2.map(|(a, _)| a),
        best_w2.map(|(a, _)| readings_w2[idx(a)].closest_at).unwrap_or(0),
        best_w2.map(|(a, _)| readings_w2[idx(a)].closest_col_gap).unwrap_or(0),
    );
    for &a in &seat_w2 {
        println!(
            "P285a ④' W2 $3064 严共位角 {a}：落点帧 {:?}（发射后第 3 个运动切片落点穿合并格——时机问题＝发射帧+2 能否对上合并帧）",
            runs(&readings_w2[idx(a)].seat_frames)
        );
    }
    println!(
        "P285a ⑤ 世界锚：W1 对照骑（行 22 律、词 $0012）pin 全复现——死 {death}／槽 0 发射 {}（首 f{}、末 f{}）／严共现 {strict_views} 视／ShellPixel {shell_pixel_writes} 笔／绿帧 f{W1_GREEN_FRAME} 记录恰坐 (L+1, 同列)；发射向量→枪角 {} 种（【P283c】pin 重推导）：{:?}；枪管 tracking 占过 {} 角（min {}、max {}——49 角的世界子集）；爆炸窗 {} 帧（枪角停 0，f{}..f{}——击毁倒计时尾）",
        launches.len(),
        launches.first().map(|&(f, _)| f).unwrap_or(0),
        launches.last().map(|&(f, _)| f).unwrap_or(0),
        launch_tuples.len(),
        launch_angles.iter().copied().collect::<Vec<_>>(),
        tracking.len(),
        *tracking.first().expect("tracking 占用非空"),
        *tracking.last().expect("tracking 占用非空"),
        explode_frames.len(),
        explode_frames.first().copied().unwrap_or(0),
        explode_frames.last().copied().unwrap_or(0),
    );
    // 交叉参照：20 个发射角的持管预测 vs 世界实测（世界是扫瞄飞行，持管预测是参照系）。
    let launch_seat: Vec<u8> = launch_angles
        .iter()
        .copied()
        .filter(|&a| !readings_w1[idx(a)].seat_frames.is_empty())
        .collect();
    let launch_green: Vec<u8> = launch_angles
        .iter()
        .copied()
        .filter(|&a| !readings_w1[idx(a)].green_frames.is_empty())
        .collect();
    let launch_near: Vec<u8> = launch_angles
        .iter()
        .copied()
        .filter(|&a| !readings_w1[idx(a)].near_frames.is_empty())
        .collect();
    println!(
        "P285a ⑥ 交叉参照：{} 个发射角在 W1 的持管预测——严共位 {} 角 {:?}、绿几何 {} 角 {:?}、近失 {} 角；世界实测严共现 {strict_views} 视（扫瞄飞行≠持管飞行，差值＝枪角逐帧移动的读法进判定）",
        launch_angles.len(),
        launch_seat.len(),
        launch_seat,
        launch_green.len(),
        launch_green,
        launch_near.len(),
    );

    // —— ⑤ ★判定（数据驱动）——
    if seat_w1.is_empty() && seat_w2.is_empty() {
        println!(
            "★P285a 判定：角度维持管尺度为空——49 角没有一条持管轨迹能把任一合并格放上记录位（W1 最近 {}＝角 {:?}、W2 最近 {}＝角 {:?}）；绿几何（L+1 同列）W1 {} 角／W2 {} 角可达、列 {} 覆盖 W1 {} 角／W2 {} 角——阈值①的壳墨路径（壳像素落在 L 行合并格）与扫描行闸（认 L+1）在持管尺度隔一行；【P283g】W2 壳墨 10 段（时间签名）证明扫瞄族能共位——49 角持管图是扫瞄族共位的几何参照系；下一岔＝扫瞄族共位的时刻表（或排队①其余轴）",
            best_w1.map(|(_, c)| c).unwrap_or(-1),
            best_w1.map(|(a, _)| a),
            best_w2.map(|(_, c)| c).unwrap_or(-1),
            best_w2.map(|(a, _)| a),
            green_w1.len(),
            green_w2.len(),
            w1.column,
            col_w1.len(),
            col_w2.len(),
        );
    } else {
        println!(
            "★P285a 判定：角度维非空——持管共位角 W1 {:?}（严共位帧 {:?}）／W2 {:?}（严共位帧 {:?}）——下一岔＝持角律＋合并帧对齐时机",
            seat_w1,
            seat_w1
                .iter()
                .map(|&a| runs(&readings_w1[idx(a)].seat_frames))
                .collect::<Vec<_>>(),
            seat_w2,
            seat_w2
                .iter()
                .map(|&a| runs(&readings_w2[idx(a)].seat_frames))
                .collect::<Vec<_>>(),
        );
    }
}

/// 【P284b】排队①(a''') 续篇——外科式单发平移：挡掉一帧扳机，平移停不停在这一发上？
///
/// 【P284a】判了整命相位平移破坏性：行 28 的齐射相位闸把一半「已坐在 ask 上」的帧挡掉，
/// 有效射率掉、合并事件本身被挪走、2／8 帧缺口失去参照物。本批换更小的尺——**只挡一帧**：
/// 行 29＝行 22 的参数＋挡帧旋钮（bot 文件 `SURGICAL_BLOCK_FRAME`）指到的那一帧扣不了
/// 扳机（冷却与节奏一位不动，那一发至少推迟一帧，其余帧的行为与行 22 完全相同）。两个问题：
/// ①**局部性**：挡帧那发推迟后，后续发次的日程动不动？【P283c】的 122 发／5,632 帧 ≈
///   46 帧一发——开火受瞄准闸约束，冷却闸很少绑定，理论上平移应停在这一发上；停不停得住
///   由两本发射账（对照／阻挡）逐发对照回答。
/// ②**世界结构**：挡帧世界在测量面（死亡帧＋三闸台账＋watch 台账）上与对照差多少？缺口
///   （最近破片×合并帧差帧，2／8 帧）动不动？
///
/// ★f0 不是拍脑袋：先骑对照占用账（槽 0 逐帧 pre/post 两本账，【P283c】模式），取**合并帧
/// 入口时刻的槽 0 住户**——green.0 前最后一发且退休帧 ≥ green.0（【P261a】槽 0＝真记录，
/// 绿帧测的就是这位住户）；挡的就是那一发。
///
/// ★两种读数都是答案：日程外科（只有一发移动、其余逐字节同）⇒ 单发尺有结构，缺口读数
/// 才有参照物；日程移动多发 ⇒ 帧轴有界——(a''') 在单发尺度也破坏，下一岔只剩角度维。
#[test]
#[ignore = "P284b 探针：外科式单发平移（两缺口世界×对照/阻挡×占用账，约 3~4 分钟）"]
fn p284b_the_surgical_single_shot_shift_asks_whether_the_shift_stays_on_one_shot() {
    const CAP: u32 = 20_000;
    /// `geometry_green` 的一条：`(帧, 地址, 槽, 墨亮不亮)`。
    type Green = (u32, u16, usize, bool);

    /// 写流槽账：槽 → 笔数（【P283g】同款）。
    fn slot_counts(writes: &[(u32, u8, u8, usize)]) -> BTreeMap<usize, u32> {
        let mut count: BTreeMap<usize, u32> = BTreeMap::new();
        for w in writes {
            *count.entry(w.3).or_insert(0) += 1;
        }
        count
    }

    /// tick 前／tick 后亮帧（watch 口径，【P280a】：tick 前＝入口闸在 merge 那一刻所见）。
    fn lit_frames(report: &P259bReport, post: bool) -> Vec<u32> {
        report
            .watch_frames
            .iter()
            .enumerate()
            .filter(|(_, (pre, p))| if post { *p != 0 } else { *pre != 0 })
            .map(|(i, _)| i as u32)
            .collect()
    }

    /// watch 台账结构自证（【P283g】同款）：每帧一条含死亡帧、tick 前字节帧间连续、
    /// 写流与 tick 前／后字节逐帧对得上。
    fn check_watch_ledger(label: &str, report: &P259bReport) {
        assert_eq!(
            report.watch_frames.len(),
            report.death as usize + 1,
            "★{label}：watch_frames 应每帧一条，含死亡帧"
        );
        for i in 1..report.watch_frames.len() {
            assert_eq!(
                report.watch_frames[i].0,
                report.watch_frames[i - 1].1,
                "★{label}：f{i} tick 前字节与上一帧 tick 后不连续——写流漏了一笔"
            );
        }
        let mut writes = report.watch_writes.iter();
        let mut current = writes.next();
        for (index, &(pre, post)) in report.watch_frames.iter().enumerate() {
            let frame = index as u32;
            let mut byte = pre;
            while let Some(&(wframe, before, after, _)) = current {
                assert!(
                    wframe >= frame,
                    "★{label}：写流帧号倒退：f{frame} 遇到 f{wframe}"
                );
                if wframe > frame {
                    break;
                }
                assert_eq!(
                    before, byte,
                    "★{label}：f{frame}：这笔写的 before 与上一笔／tick 前字节不连续"
                );
                byte = after;
                current = writes.next();
            }
            assert_eq!(post, byte, "★{label}：f{frame}：tick 后字节与写流对不上");
        }
        assert!(current.is_none(), "★{label}：有写落在帧程之外");
    }

    /// 一条世界的 pin 束（台账参照值）。
    #[derive(Clone, Copy)]
    struct WorldPin {
        label: &'static str,
        seed: u16,
        cell: u16,
        death: u32,
        green: Green,
        /// 写流总笔数 pin（【P283e】46／【P283g】116）
        expected_total: usize,
        /// 槽 0 发射数 pin（【P283c】钉过 122 发的那条世界才填）
        expected_launches: Option<usize>,
        /// 台账的最近破片×绿帧差帧（【P283e】2／【P283g】8）
        baseline_gap: u32,
    }

    /// 手动占用骑（【P283c】模式）：槽 0 逐帧 pre/post 两本账＋发射／退休帧号＋死亡帧。
    /// `death_pin` 钉对照命；阻挡命不钉（挡帧可能改命程）。
    fn occupancy_ride(
        seed: u16,
        law: BotLaw,
        death_pin: Option<u32>,
        label: &str,
    ) -> (Vec<Shell>, Vec<Shell>, Vec<u32>, Vec<u32>, u32) {
        let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(seed);
        state.law = Some(law);
        game.arm_page_change_log();
        let mut pre: Vec<Shell> = Vec::new();
        let mut post: Vec<Shell> = Vec::new();
        let mut frame: u32 = 0;
        let death = loop {
            pre.push(game.snapshot().shells[0]);
            let out = bot_ride_frame(
                &mut m,
                &mut game,
                &mut latch,
                &mut history,
                &mut state,
                frame,
                &mut NoTap,
            );
            post.push(game.snapshot().shells[0]);
            match out {
                Some(pc) => {
                    assert_eq!(
                        pc, KEYLOOP,
                        "★{label}：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                    );
                    if let Some(pin) = death_pin {
                        assert_eq!(frame, pin, "★{label}：命变了——本批钉死在台账原读数上");
                    }
                    break frame;
                }
                None => {
                    frame += 1;
                    assert!(frame < CAP, "★{label}：这条命在 {CAP} 帧内没死");
                }
            }
        };
        // 结构自证：两本账每帧一条、含死亡帧；pre 帧间连续（tick 是帧间唯一改动点）。
        assert_eq!(
            pre.len(),
            death as usize + 1,
            "★{label}：tick 前账应每帧一条、含死亡帧"
        );
        assert_eq!(post.len(), pre.len(), "★{label}：tick 后账应每帧一条");
        for i in 0..pre.len() - 1 {
            assert_eq!(
                pre[i + 1],
                post[i],
                "★{label}：f{i} tick 前与上一帧 tick 后不连续——占用账漏了一笔"
            );
        }
        let launches: Vec<u32> = (0..pre.len())
            .filter(|&i| !pre[i].is_active() && post[i].is_active())
            .map(|i| i as u32)
            .collect();
        let retires: Vec<u32> = (0..pre.len())
            .filter(|&i| pre[i].is_active() && !post[i].is_active())
            .map(|i| i as u32)
            .collect();
        assert!(
            launches.len().abs_diff(retires.len()) <= 1,
            "★{label}：槽 0 应占用／退休交替：{} 发、{} 退",
            launches.len(),
            retires.len()
        );
        (pre, post, launches, retires, death)
    }

    /// 一条世界的研究：对照骑（pin 复确认）＋对照占用账＋f0 选点＋阻挡骑（联合／占用两把尺）。
    /// 返回这条世界的判定行（进台账）。
    fn study(world: &WorldPin) -> String {
        let WorldPin {
            label,
            seed,
            cell,
            death,
            green,
            expected_total,
            expected_launches,
            baseline_gap,
        } = *world;
        // —— 对照骑：行 22＋watch，复确认 pin（【P283f】模式）——
        let control = p263_ride_joint(
            seed,
            aim_at_the_lowest_bomb_and_fire_only_when_aimed,
            CAP,
            Some(cell),
        );
        assert_eq!(
            control.death, death,
            "★{label} 对照骑的死亡帧必须仍是 {death}——漏斗漂了，本批读数失去参照"
        );
        assert_eq!(
            control.joint.geometry_green,
            vec![green],
            "★{label} 三闸同帧全绿必须仍是 {green:?}"
        );
        assert_eq!(
            control.watch_writes.len(),
            expected_total,
            "★{label} 写流总笔数必须仍是 {expected_total} 笔——漏斗漂了"
        );
        check_watch_ledger(label, &control);
        let control_shrapnel: Vec<u32> = control
            .watch_writes
            .iter()
            .filter(|w| w.3 == p252_slot(PageWriter::Shrapnel))
            .map(|w| w.0)
            .collect();
        let control_gap = control_shrapnel
            .iter()
            .min_by_key(|f| (*f).abs_diff(green.0))
            .map(|f| f.abs_diff(green.0));
        assert_eq!(
            control_gap,
            Some(baseline_gap),
            "★{label} 对照骑最近破片×绿帧差帧必须仍是 {baseline_gap} 帧——尺子本身漂了"
        );
        println!(
            "P284b {label} 对照骑（行 22）：死亡 {}｜绿帧 f{}｜格 ${cell:04X} 写流 {} 笔｜最近破片差 {} 帧——台账 pin 逐位复现",
            control.death,
            green.0,
            control.watch_writes.len(),
            baseline_gap
        );
        // —— 对照占用账：槽 0 逐帧两本账（【P283c】模式）——
        let (_, _, c_launch, c_retire, c_death) = occupancy_ride(
            seed,
            aim_at_the_lowest_bomb_and_fire_only_when_aimed,
            Some(death),
            label,
        );
        assert_eq!(
            c_death, death,
            "★{label} 占用账的死亡帧必须仍是 {death}——与联合骑同一条命"
        );
        if let Some(n) = expected_launches {
            assert_eq!(
                c_launch.len(),
                n,
                "★{label} 槽 0 发射数必须仍是 {n} 发（【P283c】台账）——占用账口径漂了"
            );
        }
        let steps: Vec<u32> = c_launch.windows(2).map(|w| w[1] - w[0]).collect();
        let (lo, hi) = match steps.iter().min().zip(steps.iter().max()) {
            Some((lo, hi)) => (*lo, *hi),
            None => (0, 0),
        };
        println!(
            "P284b {label} 对照占用账：死亡 {}｜槽 0 发射 {} 发｜首发 f{}｜末发 f{}｜发射间隔 {}~{} 帧",
            c_death,
            c_launch.len(),
            c_launch.first().copied().unwrap_or(u32::MAX),
            c_launch.last().copied().unwrap_or(u32::MAX),
            lo,
            hi
        );
        // —— f0 选点：合并帧入口时刻的槽 0 住户＝green.0 前最后一发、且退休帧 ≥ green.0
        // （【P261a】槽 0＝真记录，绿帧测的就是这位住户）——
        let f0 = (0..green.0).rev().find_map(|l| {
            let r = c_retire.iter().copied().find(|&r| r > l)?;
            (r >= green.0).then_some(l)
        });
        let Some(f0) = f0 else {
            let verdict = format!("{label}：合并帧入口时刻无槽 0 住户——挡无可挡，本世界没有参照物");
            println!("★P284b {verdict}");
            return verdict;
        };
        let f0_retire = c_retire.iter().copied().find(|&r| r > f0);
        println!(
            "P284b {label} 挡帧选点：f0 = f{f0}（合并帧入口时刻的槽 0 住户；该发对照退休帧 = {:?}，绿帧 f{}）",
            f0_retire, green.0
        );
        // —— 阻挡骑（联合口径）：行 29＋挡帧 f0，同一世界同一 watch 格 ——
        set_surgical_block_frame(f0);
        let blocked = std::panic::catch_unwind(|| {
            p263_ride_joint(
                seed,
                aim_at_the_lowest_bomb_and_fire_only_when_aimed_with_surgical_block,
                CAP,
                Some(cell),
            )
        });
        set_surgical_block_frame(u32::MAX);
        let Some(block) = blocked.ok() else {
            let verdict = format!(
                "{label}：行 29 挡帧联合骑没在 {CAP} 帧内给出可读的死亡（cap／开机／离开 MAIN 都可能）——记读数"
            );
            println!("★P284b {verdict}");
            return verdict;
        };
        check_watch_ledger(label, &block);
        // —— 阻挡占用账：同一挡帧，手动骑（槽 0 两本账）——
        set_surgical_block_frame(f0);
        let blocked_occupancy = std::panic::catch_unwind(|| {
            occupancy_ride(
                seed,
                aim_at_the_lowest_bomb_and_fire_only_when_aimed_with_surgical_block,
                None,
                label,
            )
        });
        set_surgical_block_frame(u32::MAX);
        let Some((_, _, b_launch, _, b_death)) = blocked_occupancy.ok() else {
            let verdict = format!("{label}：行 29 挡帧占用骑没在 {CAP} 帧内给出可读的死亡——记读数");
            println!("★P284b {verdict}");
            return verdict;
        };
        println!(
            "P284b {label} 阻挡占用账：死亡 {}（对照 {}）｜槽 0 发射 {} 发（对照 {} 发）｜首发 f{}｜末发 f{}",
            b_death,
            c_death,
            b_launch.len(),
            c_launch.len(),
            b_launch.first().copied().unwrap_or(u32::MAX),
            b_launch.last().copied().unwrap_or(u32::MAX)
        );
        // —— 日程尺：挡帧那发动不动、其余发动不动 ——
        let sched = if b_launch.len() != c_launch.len() {
            format!(
                "挡帧改变发射数（对照 {} 发 → 阻挡 {} 发）——世界已分岔（命程／日程都变了）",
                c_launch.len(),
                b_launch.len()
            )
        } else {
            let diffs: Vec<(u32, u32)> = c_launch
                .iter()
                .zip(b_launch.iter())
                .filter(|(a, b)| a != b)
                .map(|(a, b)| (*a, *b))
                .collect();
            match diffs.as_slice() {
                [] => "knob 没挡到任何帧——日程逐发相同（挡帧无效或 f0 不在发射窗内）".to_string(),
                [(a, b)] => format!(
                    "★日程外科 ✓：只有一发移动 f{a}→f{b}（{} 帧），其余 {} 发逐字节同",
                    b.saturating_sub(*a),
                    c_launch.len() - 1
                ),
                examples => format!(
                    "日程移动了 {} 发（前几例 {:?}）——局部性破坏",
                    diffs.len(),
                    &examples[..examples.len().min(5)]
                ),
            }
        };
        // —— 表面复制检查：测量面逐字节对照 ——
        let surface_same = block.death == control.death
            && block.joint.geometry_green == control.joint.geometry_green
            && block.watch_frames == control.watch_frames
            && block.watch_writes == control.watch_writes;
        println!(
            "P284b {label} 阻挡骑（行 29 挡 f{f0}）：死亡 {}｜落笔格 {}｜活槽 {}｜行绿 {}｜列绿 {}｜掩码绿 {}｜行列同帧 {}｜行列掩码 {}｜送墨 {}｜活到落笔 {}｜表面逐字节同对照 = {}",
            block.death,
            block.joint.cells,
            block.joint.status_live,
            block.joint.row_green,
            block.joint.col_green,
            block.joint.mask_green,
            block.joint.row_col_green,
            block.joint.row_col_mask_green,
            block.ink_events,
            block.ink_alive,
            surface_same
        );
        println!(
            "P284b {label} 阻挡骑三闸同帧全绿 (帧,地址,槽,墨) = {:?}（对照 = {green:?}）",
            block.joint.geometry_green
        );
        let block_counts = slot_counts(&block.watch_writes);
        println!(
            "P284b {label} 阻挡骑在对照合并格 ${cell:04X}：写流 {} 笔（对照 {} 笔）｜槽账 {:?}｜tick 前/后亮 {}/{}（对照 {}/{}）",
            block.watch_writes.len(),
            expected_total,
            block_counts,
            lit_frames(&block, false).len(),
            lit_frames(&block, true).len(),
            lit_frames(&control, false).len(),
            lit_frames(&control, true).len()
        );
        // —— 缺口尺：挡帧世界自己的槽 0 绿帧（不再跟进骑，保持单发尺度聚焦）——
        let greens: Vec<Green> = block
            .joint
            .geometry_green
            .iter()
            .copied()
            .filter(|g| g.2 == 0)
            .collect();
        let gap = if greens.is_empty() {
            format!(
                "挡帧世界无槽 0 三闸同帧全绿——平移把合并事件本身挪走了；对照的缺口（{baseline_gap} 帧）在这条世界没有参照物"
            )
        } else {
            let mut parts: Vec<String> = Vec::new();
            for (gf, gcell, _, _) in greens {
                if gcell == cell {
                    let shrapnel_frames: Vec<u32> = block
                        .watch_writes
                        .iter()
                        .filter(|w| w.3 == p252_slot(PageWriter::Shrapnel))
                        .map(|w| w.0)
                        .collect();
                    let near = shrapnel_frames
                        .iter()
                        .min_by_key(|f| (*f).abs_diff(gf))
                        .map(|f| f.abs_diff(gf));
                    parts.push(format!(
                        "缺口尺：挡帧世界绿帧 f{gf}（格同对照）最近破片差 {near:?} 帧（对照基线 {baseline_gap} 帧）"
                    ));
                } else {
                    parts.push(format!("绿帧移到 ${gcell:04X}——差帧尺在该格不适用"));
                }
            }
            parts.join("；")
        };
        let verdict = format!("{label}：{sched}｜表面同对照 = {surface_same}｜{gap}");
        println!("★P284b {verdict}");
        verdict
    }

    // —— 世界一：词 $0012 × 合并格 $2F3C（2 帧缺口，【P283e】台账；【P283c】122 发）——
    let v1 = study(&WorldPin {
        label: "$0012×$2F3C",
        seed: 0x0012,
        cell: 12_092,
        death: 5_632,
        green: (5_275, 12_092, 0, false),
        expected_total: 46,
        expected_launches: Some(122),
        baseline_gap: 2,
    });
    // —— 世界二：词 $0015 × 合并格 $3064（8 帧缺口，【P283g】台账）——
    let v2 = study(&WorldPin {
        label: "$0015×$3064",
        seed: 0x0015,
        cell: 12_388,
        death: 10_231,
        green: (4_964, 12_388, 0, false),
        expected_total: 116,
        expected_launches: None,
        baseline_gap: 8,
    });
    println!("★P284b 总判定：世界一 {v1}｜世界二 {v2}");
}

/// 【P284a】排队①(a''') 第一片——发射帧对齐搜索：破片×合并帧的缺口动不动？
///
/// 【P283e】/【P283g】把两个墨缺口的「破片×合并帧」距离钉成读数：`$2F3C`（词 `$0012`，
/// 绿帧 f5,275）最近破片写 f5,277 在合并帧后 **2** 帧（同帧 `$00->$80->$00` 自灭）；
/// `$3064`（词 `$0015`，绿帧 f4,964）最近破片写 f4,972 在合并帧后 **8** 帧。【P283g】判定：
/// 壳墨／破片墨／炸弹自画三个墨来源都差一次「帧对齐」。本批是 (a''') 的第一片：行 28＝
/// 行 22＋齐射相位闸（`frame % FIRE_COOLDOWN == 1`——节奏不变、发射帧整体平移到另一相位；
/// P257a 的相位族只在开环行跑过，带闸律第一次有相位行），骑两个缺口世界，用同一把差帧尺问：
/// **缺口动不动？**
///
/// ★复制检查（P257a 的教训——行 15 σ=0 是行 4 的整行副本，并排探针抓的）：若行 22 的自然
/// 齐射相位本来就是奇数，行 28 的闸一帧都没挡过，两骑在测量面上（死亡帧＋三闸台账＋watch 格
/// 台账）逐字节相同 ⇒「相位轴在这条世界上是空的」——与「缺口动了／没动」同列进判定。
///
/// ★守卫（复确认 pin，【P283f】模式）：两个世界的行 22 对照骑必须还读出台账钉住的死亡帧／
/// 三闸台账／写流槽账／最近破片差帧（2／8 帧）——漏斗漂了，本批读数就没有参照。
///
/// ★两种读数都是答案：相位世界出现候选（槽 0 三闸同帧全绿且墨亮）⇒ 下一批建机器侧证人
/// （`$6B06` 退役＋`$6B09 JSR $6B1D` 落地 pc 迹）；缺口没动（或相位轴为空）⇒ 搜索继续，
/// 下一岔是外科式单发平移／角度维。
#[test]
#[ignore = "P284a 探针：发射帧对齐搜索第一片（两缺口世界×对照/相位骑＋跟进尺，约 3~6 分钟）"]
fn p284a_the_launch_frame_parity_asks_whether_the_gap_moves() {
    const CAP: u32 = 20_000;
    /// `geometry_green` 的一条：`(帧, 地址, 槽, 墨亮不亮)`。
    type Green = (u32, u16, usize, bool);

    /// 帧号序列 → 连续段（起, 止）——【P283e】/【P283g】同款尺。
    fn runs(frames: &[u32]) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = Vec::new();
        for &f in frames {
            match out.last_mut() {
                Some((_, last)) if *last + 1 == f => *last = f,
                _ => out.push((f, f)),
            }
        }
        out
    }

    /// 写流槽账：槽 → 笔数（【P283g】同款）。
    fn slot_counts(writes: &[(u32, u8, u8, usize)]) -> BTreeMap<usize, u32> {
        let mut count: BTreeMap<usize, u32> = BTreeMap::new();
        for w in writes {
            *count.entry(w.3).or_insert(0) += 1;
        }
        count
    }

    /// tick 前／tick 后亮帧（watch 口径，【P280a】：tick 前＝入口闸在 merge 那一刻所见）。
    fn lit_frames(report: &P259bReport, post: bool) -> Vec<u32> {
        report
            .watch_frames
            .iter()
            .enumerate()
            .filter(|(_, (pre, p))| if post { *p != 0 } else { *pre != 0 })
            .map(|(i, _)| i as u32)
            .collect()
    }

    /// watch 台账结构自证（【P283g】同款）：每帧一条含死亡帧、tick 前字节帧间连续、
    /// 写流与 tick 前／后字节逐帧对得上。
    fn check_watch_ledger(label: &str, report: &P259bReport) {
        assert_eq!(
            report.watch_frames.len(),
            report.death as usize + 1,
            "★{label}：watch_frames 应每帧一条，含死亡帧"
        );
        for i in 1..report.watch_frames.len() {
            assert_eq!(
                report.watch_frames[i].0,
                report.watch_frames[i - 1].1,
                "★{label}：f{i} tick 前字节与上一帧 tick 后不连续——写流漏了一笔"
            );
        }
        let mut writes = report.watch_writes.iter();
        let mut current = writes.next();
        for (index, &(pre, post)) in report.watch_frames.iter().enumerate() {
            let frame = index as u32;
            let mut byte = pre;
            while let Some(&(wframe, before, after, _)) = current {
                assert!(
                    wframe >= frame,
                    "★{label}：写流帧号倒退：f{frame} 遇到 f{wframe}"
                );
                if wframe > frame {
                    break;
                }
                assert_eq!(
                    before, byte,
                    "★{label}：f{frame}：这笔写的 before 与上一笔／tick 前字节不连续"
                );
                byte = after;
                current = writes.next();
            }
            assert_eq!(post, byte, "★{label}：f{frame}：tick 后字节与写流对不上");
        }
        assert!(current.is_none(), "★{label}：有写落在帧程之外");
    }

    /// 一条世界的 pin 束（台账参照值）——成束是为了过 clippy 的 argument-count 限；
    /// 字段名与原参数名逐一对应，`study` 体一字未动。
    #[derive(Clone, Copy)]
    struct WorldPin {
        label: &'static str,
        seed: u16,
        cell: u16,
        death: u32,
        green: Green,
        /// 写流槽账 pin（组名, 写者, 笔数）
        expected_groups: &'static [(&'static str, &'static [PageWriter], u32)],
        /// 总笔数
        expected_total: usize,
        /// (tick 前亮帧, tick 后亮帧)（只钉台账有读数的世界）
        expected_lit: Option<(usize, usize)>,
        /// 台账的最近破片×绿帧差帧（【P283e】2／【P283g】8）
        baseline_gap: u32,
    }

    /// 一条世界的研究：对照骑（pin 复确认）＋相位骑（复制检查／跟进尺）。
    /// 返回这条世界的判定行（进台账）。
    fn study(world: &WorldPin) -> String {
        let WorldPin {
            label,
            seed,
            cell,
            death,
            green,
            expected_groups,
            expected_total,
            expected_lit,
            baseline_gap,
        } = *world;
        // —— 对照骑：行 22＋watch，复确认 pin（【P283f】模式）——
        let control = p263_ride_joint(
            seed,
            aim_at_the_lowest_bomb_and_fire_only_when_aimed,
            CAP,
            Some(cell),
        );
        assert_eq!(
            control.death, death,
            "★{label} 对照骑的死亡帧必须仍是 {death}——漏斗漂了，本批读数失去参照"
        );
        assert_eq!(
            control.joint.geometry_green,
            vec![green],
            "★{label} 三闸同帧全绿必须仍是 {green:?}"
        );
        assert_eq!(
            control.watch_writes.len(),
            expected_total,
            "★{label} 写流总笔数必须仍是 {expected_total} 笔——漏斗漂了"
        );
        let counts = slot_counts(&control.watch_writes);
        for (group, writers, n) in expected_groups {
            let got: u32 = writers
                .iter()
                .map(|w| counts.get(&p252_slot(*w)).copied().unwrap_or(0))
                .sum();
            assert_eq!(
                got, *n,
                "★{label} 写流 {group} 必须仍是 {n} 笔（实测 {got}）——漏斗漂了"
            );
        }
        let control_pre = lit_frames(&control, false);
        let control_post = lit_frames(&control, true);
        if let Some((pre_n, post_n)) = expected_lit {
            assert_eq!(
                control_pre.len(),
                pre_n,
                "★{label} tick 前亮帧数必须仍是 {pre_n}"
            );
            assert_eq!(
                control_post.len(),
                post_n,
                "★{label} tick 后亮帧数必须仍是 {post_n}"
            );
        }
        check_watch_ledger(label, &control);
        // 对照骑自己的最近破片×绿帧差帧必须复现台账基线——这把尺本身也要复确认
        // （否则「缺口动了」没有参照）。
        let control_shrapnel: Vec<u32> = control
            .watch_writes
            .iter()
            .filter(|w| w.3 == p252_slot(PageWriter::Shrapnel))
            .map(|w| w.0)
            .collect();
        let control_gap = control_shrapnel
            .iter()
            .min_by_key(|f| (*f).abs_diff(green.0))
            .map(|f| f.abs_diff(green.0));
        assert_eq!(
            control_gap,
            Some(baseline_gap),
            "★{label} 对照骑最近破片×绿帧差帧必须仍是 {baseline_gap} 帧——尺子本身漂了"
        );
        println!(
            "P284a {label} 对照骑（行 22）：死亡 {}｜绿帧 f{}｜格 ${cell:04X} 写流 {} 笔｜tick 前/后亮 {}/{}｜最近破片差 {} 帧——台账 pin 逐位复现",
            control.death,
            green.0,
            control.watch_writes.len(),
            control_pre.len(),
            control_post.len(),
            baseline_gap
        );

        // —— 相位骑：行 28，同一世界同一 watch 格 ——
        let shifted = std::panic::catch_unwind(|| {
            p263_ride_joint(
                seed,
                aim_at_the_lowest_bomb_and_fire_only_when_aimed_odd_parity,
                CAP,
                Some(cell),
            )
        });
        let Some(parity) = shifted.ok() else {
            let verdict = format!(
                "{label}：行 28 相位骑没在 {CAP} 帧内给出可读的死亡（cap／开机／离开 MAIN 都可能）——记读数"
            );
            println!("★P284a {verdict}");
            return verdict;
        };
        check_watch_ledger(label, &parity);
        // 复制检查：测量面逐字节相同 ⇒ 这条世界的自然齐射相位本来就是 δ，
        // 相位闸一帧没挡——相位轴在这条世界上为空（P257a 的教训）。
        if parity.death == control.death
            && parity.joint.geometry_green == control.joint.geometry_green
            && parity.watch_frames == control.watch_frames
            && parity.watch_writes == control.watch_writes
        {
            let verdict = format!(
                "{label}：行 28 ≡ 行 22（死亡帧／三闸台账／watch 台账逐字节同）——自然齐射相位本来就是奇数，相位闸一帧没挡；相位轴在这条世界上为空"
            );
            println!("★P284a {verdict}");
            return verdict;
        }
        // —— 相位世界读数（普查一句话，【P283f】同款）——
        println!(
            "P284a {label} 相位骑（行 28）：死亡 {}｜落笔格 {}｜活槽 {}｜行绿 {}｜列绿 {}｜掩码绿 {}｜行列同帧 {}｜三闸全绿 {}｜送墨 {}｜活到落笔 {}",
            parity.death,
            parity.joint.cells,
            parity.joint.status_live,
            parity.joint.row_green,
            parity.joint.col_green,
            parity.joint.mask_green,
            parity.joint.row_col_green,
            parity.joint.row_col_mask_green,
            parity.ink_events,
            parity.ink_alive
        );
        println!(
            "P284a {label} 相位骑三闸同帧全绿 (帧,地址,槽,墨) = {:?}（对照 = {green:?}）",
            parity.joint.geometry_green
        );
        let parity_counts = slot_counts(&parity.watch_writes);
        println!(
            "P284a {label} 相位骑在对照合并格 ${cell:04X}：写流 {} 笔（对照 {} 笔）｜槽账 {:?}｜tick 前/后亮 {}/{}（对照 {}/{}）",
            parity.watch_writes.len(),
            expected_total,
            parity_counts,
            lit_frames(&parity, false).len(),
            lit_frames(&parity, true).len(),
            control_pre.len(),
            control_post.len()
        );

        // —— 跟进尺：相位世界自己的槽 0 绿格（探针有上限，至多跟 2 条）——
        let greens: Vec<Green> = parity
            .joint
            .geometry_green
            .iter()
            .copied()
            .filter(|g| g.2 == 0)
            .collect();
        if greens.is_empty() {
            let verdict = format!(
                "{label}：相位世界没有槽 0 三闸同帧全绿——相位平移把合并事件本身挪走了；对照的缺口（{baseline_gap} 帧）在这条世界没有参照物"
            );
            println!("★P284a {verdict}");
            return verdict;
        }
        let mut candidates: Vec<Green> = Vec::new();
        let mut gaps: Vec<u32> = Vec::new();
        for g in greens.iter().take(2) {
            let (gf, gcell, _, gink) = *g;
            if gink {
                candidates.push(*g);
            }
            let follow = std::panic::catch_unwind(|| {
                p263_ride_joint(
                    seed,
                    aim_at_the_lowest_bomb_and_fire_only_when_aimed_odd_parity,
                    CAP,
                    Some(gcell),
                )
            })
            .ok();
            let Some(follow) = follow else {
                println!(
                    "P284a {label} 绿帧 f{gf} 格 ${gcell:04X} 的跟进骑没在 {CAP} 帧内给出可读的死亡——记读数"
                );
                continue;
            };
            let pre = lit_frames(&follow, false);
            let post = lit_frames(&follow, true);
            let pre_segs = runs(&pre);
            let post_segs = runs(&post);
            println!(
                "P284a {label} 绿帧 f{gf} 格 ${gcell:04X}：tick 前亮 {} 帧（共 {} 段，至多列 64 段）{:?}｜tick 后亮 {} 帧（共 {} 段）{:?}",
                pre.len(),
                pre_segs.len(),
                &pre_segs[..pre_segs.len().min(64)],
                post.len(),
                post_segs.len(),
                &post_segs[..post_segs.len().min(64)]
            );
            let follow_counts = slot_counts(&follow.watch_writes);
            for (&slot, &n) in &follow_counts {
                let frames: Vec<u32> = follow
                    .watch_writes
                    .iter()
                    .filter(|w| w.3 == slot)
                    .map(|w| w.0)
                    .collect();
                println!(
                    "P284a {label} f{gf} 格 ${gcell:04X} 写槽 {slot}（{:?}）：共 {n} 笔，帧段 {:?}",
                    PageWriter::ALL[slot],
                    runs(&frames)
                );
            }
            let nearest = |writer: PageWriter| {
                follow
                    .watch_writes
                    .iter()
                    .filter(|w| w.3 == p252_slot(writer))
                    .map(|w| w.0)
                    .min_by_key(|f| (*f).abs_diff(gf))
                    .map(|f| (f, f.abs_diff(gf)))
            };
            let shell_near = nearest(PageWriter::ShellPixel);
            let shrap_near = nearest(PageWriter::Shrapnel);
            let shrapnel_frames: Vec<u32> = follow
                .watch_writes
                .iter()
                .filter(|w| w.3 == p252_slot(PageWriter::Shrapnel))
                .map(|w| w.0)
                .collect();
            let shell_frames: Vec<u32> = follow
                .watch_writes
                .iter()
                .filter(|w| w.3 == p252_slot(PageWriter::ShellPixel))
                .map(|w| w.0)
                .collect();
            println!(
                "P284a {label} 差帧尺：绿帧 f{gf}（墨亮={gink}）——最近破片写 {:?}（差 {:?} 帧，对照基线 {baseline_gap} 帧）；破片在绿帧本身写过这格={}；最近壳墨写 {:?}（差 {:?} 帧）；壳墨在绿帧本身写过这格={}",
                shrap_near.map(|(f, _)| f),
                shrap_near.map(|(_, d)| d),
                shrapnel_frames.contains(&gf),
                shell_near.map(|(f, _)| f),
                shell_near.map(|(_, d)| d),
                shell_frames.contains(&gf)
            );
            if let Some((_, d)) = shrap_near {
                gaps.push(d);
            }
            let bomb_writes: Vec<(u32, String)> = follow
                .watch_writes
                .iter()
                .filter(|w| {
                    w.3 == p252_slot(PageWriter::BombDraw)
                        || w.3 == p252_slot(PageWriter::BombErase)
                })
                .map(|w| (w.0, format!("{:02X}->{:02X}", w.1, w.2)))
                .collect();
            println!(
                "P284a {label} 绿帧 f{gf} 本帧现场：watch (tick 前, tick 后)={:?}｜本帧写流={:?}",
                follow.watch_frames[gf as usize],
                follow
                    .watch_writes
                    .iter()
                    .filter(|w| w.0 == gf)
                    .map(|w| (w.1, w.2, PageWriter::ALL[w.3]))
                    .collect::<Vec<_>>()
            );
            println!("P284a {label} 炸弹自己对这一格的写 = {bomb_writes:?}");
            if gink {
                println!(
                    "★★P284a {label} 候选！槽 0 三闸同帧全绿且墨亮 = {g:?}——下一批建机器侧证人（$6B06 退役＋$6B09 JSR $6B1D 落地 pc 迹）"
                );
            }
        }
        if greens.len() > 2 {
            println!(
                "P284a {label} …另有 {} 条槽 0 绿条目未跟进（探针有上限）",
                greens.len() - 2
            );
        }
        // —— 判定 ——
        let verdict = if !candidates.is_empty() {
            format!(
                "{label}：★出现候选！{} 条槽 0 三闸同帧全绿且墨亮 = {candidates:?}——下一批建机器侧证人",
                candidates.len()
            )
        } else if gaps.is_empty() {
            format!(
                "{label}：相位世界的绿帧格都没有破片写（缺口无参照）——记读数；对照基线 {baseline_gap} 帧"
            )
        } else {
            let best = gaps.iter().copied().min().unwrap_or(0);
            let moved = if best < baseline_gap {
                "缺口动了（缩小）"
            } else if best == baseline_gap {
                "缺口没动（与基线同）"
            } else {
                "缺口变大了"
            };
            format!(
                "{label}：无候选；最近破片×绿帧差帧 = {gaps:?}（对照基线 {baseline_gap} 帧）——{moved}"
            )
        };
        println!("★P284a {verdict}");
        verdict
    }

    // —— 世界一：词 $0012 × 合并格 $2F3C（2 帧缺口，【P283e】台账）——
    let v1 = study(&WorldPin {
        label: "$0012×$2F3C",
        seed: 0x0012,
        cell: 12_092,
        death: 5_632,
        green: (5_275, 12_092, 0, false),
        expected_groups: &[
            ("破片", &[PageWriter::Shrapnel], 44),
            (
                "炸弹自己（画＋擦）",
                &[PageWriter::BombDraw, PageWriter::BombErase],
                2,
            ),
            ("壳墨", &[PageWriter::ShellPixel], 0),
            ("无主", &[PageWriter::Untagged], 0),
        ],
        expected_total: 46,
        expected_lit: None,
        baseline_gap: 2,
    });
    // —— 世界二：词 $0015 × 合并格 $3064（8 帧缺口，【P283g】台账）——
    let v2 = study(&WorldPin {
        label: "$0015×$3064",
        seed: 0x0015,
        cell: 12_388,
        death: 10_231,
        green: (4_964, 12_388, 0, false),
        expected_groups: &[
            ("壳墨", &[PageWriter::ShellPixel], 28),
            ("破片", &[PageWriter::Shrapnel], 84),
            ("炸弹画", &[PageWriter::BombDraw], 2),
            ("炸弹擦", &[PageWriter::BombErase], 2),
            ("无主", &[PageWriter::Untagged], 0),
        ],
        expected_total: 116,
        expected_lit: Some((53, 53)),
        baseline_gap: 8,
    });
    println!("★P284a 总判定：世界一 {v1}｜世界二 {v2}");
}

/// 【P283f】排队①★新岔兑现——`$3064` 两世界对照：【P283f】的普查在词 `$0015` 骑出
/// `(f4,964, $3064, 槽 0, 墨暗)`——与【P280a】缺口一（`$0005` × 行 22、f4,838、`$3064`、
/// 死 10,483）**同址**；复现格是结构常数的假设第一次有跨世界样本。本批把【P282a】/【P280a】
/// 的「先问」尺原样挂到 `$0015` 侧：这一格在这一世界里哪些帧亮、写流四槽账什么形状、
/// f4,964 合并那一刻什么现场、距最近亮帧多远——与【P280a】台账参考值逐轴对照。
///
/// ★关键判别问：`$3064` 的缺口签名在 `$0015` 侧是**时间**还是**空间**——`$0005` 侧壳墨
/// 20 笔／9 帧段（弹壳来过、没在合并帧＝时间缺口）；`$2F3C`（`$0012` 侧）壳墨 0 笔
/// （弹壳路径从没来过＝空间缺口）。`$0015` 侧壳墨几笔，把 `$3064` 钉进哪一种签名，
/// 就是本批的核心读数。
///
/// ★守卫三枚（防空转，【P280a】原样）：death == 10,231（【P283f】普查原读数）；
/// `geometry_green` 恰是 `(4964, $3064, 0, false)` 那一条；写流非空。结构一致性（仪表自证，
/// 【P280a】同款含那次跳过环修后的写法）：帧数 = death + 1；tick 前字节帧间连续；每笔写
/// before == 上一笔 after（首笔 == 该帧 tick 前字节）；tick 后 == 写流累计。
#[test]
#[ignore = "P283g 探针：$3064 两世界对照——先问尺挂 $0015 侧（一条命，约 12~25 s）"]
fn p283g_the_recurring_gap_cell_asks_the_second_world_about_3064() {
    /// f4,964 的合并格：`$3064`（词 `$0015` × 行 22 长命的 geometry_green 唯一条目，
    /// 与【P280a】缺口一同址）。
    const WATCH: u16 = 12388;
    /// 这条命的死亡帧（【P283f】普查原读数）。
    const DEATH: u32 = 10_231;
    /// 三闸同帧全绿那一帧（【P283f】普查原读数）。
    const GREEN_FRAME: u32 = 4964;
    let r = p263_ride_joint(
        0x0015,
        aim_at_the_lowest_bomb_and_fire_only_when_aimed,
        20_000,
        Some(WATCH),
    );
    // —— 守卫三枚（防空转）：这条命必须是【P283f】原读数的那条，watch 钩子不许空转 ——
    assert_eq!(
        r.death, DEATH,
        "命变了：本探针钉死在【P283f】的普查原读数上"
    );
    assert_eq!(
        r.joint.geometry_green,
        vec![(GREEN_FRAME, WATCH, 0, false)],
        "geometry_green 不再是【P283f】那一条"
    );
    assert!(
        !r.watch_writes.is_empty(),
        "这一格的写流是空的——watch 钩子在空转"
    );
    // —— 结构一致性（仪表自证，【P280a】同款）——
    assert_eq!(
        r.watch_frames.len(),
        DEATH as usize + 1,
        "watch_frames 应每帧一条，含死亡帧"
    );
    for i in 1..r.watch_frames.len() {
        assert_eq!(
            r.watch_frames[i].0,
            r.watch_frames[i - 1].1,
            "f{i}：tick 前字节与上一帧 tick 后不连续——写流漏了一笔"
        );
    }
    let mut writes = r.watch_writes.iter();
    let mut current = writes.next();
    for (index, &(pre, post)) in r.watch_frames.iter().enumerate() {
        let frame = index as u32;
        let mut byte = pre;
        while let Some(&(wframe, before, after, _)) = current {
            assert!(wframe >= frame, "写流帧号倒退：f{frame} 遇到 f{wframe}");
            if wframe > frame {
                break;
            }
            assert_eq!(
                before, byte,
                "f{frame}：这笔写的 before 与上一笔／tick 前字节不连续"
            );
            byte = after;
            current = writes.next();
        }
        assert_eq!(post, byte, "f{frame}：tick 后字节与写流对不上");
    }
    assert!(current.is_none(), "有写落在帧程之外");
    // —— 读数（进台账，【P280a】同款）——
    /// 帧号序列 → 连续段（起, 止）。
    fn runs(frames: &[u32]) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = Vec::new();
        for &f in frames {
            match out.last_mut() {
                Some((_, last)) if *last + 1 == f => *last = f,
                _ => out.push((f, f)),
            }
        }
        out
    }
    let show = |label: &str, frames: &[u32]| {
        let segs = runs(frames);
        println!(
            "P283g {label}亮帧：共 {} 帧｜首 {:?}｜末 {:?}｜段（至多列 64 段，共 {} 段）{:?}",
            frames.len(),
            frames.first(),
            frames.last(),
            segs.len(),
            &segs[..segs.len().min(64)]
        );
    };
    let pre_lit: Vec<u32> = r
        .watch_frames
        .iter()
        .enumerate()
        .filter(|(_, (pre, _))| *pre != 0)
        .map(|(i, _)| i as u32)
        .collect();
    let post_lit: Vec<u32> = r
        .watch_frames
        .iter()
        .enumerate()
        .filter(|(_, (_, post))| *post != 0)
        .map(|(i, _)| i as u32)
        .collect();
    show("tick 前（入口闸口径）", &pre_lit);
    show("tick 后（本帧擦／画遍之后）", &post_lit);
    println!(
        "P283g f{GREEN_FRAME}（三闸同帧全绿）本帧：watch (tick 前, tick 后)={:?}｜geometry_green 口径墨亮=false｜本帧写流={:?}",
        r.watch_frames[GREEN_FRAME as usize],
        r.watch_writes
            .iter()
            .filter(|w| w.0 == GREEN_FRAME)
            .collect::<Vec<_>>()
    );
    for (label, frames) in [("tick 前", &pre_lit), ("tick 后", &post_lit)] {
        println!(
            "P283g f{GREEN_FRAME} 距最近亮帧（{label}口径）＝{:?}",
            frames.iter().map(|f| f.abs_diff(GREEN_FRAME)).min()
        );
    }
    let mut count: BTreeMap<usize, u32> = BTreeMap::new();
    for w in &r.watch_writes {
        *count.entry(w.3).or_insert(0) += 1;
    }
    for (&slot, &n) in &count {
        let frames: Vec<u32> = r
            .watch_writes
            .iter()
            .filter(|w| w.3 == slot)
            .map(|w| w.0)
            .collect();
        println!(
            "P283g 写流槽 {slot}（{:?}）：共 {n} 笔，帧段 {:?}",
            PageWriter::ALL[slot],
            runs(&frames)
        );
    }
    let shell_frames: Vec<u32> = r
        .watch_writes
        .iter()
        .filter(|w| w.3 == p252_slot(PageWriter::ShellPixel))
        .map(|w| w.0)
        .collect();
    let shrapnel_frames: Vec<u32> = r
        .watch_writes
        .iter()
        .filter(|w| w.3 == p252_slot(PageWriter::Shrapnel))
        .map(|w| w.0)
        .collect();
    let bomb_writes: Vec<(u32, String, PageWriter)> = r
        .watch_writes
        .iter()
        .filter(|w| {
            w.3 == p252_slot(PageWriter::BombErase) || w.3 == p252_slot(PageWriter::BombDraw)
        })
        .map(|w| {
            (
                w.0,
                format!("{:02X}->{:02X}", w.1, w.2),
                PageWriter::ALL[w.3],
            )
        })
        .collect();
    println!("P283g 炸弹自己对这一格的写（帧, before→after, 写者）＝{bomb_writes:?}");
    // —— ★破片×合并帧（【P283e】尺）——
    let nearest = shrapnel_frames
        .iter()
        .min_by_key(|f| (*f).abs_diff(GREEN_FRAME))
        .copied();
    println!(
        "P283g 破片×合并帧：破片写 {} 笔；离绿帧 f{GREEN_FRAME} 最近的破片写＝{nearest:?}（差 {} 帧）；破片在绿帧本身写过这格＝{}",
        shrapnel_frames.len(),
        nearest.map(|f| f.abs_diff(GREEN_FRAME)).unwrap_or(0),
        shrapnel_frames.contains(&GREEN_FRAME)
    );
    // —— ★两世界对照（【P280a】台账参考值硬编码，本批计算值并列打印）——
    let n_shell = shell_frames.len();
    let n_shrapnel = shrapnel_frames.len();
    let n_bomb_draw = count
        .get(&p252_slot(PageWriter::BombDraw))
        .copied()
        .unwrap_or(0);
    let n_bomb_erase = count
        .get(&p252_slot(PageWriter::BombErase))
        .copied()
        .unwrap_or(0);
    let others =
        r.watch_writes.len() - n_shell - n_shrapnel - n_bomb_draw as usize - n_bomb_erase as usize;
    println!(
        "P283g 两世界对照（$3064）：$0005 侧（【P280a】台账）＝亮帧 57/57（首 f145／f144、末 f10395／f10394）、ShellPixel 20 笔／9 段、Shrapnel 98 笔／52 段（不去重）、BombDraw 2（f4838 00->E0／f10379 00->80）、BombErase 2（f4839 E0->00／f10380 80->00）；$0015 侧（本批算）＝亮帧 {} / {}（首 {:?}／{:?}）、ShellPixel {} 笔、Shrapnel {} 笔、BombDraw {} 笔、BombErase {} 笔、其余写者 {} 笔",
        pre_lit.len(),
        post_lit.len(),
        pre_lit.first(),
        post_lit.first(),
        n_shell,
        n_shrapnel,
        n_bomb_draw,
        n_bomb_erase,
        others
    );
    let lit_note = if pre_lit.contains(&GREEN_FRAME) {
        format!(
            "f{GREEN_FRAME} 合并那一刻（tick 前口径）其实是亮的（{:02X}）——geometry_green 的暗与 watch 打架，先查这个",
            r.watch_frames[GREEN_FRAME as usize].0
        )
    } else {
        format!(
            "f{GREEN_FRAME} 合并那一刻（tick 前口径）这一格是暗的（{:02X}）；整条命 tick 前亮帧共 {} 帧——入口闸从未在三闸全绿的时刻看见这一格有墨",
            r.watch_frames[GREEN_FRAME as usize].0,
            pre_lit.len()
        )
    };
    let shell_note = if shell_frames.is_empty() {
        "ShellPixel（弹壳墨）整条命一笔都没写过这一格——空间缺口签名（$2F3C 同款）".to_string()
    } else {
        format!(
            "ShellPixel 写过这一格 {} 笔，帧段 {:?}",
            shell_frames.len(),
            runs(&shell_frames)
        )
    };
    println!("★P283g 判定：{shell_note}；{lit_note}");
}

/// 【P251a】the retraction, quoted from the listing: the scan's entry **is** a branch on the
/// merge, for both sprite bytes. This is the line 【P250a】 did not read before concluding that
/// `lit_before` was only the domain's business — and it is why the two addresses the funnel
/// names ([`P251_DARK_ENTRY_PC`] the test, [`P251_SCAN_CALL_PC`] the call) are load-bearing
/// rather than decoration.
#[test]
fn p251a_the_scan_entry_is_a_branch_on_the_merge_in_the_listing() {
    let l = listing();
    let asked = "p251a scan entry gate";
    // left sprite byte: merge, compare against the sprite, branch over the call when dark
    assert!(l.at(0x6AA5, asked).is("STA", "($7D),Y"));
    assert!(l.at(0x6AA7, asked).is("CMP", "$6BCE,X"));
    assert!(l.at(P251_DARK_ENTRY_PC, asked).is("BEQ", "$6AAF"));
    assert!(l.at(P251_SCAN_CALL_PC, asked).is("JSR", "$6AC9"));
    // right sprite byte: the same three lines with the other table byte and the other entry
    assert!(l.at(0x6AB5, asked).is("STA", "($7D),Y"));
    assert!(l.at(0x6AB7, asked).is("CMP", "$6BCF,X"));
    assert!(l.at(0x6ABA, asked).is("BEQ", "$6ABF"));
    assert!(l.at(0x6ABC, asked).is("JSR", "$6ACF"));
    // and the call target really is the scan, whose first job is to publish $7C
    assert!(l.at(0x6AC9, asked).is("LDA", "$6BCE,X"));
    assert!(l.at(0x6AD2, asked).is("STA", "$7C"));
}

// ──────────────────────────────────────────────────────────────────────────────
// 【P252a】谁在一颗下落炸弹底下的字节上留过墨
// ──────────────────────────────────────────────────────────────────────────────

/// [`PageWriter`] 的格数——两本账数组的长度，也是【P240a】那本写入者名册的格数。
const PAGE_WRITER_SLOTS: usize = PageWriter::ALL.len();

/// 把一枚 [`PageWriter`] 折成数组下标；名册里没有的写者直接响，不静默落格。
fn p252_slot(writer: PageWriter) -> usize {
    PageWriter::ALL
        .iter()
        .position(|&named| named == writer)
        .expect("every drawer is in PageWriter::ALL")
}

/// 【P252a】把【P251a】那条读数往下游追一句：608 个 merge 字节里只有 1 个是亮的 ——
/// 那 608 个字节（以及击杀真正要读的、每个 merge 字节**正下方**那一行的同列字节）
/// 在页面自己的写入者账 [`Screen::last_writer_at`] 上分别是谁的墨。
///
/// 三本账各自只回答一个问题：
///
/// * [`Self::inked_by`] —— armed 绘制遍**准备落笔**的那些字节，帧首页面上「上一个写这个字节的画手」是谁；
/// * [`Self::inked_below`] —— `$6AEA cpy $77` 真正比的那一行（`row_after` ＝ 刚 merge 的那行 +1）
///   的同列字节：击杀要成立，墨必须落在**这里**，落在炸弹自己的轮廓里没用；
/// * [`Self::lit_events`] —— 【P251a】入口闸真正放行过的那些字节（`lit_before != 0`），整条不聚合，
///   逐条留 (帧号, 帧首账上的主人)。
///
/// 口径边界（写在字段名之外，因为它是三本账共同的边界）：账读在**帧首**，不是 merge 那一刻；
/// 同一帧内 erase 遍先跑、slot 0 的遍先跑，那些帧内改写在帧首都看不见。所以
/// [`Self::self_inked`] 是「这帧之前的主人是炸弹自己两遍之一」，不等于「这一笔墨是炸弹自己刚上的」。
/// 账也从 `Screen::from_page` 起步，开局前就已在页上的墨一律是 [`PageWriter::Untagged`]。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct P252Ink {
    frames: u32,
    /// armed 绘制遍准备画的非零 sprite 字节数（【P251a】的 `merge_bytes` 同一口径）
    merge_bytes: u32,
    /// 这些字节的帧首写入者分布，按 [`PageWriter::ALL`] 顺序
    inked_by: [u32; PAGE_WRITER_SLOTS],
    /// 帧首主人是 `BombErase`/`BombDraw` 的 merge 字节数
    self_inked: u32,
    /// 帧首主人是**别的画手**的 merge 字节数 —— 击杀唯一可能的墨源
    foreign_inked: u32,
    /// 这些 merge 字节里**帧首**就是亮的（`byte_at(addr) != 0`）
    merge_lit: u32,
    /// 【P251a】入口闸放行的字节数（`lit_before != 0`）—— 即 merge **那一刻**还亮着的
    lit_bytes: u32,
    /// 那些亮字节，逐条：(帧号, 帧首账上的主人)
    lit_events: Vec<(u32, PageWriter)>,
    /// 数过的主人落在页外的 merge 字节数（应为 0；不为 0 就说明这套几何自己越了页）
    off_page: u32,
    /// `row_after` 那一行、同一列的字节数（扫描真正读的地址）
    below_bytes: u32,
    /// 其中在帧首就是亮的
    below_lit: u32,
    /// 那些「下方字节」的帧首写入者分布
    inked_below: [u32; PAGE_WRITER_SLOTS],
    /// 下方字节里主人是别的画手的（＝真正的击杀墨源）
    below_foreign: u32,
}

/// 骑【P213a】那只手，只记账不打桩：每个活炸弹帧、每条 armed 绘制遍的每个非零 sprite 字节，
/// 都去页面自己的写入者账上问一次「这字节上一个被谁写过」，以及「它正下方那一行的同列字节被谁写过」。
/// 与【P251a】同一只种子、同一条命、同一套 merge 几何（[`p251_merge_time_bytes`] 保留壳 0 的墨）。
fn p252_ink_seeded(rng_seed: u32) -> P252Ink {
    let mut m = boot_quiet_game(rng_seed);
    let snapshot = domain_export::snapshot(&m.bus);
    let page = Screen::from_page(&page_of(&m)).expect("the board's page is a page");
    let mut game = Game::new(snapshot, page);
    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    let mut ink = P252Ink::default();
    loop {
        let view = BotView::from_snapshot(game.snapshot());
        let key = decide(&view, &mut history, latch.frame);
        if let Some(key) = key {
            m.key_down(key);
            latch.issue(key);
            game.press_key(key);
        }
        let buttons = [m.bus.button[0], m.bus.button[1]];
        let before = game.snapshot().clone();
        let frame = ink.frames;

        let live: Vec<usize> = (0..before.bombs.len())
            .filter(|&s| before.bombs[s].status != 0 && before.bombs[s].y < BOMB_CONTACT_FLOOR)
            .collect();
        for slot in &live {
            let bomb = before.bombs[*slot];
            for entry in p251_merge_time_bytes(&m, &before, *slot) {
                // 地址算法抄【P199e】的 Screen::bomb_pass_byte：hires_line(row + row_off) + (col + side)
                let column = bomb.x_hi.wrapping_add(entry.side);
                let row = bomb.y.wrapping_add(entry.row_off);
                ink.merge_bytes += 1;
                let addr = hires_line(row).wrapping_add(u16::from(column));
                if !is_hires_address(addr) {
                    ink.off_page += 1;
                    continue;
                }
                let owner = game.page().last_writer_at(addr);
                ink.inked_by[p252_slot(owner)] += 1;
                if matches!(owner, PageWriter::BombErase | PageWriter::BombDraw) {
                    ink.self_inked += 1;
                } else {
                    ink.foreign_inked += 1;
                }
                if game.page().byte_at(addr) != 0 {
                    ink.merge_lit += 1;
                }
                if entry.lit_before != 0 {
                    ink.lit_bytes += 1;
                    ink.lit_events.push((frame, owner));
                }
                // $6AEA cpy $77 读的是刚 merge 那行的**下一行**：击杀的墨必须在那一行
                let below = hires_line(row.wrapping_add(1)).wrapping_add(u16::from(column));
                if !is_hires_address(below) {
                    continue;
                }
                ink.below_bytes += 1;
                if game.page().byte_at(below) != 0 {
                    ink.below_lit += 1;
                }
                let below_owner = game.page().last_writer_at(below);
                ink.inked_below[p252_slot(below_owner)] += 1;
                if !matches!(below_owner, PageWriter::BombErase | PageWriter::BombDraw) {
                    ink.below_foreign += 1;
                }
            }
        }

        let _ = game.tick(0, buttons);
        latch.advance();
        let pc = m.run_frame(400_000);
        m.key_up();
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "frame {frame}: left MAIN to {pc:#06X}");
            break;
        }
        assert_eq!(
            game.page().page().as_slice(),
            page_of(&m).as_slice(),
            "frame {frame}: the page drifted — the ledger below would no longer be the board's"
        );
        ink.frames += 1;
    }
    ink
}

/// 把一本写入者账打印成「画手名 → 次数」，只列非零格，供 P252A_TRACE 与 ignored 探针用。
fn p252_census_lines(census: &[u32; PAGE_WRITER_SLOTS]) -> Vec<String> {
    PageWriter::ALL
        .iter()
        .zip(census.iter())
        .filter(|(_, &count)| count != 0)
        .map(|(writer, count)| format!("{writer:?}={count}"))
        .collect()
}

/// 【P252a】击杀扫描一辈子只进 1 次（【P251a】），那这一批问的是**谁有资格是那 1 次**：
/// 一条下落炸弹的 608 个 merge 字节，在页面自己的写入者账上全是谁的墨。
///
/// 这条证人钉住的读数是【P253a】的选题依据，不是结论：
/// * merge 字节这一族：`self_inked`／`foreign_inked` —— 如果**别的画手一次都没**在炸弹轮廓上留过墨，
///   那「等别人来点炸弹底下」这条激励就不是难，而是这条命里根本没有这个来源；
/// * `row_after` 那一行（扫描真正读的地址）这一族：`below_foreign` —— 击杀需要的墨必须落在这里，
///   如果这里有别人的墨而 `lit_before` 依旧全暗，缺的就是**时序**（墨在帧内被擦掉），不是墨源；
/// * `lit_events` 逐条留名：那唯一一次亮的字节，帧首账上是谁持有它。
///
/// ★`merge_lit` 与 `lit_bytes` 的**差**是本批最要紧的一格：**帧首 176 个亮的 merge 字节，到
/// `$6AA5 sta ($7D),Y` 落笔那一刻只剩 1 个**。墨不是没有 —— 175 处墨被排在这一遍前面的擦除遍
/// 吃掉了（`$69D6` 之前跑的东西很多：炸弹自己上一帧那个位置的 erase 遍就盖住四行里的三行，
/// 破片与飞艇各自的擦除遍、弹壳的 entry-erase 也都在前面）。于是【P251a】那句「炸弹底下没墨」
/// 被本批改写成一句更硬的话：**炸弹底下有墨（608 格里 436 格是别的画手的墨，帧首 176 格是亮的），
/// 但帧内顺序把它擦在扫描之前**。这就是【P253a】要问的那一问：那 176 处各自是谁擦的。
/// ★【P253a】的回答：**176 处全部是这枚记录自己的擦除遍**，别的画手一次都没参与，而且
/// 「擦它那一笔」与「落它那一笔」之间挤不进别的画手；上面那句「176 → 1」在主线里还是
/// **两个不相交的口径**——帧首亮的 176 格到落笔全暗，落笔时亮着的那 1 格帧首是暗的。
///
/// **没证什么**：一枚种子一条 bot 律；账读在帧首而非 merge 那一刻（帧内 erase 先跑这件事看不见）；
/// 开局前就在页上的墨一律记作 `Untagged`；本批零生产码改动 ⇒ 六道硬门槛一点没动。
#[test]
fn p252a_whose_ink_sits_under_a_falling_bomb() {
    let ink = p252_ink_seeded(0x8ACE);
    if std::env::var("P252A_TRACE").is_ok() {
        println!("merge  {}", p252_census_lines(&ink.inked_by).join(" "));
        println!("below  {}", p252_census_lines(&ink.inked_below).join(" "));
        println!("{ink:?}");
    }
    assert_eq!(ink.frames, 5_128, "the firing life changed shape");
    assert_eq!(ink.off_page, 0, "the merge geometry walked off the page");
    // 墨源这一族：别的画手在炸弹轮廓下留过墨，而且留得不算少
    assert_eq!(ink.merge_bytes, 608, "【P251a】's merge population changed");
    assert_eq!(
        (ink.self_inked, ink.foreign_inked),
        (172, 436),
        "the bomb's own two passes no longer hold a quarter of the bytes it is about to paint"
    );
    assert_eq!(
        p252_census_lines(&ink.inked_by),
        [
            "Untagged=11",
            "BombDraw=172",
            "Shrapnel=293",
            "Para=6",
            "Flier=73",
            "ShellPixel=53",
        ],
        "whoever inked the bytes under a falling bomb, in ledger order"
    );
    // 扫描真正读的那一行：531/608 是别的画手的墨，78 格帧首是亮的
    assert_eq!(
        p252_census_lines(&ink.inked_below),
        [
            "Untagged=10",
            "BombDraw=77",
            "Shrapnel=340",
            "Para=5",
            "Flier=106",
            "ShellPixel=70",
        ],
        "whoever inked the row the scan actually reads"
    );
    assert_eq!(
        (ink.below_bytes, ink.below_lit, ink.below_foreign),
        (608, 78, 531),
        "the row below the sprite lost either its population or its ink"
    );
    // ★整局唯一一次进扫描：那一个亮字节，帧首账上是弹壳的像素
    assert_eq!(
        ink.lit_events,
        vec![(4_974, PageWriter::ShellPixel)],
        "the single entry gate pass is no longer the shell pixel's"
    );
    // ★帧首亮 vs merge 时亮：**176 → 1**。差的那 175 处不是没墨，是被排在这一遍前面的
    // 擦除遍吃掉了——这才是【P251a】那句「炸弹底下没墨」的真正形状。
    assert_eq!(
        (ink.merge_lit, ink.lit_bytes),
        (176, 1),
        "the frame no longer eats the ink it starts with"
    );
}

/// 【P252a】同本账换几枚种子看形状（每枚 ~5 s，故 ignored）。
#[test]
#[ignore]
fn p252a_probe_ink_across_seeds() {
    for seed in [0x8ACE_u32, 0x59, 0x1F2E, 0xBEEF] {
        let ink = p252_ink_seeded(seed);
        println!(
            "{seed:#06X} frames={} merge={} self={} foreign={} lit={:?} below={}/{} foreign_below={}",
            ink.frames,
            ink.merge_bytes,
            ink.self_inked,
            ink.foreign_inked,
            ink.lit_events,
            ink.below_lit,
            ink.below_bytes,
            ink.below_foreign,
        );
        println!("  merge {}", p252_census_lines(&ink.inked_by).join(" "));
        println!("  below {}", p252_census_lines(&ink.inked_below).join(" "));
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// 【P253a】帧首亮着的那 176 格墨，是谁在炸弹落笔之前擦掉的
// ──────────────────────────────────────────────────────────────────────────────

/// 【P253a】的取法（本批全部读数的口径，写在这里是因为它换过两次，每一次都是被机器纠正的）。
///
/// ★**观察点只挂在主线那只 [`Game`] 上**。[`Screen::arm_bomb_draw_log`]（哪些字节将被 merge、
/// merge 那一刻字节是什么）与 [`Screen::arm_page_change_log`]（这一帧每一笔页面改动，含
/// [`PageWriter`]）都不写字节、不折状态，同一条命开不开这两条记录逐字节相同；而主线页面每帧与
/// 棋盘逐字节对账（循环末尾那条 `assert_eq!`），所以这两本账**就是**棋盘自己那一帧的账。
///
/// ★**到达记录窗口要每帧自己清**：[`Screen::begin_frame`] 清 `page_changes`，却**不清**
/// [`BombDrawLog`]——那是容量 4（`2 × BOMB_SLOTS`＝两枚记录各两遍）的封顶窗口，跨帧填到满之后
/// 只往 `overflow` 上加数。不清它的现场长这样：诊断打印里帧 4,945..4,949 的 arrival 与 4,944
/// 一字不差，而炸弹的 `y` 已经从 17 走到 22 —— 窗口冻在「这只 [`Game`] 一辈子最早的那四遍」上，
/// 拿它算出来的 merge 总数（16）与擦除数（6）都只是截断产物。
///
/// ★**归因不做临时重建**。早先一版从帧首快照重建一只 [`Game`] 再跑一遍，被它自己的页面摘要对账
/// 抓在帧 4,950 分歧：[`Game::press_key`] 的当帧按键**不在 [`DomainSnapshot`] 里**，重建那只少了
/// 这一按，跑的是另一条世界线。本批仍跑一遍重建线（[`p251_merge_time_bytes`]），但**只用它量分歧**：
/// 608 笔 merge 字节里两条线读出不一样的＝`line_divergent`＝**0** ⇒ 这条命的 merge 这一族两条线
/// 同数，【P251a】/【P252a】钉的 608／176／1 不必改口；而「谁擦的、隔几笔」一律取主线写流。
///
/// 写流只记**真正改了字节**的笔（`before == after` 不入流），所以「擦它那一笔」必定是一次从亮到暗
/// 的改写，[`P253Eaten::steps_min`] 那些数数的也是这种有效笔，不是指令笔数。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct P253Eaten {
    frames: u32,
    /// armed 绘制遍准备画的非零 sprite 字节数（与【P251a】/【P252a】同一族）
    merge_bytes: u32,
    /// 其中帧首亮的（＝【P252a】的 `merge_lit`）
    lit_at_entry: u32,
    /// 帧首亮、merge 那一刻已暗 ⇒ 被帧内擦除吃掉的
    eaten: u32,
    /// merge 那一刻亮着的（【P252a】`lit_bytes` 的主线口径：击杀入口闸放行过几笔）
    lit_at_merge: u32,
    /// 主线与【P251a】重建线对同一个 merge 字节读出不同的次数（「另一条世界线」的尺寸）
    line_divergent: u32,
    /// 擦除者是这枚自己上一帧那个位置的擦除遍的次数
    erased_by_own_pass: u32,
    /// 擦除者是另一枚记录的擦除遍的次数
    erased_by_sibling_pass: u32,
    /// 擦除遍的签名对不上任何一枚记录的旧盒子（应当恒为 0）
    erased_by_unknown_pass: u32,
    /// 这一批活炸弹帧里到达记录的总笔数（每帧 ≤ 4，见下面的 `overflow`）
    arrivals: u32,
    /// 到达记录被容量丢弃的笔数（应当恒为 0；不为 0 就是窗口没清干净，
    /// 或这一帧画了不止两枚记录）
    overflow: u32,
    /// 每一处擦除者的分布，按 [`PageWriter::ALL`] 顺序
    eaten_by: [u32; PAGE_WRITER_SLOTS],
    /// 「擦它那一笔」与「落笔那一笔」之间隔着几笔页面改动：这三格是【P254a】的尺寸
    steps_min: Option<u32>,
    steps_max: u32,
    steps_sum: u64,
    /// 找不到落笔那一笔或它前面那一笔的次数（应当恒为 0；不为 0 就是归因写错了）
    unmatched: u32,
    /// 逐条留名（只留前 12 条，够复述形状）：(帧, 地址, 擦除者, 中间隔了几笔)
    cases: Vec<(u32, u16, PageWriter, u32)>,
    /// 「擦它那一笔」与「落笔那一笔」**之间**那些页面改动的写者分布
    /// （含同一遍内的别的字节，口径写在证人里）
    between_writers: [u32; PAGE_WRITER_SLOTS],
    /// merge 那一刻亮着的那些字节，逐条：(帧, 哪一枚记录, 地址, 点亮它的写者,
    /// 帧首是否是暗的, 这格是否也落在**另一枚**记录的现盒子里)
    lit_events: Vec<(u32, u32, u16, PageWriter, bool, bool)>,
}

/// 这个被擦暗的地址落在哪一枚记录的**旧**盒子（`old_y`/`old_x_hi` 起的四行×两列）里。
///
/// `Some(true)`＝这枚自己的擦除遍；`Some(false)`＝另一枚记录的擦除遍；`None`＝两个旧盒子都不盖它
/// （那就说明「写者签名是 `BombErase`」还不够说明是哪一遍，如实记一格）。
/// 盒子的地址法与 [`Screen::bomb_pass_byte`] 一致（`hires_line(row) + col`，4 行 × 2 列）。
fn p253_erase_owner(addr: u16, snap: &DomainSnapshot, slot: usize) -> Option<bool> {
    let covers = |s: usize| {
        let record = snap.bombs[s];
        (0..4).any(|row_off| {
            (0..2).any(|side| {
                hires_line(record.old_y.wrapping_add(row_off))
                    .wrapping_add(u16::from(record.old_x_hi.wrapping_add(side)))
                    == addr
            })
        })
    };
    if covers(slot) {
        Some(true)
    } else if (0..snap.bombs.len()).any(|s| s != slot && covers(s)) {
        Some(false)
    } else {
        None
    }
}

/// 这格是否**也**落在另一枚记录的**现**盒子（`y`/`x_hi` 起的 4 行 × 2 列）里。
///
/// 两枚盒子重叠时给 `true`——那时「谁把它点亮的」就还有第二个几何候选。
fn p253_sibling_box(addr: u16, snap: &DomainSnapshot, slot: usize) -> bool {
    (0..snap.bombs.len()).any(|s| {
        s != slot
            && (0..4).any(|row_off| {
                (0..2).any(|side| {
                    hires_line(snap.bombs[s].y.wrapping_add(row_off))
                        .wrapping_add(u16::from(snap.bombs[s].x_hi.wrapping_add(side)))
                        == addr
                })
            })
    })
}

/// 骑【P213a】那只手，与【P252a】同一条命同一批活炸弹帧，每帧归因一次擦除者。
///
/// 归因走写流本身，不靠猜：这字节帧首亮、merge 时暗 ⇒ 这一帧里至少有一笔把它写暗了。
/// 该地址上**第一笔 `before == 0`** 的改动就是炸弹这一遍的落笔（它读到的是暗的），而**它前面
/// 最近的一笔同址改动**就是擦除者——[`PageChange::after`] 必须是 `$00`，这条在代码里
/// `assert_eq!` 钉住（不满足＝归因错，不是世界线的错）。
fn p253_eaten_seeded(rng_seed: u32) -> P253Eaten {
    let mut m = boot_quiet_game(rng_seed);
    let snapshot = domain_export::snapshot(&m.bus);
    let mut page = Screen::from_page(&page_of(&m)).expect("the board's page is a page");
    page.arm_bomb_draw_log();
    page.arm_page_change_log();
    let mut game = Game::new(snapshot, page);
    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    let mut eaten = P253Eaten::default();
    loop {
        let view = BotView::from_snapshot(game.snapshot());
        let key = decide(&view, &mut history, latch.frame);
        if let Some(key) = key {
            m.key_down(key);
            latch.issue(key);
            game.press_key(key);
        }
        let buttons = [m.bus.button[0], m.bus.button[1]];
        let before = game.snapshot().clone();
        let frame = eaten.frames;
        // 帧首页面抄一份：tick 之后就是落笔之后的了，「帧首亮不亮」只有在这里读得出
        let page_at_entry = *game.page().page();

        let live: Vec<usize> = (0..before.bombs.len())
            .filter(|&s| before.bombs[s].status != 0 && before.bombs[s].y < BOMB_CONTACT_FLOOR)
            .collect();
        // ★ [`Screen::begin_frame`] clear every frame's `page_changes`, but does **not** clear
        // [`BombDrawLog`]: that one is a capped window of [`BOMB_DRAW_LOG_CAPACITY`] = 4 and
        // keeps filling across frames until it only adds to `overflow`. So clear it here once
        // per frame — only then is `arrivals()` "this frame's draw passes" instead of "the
        // first four passes this [`Game`] ever issued". Clearing touches the recorder only:
        // it writes no byte and folds no state.
        game.clear_bomb_draw_log();
        let _ = game.tick(0, buttons);
        if !live.is_empty() {
            let changes = game.page().page_changes();
            let log = game.page().bomb_draw_log();
            let arrivals = log.arrivals().to_vec();
            eaten.arrivals += arrivals.len() as u32;
            eaten.overflow += u32::try_from(log.overflow()).expect("an overflow count fits");
            for slot in &live {
                let bomb = before.bombs[*slot];
                // 同一段几何再用【P251a】的重建线跑一遍，只为量两条线的分歧（不拿它归因）
                let recon = p251_merge_time_bytes(&m, &before, *slot);
                for arrival in arrivals
                    .iter()
                    .filter(|ar| ar.arm && ar.row == bomb.y && ar.col == bomb.x_hi)
                {
                    for (index, &sprite) in arrival.sprite.iter().enumerate() {
                        if sprite == 0 {
                            continue;
                        }
                        let column = bomb.x_hi.wrapping_add((index % 2) as u8);
                        let row = bomb.y.wrapping_add((index / 2) as u8);
                        eaten.merge_bytes += 1;
                        let addr = hires_line(row).wrapping_add(u16::from(column));
                        if !is_hires_address(addr) {
                            continue;
                        }
                        // 【P252a】的 `lit_bytes` 同口径：先数 merge 那一刻亮着的（全部 608 笔），
                        // 再数帧首亮着的——两个口径的差才是「被帧内擦除吃掉」。
                        if arrival.page_before[index] != 0 {
                            eaten.lit_at_merge += 1;
                            // 帧首暗、merge 那一刻亮 ⇒ 点它的那一笔在**同一帧之内**。写流每帧清一次，而
                            // [`Screen`] 只记真正改了字节的笔（`before == after` 不入流），所以**最早**
                            // 那一笔 `after != 0` 就是点它的人：在它之前这格一直暗着。取 `rposition`
                            // 会一路落到本遍自己的落笔上，那条是废话，不是凶手。
                            let dark_at_entry =
                                page_at_entry[usize::from(addr - HIRES_PAGE_BASE)] == 0;
                            let lit = changes
                                .iter()
                                .position(|c| c.addr == addr && c.after != 0)
                                .expect(
                                "a byte dark at frame entry but lit at merge was lit in this frame",
                            );
                            assert_eq!(
                                changes[lit].before,
                                0,
                                "frame {frame}: ${addr:04X} 帧首是暗的，可写流里最早点亮它的那一笔不是从零起的"
                            );
                            eaten.lit_events.push((
                                frame,
                                u32::try_from(*slot).expect("a slot index fits"),
                                addr,
                                changes[lit].writer,
                                dark_at_entry,
                                p253_sibling_box(addr, &before, *slot),
                            ));
                        }
                        let recon_lit = recon.iter().any(|mb| {
                            mb.row_off == (index / 2) as u8
                                && mb.side == (index % 2) as u8
                                && mb.lit_before != 0
                        });
                        if recon_lit != (arrival.page_before[index] != 0) {
                            eaten.line_divergent += 1;
                        }
                        if page_at_entry[usize::from(addr - HIRES_PAGE_BASE)] == 0 {
                            continue;
                        }
                        eaten.lit_at_entry += 1;
                        if arrival.page_before[index] != 0 {
                            continue;
                        }
                        eaten.eaten += 1;
                        let landing = changes.iter().position(|c| c.addr == addr && c.before == 0);
                        let eraser = landing
                            .and_then(|pos| changes[..pos].iter().rposition(|c| c.addr == addr));
                        match (landing, eraser) {
                            (Some(pos), Some(ep)) => {
                                assert_eq!(
                                    changes[ep].after, 0,
                                    "frame {frame}: ${addr:04X} 的擦除者没有把它写暗"
                                );
                                let who = changes[ep].writer;
                                eaten.eaten_by[p252_slot(who)] += 1;
                                match p253_erase_owner(addr, &before, *slot) {
                                    Some(true) => eaten.erased_by_own_pass += 1,
                                    Some(false) => eaten.erased_by_sibling_pass += 1,
                                    None => eaten.erased_by_unknown_pass += 1,
                                }
                                for between in &changes[ep + 1..pos] {
                                    eaten.between_writers[p252_slot(between.writer)] += 1;
                                }
                                let steps = (pos - ep) as u32;
                                eaten.steps_min =
                                    Some(eaten.steps_min.map_or(steps, |best| best.min(steps)));
                                eaten.steps_max = eaten.steps_max.max(steps);
                                eaten.steps_sum += u64::from(steps);
                                if eaten.cases.len() < 12 {
                                    eaten.cases.push((frame, addr, who, steps));
                                }
                            }
                            _ => eaten.unmatched += 1,
                        }
                    }
                }
            }
        }
        latch.advance();
        let pc = m.run_frame(400_000);
        m.key_up();
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "frame {frame}: left MAIN to {pc:#06X}");
            break;
        }
        assert_eq!(
            game.page().page().as_slice(),
            page_of(&m).as_slice(),
            "frame {frame}: the page drifted — the write stream above would no longer be the board's"
        );
        eaten.frames += 1;
    }
    eaten
}

/// 【P253a】给【P252a】那句「帧首 176 格亮、落笔时只剩 1 格」各起一个名字——答案是**一个名字**，
/// 而且不是别人：**炸弹自己上一帧那个位置的擦除遍**。
///
/// 【P252a】说到「墨被排在这一遍前面的擦除遍吃掉了」，那是**后果**；这一批问**凶手**，用主线写流
/// 逐笔对质：该地址上第一笔 `before == 0` 的改动＝炸弹这一遍的落笔，它前面最近的一笔同址改动＝
/// 擦除者（它的 `after == 0` 在代码里 `assert_eq!` 钉住——不满足就是归因写错，不是世界的错）。
///
/// ★钉住的读数里最要紧的四格：
/// * `eaten_by` 只有 **`BombErase=176`**，而且 176 处**全部**落在这一枚记录**自己**上一帧那个盒子
///   里（`erased_by_own_pass` 176／兄弟那枚 0／两个盒子都对不上 0）。破片、飞艇、伞兵、弹壳的
///   擦除遍一次都没参与——【P252a】那本「608 格里 436 格是别的画手的墨」到此接上一句：
///   别人的墨到了帧首还在，是炸弹自己的擦除遍把它们盖在了扫描之前。
/// * **擦与画之间挤不进别人**：`between_writers` 只有 `BombErase=289`＋`BombDraw=289`，
///   即「擦它那一笔」到「落它那一笔」之间那 1..7 笔全是这两遍**自己的别的字节**，零笔来自别的画手。
///   ⇒「等谁在炸弹落笔前刚好留一笔墨」在这条帧序里不是稀有，是**空集**。【P254a】要问的因此是
///   **帧内顺序**（哪一遍有可能排进这两笔之间），而不是再去找墨源。
/// * ★**【P252a】那句「176 → 1」在主线里是两个不相交的口径**：帧首亮的 176 格到落笔**全暗**
///   （`eaten`＝176），而落笔那一刻唯一亮着的那一格（帧 4,974 的 `$21BA`）**帧首是暗的**——
///   它不在这 176 格里，墨是**同一帧**里由**弹壳的像素**在这遍之前送进来的（`lit_events` 逐字钉：
///   slot 1／`ShellPixel`／帧首暗／不在另一枚记录的现盒子里）。击杀入口闸要的形状第一次有了尺寸：
///   **同一帧、排在这遍之前**，不是「上一帧留下」。
/// * 复核两条世界线：主线自己读出的 merge 这一族 **608／176／1** 与【P251a】/【P252a】钉的三个数
///   同数，且 608 笔逐笔零分歧（`line_divergent`）⇒ 那两批的读数是这条命的读数，不是重建的产物。
///
/// **没证什么**：一枚种子、一条 bot 律；★「某一笔在**机器**里排在第几笔」不由本批给出——写流是**域**
/// 的帧内顺序，它与棋盘逐帧逐字节相等由循环里那条 `assert_eq!` 担保，但**顺序**本身没有指令级证人，
/// 「擦与画之间挤不进别人」目前只在域这一侧成立；只数 merge 字节这一族，没数扫描真正读的 `row_after`
/// 那一行（在【P252a】）；本批零生产码改动 ⇒ 六道硬门槛一点没动，自然 `$6B06` 仍关不上。
#[test]
fn p253a_who_erases_the_ink_under_a_falling_bomb() {
    let eaten = p253_eaten_seeded(0x8ACE);
    if std::env::var("P253A_TRACE").is_ok() {
        println!("eaten_by {}", p252_census_lines(&eaten.eaten_by).join(" "));
        println!(
            "between  {}",
            p252_census_lines(&eaten.between_writers).join(" ")
        );
        println!("{eaten:?}");
    }
    assert_eq!(eaten.frames, 5_128, "the firing life changed shape");
    // 主线复核【P251a】/【P252a】：merge 这一族三个数同数
    assert_eq!(
        eaten.merge_bytes, 608,
        "【P251a】's merge population changed"
    );
    assert_eq!(
        (eaten.lit_at_entry, eaten.lit_at_merge),
        (176, 1),
        "【P252a】钉的 176→1 是重建线读数；主线必须自己再说一遍，否则归因换了世界线"
    );
    assert_eq!(
        eaten.line_divergent, 0,
        "主线与【P251a】的重建线对同一个 merge 字节读出了不同的亮暗"
    );
    // 记录器自己：窗口每帧清得干净，没有一笔被容量丢掉
    assert_eq!(
        (eaten.arrivals, eaten.overflow),
        (151, 0),
        "到达记录不再是这只 Game 一辈子最早的那四遍"
    );
    assert_eq!(eaten.unmatched, 0, "一处擦除者归因不出来");
    // ★凶手只有一个名字，而且是这枚自己
    assert_eq!(
        p252_census_lines(&eaten.eaten_by),
        ["BombErase=176"],
        "吃掉帧首那 176 格墨的出现了别的画手"
    );
    assert_eq!(eaten.eaten, 176, "帧首亮着的格子不再全部被帧内擦除吃掉");
    assert_eq!(
        (
            eaten.erased_by_own_pass,
            eaten.erased_by_sibling_pass,
            eaten.erased_by_unknown_pass
        ),
        (176, 0, 0),
        "擦除者不再落在这枚记录自己上一帧那个盒子里"
    );
    // ★擦与画之间没有别的画手
    assert_eq!(
        p252_census_lines(&eaten.between_writers),
        ["BombErase=289", "BombDraw=289"],
        "擦它那一笔与落它那一笔之间挤进了别的画手"
    );
    assert_eq!(
        (eaten.steps_min, eaten.steps_max, eaten.steps_sum),
        (Some(1), 7, 754),
        "擦与画之间的尺寸变了（289 + 289 应当等于 754 − 176）"
    );
    // ★整局唯一一次进扫描：墨是同帧由弹壳的像素送进来的
    assert_eq!(
        eaten.lit_events,
        vec![(4_974, 1, 0x21BAu16, PageWriter::ShellPixel, true, false)],
        "唯一一次击杀入口的墨源 / 时刻 / 几何不再是帧 4,974 那一格弹壳像素"
    );
}

/// 【P253a】同一本账换几枚种子看形状（每枚 ~5 s，故 ignored）。
#[test]
#[ignore]
fn p253a_probe_erasers_across_seeds() {
    for seed in [0x8ACE_u32, 0x59, 0x1F2E, 0xBEEF] {
        let eaten = p253_eaten_seeded(seed);
        println!(
            "{seed:#06X} frames={} merge={} entry_lit={} eaten={} unmatched={} steps {}/{} avg {}",
            eaten.frames,
            eaten.merge_bytes,
            eaten.lit_at_entry,
            eaten.eaten,
            eaten.unmatched,
            eaten.steps_min.unwrap_or(0),
            eaten.steps_max,
            eaten.steps_sum / u64::from(eaten.eaten.max(1)),
        );
        println!("  by      {}", p252_census_lines(&eaten.eaten_by).join(" "));
        println!(
            "  between {}",
            p252_census_lines(&eaten.between_writers).join(" ")
        );
        println!("  cases   {:?}", eaten.cases);
        println!("  lit     {:?}", eaten.lit_events);
    }
}

/// 【P254a】`update_bombs`（`$69D6`）到它的 `RTS` 为止的全部地址范围。终点不另抄一个裸址：
/// [`DRAW_BOMB_ENTRY`] 是紧随其后的那一段例程的入口，本 routine 一定停在它前一字节。
const P254_BOMB_ROUTINE_END: u16 = crate::ram_map::DRAW_BOMB_ENTRY - 1;

/// 从 listing 的一行操作数里取出它点名的地址（`$6A87` / `$6B49,X` / `#$02` 都不成问题）。
fn p254_operand_addr(operand: &str) -> u16 {
    let hex: String = operand
        .trim()
        .trim_start_matches('$')
        .chars()
        .take_while(|c| c.is_ascii_hexdigit())
        .collect();
    u16::from_str_radix(&hex, 16)
        .unwrap_or_else(|e| panic!("operand {operand:?} names no address: {e}"))
}

/// 沿 listing 走 `[lo, hi]`，按地址升序把里面每一条 `JSR` 点名成 `(调用点, 目标)`。
fn p254_calls_in(
    l: &crate::domain_state_family_naming_tests::Listing,
    lo: u16,
    hi: u16,
) -> Vec<(u16, u16)> {
    let mut out: Vec<(u16, u16)> = l
        .rows
        .iter()
        .filter(|(addr, line)| **addr >= lo && **addr <= hi && !line.data && line.mnemonic == "JSR")
        .map(|(addr, line)| (*addr, p254_operand_addr(&line.operand)))
        .collect();
    out.sort_unstable();
    out
}

/// 【P254a】把【P253a】那句「擦的一遍与画的一遍之间挤不进别的画手」从**语料里数出来的**
/// 升级成**机器上没有这条路**：沿 listing 把 `update_bombs` 全程的调用逐条点名 ⇒ 整个 routine
/// 只有**三条**调用，顺序钉死：
///
/// * [`crate::ram_map::UPDATE_BOMBS_ERASE_RETURN`] 前一字节 → [`DRAW_BOMB_ENTRY`]：**擦的一遍**
///   （进门前 `$7F` 已由 `$69DB` 清零）；
/// * [`crate::ram_map::UPDATE_BOMBS_DRAW_RETURN`] 前一字节 → [`DRAW_BOMB_ENTRY`]：**画的一遍**
///   （`$6A01` 先 `INC $7F` 再进门）；
/// * [`crate::ram_map::UPDATE_BOMBS_SHRAPNEL_RETURN`] 前一字节 →
///   [`ADD_BOMB_SHRAPNEL_ENTRY`]：起爆尾巴，只在触地/触炮判定之后才走。
///
/// ★两条 `$6A87` 是同一段例程的两次进入，不是一段例程的两个入口 —— 这正是【P253a】里
/// 「176 处全归 `BombErase`」的来处：本枚记录擦完到落笔之间那 `[` 擦除返回 `, 落笔地址 `]`
/// 一截（左闭右开，到那条 `JSR` 之前；现采 **10 条**指令）**零条调用**、**零条 `JMP`**、**零笔页面写**，只有这枚记录自己的
/// 字段搬运和两个零页刻度 ⇒ 别的画手要在这两遍中间留墨**没有通路**，不是"这一局恰好没碰上"。
///
/// 没证什么：没证任何一帧真会走到这两遍（可达性是【P250a】的漏斗在管），也没证 `$6B06` 能自然
/// 发生 —— 本批只把【P253a】的"没碰上"改成"没有通路"，剩下那一格靠的是
/// [`the_shell_stage_paints_before_the_bomb_stage_in_the_frame_body`] 那条相邻阶段。
#[test]
fn the_bomb_routine_calls_exactly_three_routines_and_in_this_order() {
    let l = listing();
    let erase_site = crate::ram_map::UPDATE_BOMBS_ERASE_RETURN - 3;
    let draw_site = crate::ram_map::UPDATE_BOMBS_DRAW_RETURN - 3;
    let shrapnel_site = crate::ram_map::UPDATE_BOMBS_SHRAPNEL_RETURN - 3;
    let want = vec![
        (erase_site, crate::ram_map::DRAW_BOMB_ENTRY),
        (draw_site, crate::ram_map::DRAW_BOMB_ENTRY),
        (shrapnel_site, crate::ram_map::ADD_BOMB_SHRAPNEL_ENTRY),
    ];
    assert_eq!(
        p254_calls_in(
            &l,
            crate::ram_map::UPDATE_BOMBS_ENTRY,
            P254_BOMB_ROUTINE_END
        ),
        want,
        "update_bombs 的调用表换了形状 —— 多一条少一条顺序挪一位，都会改掉\
         「别的画手能否挤进这两遍之间」的答案"
    );
    // 一个返回点必须落在一条三字节 JSR 之后，且注记里写着它调用的例程名：钉住"名字对得上地址"
    for (site, entry, symbol) in [
        (erase_site, crate::ram_map::DRAW_BOMB_ENTRY, "draw_bomb"),
        (draw_site, crate::ram_map::DRAW_BOMB_ENTRY, "draw_bomb"),
        (
            shrapnel_site,
            crate::ram_map::ADD_BOMB_SHRAPNEL_ENTRY,
            "add_bomb_shrapnel",
        ),
    ] {
        let line = l.at(site, "P254a 调用点");
        assert_eq!(line.mnemonic, "JSR", "每 ${site:04X} 得是一条 JSR");
        assert_eq!(
            p254_operand_addr(&line.operand),
            entry,
            "每 ${site:04X} 调的必须是 ${entry:04X}"
        );
        assert!(
            line.note.contains(symbol),
            "${site:04X} 的反汇编注记里没有 {symbol}：地址认错人了"
        );
    }
}

/// 【P254a】★本批的主张：同一枚记录**擦完到落笔之间**那一截，机器上没有任何写页面的通路。
///
/// 三条独立的小断言，缺一条就退化成"数了一下没数到"：**①** 这一截里零条 `JSR`（连跳板都没有）；
/// **②** 零条 `JMP`；**③** 真正改内存的只有三条（`STA` 这枚记录的旧状态、`INC $7F` 的层闸刻度、
/// `STA` 画例程的行刻度），且**没有一条落在 HiRES 页上**。
///
/// 牙：把这一截的起点从「擦除返回」挪到「routine 入口」⇒ 会立刻变红，因为那里面含了擦的一遍
/// 自己那条 `JSR $6A87`。
#[test]
fn nothing_between_the_bomb_erase_and_its_draw_can_write_the_page() {
    let l = listing();
    let lo = crate::ram_map::UPDATE_BOMBS_ERASE_RETURN;
    // 右界取到「画的一遍」那条 JSR **之前**：那条 JSR 本身是这一截的终点，不算在中间
    let hi = crate::ram_map::UPDATE_BOMBS_DRAW_RETURN - 4;
    let rows: Vec<(u16, crate::domain_state_family_naming_tests::Line)> = {
        let mut v: Vec<_> = l
            .rows
            .iter()
            .filter(|(addr, line)| **addr >= lo && **addr <= hi && !line.data)
            .map(|(addr, line)| (*addr, line.clone()))
            .collect();
        v.sort_unstable_by_key(|(addr, _)| *addr);
        v
    };
    assert_eq!(
        rows.len(),
        10,
        "擦除返回到落笔之间现采 10 条指令；条数变了说明这一截的形状被改过，\
         下面的断言就不再是在说同一件事"
    );
    assert!(
        p254_calls_in(&l, lo, hi).is_empty(),
        "这一截里出现了 JSR：那就有人能挤在擦的一遍与画的一遍中间，\
         【P253a】176/176 的解释要整个重写"
    );
    assert!(
        rows.iter().all(|(_, line)| line.mnemonic != "JMP"),
        "这一截里出现了 JMP：可能有跳板绕进别的画手"
    );
    let stores: Vec<(u16, u16)> = rows
        .iter()
        .filter(|(_, line)| {
            matches!(
                line.mnemonic.as_str(),
                "STA" | "STX" | "STY" | "INC" | "DEC"
            )
        })
        .map(|(addr, line)| (*addr, p254_operand_addr(&line.operand)))
        .collect();
    assert_eq!(
        stores.len(),
        3,
        "这一截里改内存的必须只有三条（这枚记录的旧状态 + 两个零页刻度），\
         现采 {stores:?}"
    );
    let page_hi = HIRES_PAGE_BASE + sabotage_domain::HIRES_PAGE_SIZE as u16 - 1;
    assert!(
        stores
            .iter()
            .all(|(_, target)| !(HIRES_PAGE_BASE..=page_hi).contains(target)),
        "这一截里竟有一笔写向 HiRES 页：{stores:?}"
    );
}

/// 【P254a】两枚记录之间（本枚画完 → 回边 → 下一枚擦之前）唯一的调用是破片：
/// [`ADD_BOMB_SHRAPNEL_ENTRY`]，且它排在**本枚落笔之后**。⇒ 破片是唯一有机会挤在两枚记录中间的
/// 写者，而它对【P253a】那 176 格**永远在下游**，喂不到同一枚的落笔前。
/// 顺带把循环上限钉成域常量的来处：`CPX #$02` = 域里两枚记录位。
#[test]
fn the_bomb_loop_holds_two_records_and_shrapnel_is_the_only_call_between_records() {
    let l = listing();
    let calls = p254_calls_in(
        &l,
        crate::ram_map::UPDATE_BOMBS_DRAW_RETURN,
        P254_BOMB_ROUTINE_END,
    );
    assert_eq!(
        calls,
        vec![(
            crate::ram_map::UPDATE_BOMBS_SHRAPNEL_RETURN - 3,
            crate::ram_map::ADD_BOMB_SHRAPNEL_ENTRY
        )],
        "本枚落笔之后到 routine 末尾之间的调用表变了：破片之外的写者一旦进来，\
         下一枚记录的擦除遍就可能读到别人的墨"
    );
    let rts = crate::ram_map::DRAW_BOMB_ENTRY - 1;
    assert_eq!(l.at(rts, "P254a routine 末尾").mnemonic, "RTS");
    assert!(
        l.at(rts - 7, "P254a 循环上限").is("CPX", "#$02"),
        "循环上限不再是 #$02：域里的记录位数与机器不再同源"
    );
    assert_eq!(
        sabotage_domain::BOMB_SLOTS,
        2,
        "机器用 CPX #$02 数两枚记录，域里的记录位数必须是同一个 2"
    );
    assert!(
        l.at(rts - 3, "P254a 回边").is(
            "JMP",
            &format!("${:04X}", crate::ram_map::UPDATE_BOMBS_LOOP)
        ),
        "回边不再跳回循环头：两枚记录的先后关系要重新推"
    );
}

/// 【P254a】★把两遍之间的"没有通路"接到**帧体阶段表**上（【P232a】的 15 阶段次序）：
/// `update_shells`（`$5EAC`）与 `update_bombs`（`$69D6`）在帧体里**紧邻**，弹壳在前。
/// ⇒ 同一帧里能赶在炸弹落笔之前上墨的画手，按机器次序只剩：弹壳像素，以及比弹壳更早的
/// 地面带／伞兵／分数／炮座这些**静态**位置 —— 这正好对上【P253a】帧 **4,974** 那一格
/// 的归因（`ShellPixel` 在同帧这遍之前点亮）。★于是"自然 `$6B06` 要什么激励"从一句愿望
/// 缩成一句可检查的话：**弹壳像素必须落在下落中这枚炸弹这一遍要合并的那一格上**。
///
/// 牙：把帧体阶段表里这两行的次序调换 ⇒ 本证人立刻变红（阶段表与域帧序不再同源）。
#[test]
fn the_shell_stage_paints_before_the_bomb_stage_in_the_frame_body() {
    use crate::domain_frame_stage_naming_tests::STAGES;
    let stage_of = |ret: u16| {
        STAGES
            .iter()
            .position(|row| row.1 == ret)
            .unwrap_or_else(|| panic!("帧体阶段表里没有返回点 ${ret:04X}"))
    };
    let shells = stage_of(crate::ram_map::LATE_UPDATE_SHELLS_RETURN);
    let bombs = stage_of(crate::ram_map::LATE_UPDATE_BOMBS_RETURN);
    assert!(
        shells < bombs,
        "弹壳阶段必须排在炸弹阶段之前：否则帧 4,974 那格的归因要重新解释"
    );
    assert_eq!(
        bombs,
        shells + 1,
        "★这两阶段在帧体里必须紧邻（中间不插别的画手）——「弹壳是同一帧里唯一赶得上\
         炸弹落笔的写者」这句就靠这个紧邻"
    );
    assert_eq!(
        STAGES[shells].3, "update_shells",
        "阶段表的行序没变但callee 换了人？"
    );
    assert_eq!(STAGES[bombs].3, "update_bombs");
}

/// 【P255a】把【P254a】那句静态结论搬到动态上量的那张表：全 608 笔 merge 字节上，
/// **本帧之内**这一格曾被**非炸弹**画手写过的次数、那些墨活到落笔的时刻还剩几次。
#[derive(Default)]
struct P255Ink {
    frames: u32,
    /// 与【P252a】/【P253a】同一口径的 merge 字节总数（armed 遍要画的非零 sprite 字节）
    merge_bytes: u32,
    /// 落笔这一笔在写流里找不到的次数（应当恒为 0；不为 0＝归因写错）
    unmatched: u32,
    /// ★落笔之前，本帧之内这一格被**非炸弹**画手写过的次数
    inked_in_frame: u32,
    /// ★其中墨**活到落笔**那一刻的（`page_before != 0`）——击杀入口闸放行的那一族
    inked_alive_at_merge: u32,
    /// ★其中墨到了、却被同一帧某一遍擦除盖掉的
    inked_then_erased: u32,
    /// ★墨那一笔排在**这遍的擦除那一笔之后**（＝真的挤进擦与画之间；【P253a】的空集在这里验）
    inked_between_passes: u32,
    /// 送墨者的分布（取落笔前最近的那一笔），按 [`PageWriter::ALL`] 顺序
    inker: [u32; PAGE_WRITER_SLOTS],
    /// 抹掉那格墨的擦除遍落在哪一枚记录的旧盒子里
    erased_by_own_pass: u32,
    erased_by_sibling_pass: u32,
    erased_by_unknown_pass: u32,
    /// 逐条留名（只留前 16 条）：(帧, 地址, 送墨者, 墨是否活到落笔)
    cases: Vec<(u32, u16, PageWriter, bool)>,
}

/// 骑【P213a】那只手，与【P252a】/【P253a】同一条命同一批活炸弹帧，逐 merge 字节问一遍：
/// 「这一格在本帧之内被谁送过墨，那墨活到落笔了吗」。
///
/// 落笔那一笔不靠猜：它必须满足 `before == page_before` 且 `after == page_before ^ sprite`
/// （XOR 合并的算术），在代码里 `expect` 钉住——找不到就是归因写错，不是世界线的错。
/// 送墨者取**落笔之前最近的一笔**同址改动，且写者既不是 `BombErase` 也不是 `BombDraw`。
fn p255_ink_in_the_box_seeded(rng_seed: u32) -> P255Ink {
    let mut m = boot_quiet_game(rng_seed);
    let snapshot = domain_export::snapshot(&m.bus);
    let mut page = Screen::from_page(&page_of(&m)).expect("the board's page is a page");
    page.arm_bomb_draw_log();
    page.arm_page_change_log();
    let mut game = Game::new(snapshot, page);
    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    let mut ink = P255Ink::default();
    loop {
        let view = BotView::from_snapshot(game.snapshot());
        let key = decide(&view, &mut history, latch.frame);
        if let Some(key) = key {
            m.key_down(key);
            latch.issue(key);
            game.press_key(key);
        }
        let buttons = [m.bus.button[0], m.bus.button[1]];
        let before = game.snapshot().clone();
        let frame = ink.frames;
        game.clear_bomb_draw_log();
        let _ = game.tick(0, buttons);
        if !before
            .bombs
            .iter()
            .any(|b| b.status != 0 && b.y < BOMB_CONTACT_FLOOR)
        {
            latch.advance();
            let pc = m.run_frame(400_000);
            m.key_up();
            if pc != MAIN {
                assert_eq!(pc, KEYLOOP, "frame {frame}: left MAIN to {pc:#06X}");
                break;
            }
            assert_eq!(
                game.page().page().as_slice(),
                page_of(&m).as_slice(),
                "frame {frame}: the page drifted — the write stream above would no longer be the board's"
            );
            ink.frames += 1;
            continue;
        }
        {
            let changes = game.page().page_changes();
            let log = game.page().bomb_draw_log();
            let arrivals = log.arrivals().to_vec();
            for slot in 0..before.bombs.len() {
                let bomb = before.bombs[slot];
                if bomb.status == 0 || bomb.y >= BOMB_CONTACT_FLOOR {
                    continue;
                }
                for arrival in arrivals
                    .iter()
                    .filter(|ar| ar.arm && ar.row == bomb.y && ar.col == bomb.x_hi)
                {
                    for (index, &sprite) in arrival.sprite.iter().enumerate() {
                        if sprite == 0 {
                            continue;
                        }
                        ink.merge_bytes += 1;
                        let column = bomb.x_hi.wrapping_add((index % 2) as u8);
                        let row = bomb.y.wrapping_add((index / 2) as u8);
                        let addr = hires_line(row).wrapping_add(u16::from(column));
                        if !is_hires_address(addr) {
                            continue;
                        }
                        let before_byte = arrival.page_before[index];
                        let drawn = before_byte ^ sprite;
                        let Some(draw_idx) = changes.iter().position(|c| {
                            c.addr == addr && c.before == before_byte && c.after == drawn
                        }) else {
                            ink.unmatched += 1;
                            continue;
                        };
                        let Some(inker_idx) = changes[..draw_idx].iter().rposition(|c| {
                            c.addr == addr
                                && !matches!(c.writer, PageWriter::BombErase | PageWriter::BombDraw)
                        }) else {
                            continue;
                        };
                        ink.inked_in_frame += 1;
                        let inker = changes[inker_idx].writer;
                        ink.inker[p252_slot(inker)] += 1;
                        let alive = before_byte != 0;
                        if alive {
                            ink.inked_alive_at_merge += 1;
                        }
                        // 这一遍的擦除那一笔：落笔之前最近的一笔 `BombErase` 同址改动
                        let erase_idx = changes[..draw_idx]
                            .iter()
                            .rposition(|c| c.addr == addr && c.writer == PageWriter::BombErase);
                        if let Some(ei) = erase_idx {
                            if ei > inker_idx {
                                ink.inked_between_passes += 1;
                            }
                            if !alive {
                                ink.inked_then_erased += 1;
                                match p253_erase_owner(addr, &before, slot) {
                                    Some(true) => ink.erased_by_own_pass += 1,
                                    Some(false) => ink.erased_by_sibling_pass += 1,
                                    None => ink.erased_by_unknown_pass += 1,
                                }
                            }
                        }
                        if ink.cases.len() < 16 {
                            ink.cases.push((frame, addr, inker, alive));
                        }
                    }
                }
            }
        }
        latch.advance();
        let pc = m.run_frame(400_000);
        m.key_up();
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "frame {frame}: left MAIN to {pc:#06X}");
            break;
        }
        assert_eq!(
            game.page().page().as_slice(),
            page_of(&m).as_slice(),
            "frame {frame}: the page drifted — the write stream above would no longer be the board's"
        );
        ink.frames += 1;
    }
    ink
}

/// 【P255a】★把【P254a】的静态结论（两遍之间没有通路）搬到动态上量，答案把我自己的猜测
/// **否证**了，而且把门槛①的瓶颈换了地方：
///
/// 我原本以为「弹壳往炸弹要合并的格子里送墨」这件事应远多于一次，只是墨总被自己的擦除遍
/// 抢在前面盖掉。这条命（种子 `$8ACE`／5,128 帧／608 笔 merge 字节）量出来是：
///
/// ```text
/// frames 5128 | merge_bytes 608 | unmatched 0
/// inked_in_frame 1 | alive 1 | erased 0 | between 0
/// inker ShellPixel=1
/// cases [(4974, $21BA, ShellPixel, alive)]
/// ```
///
/// ★**一帧之内送墨进这一格，整条命只发生 1 次**；而那 1 次墨**活着**到了落笔（`alive = 1`／
/// `erased = 0`）——正好就是【P251a】/【P252a】唯一那次进扫描（帧 4,974 的 `$21BA`）。
/// ⇒ **瓶颈不是时序，是共位**：墨一旦到了这一格就活（1/1），缺的是「弹壳像素落进下落中这枚
/// 炸弹这一遍合并的那一格」这件事本身。门槛①因此不再是「让墨赶在这遍之前」——赶得到的时候
/// 它就没被擦过——而是**几何**：弹道与炸弹下落要在这 2×4 的格子里相遇。
/// ★【P252a】那本「608 格里 436 格是别的画手的墨」与本批不矛盾：那 436 格的墨是**以前若干帧**
/// 留下的（写流每帧清空，所以本批看不到它们），本批只数**本帧之内**送进来的墨。
///
/// 恒等式 `alive + erased == inked_in_frame` 在证人里钉住：送进来的墨要么活到落笔，要么被
/// 同一帧的擦除遍盖掉，不许有第三种去向。`between == 0` 是【P253a】那句「空集」在**全部 608 笔**
/// 上的版本（不止那 176 笔被吃掉的）。
#[test]
fn p255a_ink_reaching_a_falling_bombs_cell_is_one_event_in_the_whole_ride() {
    let ink = p255_ink_in_the_box_seeded(0x8ACE);
    assert_eq!(ink.frames, 5_128, "与【P252a】/【P253a】必须是同一条命");
    assert_eq!(
        ink.merge_bytes, 608,
        "merge 字节族与【P251a】/【P252a】同数"
    );
    assert_eq!(ink.unmatched, 0, "每笔落笔都要在写流里找得到那笔 XOR 合并");
    assert_eq!(
        ink.inked_in_frame, 1,
        "★整条命里「本帧之内有别的画手往这一格送墨」只发生一次；变了就说明弹道或下落几何\
         被改过——那正是门槛①的尺寸"
    );
    assert_eq!(
        ink.inked_alive_at_merge, 1,
        "★那一次墨活着到了落笔（＝唯一那次进扫描）；墨一到达就被擦掉的次数仍是 0"
    );
    assert_eq!(
        ink.inked_then_erased, 0,
        "「墨被自己抢擦」这一族在这条命里不存在"
    );
    assert_eq!(
        ink.inked_between_passes, 0,
        "★【P253a】的空集在全部 608 笔上的版本：没有一笔墨挤在这两遍中间"
    );
    assert_eq!(
        ink.inked_alive_at_merge + ink.inked_then_erased,
        ink.inked_in_frame,
        "送进来的墨只有两种去向：活到落笔，或被同一帧的擦除遍盖掉"
    );
    assert_eq!(
        ink.inker[p252_slot(PageWriter::ShellPixel)],
        ink.inked_in_frame,
        "送墨者只有弹壳像素——别的画手连一次都没有"
    );
    assert_eq!(
        ink.cases.as_slice(),
        [(4_974, 0x21BAu16, PageWriter::ShellPixel, true)].as_slice(),
        "逐条留名也要钉住：与【P252a】/【P253a】那唯一一次进扫描同一帧同一格"
    );
}

/// 【P255a】探针：换种子看「一帧之内送墨进这一格」到底是不是恒为一次。四种子各 5 秒上下。
#[test]
#[ignore = "P255a 探针：逐种子打印送墨分布，需要 --ignored 手动跑"]
fn p255a_probe_ink_in_the_box_across_seeds() {
    for seed in [0x0000_u32, 0x291B, 0x8ACE, 0xFFFF] {
        let ink = p255_ink_in_the_box_seeded(seed);
        println!(
            "seed ${seed:04X}: frames {} | merge {} | unmatched {} | inked {} | alive {} | erased {} | between {}",
            ink.frames,
            ink.merge_bytes,
            ink.unmatched,
            ink.inked_in_frame,
            ink.inked_alive_at_merge,
            ink.inked_then_erased,
            ink.inked_between_passes
        );
        println!("  inker   {}", p252_census_lines(&ink.inker).join(" "));
        println!(
            "  owners  own {} sib {} unknown {}",
            ink.erased_by_own_pass, ink.erased_by_sibling_pass, ink.erased_by_unknown_pass
        );
        println!("  cases   {:?}", ink.cases);
    }
}

/// 【P256a】一条变体命的「送墨」尺子：换了开火／扫瞄律之后，弹壳像素到底有没有落进
/// 下落中这枚炸弹这一遍合并的那一格。字段口径与 [`P255Ink`] 逐字相同，只是命换了来源——
/// 【P255a】骑的是与机器逐帧对账的那条命，这里骑 [`domain_survival_bot_tests::variant_key`]
/// 那套**纯域内**变体命（无机器对账，边界就写在这里）。
#[derive(Default)]
struct P256Ink {
    variant: u8,
    /// 这一条命跑到第几帧离开游戏（`awaits_key`）；跑满上限则是 `cap`
    frames: u32,
    /// 有几帧存在「还在接触地板之上」的活炸弹（★`merge_bytes == 0` 要靠这一格解释，不能靠猜：
    /// 这些变体很可能死在第一枚炸弹落下之前）
    bomb_frames: u32,
    /// 第一帧有活炸弹的帧号；整条命没见过炸弹就是 `None`
    first_bomb_frame: Option<u32>,
    merge_bytes: u32,
    unmatched: u32,
    inked_in_frame: u32,
    inked_alive_at_merge: u32,
    inked_then_erased: u32,
    /// 【P258a】墨**没**亮到落笔，而且这一遍的擦笔根本没碰过那一格——是被别的写者抹掉的
    /// （多半是送墨者自己那一遍的擦笔）。★旧尺子没有这一格：`inked <= 1` 时「没亮」必然
    /// 「被这一遍擦掉」，两格分不出差别；21/22 行一次跑出 5 笔落笔，缺口才露出来（22 行 5 笔里
    /// 3 笔落在这里）。补上它，`alive + erased + dark_other == inked` 才是**逐笔**守恒而不是巧合。
    inked_dark_other: u32,
    inked_between_passes: u32,
    /// 落笔那一刻亮着的笔数＝击杀入口闸放行过几笔（门槛①的直接尺子）
    lit_at_merge: u32,
    inker: [u32; PAGE_WRITER_SLOTS],
    /// 逐条留名（只留前 8 条）：(帧, 地址, 送墨者, 墨是否活到落笔)
    cases: Vec<(u32, u16, PageWriter, bool)>,
}

/// 骑 [`domain_survival_bot_tests::variant_key`] 那条**纯域内**变体命，逐 merge 字节量「送墨」。
///
/// ★为什么允许这里不骑机器：本批要找的是**哪种玩家激励**能让弹壳像素落进那一格——搜索空间里
/// 每条候选命都得跑一遍，而机器逐帧对账一条要跑几十秒。域内命跑完若真出现「墨活到落笔」，
/// ★必须回机器重跑一遍才算门槛①的证据（这条边界在证人与台账里都写明，不当已证）。
fn p256_variant_ink_census(cap: u32, variant: u8) -> P256Ink {
    let mut game =
        crate::domain_opening_tests::domain_opening(sabotage_domain::Bcd16::new(0x34, 0x12));
    game.arm_page_change_log();
    game.arm_bomb_draw_log();
    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    let mut ink = P256Ink {
        variant,
        ..P256Ink::default()
    };
    for frame in 0..cap {
        let view = BotView::from_snapshot(game.snapshot());
        let key = crate::domain_survival_bot_tests::variant_key(
            variant,
            &view,
            &mut history,
            frame,
            latch.frame,
        );
        if let Some(key) = key {
            latch.issue(key);
            game.press_key(key);
        }
        let before = game.snapshot().clone();
        game.clear_bomb_draw_log();
        latch.advance();
        game.tick(0, [false, false]);
        let live: Vec<usize> = (0..before.bombs.len())
            .filter(|&slot| {
                before.bombs[slot].status != 0 && before.bombs[slot].y < BOMB_CONTACT_FLOOR
            })
            .collect();
        if !live.is_empty() {
            ink.bomb_frames += 1;
            if ink.first_bomb_frame.is_none() {
                ink.first_bomb_frame = Some(frame);
            }
            let changes = game.page().page_changes();
            let arrivals = game.page().bomb_draw_log().arrivals().to_vec();
            for slot in live {
                let bomb = before.bombs[slot];
                for arrival in arrivals
                    .iter()
                    .filter(|ar| ar.arm && ar.row == bomb.y && ar.col == bomb.x_hi)
                {
                    for (index, &sprite) in arrival.sprite.iter().enumerate() {
                        if sprite == 0 {
                            continue;
                        }
                        ink.merge_bytes += 1;
                        let column = bomb.x_hi.wrapping_add((index % 2) as u8);
                        let row = bomb.y.wrapping_add((index / 2) as u8);
                        let addr = hires_line(row).wrapping_add(u16::from(column));
                        if !is_hires_address(addr) {
                            continue;
                        }
                        let before_byte = arrival.page_before[index];
                        let drawn = before_byte ^ sprite;
                        if before_byte != 0 {
                            ink.lit_at_merge += 1;
                        }
                        let Some(draw_idx) = changes.iter().position(|c| {
                            c.addr == addr && c.before == before_byte && c.after == drawn
                        }) else {
                            ink.unmatched += 1;
                            continue;
                        };
                        let Some(inker_idx) = changes[..draw_idx].iter().rposition(|c| {
                            c.addr == addr
                                && !matches!(c.writer, PageWriter::BombErase | PageWriter::BombDraw)
                        }) else {
                            continue;
                        };
                        ink.inked_in_frame += 1;
                        let inker = changes[inker_idx].writer;
                        ink.inker[p252_slot(inker)] += 1;
                        let alive = before_byte != 0;
                        if alive {
                            ink.inked_alive_at_merge += 1;
                        }
                        // ★【P258a】三格互斥且穷尽。「被擦掉」必须擦笔落在**送墨之后**——旧码
                        // 只要那格在落笔前有过一次擦笔就记账，擦笔早于送墨也算，于是「没亮」的
                        // 笔数被算进 erased、又漏掉真正抹掉它的那一位写者。`inked <= 1` 的旧语料
                        // 里这条 tightening 不改任何数字（那批 erased 全是 0），21/22 行才需要它。
                        let erased_after_ink = changes[..draw_idx]
                            .iter()
                            .rposition(|c| c.addr == addr && c.writer == PageWriter::BombErase)
                            .is_some_and(|ei| ei > inker_idx);
                        if erased_after_ink {
                            ink.inked_between_passes += 1;
                        }
                        if !alive && erased_after_ink {
                            ink.inked_then_erased += 1;
                        }
                        if !alive && !erased_after_ink {
                            ink.inked_dark_other += 1;
                        }
                        if ink.cases.len() < 8 {
                            ink.cases.push((frame, addr, inker, alive));
                        }
                    }
                }
            }
        }
        if game.snapshot().awaits_key {
            // ★与 [`bot_ride_variant`] 同口径：死亡那一帧不计进「跑过的帧数」，那张存活表才可比
            ink.frames = frame;
            break;
        }
        ink.frames = frame + 1;
    }
    ink
}

/// 【P256a】换弹道找门槛①：把【P155a】那套变体扫瞄律（纯域内，含 `p = 16/20/24/28/32/40`
/// 那族扫瞄）逐条用【P255a】的「送墨」尺子重读一遍——存活表早就有了，**送墨表一条没有**。
/// ★探针跑出来的东西进台账，证人只钉两条稳的：变体 2（出厂律）必须与【P255a】那条机器命
/// 同读数（`inked 1`／`alive 1`／`erased 0`／`between 0`／`lit_at_merge 1`），因为它就是同一条命
/// 的纯域内重跑；恒等式 `alive + erased == inked` 对每条变体成立。
#[test]
fn p256a_the_shipped_policy_census_reproduces_the_machine_ride_reading() {
    let ink = p256_variant_ink_census(6_000, 2);
    assert_eq!(
        ink.frames, 5_128,
        "纯域内变体 2 的死亡帧要仍是 5,128（【P155a】那张表的行）"
    );
    assert_eq!(
        ink.merge_bytes, 608,
        "merge 字节族与【P251a】/【P255a】同数"
    );
    assert_eq!(ink.unmatched, 0, "每笔落笔都要在写流里找得到那笔 XOR 合并");
    assert_eq!(
        (
            ink.inked_in_frame,
            ink.inked_alive_at_merge,
            ink.inked_then_erased,
            ink.inked_between_passes
        ),
        (1, 1, 0, 0),
        "★纯域内重跑必须与【P255a】那条机器命逐字同读数，否则这条搜索尺子量的就不是同一样东西"
    );
    assert_eq!(
        ink.lit_at_merge, 1,
        "击杀入口闸整条命放行 1 笔＝【P251a】那个唯一一次进扫描"
    );
    assert_eq!(
        ink.cases.as_slice(),
        [(4_974, 0x21BAu16, PageWriter::ShellPixel, true)].as_slice(),
        "同一帧同一格同一个送墨者"
    );
}

/// 送墨表的一行：`(变体, 死亡帧, 有活炸弹的帧数, 首枚活炸弹帧, merge 字节, 本帧送墨, 活到落笔, 落笔时亮)`
type P256Row = (u8, u32, u32, Option<u32>, u32, u32, u32, u32);

/// 【P256a】★送墨表：【P155a】那十条变体律（何时开火／扫瞄形状）逐条用【P255a】的「送墨」
/// 尺子读一遍，钉成一张表。此前那张表只有存活一列，送墨一列**一条都没有**。
///
/// ★表里最要紧的一列不是 `inked`，而是 `first_bomb_frame`：十条律里有八条**整条命没见过一枚
/// 还在接触地板之上的炸弹**（`bomb_frames == 0`），它们那行 `merge_bytes == 0` 是**尺子空转**，
/// 不是「这条弹道没把墨送进那一格」。出厂律（变体 2／4）的首枚活炸弹在 f4,943，这八条律**全部
/// 死在它之前** ⇒ 「换开火节拍／换扫瞄形状」这条激励轴在门槛①上连取样都不成立，谈不上读数。
///
/// 顺带钉住尺子本身不扰动被量的东西：挂着 `arm_page_change_log` + `arm_bomb_draw_log` 两把
/// 日志尺子骑出来的死亡帧，与【P155a】那条不挂尺子的裸骑乘逐条相同。
#[test]
fn p256a_the_ink_table_across_the_variant_sweep() {
    let mut rows: Vec<P256Row> = Vec::new();
    for variant in 0..18u8 {
        let ink = p256_variant_ink_census(6_000, variant);
        assert_eq!(ink.variant, variant, "行标签必须是自己那条律");
        assert_eq!(
            ink.inked_alive_at_merge + ink.inked_then_erased + ink.inked_dark_other,
            ink.inked_in_frame,
            "变体 {variant}：本帧送进来的墨要么活到落笔，要么被这枚炸弹自己的擦除遍擦掉，要么被别的写者抹掉——三格必须穷尽，不能有一笔两头都不算（【P258a】把第三格补上；这批旧语料里它恒为 0）"
        );
        assert_eq!(
            ink.frames,
            crate::domain_survival_bot_tests::bot_ride_variant(6_000, variant),
            "变体 {variant}：挂上两把日志尺子的骑乘必须与【P155a】那条裸骑乘是同一条命（尺子不扰动被量的东西）"
        );
        rows.push((
            ink.variant,
            ink.frames,
            ink.bomb_frames,
            ink.first_bomb_frame,
            ink.merge_bytes,
            ink.inked_in_frame,
            ink.inked_alive_at_merge,
            ink.lit_at_merge,
        ));
    }
    assert_eq!(
        rows.as_slice(),
        [
            // 变体, 死亡帧, 有活炸弹的帧数, 首枚活炸弹帧, merge 字节, 本帧送墨, 活到落笔, 落笔时亮
            (0, 1_318, 0, None, 0, 0, 0, 0),
            (1, 4_509, 0, None, 0, 0, 0, 0),
            (2, 5_128, 77, Some(4_943), 608, 1, 1, 1),
            (3, 2_775, 0, None, 0, 0, 0, 0),
            (4, 5_128, 77, Some(4_943), 608, 1, 1, 1),
            (5, 4_509, 0, None, 0, 0, 0, 0),
            (6, 4_021, 0, None, 0, 0, 0, 0),
            (7, 3_151, 0, None, 0, 0, 0, 0),
            (8, 3_348, 0, None, 0, 0, 0, 0),
            (9, 719, 0, None, 0, 0, 0, 0),
            // 【P257a】三条新族：开火相位 δ=0/1（10/11）、开火速率 extra=1/2/3（12/13/14）、
            // 扫瞄相位 σ=5/10/15（15/16/17）——全部以变体 4（p=20 那一族）为基准；
            // ★行 10 是行 4 的 δ=0 对照（按键流逐帧全等），行 15..17 全部死在首枚炸弹之前
            (10, 5_128, 77, Some(4_943), 608, 1, 1, 1),
            (11, 3_958, 0, None, 0, 0, 0, 0),
            (12, 1_285, 0, None, 0, 0, 0, 0),
            (13, 2_045, 0, None, 0, 0, 0, 0),
            (14, 2_362, 0, None, 0, 0, 0, 0),
            (15, 4_833, 0, None, 0, 0, 0, 0),
            (16, 3_769, 0, None, 0, 0, 0, 0),
            (17, 3_454, 0, None, 0, 0, 0, 0),
        ]
        .as_slice(),
        "送墨表：(变体, 死亡帧, 有活炸弹的帧数, 首枚活炸弹帧, merge 字节, 本帧送墨, 活到落笔, 落笔时亮)"
    );
    let blind: Vec<u8> = rows
        .iter()
        .filter(|row| row.2 == 0)
        .map(|row| row.0)
        .collect();
    assert_eq!(
        blind.as_slice(),
        [0u8, 1, 3, 5, 6, 7, 8, 9, 11, 12, 13, 14, 15, 16, 17].as_slice(),
        "★十八条律里有**十五条**整条命没碰过一枚接触地板之上的炸弹——它们的 merge 零是空转，不是证据"
    );
    for row in rows.iter().filter(|row| row.2 == 0) {
        assert_eq!(
            (row.3, row.4),
            (None, 0),
            "变体 {}：没见过炸弹 ⇒ 这一行的首弹帧与 merge 字节必然都是空转",
            row.0
        );
        assert!(
            row.1 < 4_943,
            "变体 {}：死在首枚活炸弹 f4,943 之前 ⇒ 「没见过炸弹」是命太短，不是炸弹不出现",
            row.0
        );
    }
    for row in rows.iter().filter(|row| row.2 > 0) {
        assert_eq!(
            (row.3, row.4, row.5, row.6, row.7),
            (Some(4_943), 608, 1, 1, 1),
            "变体 {}：★三条活得过 f4,943 的律（出厂律 2／p=20 的 4／开火相位 δ=0 的 10＝4 的对照）在这把尺子上逐字相同 ⇒ ★送墨次数在这三条激励轴上**从来没离开过 1**",
            row.0
        );
    }
    let sampling: Vec<u8> = rows
        .iter()
        .filter(|row| row.2 > 0)
        .map(|row| row.0)
        .collect();
    assert_eq!(
        sampling.as_slice(),
        [2u8, 4, 10].as_slice(),
        "★只有这三条律给得出读数（其中 10 是 4 的 δ=0 对照）；其余十五条连取样都不成立"
    );
    let blind_death_max = rows
        .iter()
        .filter(|row| row.2 == 0)
        .map(|row| row.1)
        .max()
        .unwrap_or(0);
    assert_eq!(
        blind_death_max, 4_833,
        "★最长寿的那条盲律（扫瞄相位 σ=5，变体 15）也只跑到 f4,833，比首枚活炸弹还早 110 帧"
    );
}

/// 【P257a】★相位族的对照证人：δ = 0 那道开火相位门必须是**空操作**，必须与变体 4（p = 20
/// 那一族的原律）逐字同读数。★这条不是装饰——我第一版把模写成 `FIRE_COOLDOWN + 1`（以为弹列
/// 周期是 3 帧），探针当场给出 **1,285 ≠ 5,128**，才现采出**实测周期是 2 帧**（减 1 与判 0 挤在
/// 同一帧 ⇒ 发射落在 0/2/4…）；门修成 `% FIRE_COOLDOWN` 之后这条对照才立起来。
#[test]
fn p257a_the_volley_phase_gate_at_zero_is_exactly_variant_fours_law() {
    let gated = p256_variant_ink_census(6_000, 10);
    let plain = p256_variant_ink_census(6_000, 4);
    assert_eq!(
        (
            gated.frames,
            gated.bomb_frames,
            gated.first_bomb_frame,
            gated.merge_bytes,
            gated.unmatched,
            gated.inked_in_frame,
            gated.inked_alive_at_merge,
            gated.inked_then_erased,
            gated.inked_between_passes,
            gated.lit_at_merge,
            gated.cases.as_slice()
        ),
        (
            plain.frames,
            plain.bomb_frames,
            plain.first_bomb_frame,
            plain.merge_bytes,
            plain.unmatched,
            plain.inked_in_frame,
            plain.inked_alive_at_merge,
            plain.inked_then_erased,
            plain.inked_between_passes,
            plain.lit_at_merge,
            plain.cases.as_slice()
        ),
        "δ = 0 的相位门必须一个字节都不改；若这条红了，说明相位族量的不是相位而是射速"
    );
}

/// 【P257a】探针：并排骑两条律，逐帧比**按键**与**整张快照**——「两条律读数相同」这句话到底该
/// 信到哪一层？现采三条答案（都需要 `--nocapture` 看打印）：① 行 10（δ=0 的相位门）与行 4
/// ⇒ 按键 **0** 处分歧、快照 **0** 处分歧 ⇒ 那道门在 δ=0 上确实是空操作，这条对照立得住；
/// ② 变体 15／16（σ=5／10）与变体 4 ⇒ 按键各差 **360**／**470** 帧、快照从 **f35**／**f31** 就
/// 分岔（先动的是 `desired_gun_angle` 与 `current_gun_angle`）⇒ σ 族确实换了一条律，不是把
/// 变体 4 抄一遍（★这一条就是抓出「σ 下标少加 1」那次口误的尺子）；③ 出厂闭环律 2 与开环
/// p=20 的 4 ⇒ 整条 5,128 帧只有 **99** 帧按键不同、**63** 帧快照不同，且直到 **f5,030** 才
/// 第一次分岔 ⇒ 这两条律几乎就是同一条命，闭环那部分只在最后九十几帧里说话。
#[test]
#[ignore = "P257a 探针：并排骑两条律逐帧比快照，需要 --ignored 手动跑"]
fn p257a_probe_how_deep_the_two_laws_agree() {
    for (a, b) in [(4u8, 15u8), (4u8, 16u8), (2u8, 4u8), (4u8, 10u8)] {
        let mut ga =
            crate::domain_opening_tests::domain_opening(sabotage_domain::Bcd16::new(0x34, 0x12));
        let mut gb =
            crate::domain_opening_tests::domain_opening(sabotage_domain::Bcd16::new(0x34, 0x12));
        let mut la = Latch::new(0x59);
        let mut lb = Latch::new(0x59);
        let mut ha = BotHistory::default();
        let mut hb = BotHistory::default();
        let mut first_key: Option<u32> = None;
        let mut first_state: Option<u32> = None;
        let mut state_diffs: u32 = 0;
        let mut key_diffs: u32 = 0;
        let mut fields: Vec<String> = Vec::new();
        for frame in 0..6_000u32 {
            let ka = crate::domain_survival_bot_tests::variant_key(
                a,
                &BotView::from_snapshot(ga.snapshot()),
                &mut ha,
                frame,
                la.frame,
            );
            let kb = crate::domain_survival_bot_tests::variant_key(
                b,
                &BotView::from_snapshot(gb.snapshot()),
                &mut hb,
                frame,
                lb.frame,
            );
            if ka != kb {
                key_diffs += 1;
                if first_key.is_none() {
                    first_key = Some(frame);
                }
            }
            if let Some(key) = ka {
                la.issue(key);
                ga.press_key(key);
            }
            if let Some(key) = kb {
                lb.issue(key);
                gb.press_key(key);
            }
            la.advance();
            ga.tick(0, [false, false]);
            lb.advance();
            gb.tick(0, [false, false]);
            let diff = crate::domain_tick_frame_tests::diff_fields(ga.snapshot(), gb.snapshot());
            if !diff.is_empty() {
                state_diffs += 1;
                if first_state.is_none() {
                    first_state = Some(frame);
                    fields = diff.iter().take(6).cloned().collect();
                }
            }
            if ga.snapshot().awaits_key || gb.snapshot().awaits_key {
                break;
            }
        }
        println!(
            "law {a} vs {b}: 按键分歧 {key_diffs} 帧（首帧 {first_key:?}）| 快照分歧 {state_diffs} 帧（首帧 {first_state:?}）| 头几处字段差 {fields:?}"
        );
    }
}

/// 【P258a】闭环那一族的送墨表：`P256Row` 再补两列（`dark_other`／`between`），因为这一族
/// 第一次让 `inked` 离开 1，两格分不开就说不清账。
type P258Row = (u8, u32, u32, Option<u32>, u32, u32, u32, u32, u32, u32);

/// 【P258a】★换「指向」这条轴，是送墨第一次离开 1 的那条轴。
///
/// 【P256a】量了开火节拍、【P257a】把「换弹道」拆成开火相位／开火速率／扫瞄相位三条子轴，
/// 全部挂在同一个**开环** `p = 20` 扇面上：能取样的三行送墨逐字都是 1。这批动的是没人动过的
/// 那个自由度——**枪口朝哪**。三行都调域自己的生产律（不是测试里现写的指向算术）：
///
/// | 行 | 律 | 死亡帧 | 有活炸弹的帧 | merge 字节 | 落笔时亮 | 本帧送墨 | 活到落笔 | 被这遍擦掉 | 被别的写者抹掉 |
/// |---|---|---|---|---|---|---|---|---|---|
/// | 20 | `lead_nearest_threat`（**不看炸弹**） | 5,092 | 117 | 928 | **39** | **0** | 0 | 0 | 0 |
/// | 21 | `shoot_bombs_first`（先打最低那枚） | **5,491** | 178 | 1,416 | 4 | **5** | 4 | 1 | 0 |
/// | 22 | 21 ＋只在已瞄准时开火 | 跑满 6,000 上限 | 144 | 1,120 | 6 | **5** | 2 | 0 | 3 |
///
/// ★两件事分开说清：
/// * **证到的**：`inked` 从 1 变成 5——同一格「弹壳像素落进下落炸弹这一遍合并的那一格」这件事，
///   在**纯域内**的一条命里发生了五次，其中行 21 有四次墨活到落笔。这是门槛①的**取样条件**，
///   此前从未具备（【P255a】整条 5,128 帧机器命只有 1 次）。
/// * **没证到的**：门槛①要的是机器 `$6B06`／击杀扫描入口真的走进。★这五行全是域内命，
///   没有一帧机器对账 ⇒ 下一批必须把这一族挂上机器骑法重跑，才算数。
///
/// 行 20 是这批最要紧的**对照**：闭环指向本身把「见过活炸弹的帧」从 77 抬到 117、把落笔时亮着的
/// 笔数抬到 **39**，可送墨是 **0** ⇒ 「页面上有亮着的字节」跟「那一格的亮是弹壳送进来的」是两件
/// 事，把这 39 当门槛①的读数会读错。行 20 与行 21 只差**目标表**（看不看炸弹）。
#[test]
fn p258a_pointing_at_the_bombs_sends_the_first_multiple_ink() {
    let mut rows: Vec<P258Row> = Vec::new();
    for variant in 20..=22u8 {
        let ink = p256_variant_ink_census(6_000, variant);
        assert_eq!(
            ink.inked_alive_at_merge + ink.inked_then_erased + ink.inked_dark_other,
            ink.inked_in_frame,
            "变体 {variant}：三格必须穷尽——inked {} 笔要分完（亮 {}／这遍擦 {}／别的写者抹 {}）",
            ink.inked_in_frame,
            ink.inked_alive_at_merge,
            ink.inked_then_erased,
            ink.inked_dark_other
        );
        assert_eq!(
            ink.frames,
            crate::domain_survival_bot_tests::bot_ride_variant(6_000, variant),
            "变体 {variant}：挂两把日志尺子的骑乘必须与裸骑乘同一条命（尺子不扰动被量的东西）"
        );
        assert_eq!(
            ink.unmatched, 0,
            "变体 {variant}：merge 字节仍要逐笔能在页面改动流里找到那一笔"
        );
        rows.push((
            ink.variant,
            ink.frames,
            ink.bomb_frames,
            ink.first_bomb_frame,
            ink.merge_bytes,
            ink.lit_at_merge,
            ink.inked_in_frame,
            ink.inked_alive_at_merge,
            ink.inked_then_erased,
            ink.inked_dark_other,
        ));
    }
    assert_eq!(
        rows.as_slice(),
        [
            // 变体, 帧数, 有活炸弹的帧, 首枚活炸弹, merge, 落笔时亮, 送墨, 活到落笔, 这遍擦掉, 别的写者抹掉
            (20, 5_092, 117, Some(4_817), 928, 39, 0, 0, 0, 0),
            (21, 5_491, 178, Some(4_817), 1_416, 4, 5, 4, 1, 0),
            (22, 6_000, 144, Some(4_796), 1_120, 6, 5, 2, 0, 3),
        ]
        .as_slice(),
        "闭环送墨表：(变体, 帧数, 有活炸弹的帧数, 首枚活炸弹帧, merge 字节, 落笔时亮, 本帧送墨, 活到落笔, 被这遍擦掉, 被别的写者抹掉)；★行 22 的 6,000 是**上限**不是死亡帧——它的死亡帧由【P258a】那条寿命证人钉在 10,210"
    );
    // ★送墨离开 1：这两行是门槛①的取样条件首次成立，也是它此前从未成立的反面证据。
    assert_eq!(rows[1].6, 5, "行 21：本帧送墨 5 笔");
    assert_eq!(rows[2].6, 5, "行 22：本帧送墨 5 笔");
    assert_eq!(rows[0].6, 0, "行 20（不看炸弹）：一笔都没有");
    assert_eq!(rows[0].5, 39, "行 20 落笔时亮着 39 笔——亮着的不是弹壳送的");
}

/// 【P258a】★行 22（闭环指向＋只在已瞄准时开火）把纯域内寿命从 5,128 抬到 **10,210** 帧——
/// 是此前所有开环行最好成绩（p=20 那行的 5,128）的两倍。
///
/// ★口径：纯域内裸骑乘（不挂页面尺子），与【P155a】那张存活表同一条缝，因此这两个数可以直接并排。
/// 上限给到 12,000 帧：行 22 在其内**会死**，所以这不是「跑满上限」那类读数。
/// ★仍未证：机器逐帧对账最长仍是 5,128（门槛④），以及难度峰值只有 **1**（门槛③要 ≥2，
/// 见 `p258a_probe_the_horizon_of_the_aimed_player`：波次峰值 5、`bomber_mode` 峰值 0x64、分数峰值 41）。
#[test]
fn p258a_the_aimed_player_outlives_every_open_loop_row() {
    let open_loop = crate::domain_survival_bot_tests::bot_ride_variant(12_000, 4);
    let aimed = crate::domain_survival_bot_tests::bot_ride_variant(12_000, 22);
    assert_eq!(
        open_loop, 5_128,
        "开环基准（p=20 那行）的死亡帧必须仍是那张表的 5,128"
    );
    assert_eq!(
        aimed, 10_210,
        "闭环行的死亡帧：10,210 帧，比开环基准多一倍——这条数是「指向」这个自由度买的"
    );
}

/// 【P256a】探针：把**全族**变体命逐条用「送墨」尺子读一遍（【P256a】十条 → 【P257a】十八条 →
/// 【P258a】二十三条，多出来的 20/21/22 是闭环指向那一族）。★跑完若某条变体出现
/// `alive > 0`（墨活到落笔），那才是门槛①的候选激励，必须回机器重跑一遍才算证据。
#[test]
#[ignore = "P256a 探针：逐变体打印送墨分布，需要 --ignored 手动跑"]
fn p256a_probe_ink_across_policy_variants() {
    for variant in 0..23u8 {
        let ink = p256_variant_ink_census(6_000, variant);
        println!(
            "variant {variant}: frames {} | bomb_frames {} first_bomb {:?} | merge {} | unmatched {} | lit_at_merge {} | inked {} | alive {} | erased {} | dark_other {} | between {}",
            ink.frames,
            ink.bomb_frames,
            ink.first_bomb_frame,
            ink.merge_bytes,
            ink.unmatched,
            ink.lit_at_merge,
            ink.inked_in_frame,
            ink.inked_alive_at_merge,
            ink.inked_then_erased,
            ink.inked_dark_other,
            ink.inked_between_passes
        );
        println!("  inker   {}", p252_census_lines(&ink.inker).join(" "));
        println!("  cases   {:?}", ink.cases);
    }
}

/// 【P258a】探针：把上限抬到 20,000 帧，量**闭环＋只在已瞄准时开火**这一行（22）到底骑多远，
/// 并沿途记下难度／波次／`bomber_mode`／分数的最大值与「见过活炸弹的帧数」。
///
/// ★为什么单独立一支：6,000 帧的上限是【P256a】沿用下来的，22 行**跑满了它**——「没在 6,000 帧
/// 内死」和「能骑多远」是两个问题，后者才是门槛③（难度 ≥2 的玩家证人）的入口。★口径同【P256a】
/// 全部表类证人：**纯域内**骑法，无机器逐帧对账，所以这里数出来的难度/波次只能算「域内的玩家在
/// 这个激励下会走到哪」，要当机器证据必须回 [`crate::domain_paddle_band_tests`] 那条对账骑法重跑。
#[test]
#[ignore = "P258a 探针：闭环玩家的寿命上限与难度读数，需要 --ignored 手动跑"]
fn p258a_probe_the_horizon_of_the_aimed_player() {
    const CAP: u32 = 20_000;
    for variant in 21..=22u8 {
        let mut game = crate::domain_opening_tests::domain_opening(Bcd16::new(0x34, 0x12));
        let mut latch = Latch::new(0x59);
        let mut history = BotHistory::default();
        let mut best_difficulty = 0u8;
        let mut best_wave = 0u8;
        let mut best_mode = 0u8;
        // Packed BCD compares as a raw `(hi, lo)` pair, so the running maximum needs no Ord.
        let mut best_score = (0u8, 0u8);
        let mut bomb_frames = 0u32;
        let mut lives = 1u32;
        let mut death = CAP;
        for frame in 0..CAP {
            let view = BotView::from_snapshot(game.snapshot());
            let key = crate::domain_survival_bot_tests::variant_key(
                variant,
                &view,
                &mut history,
                frame,
                latch.frame,
            );
            if let Some(key) = key {
                latch.issue(key);
                game.press_key(key);
            }
            latch.advance();
            game.tick(0, [false, false]);
            let snapshot = game.snapshot();
            best_difficulty = best_difficulty.max(snapshot.difficulty);
            best_wave = best_wave.max(snapshot.wave_counter);
            best_mode = best_mode.max(snapshot.bomber_mode);
            if (snapshot.score.hi, snapshot.score.lo) > best_score {
                best_score = (snapshot.score.hi, snapshot.score.lo);
            }
            if snapshot.bombs.iter().any(|bomb| bomb.is_active()) {
                bomb_frames += 1;
            }
            if snapshot.awaits_key {
                lives += 1;
                death = frame;
                break;
            }
        }
        println!(
            "variant {variant}: 停止帧 {death}（上限 {CAP}）| 命数 {lives} | 见过活炸弹的帧 {bomb_frames} \
             | 难度峰值 {best_difficulty} | 波次峰值 {best_wave} | bomber_mode 峰值 {best_mode:#04x} \
             | 分数峰值 {best_score:?}"
        );
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// 【P259b】把送墨尺子搬到机器逐帧对账的骑乘上：门槛①在「先打最低那枚炸弹」这条命上的直接读数
// ──────────────────────────────────────────────────────────────────────────────

/// 【P259a】钉下的那条对账命的死亡帧——这里逐字节复现它，尺子换一个都不许错位。
const P259B_DEATH_FRAME: u32 = 5_491;
/// 安全上限：与【P259a】证人的 `bot_life_to_death` 同参数。
const P259B_CAP: u32 = 12_000;

/// 【P261a】一次进闸时 shell 0 的现场：`(active, x_hi, dy 原值, dx 原值, 本帧炸弹的 velocity_index)`。
type Shell0Entry = (u8, u8, u16, u16, u8);
/// 【P261a】跟进里一帧的三闸实测：`(行差, 列差, 掩码是否亮)`——三个分量同时 `0/0/true`
/// 就是「三闸同帧全绿」。
type GateSample = (i32, i32, bool);

/// 【P261a】每次进闸之后**真帧**跟进的帧数：不外推、不假设两速，直接拿域快照（与机器
/// 逐帧逐字节相等）逐帧重算同一落笔格的三闸。12 取的是弹壳子步预算（非制导 12 步）——
/// 一帧最多走 12 个像素子步，跟进满 12 帧足够让行闸那 31/45/83 行的距离走完。
const P261A_FOLLOW: usize = 12;
/// 【P264a】一次「行闸＋列闸同帧绿」之后逐帧跟进的帧数（与【P261a】同一把尺，好横向比）。
const P264A_FOLLOW: usize = 12;

/// 【P264a】一次槽 0 交汇的**位级现场**（【P264a】把门槛①最后这一里量到「一个像素位」）：
/// `(帧, 页面地址, 落笔行, 落笔列, sprite 字节, 弹壳像素, 弹壳在本字节的位序,
/// sprite 在 0..6 里点亮的最邻近位序, 带符号位差)`——★后两位是 `Option`：sprite 可能
/// 只带 bit7（hires 的 mode 位，一个像素都没点亮），那时位差**不存在**，不是 0。
/// 起这个名字而不是就地写元组，是为了让 clippy 的 `type_complexity` 不再报，
/// 也让「位差」这一位在结构上有名有姓（用户常令：裸的复合读数要具名）。
type P264Scene = (u32, u16, u8, u8, u8, u8, u8, Option<u8>, Option<i8>);

/// 【P262a】三闸的**联合**漏斗：不再只看过了入口闸的那几格，而是把这条对账命里**每一笔
/// 真落笔的每一格**（亮与暗都算，入口闸放不放行都算）对着全部 8 个窗口槽逐帧问一遍——
/// 行闸绿的那些帧列差到底差多少、列闸绿的那些帧行差到底差多少、有没有哪一帧三把闸同开
/// （以及那一格的墨到底亮不亮）。八个槽都算，因为机器 `$42F5` 读的就是这八格，镜像也在内。
#[derive(Clone, Debug, Default)]
struct P262Joint {
    /// 被问过的 merge 格数（过完 `is_hires_address` 的那一层）
    cells: u32,
    /// `cells × 8` —— 每一格对八个窗口槽各问一次
    views: u32,
    /// 其中 `status != 0` 的视图（扫描体第一道就是它）
    status_live: u32,
    /// 行闸绿的视图数（`record.row == row_after`）
    row_green: u32,
    /// 列闸绿的视图数
    col_green: u32,
    /// 行、列两闸同帧绿的视图数
    row_col_green: u32,
    /// 【P264a】掩码闸绿（弹壳像素那一位与 sprite 在这一格点亮的位相交）的视图数
    mask_green: u32,
    /// 【P264a】行闸 ∧ 掩码闸同帧绿的视图数
    row_mask_green: u32,
    /// 【P264a】列闸 ∧ 掩码闸同帧绿的视图数
    col_mask_green: u32,
    /// 【P264a】★三闸同帧全绿的视图数（`geometry_green` 有 16 条上限，聚合数走这把标量尺）
    row_col_mask_green: u32,
    /// 三闸同帧全绿（行＝列＝掩码相交）的样本：`(帧, 地址, 槽, 这一格的墨亮不亮)`
    geometry_green: Vec<(u32, u16, usize, bool)>,
    /// 【P263a】行列两闸同帧绿的**全部**现场（至多 16 条，掩码亮不亮都记）：
    /// `(帧, 地址, 槽, 掩码亮不亮, 墨亮不亮)`——【P262a】只记掩码也相交的那些，于是
    /// 「对上了但掩码没相交」那一类在现场账里是空的，换词之后恰好需要它。
    at_row_col: Vec<(u32, u16, usize, bool, bool)>,
    /// 行闸绿的那些视图里**最贴近的列差**（绝对值）——「行对了列还差几列」
    closest_col_at_row: Option<u32>,
    /// 列闸绿的那些视图里**最贴近的行差**（绝对值）——「列对了行还差几行」
    closest_row_at_col: Option<u32>,
    /// 最贴近那一次「行差最小」发生在哪：`(帧, 槽, 掩码亮不亮)`
    closest_row_at_col_at: Option<(u32, usize, bool)>,
    /// 最贴近那一次「列差最小」发生在哪：`(帧, 槽, 掩码亮不亮)`
    closest_col_at_row_at: Option<(u32, usize, bool)>,
    /// 行闸绿的样本（至多 24 条）：`(帧, 槽, 当时的列差, 掩码亮不亮, 墨亮不亮)`
    at_row_green: Vec<(u32, usize, i32, bool, bool)>,
    /// 列闸绿的样本（至多 24 条）：`(帧, 槽, 当时的行差, 掩码亮不亮, 墨亮不亮)`
    at_col_green: Vec<(u32, usize, i32, bool, bool)>,
}

/// 【P259b】一条对账命上的「送墨→入口闸」报告。
///
/// 两套口径同骑一条命：[`P256Ink`] 那套数（merge 字节 / 送墨笔数 / 活到落笔的笔数）与
/// 【P251a】的闸门漏斗（入口闸放行的每一笔，往下真走了几道闸）。漏斗里每个计数只统计
/// **弹壳送墨**的字节——`every` 填这笔的全部读数，`inked` 只填这一笔自己；于是
/// `inked.merge_bytes` 就是送墨笔数，恒等式 `scan_entries + walked_other + walked_dark ==
/// merge_bytes` 逐笔成立（`views == 0` 恰好说明没过闸的笔一笔都没被误算）。
#[derive(Clone, Debug, Default)]
struct P259bReport {
    death: u32,
    ink_events: u32,
    ink_alive: u32,
    every: P251Funnel,
    inked: P251Funnel,
    /// 落笔在帧写流里找不到那笔 XOR 合并的笔数——【P256a】的 `unmatched` 同口径，证人钉 0
    unmatched: u32,
    /// 【P260a】**每次进闸**一行：该行 8 格里活着的那些记录的 `record.row − row_after`，
    /// **带符号**（行闸 `$6AEA cpy $77` 要的是 0）。负＝记录还挂在落笔格上方（弹壳没落下来），
    /// 正＝记录已经穿到下一行下面。4 行 × 每行若干格——17 那一格之外还有什么，全在这。
    /// 【P261a】改成**逐槽**（8 格都留，死槽 `None`）——`+17` 到底挂在哪一号槽上，
    /// 只有点名到槽才答得出来。
    signed_row_gaps: Vec<Vec<Option<i32>>>,
    /// 【P261a】**每次进闸**一行 shell 0 的现场（窗口槽 0 是 8 格里唯一「真弹壳记录」的形状：
    /// `scan_alias` 说它的 status/pixel/row 恰是 shell 0 的 `active`/`x.hi`/`y.hi`，其余七格
    /// 都是拿速度字节当状态读出来的镜像）。`None`＝这一次进闸时 shell 0 不活跃。
    /// `(active, x_hi, dy 原值 Fixed8x8, dx 原值 Fixed8x8, 本帧炸弹的 velocity_index)`。
    shell0_at_entries: Vec<Option<Shell0Entry>>,
    /// 【P261a】**每次进闸**一行：`x_pixel_to_column(shell0.x_hi) − 落笔格列`（列闸的现场），
    /// 以及 `x_pixel_mask(shell0.x_hi) & sprite != 0`（掩码闸）。shell 0 不活跃 ⇒ `None`。
    shell0_gates: Vec<Option<(i32, bool)>>,
    /// 【P261a】**每次进闸**一行：`(帧号, 域自己的 shell0.y.hi − row_after)`。域快照与机器
    /// 逐帧相等，这一格就是「真弹壳记录」在行闸前的真实距离（窗口槽 0 的镜像读法与它同源）。
    shell0_gap_rows: Vec<(u32, i32)>,
    /// 【P261a】**每次进闸**一行：`(is_steerable, current_gun_angle)`——弹壳速度闸的两个活字节。
    /// 实测这条命上 `is_steerable` 恒为 1 ⇒ 速度**每帧**从 `SHELL_DELTA_TABLE[angle*4]` 重钉，
    /// 记录里的 `dx`/`dy` 只是上一次发射留下的旧向量——所以【P261a】第一版拿 `dx.hi`/`dy.hi`
    /// 当每帧速度是错的（`0x00F1` 整数部分是 0，可 8 个子步定点累加下来每帧照样 ≈8 行），
    /// 而「入口时刻两速外推」结构上不成立。shell 0 不活跃 ⇒ `None`。
    shell0_latch: Vec<Option<(u8, u8)>>,
    /// 【P261a】**每次进闸**一行，内层 = 该入口之后第 1~`P261A_FOLLOW` 帧的**实测**三闸：
    /// `(行差 shell.y.hi − row_after, 列差 x_pixel_to_column(shell.x.hi) − column, 掩码是否亮)`。
    /// 几何沿用入口那一刻的 `(slot, row_off, side, sprite)`，炸弹位置逐帧跟着域快照走；
    /// shell 0 在跟进中退役 ⇒ 那一帧 `None`。三闸同帧全绿 = 三个分量同时是 `0/0/true`。
    shell0_follow: Vec<Vec<Option<GateSample>>>,
    /// 【P262a】同一趟骑乘上的三闸联合漏斗（每一格 × 八槽，入口闸放行与否都算）
    joint: P262Joint,
    /// 【P264a】行闸与列闸同帧绿的那些**现场**（只记窗口槽 0＝真弹壳记录）；
    /// 逐字段口径见 [`P264Scene`]。
    cross264: Vec<P264Scene>,
    /// 【P264a】上面每一次交汇之后 `P264A_FOLLOW` 帧的**实测**三闸（同 [`GateSample`] 口径；
    /// 弹壳不活跃 ⇒ `None`）——问「差的那几位像素追不追得回来、行闸还开着没有」
    cross264_follow: Vec<Vec<Option<GateSample>>>,
    /// (帧, 地址, 送墨者, 墨是否活到落笔, 这笔是否过了入口闸)
    cases: Vec<(u32, u16, PageWriter, bool, bool)>,
    /// 【P265a】**字段面活跃度账**：字段名 → 这条命里它在**帧边界之间**改动过的次数。
    /// 尺子不外借——用的就是逐帧对账那同一台 [`diff_fields`]，只是两份快照都取自会话自己
    /// （上一帧边界 vs 这一帧边界），于是「这台尺在这条命上真的能看见哪些字段」第一次有数。
    /// 分歧行的形状是 `name: …` 或 `name[slot]: …`，取前缀作字段名。
    field_moves: BTreeMap<String, u32>,
    /// 【P265a】比过字段面的**帧边界**数（＝骑过的帧数 − 1；第一帧没有上一帧可比）。
    field_boundaries: u32,
    /// 【P265a】机器侧读不出 [`DomainSnapshot::printout`]（导出交 `None`）的帧数。
    /// 【P265a】当时这条数是**逐帧全量**：RAM 导不出「这页 40 列最近印过哪一对」，
    /// 于是这一枚的逐帧相等在机器上**永远空转**——域说什么都没人反驳。
    /// ★【P268a】口径 A 把它打掉：导出现在从 `$0400-$07FF` 现读这一对，这一枚**上了尺**，
    /// 所以这一条数的正确读数应当是 **0**。它还留着，是因为「无人反驳」这一栏从此必须是
    /// **空集**，而空集也要有人钉着——留着数，它一旦回到非零就是口径 A 塌了的警报。
    printout_unread_frames: u32,
    /// 【P280a】watched 格（[`p263_ride_joint`] 的 `watch` 参数）逐帧两枚字节：
    /// `(tick 前, tick 后)`，下标＝帧号。tick 前＝入口闸在 merge 那一刻读到的字节
    /// （`alive = before != 0` 同口径）；tick 后＝本帧擦遍／画遍跑完之后的字节。
    /// `watch = None` 时恒空。
    watch_frames: Vec<(u8, u8)>,
    /// 【P280a】watched 格的写流：`(帧, before, after, 写者槽)`——写者槽＝[`PageWriter::ALL`]
    /// 里的位置（[`p252_slot`] 口径，11＝`ShellPixel`）。帧内多笔按写流原序；
    /// `before == after` 的空写不进 [`Screen::page_changes`]，这里也就没有。
    watch_writes: Vec<(u32, u8, u8, usize)>,
}

/// 【P263a】下面那趟骑乘的 **seed-0 特例**：开机词 `$0000` ＋ 送墨表第 **21** 行 ＋
/// [`P259B_CAP`] 帧上限。【P259b】/【P261a】/【P262a】三批钉下的每一位读数都骑在这一趟上。
fn p259b_ride_ink_over_the_board() -> P259bReport {
    p263_ride_joint(0, aim_at_the_lowest_bomb, P259B_CAP, None)
}

/// 骑【P259a】那条「先打最低那枚炸弹」的对账命，逐 merge 字节问两件事：
/// 这一格的墨是不是**别的画手**（多半是弹壳）送的；是的话，机器这一帧的入口闸（
/// [`P251_DARK_ENTRY_PC`] 的那次 `cmp`）放行没有，放行之后八格窗口又走了几道闸。
///
/// 口径与【P251a】的三处差别，逐条写明：
/// * 骑乘体是 [`bot_ride_frame`]（逐帧对账全量在册）；帧内的**写流账**（谁先写的这一格）
///   读会话 tick 后的 [`Screen::page_changes`]，口径与【P252a】一致：那是本帧的写流，
///   erase 遍先记、draw 遍后记；merge 时刻的**亮暗**不读这份账，走上条的探测 `Game`；
/// * merge 几何与【P251a】同源：tick **前**的快照+页喂一只一次性探测 `Game` 取到达表——
///   首跑证明了这个选择的必要性：tick 后的页会被本帧擦遍/画遍改过，拿它当 merge 时刻的字节
///   在 f4,817 就把「暗」读成了「亮 240」；
/// * 死亡帧取「第一次离开 MAIN」那一次迭代，与 `bot_life_to_death` 返回的 `frame` 同口径。
///
/// 【P263a】把三个从没动过的自由度（**开机词／律／帧上限**）摊开成参数：★除此之外函数体
/// 逐字未动，故 `seed = 0` 这一趟的读数必须与【P262a】钉下的每一位相同（第一颗牙就在这条上）。
/// 【P280a】第四个参数 `watch`：`Some(addr)` 时每帧加记这一格的 tick 前／tick 后字节与写流
/// （[`P259bReport::watch_frames`]／[`P259bReport::watch_writes`]）；`None` 时两本账恒空，
/// 其余逐字不动。
fn p263_ride_joint(seed: u16, law: BotLaw, cap: u32, watch: Option<u16>) -> P259bReport {
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(seed);
    state.law = Some(law);
    game.arm_page_change_log();
    let mut report = P259bReport::default();
    // 【P261a】待跟进的入口：(报告下标, 炸弹槽, row_off, side, sprite)
    let mut pending: Vec<(usize, usize, u8, u8, u8)> = Vec::new();
    // 【P264a】待跟进的**交汇**（行闸＋列闸同帧绿，且只看槽 0）：同上形状
    let mut pending264: Vec<(usize, usize, u8, u8, u8)> = Vec::new();
    let mut frame: u32 = 0;
    // 【P265a】上一帧边界的域快照（只在字段面账里用；`before` 本帧还要喂探测 Game）
    let mut prev265: Option<DomainSnapshot> = None;
    loop {
        let before = game.snapshot().clone();
        // 【P265a】先把字段面活跃度记上：同一台 [`diff_fields`]，两份快照都来自会话自己，
        // 比的是**相邻两个帧边界**——这台尺在整条命上真能看见哪几枚字段，本批第一次有数。
        if let Some(prev) = prev265.as_ref() {
            for line in diff_fields(prev, &before) {
                if let Some(name) = line.split([':', '[']).next() {
                    if !name.is_empty() {
                        *report.field_moves.entry(name.to_string()).or_insert(0) += 1;
                    }
                }
            }
            report.field_boundaries += 1;
        }
        prev265 = Some(before.clone());
        // 【P261a】先把上一帧挂下的入口再量一次：行/列/掩码三闸**逐帧**重算，用的全是
        // 本帧的域快照——这是真读数，不是两速外推。
        for pend in &mut pending {
            let bomb = before.bombs[pend.1];
            let row_after = bomb.y.wrapping_add(pend.2 + 1);
            let column = bomb.x_hi.wrapping_add(pend.3);
            let shell = before.shells[0];
            report.shell0_follow[pend.0].push(shell.is_active().then(|| {
                (
                    i32::from(shell.y.hi) - i32::from(row_after),
                    i32::from(x_pixel_to_column(u16::from(shell.x.hi))) - i32::from(column),
                    x_pixel_mask(u16::from(shell.x.hi)) & pend.4 != 0,
                )
            }));
        }
        pending.retain(|pend| report.shell0_follow[pend.0].len() < P261A_FOLLOW);
        // 【P264a】交汇之后逐帧再问一遍同一格的三闸：差的那几位像素追不追得回来？
        for pend in &mut pending264 {
            let bomb = before.bombs[pend.1];
            let row_after = bomb.y.wrapping_add(pend.2 + 1);
            let column = bomb.x_hi.wrapping_add(pend.3);
            let shell = before.shells[0];
            report.cross264_follow[pend.0].push(shell.is_active().then(|| {
                (
                    i32::from(shell.y.hi) - i32::from(row_after),
                    i32::from(x_pixel_to_column(u16::from(shell.x.hi))) - i32::from(column),
                    x_pixel_mask(u16::from(shell.x.hi)) & pend.4 != 0,
                )
            }));
        }
        pending264.retain(|pend| report.cross264_follow[pend.0].len() < P264A_FOLLOW);
        // ★merge 时刻的页必须**在 tick 之前**抄：炸弹这一遍先擦后画，tick 之后的页早已被
        // 本帧的擦遍/画遍改过（首跑在 f4,817 抓到：merge 时暗、tick 后亮 240）。入口闸读的是
        // merge 那一刻的字节，所以和【P251a】一样拿 tick 前的快照+页跑一只一次性探测 `Game`
        // 取到达表——会话与机器逐帧逐字节相等，探测算出的就是机器那一帧的八格。
        let page_before_tick = *game.page().page();
        let out = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        );
        // 【P280a】watched 格：这一帧的 tick 前／tick 后字节＋写流都记上。钩子在 `match out`
        // **之前**——死亡帧（第一次离开 MAIN 的那一帧）也骑过 tick，同样记。
        if let Some(watch) = watch {
            let index = usize::from(watch - HIRES_PAGE_BASE);
            let pre = page_before_tick[index];
            let post = game.page().page()[index];
            report.watch_frames.push((pre, post));
            for change in game.page().page_changes() {
                if change.addr == watch {
                    report.watch_writes.push((
                        frame,
                        change.before,
                        change.after,
                        p252_slot(change.writer),
                    ));
                }
            }
        }
        // 【P265a】数的是「机器侧读不出这一枚」的帧数。【P265a】那时它是全量；【P268a】
        // 口径 A 之后应当一帧都不记（下面 p265a 的证人把这条钉成 0）。
        if m.domain_snapshot().printout.is_none() {
            report.printout_unread_frames += 1;
        }
        let live: Vec<usize> = (0..before.bombs.len())
            .filter(|&slot| {
                before.bombs[slot].status != 0 && before.bombs[slot].y < BOMB_CONTACT_FLOOR
            })
            .collect();
        if !live.is_empty() {
            report.every.live_bomb_frames += 1;
            report.inked.live_bomb_frames += 1;
            let window = scan_window_from_machine(&m);
            let changes = game.page().page_changes().to_vec();
            for slot in live {
                let bomb = before.bombs[slot];
                let probe_page = Screen::from_page(&page_before_tick[..])
                    .expect("the pre-tick page rides byte-identical to the board, so it is a page");
                let mut probe = Game::new(before.clone(), probe_page);
                probe.arm_bomb_draw_log();
                probe.tick(0, [false, false]);
                let arrivals = probe.page().bomb_draw_log().arrivals().to_vec();
                for arrival in arrivals
                    .iter()
                    .filter(|ar| ar.arm && ar.row == bomb.y && ar.col == bomb.x_hi)
                {
                    for (index, &sprite) in arrival.sprite.iter().enumerate() {
                        if sprite == 0 {
                            continue;
                        }
                        let row_off = (index / 2) as u8;
                        let side = (index % 2) as u8;
                        let row_after = bomb.y.wrapping_add(row_off + 1);
                        let column = bomb.x_hi.wrapping_add(side);
                        let addr = hires_line(bomb.y.wrapping_add(row_off))
                            .wrapping_add(u16::from(column));
                        if !is_hires_address(addr) {
                            continue;
                        }
                        let before_byte = arrival.page_before[index];
                        report.every.merge_bytes += 1;
                        let drawn = before_byte ^ sprite;
                        let alive = before_byte != 0;
                        // 【P262a】这一格**不管入口闸放不放行**，对八个窗口槽各问一遍三闸。
                        report.joint.cells += 1;
                        for (view_slot, record) in window.slots.iter().enumerate() {
                            report.joint.views += 1;
                            if record.status == 0 {
                                continue;
                            }
                            report.joint.status_live += 1;
                            let row_gap = i32::from(record.row) - i32::from(row_after);
                            let col_gap = i32::from(x_pixel_to_column(u16::from(record.pixel)))
                                - i32::from(column);
                            let mask_lit = x_pixel_mask(u16::from(record.pixel)) & sprite != 0;
                            if mask_lit {
                                report.joint.mask_green += 1;
                            }
                            if row_gap == 0 && mask_lit {
                                report.joint.row_mask_green += 1;
                            }
                            if col_gap == 0 && mask_lit {
                                report.joint.col_mask_green += 1;
                            }
                            if row_gap == 0 {
                                report.joint.row_green += 1;
                                let col = col_gap.unsigned_abs();
                                if report
                                    .joint
                                    .closest_col_at_row
                                    .is_none_or(|best| col < best)
                                {
                                    report.joint.closest_col_at_row = Some(col);
                                    report.joint.closest_col_at_row_at =
                                        Some((frame, view_slot, mask_lit));
                                }
                                if report.joint.at_row_green.len() < 24 {
                                    report
                                        .joint
                                        .at_row_green
                                        .push((frame, view_slot, col_gap, mask_lit, alive));
                                }
                            }
                            if col_gap == 0 {
                                report.joint.col_green += 1;
                                let row = row_gap.unsigned_abs();
                                if report
                                    .joint
                                    .closest_row_at_col
                                    .is_none_or(|best| row < best)
                                {
                                    report.joint.closest_row_at_col = Some(row);
                                    report.joint.closest_row_at_col_at =
                                        Some((frame, view_slot, mask_lit));
                                }
                                if report.joint.at_col_green.len() < 24 {
                                    report
                                        .joint
                                        .at_col_green
                                        .push((frame, view_slot, row_gap, mask_lit, alive));
                                }
                            }
                            if row_gap == 0 && col_gap == 0 {
                                report.joint.row_col_green += 1;
                                if mask_lit {
                                    report.joint.row_col_mask_green += 1;
                                }
                                // 【P264a】槽 0＝真弹壳记录（【P261a】：其余槽是别的记录的镜像）
                                // ⇒ 只有它值得抄位级现场并逐帧跟进。
                                if view_slot == 0 {
                                    let shell_bit = (u16::from(record.pixel) % 7) as u8;
                                    // ★只数 0..6：bit7 是 hires 的 mode 位，不是像素位
                                    let nearest =
                                        (0..7u8).filter(|bit| sprite & (1 << bit) != 0).min_by_key(
                                            |bit| (i16::from(*bit) - i16::from(shell_bit)).abs(),
                                        );
                                    report.cross264.push((
                                        frame,
                                        addr,
                                        row_after,
                                        column,
                                        sprite,
                                        record.pixel,
                                        shell_bit,
                                        nearest,
                                        nearest.map(|bit| shell_bit as i8 - bit as i8),
                                    ));
                                    report.cross264_follow.push(Vec::new());
                                    pending264.push((
                                        report.cross264_follow.len() - 1,
                                        slot,
                                        row_off,
                                        side,
                                        sprite,
                                    ));
                                }
                                if report.joint.at_row_col.len() < 16 {
                                    report
                                        .joint
                                        .at_row_col
                                        .push((frame, addr, view_slot, mask_lit, alive));
                                }
                                if mask_lit && report.joint.geometry_green.len() < 16 {
                                    report
                                        .joint
                                        .geometry_green
                                        .push((frame, addr, view_slot, alive));
                                }
                            }
                        }
                        let entry = MergeByte {
                            row_off,
                            side,
                            sprite,
                            lit_before: before_byte,
                        };
                        // ★入口闸**不认送墨者**：亮就进扫描。every 先按机器本来的走法把每一笔
                        // 过闸的都走一遍（首跑就抓到一笔「亮但不是弹壳送的」被旧口径漏了）。
                        if alive {
                            report.every.scan_entries += 1;
                            p251_walk(&entry, row_after, column, &window, frame, &mut report.every);
                        }
                        let Some(draw_idx) = changes.iter().position(|c| {
                            c.addr == addr && c.before == before_byte && c.after == drawn
                        }) else {
                            report.unmatched += 1;
                            continue;
                        };
                        let inker_idx = changes[..draw_idx].iter().rposition(|c| {
                            c.addr == addr
                                && !matches!(c.writer, PageWriter::BombErase | PageWriter::BombDraw)
                        });
                        if let Some(inker_idx) = inker_idx {
                            // —— 这一格是别的画手在本帧早些时候送的墨 ——
                            let inker = changes[inker_idx].writer;
                            report.ink_events += 1;
                            if alive {
                                report.ink_alive += 1;
                                report.inked.scan_entries += 1;
                                p251_walk(
                                    &entry,
                                    row_after,
                                    column,
                                    &window,
                                    frame,
                                    &mut report.inked,
                                );
                                // 【P260a】同一次进闸，把 8 格活着的那几格的**带符号**行差抄下来
                                report.signed_row_gaps.push(
                                    window
                                        .slots
                                        .iter()
                                        .map(|record| {
                                            (record.status != 0).then(|| {
                                                i32::from(record.row) - i32::from(row_after)
                                            })
                                        })
                                        .collect(),
                                );
                                // 【P261a】同一次进闸，抄 shell 0（窗口槽 0 的拥有者）的现场：
                                // 它在上升（`y −= dy`）、炸弹在下坠（`BOMB_DY`）——17 行是
                                // 收敛的还是发散的，这两组速度说了算。
                                let shell0 = game.snapshot().shells[0];
                                report.shell0_at_entries.push(shell0.is_active().then(|| {
                                    (
                                        shell0.active,
                                        shell0.x.hi,
                                        shell0.dy.raw(),
                                        shell0.dx.raw(),
                                        game.snapshot().bombs[slot].velocity_index,
                                    )
                                }));
                                report.shell0_gates.push(shell0.is_active().then(|| {
                                    (
                                        i32::from(x_pixel_to_column(u16::from(shell0.x.hi)))
                                            - i32::from(column),
                                        x_pixel_mask(u16::from(shell0.x.hi)) & sprite != 0,
                                    )
                                }));
                                report
                                    .shell0_gap_rows
                                    .push((frame, i32::from(shell0.y.hi) - i32::from(row_after)));
                                // 【P261a】抄下弹壳**速度闸**的两个活字节（制导开着的 ⇒ 速度每帧
                                // 按实时枪角从 `SHELL_DELTA_TABLE` 重钉），并把这一格的几何挂进
                                // 后续 P261A_FOLLOW 帧。
                                let snap = game.snapshot();
                                report.shell0_latch.push(
                                    shell0
                                        .is_active()
                                        .then_some((snap.is_steerable, snap.current_gun_angle)),
                                );
                                report.shell0_follow.push(Vec::new());
                                pending.push((
                                    report.shell0_follow.len() - 1,
                                    slot,
                                    row_off,
                                    side,
                                    entry.sprite,
                                ));
                            }
                            if report.cases.len() < 16 {
                                report.cases.push((frame, addr, inker, alive, alive));
                            }
                        }
                    }
                }
            }
        }
        match out {
            Some(pc) => {
                assert_eq!(
                    pc, KEYLOOP,
                    "frame {frame}: 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                );
                report.death = frame;
                report.every.frames = frame;
                report.inked.frames = frame;
                break;
            }
            None => {
                frame += 1;
                assert!(frame < cap, "这条命在 {cap} 帧内没死");
            }
        }
    }
    report
}

/// 【P259b】跑一遍并把逐笔清单打出来（初读用，钉值前靠它）。
#[test]
#[ignore = "P259b 初读：送墨逐笔清单"]
fn p259b_probe_ink_over_the_board() {
    let started = std::time::Instant::now();
    let r = p259b_ride_ink_over_the_board();
    println!("{r:?}");
    for (f, a, w, alive, gated) in &r.cases {
        println!("f{f}  ${a:04X}  写者 {w:?}  活到落笔={alive}  过闸={gated}");
    }
    let entries: Vec<(u32, u16)> = r.cases.iter().filter(|c| c.4).map(|c| (c.0, c.1)).collect();
    for (i, gaps) in r.signed_row_gaps.iter().enumerate() {
        let (f, a) = entries.get(i).copied().unwrap_or((0, 0));
        let named: Vec<String> = gaps
            .iter()
            .enumerate()
            .filter_map(|(slot, g)| g.map(|v| format!("slot{slot}={v:+}")))
            .collect();
        println!("进闸 #{i}  f{f}  ${a:04X}  逐槽行差：{}", named.join(" "));
    }
    use sabotage_domain::BOMB_DY;
    for (i, s) in r.shell0_at_entries.iter().enumerate() {
        let (f, a) = entries.get(i).copied().unwrap_or((0, 0));
        let gaps = &r.signed_row_gaps[i];
        match s {
            None => println!("进闸 #{i} f{f} ${a:04X}  shell0 不活跃｜行差 {gaps:?}"),
            Some((active, x_hi, dy_raw, dx_raw, vidx)) => {
                let bomb_dy = u16::from(BOMB_DY[usize::from(*vidx)]);
                let rate = (*dy_raw >> 8) + bomb_dy;
                println!(
                    "进闸 #{i} f{f} ${a:04X}  shell0 active={active:#04X} x_hi={x_hi:#04X} \
                     dy={dy_raw:#06X}(≈{}/帧) dx={dx_raw:#06X} 炸弹 vidx={vidx} BOMB_DY={bomb_dy} \
                     ⇒ 会合速率≈{rate} 行/帧｜逐槽行差见上｜列/掩码 {:?}",
                    *dy_raw >> 8,
                    r.shell0_gates[i],
                );
            }
        }
    }
    println!("用时 {:.1}s", started.elapsed().as_secs_f64());
}

/// 【P259b】门槛①的第一台**逐帧对账**证人：在【P259a】那条「先打最低那枚炸弹」的机器命上，
/// 送墨的格子不但存在，而且**真的**走进了击杀扫描——入口闸（[`P251_DARK_ENTRY_PC`] 那次
/// `cmp`）整条命放行 4 次，与【P258a】纯域内送墨表第 21 行的 `lit_at_merge 4` 逐位吻合。
///
/// 证了什么：
/// * 骑乘体换律之后死亡帧仍是 [`P259B_DEATH_FRAME`]（尺子没有挪动这条命）；merge 字节
///   1,416、送墨 5、活到落笔 4——三个数与【P258a】纯域内行 21 逐字相同；
/// * 5 笔送墨的写者**全是** [`PageWriter::ShellPixel`]——门槛①缺的那种墨只有弹壳送得出来；
/// * 4 次过闸各走 8 格窗口（`views 32`）、26 格状态活着，然后 **0** 格过 `$6AEA cpy $77`
///   行闸：最近的一格差 **17** 行。⇒ 送墨把扫描喂饱了，击杀仍然死在行闸上——门槛①剩下的
///   缺口不是「没人往那格里送墨」，也不是「墨没被扫到」，而是**窗口里根本没有蹲在那一格
///   下一行的记录**。这把【P251a】那条命上「整条命只进闸 1 次、差 1 行」的偶然，换成了
///   「进闸 4 次、差 17 行」的常态。
/// * 纯域内尺子与机器对账同读数（`every` 与【P256a】行 21 一致）⇒ P256 那条搜索尺子量的是
///   同一样东西，后续拿它筛激励不必每条都回机器。
///
/// 没证什么：击杀本身仍未发生（`mask_pass == 0` 依旧）；行闸差 17 是这条命的几何，不是界；
/// 其它种子/其它律的同一张漏斗在 ignored 探针之外没有册。
#[test]
fn p259b_the_inked_cells_really_enter_the_scan_on_the_reconciled_life() {
    let report = p259b_ride_ink_over_the_board();
    assert_eq!(
        report.death, P259B_DEATH_FRAME,
        "对账命的死亡帧动了——下面全部读数作废"
    );
    assert_eq!(
        report.unmatched, 0,
        "每一笔落笔都要在帧写流里找得到那笔 XOR 合并"
    );
    assert_eq!(
        report.every.merge_bytes, 1_416,
        "merge 字节数要仍是【P258a】行 21 的 1,416"
    );
    assert_eq!(
        (report.ink_events, report.ink_alive),
        (5, 4),
        "送墨 5／活到落笔 4 要仍是【P258a】行 21 的读数"
    );
    assert_eq!(
        report.every.scan_entries, 4,
        "★门槛①：入口闸在对账命上放行过 4 次——这个数字变了就是送墨或闸变了，逐条看 cases"
    );
    // 逐笔恒等式：cases 里标了「过闸」的笔数 == 漏斗的进闸数
    assert_eq!(
        report.cases.iter().filter(|c| c.4).count() as u32,
        report.every.scan_entries,
        "cases 的过闸标记与漏斗脱钩了——两处得同时改：{report:?}"
    );
    // 4 次过闸全部来自送墨的格子 ⇒ inked 漏斗的过闸数与 every 相同
    assert_eq!(
        report.inked.scan_entries, report.every.scan_entries,
        "对账命上进闸的只有送墨的格子——若不是，这条证人的 cases 就不再是进闸的全集"
    );
    assert_eq!(
        (
            report.inked.views,
            report.inked.status_live,
            report.inked.row_pass,
            report.inked.column_pass,
            report.inked.mask_pass,
        ),
        (32, 26, 0, 0, 0),
        "4 次进闸各走 8 格、26 格活着、全部死在行闸——变了就是窗口或行闸的几何变了：{report:?}",
    );
    assert_eq!(
        report.inked.closest_row_gap,
        Some(17),
        "最近记录到行闸的距离不再是 17 行——门槛①的缺口形状变了：{report:?}",
    );
    assert!(
        report.inked.candidates.is_empty(),
        "击杀候选出现了——门槛①开了，重跑【P210a】并改台账"
    );
    // 5 笔送墨的写者全是弹壳
    assert_eq!(
        report
            .cases
            .iter()
            .filter(|c| c.2 == PageWriter::ShellPixel)
            .count() as u32,
        report.ink_events,
        "送墨写者不再全是 ShellPixel：{cases:?}",
        cases = report.cases
    );
}

/// 【P260a】把【P259b】那句「最近差 17 行」摊开成逐格带符号分布：门槛①剩下的缺口是
/// **距离**，不是方向、也不是行号口径。
///
/// 证了什么（4 次进闸 × 每行活着的记录，共 26 格，逐格 `record.row − row_after`）：
/// * **没有一格落在 ±16 以内**——行闸要 0，最小也差 17 ⇒ 这不是【P210a】那种 off-by-one
///   的口径债（若模型行号差一格，这批里会冒出一格 −1/0/1，全表没有）；
/// * 方向两向都有：负（记录在落笔格上方）最多 **−141**，正（穿到下面）最多 **+213**，
///   26 格里 15 负 11 正 ⇒ 「弹壳都还在天上」这句也被否证——近的那枚（+17）就在脚下
///   17 行**下面**，可 17 行不是 1 行；
/// * 逐格的带符号全表钉死（排序后），任何一侧的行号/窗口/几何挪动都会先在这里红，
///   再轮到【P259b】那条聚合证人。
///
/// 没证什么：仍没证「任何合法激励能把某枚弹壳送到 row_after 上」——这把尺只说缺口是
/// 距离；`status_live 26` 里有多少格会属于**同一枚弹壳的 stride-5 镜像**没逐格点名。
#[test]
fn p260a_the_row_gap_is_distance_not_a_row_convention() {
    let report = p259b_ride_ink_over_the_board();
    assert_eq!(
        report.signed_row_gaps.len() as u32,
        report.inked.scan_entries,
        "每次进闸该留一行带符号分布：{report:?}"
    );
    let all: Vec<i32> = report
        .signed_row_gaps
        .iter()
        .flatten()
        .flatten()
        .copied()
        .collect();
    assert_eq!(
        all.len() as u32,
        report.inked.status_live,
        "带符号表要正好覆盖活着的格：{report:?}"
    );
    let mut sorted = all.clone();
    sorted.sort_unstable();
    assert_eq!(
        sorted,
        [
            -141, -117, -116, -111, -110, -87, -83, -81, -61, -55, -54, -45, -42, -31, -27, 17, 34,
            59, 65, 83, 87, 113, 118, 134, 172, 213
        ],
        "逐格带符号行差整表变了——门槛①缺口的形状不再是我量过的那个：{report:?}"
    );
    let below = all.iter().filter(|g| (**g).abs() <= 16).count();
    assert_eq!(
        below, 0,
        "出现了 ±16 以内的行差——若它是 ±1，那是行号口径债回潮，先重跑【P210a】：{report:?}"
    );
    let (neg, pos) = (
        all.iter().filter(|g| **g < 0).count() as u32,
        all.iter().filter(|g| **g > 0).count() as u32,
    );
    assert_eq!(
        (
            neg,
            pos,
            *all.iter().min().unwrap(),
            *all.iter().max().unwrap()
        ),
        (15, 11, -141, 213),
        "方向不再是双向都有——「弹壳都在天上」这条解释若要复活，这里会先红：{report:?}"
    );
}

/// 【P261a】给【P260a】全表最近的那一格点名，并把「17 行差几帧」换成**真帧逐帧跟进**。
///
/// 证了什么：
/// * **逐槽点名**：`+17` ∈ slot 6（镜像）——`scan_alias` 说那三个字节是 shell 3 的
///   `dy.hi`/`dy.lo`/`dx.lo`，那个「行号」是拿 `dx.lo` 当 `y.hi` 读出来的；真弹壳记录
///   （槽 0＝shell 0 的 `active`/`x.hi`/`y.hi`）这四次离行闸 `-31 / -45 / +83 / -83`，
///   四次全不是全表最小值；
/// * ★**弹壳是制导的**：这条命上 `is_steerable` 恒为 1 ⇒ 速度每帧从
///   `SHELL_DELTA_TABLE[angle*4]`（8 个子步）按**实时枪角**重钉，记录里的 `dx`/`dy` 只是
///   上一次发射留下的旧向量。⇒【P261a】第一版的「入口两速外推」就此推翻：它把 `dy = 0x00F1`
///   读成「每帧 0 行」（整数部分是 0），实际定点 × 子步累加是每帧 ≈8 行，跟进实测正是 ≈8 行/帧。
///   外推不只是不准，是**结构上不成立**——每一帧的速度都由玩家下一刻的枪角决定；
/// * **真帧跟进**把门槛①的瓶颈钉成一张交叉表（4 次入口 × 之后 12 帧，几何沿用入口那一格，
///   三闸逐帧用域快照重算）：行闸一共只绿**一帧**——入口 #2 跟进第 10 帧 `row = 0`，可那时
///   列差还差 `−5`；列闸绿的三帧（入口 #0 第 11 帧、入口 #2 第 3/4 帧）行差还差 `−116`／
///   `+66`／`+56` 行；4×12 帧里**三闸同帧全绿 0 笔**。⇒ 两把闸各自都单独绿过，只是从不在
///   同一帧——门槛①的瓶颈从【P260a】的「17 行距离」正式改口成**三闸同帧的交汇**，
///   单靠把弹壳送低没有用；
/// * 外加 #0 那次的掩码闸当场就是关的（`x_pixel_mask(0x99) & sprite == 0`）。
///
/// 没证什么：跟进跟的是**记录槽 0**，不是同一颗物理弹壳——入口 #1 第 11 帧槽 0 退役、第 12
/// 帧又活了，那是**新发射复用了这一号记录**（证人把这一格钉死，免得读成同一颗穿到了下面）；
/// 只跟槽 0（窗口里唯一的真记录形状），其余七格是镜像；跟进只 12 帧；落笔格的 `sprite`
/// 取入口那一刻的形状（炸弹帧形后续会换）；只跟了这条对账命（种子 0）的四次入口。
/// 【P262a】接着做的不再是「外推」，而是把跟进窗口拉长＋覆盖别的种子与别的槽。
#[test]
fn p261a_the_closest_cell_is_a_mirror_and_the_real_shell_races_the_row_gate() {
    let r = p259b_ride_ink_over_the_board();
    let gated: Vec<(u32, u16)> = r.cases.iter().filter(|c| c.4).map(|c| (c.0, c.1)).collect();
    assert_eq!(gated.len(), 4);
    let fields = [
        "Active", "XHi", "XLo", "YHi", "YLo", "DxHi", "DxLo", "DyHi", "DyLo",
    ];
    let alias = |slot: usize, delta: usize| {
        let off = slot * 5 + delta;
        (off / 9, fields[off % 9])
    };
    assert_eq!(
        alias(6, 3),
        (3, "DxLo"),
        "槽 6 的行字节身份变了——scan_alias 的账要重对"
    );
    assert_eq!(
        (alias(0, 0), alias(0, 1), alias(0, 3)),
        ((0, "Active"), (0, "XHi"), (0, "YHi")),
        "槽 0 不再是「真弹壳记录」的形状"
    );
    // ① +17 在 slot 6（镜像），不在 slot 0（真记录）
    assert_eq!(
        r.signed_row_gaps[2][6],
        Some(17),
        "全表最近的 +17 不在槽 6 了：{r:?}"
    );
    assert_eq!(
        r.signed_row_gaps[2][0],
        Some(83),
        "f5,203 那次真弹壳记录的行差不再是 +83：{r:?}"
    );
    let slot0: Vec<i32> = r.signed_row_gaps.iter().map(|g| g[0].unwrap()).collect();
    assert_eq!(slot0, vec![-31, -45, 83, -83], "slot 0 的四次行差表动了");
    // ② 入口现场：shell0 全活跃，列/掩码现场钉死
    let snaps: Vec<(u8, u8, u16, u16, u8)> =
        r.shell0_at_entries.iter().map(|s| s.unwrap()).collect();
    assert_eq!(
        snaps,
        vec![
            (1, 0x99, 0x00F1, 0x0058, 38),
            (1, 0x99, 0x00F1, 0x0058, 39),
            (1, 0x5B, 0x00D6, 0xFF73, 9),
            (1, 0x3E, 0x00E5, 0xFF8D, 42),
        ],
        "四次进闸的 shell0 现场变了：{snaps:?}"
    );
    let gates: Vec<(i32, bool)> = r.shell0_gates.iter().map(|g| g.unwrap()).collect();
    assert_eq!(
        gates,
        vec![(1, false), (2, true), (3, true), (-8, true)],
        "列/掩码现场变了——列闸这条新瓶颈要重量"
    );
    assert!(
        gates.iter().all(|(col, _)| *col != 0),
        "进闸时列对上了——列闸不再是当场关闭的那一闸"
    );
    // ③ 真帧逐帧跟进：这四次入口之后各 P261A_FOLLOW 帧，同一落笔格的三闸**实测**
    //    （【P261a】第一版那套「入口两速外推」已推翻，理由见函数头与 ③a 的每帧位移）。
    let follow = &r.shell0_follow;
    assert_eq!(follow.len(), 4, "跟进表该有四次入口，实际 {follow:?}");
    assert!(
        follow.iter().all(|f| f.len() == P261A_FOLLOW),
        "跟进帧数不齐：{:?}",
        follow.iter().map(|f| f.len()).collect::<Vec<_>>()
    );
    // ③a ★弹壳是制导的：入口四次 `is_steerable` 全为 1 ⇒ 速度每帧按实时枪角重钉，
    //     所以「入口两速外推」结构上不成立，只有真帧跟进能说话。
    let latch: Vec<(u8, u8)> = r.shell0_latch.iter().map(|l| l.unwrap()).collect();
    println!("P261a 速度闸 (is_steerable, current_gun_angle) = {latch:?}");
    assert!(
        latch.iter().all(|(steerable, _)| *steerable == 1),
        "弹壳不再是制导的——『两速外推结构上不成立』这条结论要重说：{latch:?}"
    );
    // 枪角四次各不相同（28/24/40/40，量程 0..=52）：制导下的速度矢量每次入口都在换，
    // 这正是「入口两速」不能往后续推的原因。
    assert_eq!(
        latch,
        vec![(1u8, 28u8), (1u8, 24u8), (1u8, 40u8), (1u8, 40u8)],
        "入口时刻的速度闸变了：{latch:?}"
    );
    // ③b 跟进全表打印 + 三闸同帧全绿的穷举
    let mut green: Vec<(usize, usize)> = Vec::new();
    let mut row_green: Vec<(usize, usize, i32, bool)> = Vec::new();
    let mut col_green: Vec<(usize, usize, i32, bool)> = Vec::new();
    for (i, frames) in follow.iter().enumerate() {
        let mut line = format!("P261a 入口#{i} 跟进:");
        for (k, sample) in frames.iter().enumerate() {
            match sample {
                None => line.push_str(&format!(" f{}:退役", k + 1)),
                Some((row, col, mask)) => {
                    line.push_str(&format!(
                        " f{}:({row:+},{col:+},{})",
                        k + 1,
                        u8::from(*mask)
                    ));
                    if *row == 0 {
                        row_green.push((i, k + 1, *col, *mask));
                    }
                    if *col == 0 {
                        col_green.push((i, k + 1, *row, *mask));
                    }
                    if *row == 0 && *col == 0 && *mask {
                        green.push((i, k));
                    }
                }
            }
        }
        println!("{line}");
    }
    println!("P261a 行闸绿的帧 (入口,跟进帧,列差,掩码) = {row_green:?}");
    println!("P261a 列闸绿的帧 (入口,跟进帧,行差,掩码) = {col_green:?}");
    // ③c ★跟进实测表整表钉死：三闸的交叉图一旦变了，这张表第一个红
    fn live(rows: &[(i32, i32, u8)]) -> Vec<Option<GateSample>> {
        rows.iter()
            .map(|&(row, col, mask)| Some((row, col, mask != 0)))
            .collect()
    }
    let mut e0 = live(&[
        (-35, 1, 0),
        (-47, 1, 0),
        (-55, 2, 0),
        (-63, 2, 0),
        (-71, 2, 0),
        (-79, 2, 0),
        (-86, 2, 0),
        (-94, 2, 1),
        (-101, 1, 0),
        (-109, 1, 0),
        (-116, 0, 0),
    ]);
    e0.push(None);
    let mut e1 = live(&[
        (-49, 2, 1),
        (-57, 3, 0),
        (-65, 3, 1),
        (-73, 3, 1),
        (-81, 3, 1),
        (-88, 3, 0),
        (-96, 3, 0),
        (-103, 2, 1),
        (-111, 2, 0),
        (-118, 1, 1),
    ]);
    e1.push(None);
    e1.extend(live(&[(35, -2, 0)]));
    let e2 = live(&[
        (81, 3, 1),
        (74, 2, 0),
        (66, 0, 0),
        (56, 0, 1),
        (47, -1, 0),
        (38, -2, 1),
        (29, -3, 0),
        (20, -4, 0),
        (10, -5, 0),
        (0, -5, 1),
        (-10, -6, 0),
        (-19, -6, 1),
    ]);
    let e3 = live(&[
        (-88, -8, 1),
        (-99, -8, 0),
        (-110, -9, 1),
        (-123, -9, 0),
        (-123, -9, 0),
        (-124, -8, 0),
        (-127, -7, 0),
        (-132, -6, 0),
        (-138, -5, 0),
        (-145, -5, 1),
        (-153, -5, 1),
        (-161, -5, 1),
    ]);
    assert_eq!(
        r.shell0_follow,
        vec![e0, e1, e2, e3],
        "跟进实测表变了——三闸交叉图要重画，门槛①的瓶颈结论要重量"
    );
    // ④ 交叉：行闸只绿过一帧、列闸只绿过三帧，两把闸从不在同一帧碰面
    assert_eq!(
        row_green,
        vec![(2usize, 10usize, -5i32, true)],
        "行闸绿的帧变了：{row_green:?}——『行绿时列还对不上』这条要重说"
    );
    assert_eq!(
        col_green,
        vec![
            (0usize, 11usize, -116i32, false),
            (2usize, 3usize, 66i32, false),
            (2usize, 4usize, 56i32, true)
        ],
        "列闸绿的帧变了：{col_green:?}——『列绿时行还差着』这条要重说"
    );
    assert!(
        row_green
            .iter()
            .all(|(_, _, col, _)| col.unsigned_abs() >= 5),
        "行闸绿的帧里列差贴近到 5 列以内了——交汇只剩一点点缝：{row_green:?}"
    );
    assert!(
        col_green
            .iter()
            .all(|(_, _, row, _)| row.unsigned_abs() >= 56),
        "列闸绿的帧里行差贴近到 56 行以内了——交汇只剩一点点缝：{col_green:?}"
    );
    // 记录槽复用（不是同一颗弹壳穿到下面）：入口 #1 第 11 帧退役、第 12 帧复活
    assert!(
        r.shell0_follow[1][10].is_none() && r.shell0_follow[1][11].is_some(),
        "槽 0 的『退役→新发射复用』形状变了，跟进表会被读成同一颗弹壳：{:?}",
        r.shell0_follow[1]
    );
    // ⑥ 方向：行差逐帧**单调不增**（弹壳在上升、落笔格随炸弹下坠，两边同向把距离拉开）⇒
    //    入口时行差为负的那三次（弹壳已在落笔格**上方**）追不回来；只有入口 #2 是从下面
    //    上来的，而它穿过 0 的那一帧列差还差 5 列。
    for (i, frames) in r.shell0_follow.iter().enumerate() {
        let rows: Vec<i32> = frames
            .iter()
            .map_while(|sample| *sample)
            .map(|sample| sample.0)
            .collect();
        assert!(
            rows.windows(2).all(|w| w[1] <= w[0]),
            "入口 #{i} 的行差不再单调不增（弹壳与落笔格的相对方向变了）：{rows:?}"
        );
        assert_eq!(
            rows.contains(&0),
            i == 2,
            "只有入口 #2 该穿过行闸——其余三次弹壳在落笔格上方还在上升：入口 {i} rows={rows:?}"
        );
    }
    // ⑤ 门槛①的直接否定证据：跟进的 4×P261A_FOLLOW 帧里三闸同帧全绿一笔都没有
    assert!(
        green.is_empty(),
        "跟进里出现了三闸同帧全绿 {green:?}——门槛①该有自然证人，P261a 的结论要改成\"有交汇\""
    );
}

/// 【P262a】把【P261a】的四次入口扩成**整条命的穷举**：这条对账命里每一笔真落笔的每一格
/// （★亮与暗都算——入口闸放不放行都不问）对全部 8 个窗口槽各问一遍三闸，问一句硬话：
/// **有没有哪一帧三把闸同开**。
///
/// 证了什么：
/// * **三闸同帧全绿 0 笔**——而且这一次连**暗格**都算了。⇒ 门槛①在这条命上不是【P252a】
///   那句「墨被擦在扫描之前」能挡到底的：★把「墨亮不亮」整个拿掉，几何本身也没交汇过一次；
/// * 行闸整条命绿过 **10** 个视图（5 个时刻 × 相邻两格），**十次全落在暗格上**，且列闸
///   当场都不绿：最近的一次是 f**4,836** 槽 0（真弹壳记录）列差只剩 **1**、掩码还是亮的；
/// * 列闸绿过 **164** 个视图，同样全落在暗格上，行闸最近的一次差 **14** 行；
/// * ★两把闸各自**最贴**的两次：行闸绿而列差只剩 **1** 列在 f**4,836** 槽 0（真弹壳记录、
///   掩码亮）；列闸绿而行差只剩 **14** 行在 f**5,222** 槽 2（掩码亮）——两把闸各自都逼近到
///   一列／十几行以内，可就是从没在同一帧同时落下；
/// * 走法与扫描体一致：每格八个视图（`views == cells × 8`），其中 `status == 0` 的槽先退
///   （活槽 8,784／11,328）——所以「八格里只有槽 0 是真记录」不影响这道闸的计数口径。
///   ⇒ 门槛①的瓶颈从【P261a】的「三闸同帧的交汇」再收紧一层：**这条命连几何交汇都没有**，
///   光把墨送到那一格（【P258a】那条轴）不够，得让**行、列、掩码在同一帧**都落在同一格上。
///
/// 没证什么：只这一条命（种子 0、行 21 那条律）；没换 bot 律、没换词，所以「任何合法激励
/// 都交汇不上」**没有证**——本批只把「一条命的四次入口」换成「一条命的全量格子」；
/// 墨亮不亮只被记下、没被用来改任何规则；②③⑤⑥一道没动。
#[test]
fn p262a_the_three_gates_never_open_together_on_any_drawn_cell() {
    let r = p259b_ride_ink_over_the_board();
    let j = &r.joint;
    println!(
        "P262a 死亡 {} | 落笔格 {} | 视图 {} | 活槽视图 {} | 行闸绿 {} | 列闸绿 {} \
         | 行绿时最近列差 {:?} | 列绿时最近行差 {:?}",
        r.death,
        j.cells,
        j.views,
        j.status_live,
        j.row_green,
        j.col_green,
        j.closest_col_at_row,
        j.closest_row_at_col
    );
    println!(
        "P262a 行闸绿的样本 (帧,槽,列差,掩码,墨) = {:?}",
        j.at_row_green
    );
    println!(
        "P262a 列闸绿的样本（前 24 条）(帧,槽,行差,掩码,墨) = {:?}",
        j.at_col_green
    );
    println!(
        "P262a 三闸同帧全绿 (帧,地址,槽,墨) = {:?}",
        j.geometry_green
    );
    assert_eq!(
        r.death, P259B_DEATH_FRAME,
        "这条对账命本身变了，联合漏斗的读数要重说"
    );
    assert_eq!(j.views, j.cells * 8, "视图不是每格八槽——扫描体的走法要重看");
    // ① ★行、列两闸同帧绿：0 次 ⇒ 三闸同帧全绿更是一次都没有（连暗格都算了）
    assert_eq!(
        j.row_col_green, 0,
        "行、列两闸同帧绿过——『两把闸从没在同一帧对上』这条要改口：{:?}",
        j.geometry_green
    );
    // ① ★三闸同帧全绿：连暗格都算，一次都没有
    assert!(
        j.geometry_green.is_empty(),
        "出现三闸同帧全绿 {geometry:?}——门槛①的自然证人该在这里，P262a 的结论要改",
        geometry = j.geometry_green
    );
    // ② 口径三把尺：格子数／视图数／活槽视图数
    assert_eq!(
        (j.cells, j.views, j.status_live),
        (1_416, 11_328, 8_784),
        "联合漏斗的口径变了"
    );
    // ③ 两把闸各自绿过的次数，以及「绿的时候另一把闸还差多少」
    assert_eq!(
        (j.row_green, j.col_green),
        (10, 164),
        "两把闸各自绿过的次数变了"
    );
    assert_eq!(
        j.closest_col_at_row,
        Some(1),
        "行闸绿时列差最近的一次不再是 1 列"
    );
    assert_eq!(
        j.closest_col_at_row_at,
        Some((4836, 0, true)),
        "行闸绿、列差最近那一次的现场变了（槽 0＝真弹壳记录、掩码亮）"
    );
    assert_eq!(
        j.closest_row_at_col,
        Some(14),
        "列闸绿时行差最近的一次不再是 14 行"
    );
    assert_eq!(
        j.closest_row_at_col_at,
        Some((5222, 2, true)),
        "列闸绿、行差最近那一次的现场变了：{:?}",
        j.closest_row_at_col_at
    );
    // ④ 行闸绿的那 10 个视图逐条钉死：十次全在暗格上，最贴的是 f4,836 槽 0 差 1 列（掩码亮）
    let at_row: &[(u32, usize, i32, bool, bool)] = &j.at_row_green;
    assert_eq!(
        at_row,
        &[
            (4836, 0, 2, false, false),
            (4836, 0, 1, true, false),
            (4841, 7, -21, false, false),
            (4841, 7, -22, true, false),
            (4848, 6, -7, true, false),
            (4848, 6, -8, false, false),
            (5317, 6, 17, false, false),
            (5317, 6, 16, false, false),
            (5380, 6, 18, true, false),
            (5380, 6, 17, false, false),
        ][..],
        "行闸绿的样本表变了——『十次全在暗格、最贴差一列』这条要重说"
    );
    assert!(
        at_row.iter().all(|&(_, _, _, _, lit)| !lit),
        "行闸绿的视图出现了**亮格**：那一格机器会真开窗扫描，门槛①要重量：{at_row:?}"
    );
    assert!(
        j.at_col_green.iter().all(|&(_, _, _, _, lit)| !lit),
        "列闸绿的视图出现了亮格：门槛①要重量：{:?}",
        j.at_col_green
    );
    assert_eq!(
        j.at_col_green.len(),
        24,
        "列闸绿的样本被 24 条上限截断的口径变了"
    );
}

/// 【P263a】第二颗开机词（【P155a】四颗词里的 `$291B`）——CI 证人骑的这一颗。
const P263A_WORD: u16 = 0x291B;
/// 【P263a】这颗词上这条律的死亡帧（实测）——与 seed 0 的 5,491 不同，正是 seed 接上了的证据。
const P263A_DEATH_FRAME: u32 = 5_149;
/// 【P259a】那条 seed-0 对账命的死亡帧，换个名字好让这颗词的证人能引用它做对照。
const P263B_DEATH_FRAME_SEED_ZERO: u32 = P259B_DEATH_FRAME;
/// 【P263a】同一颗词上换律（行 22）那条长命的死亡帧——与【P259a】那条 ignored 探针同数。
const P263A_LONG_DEATH_FRAME: u32 = 10_210;
/// 【P263a】四词探针的帧上限：行 22 那条律在 seed 0 上纯域内跑 10,210 帧，换词后没有理由
/// 更短，故把【P259b】的 12,000 抬到 16,000。★超上限不算吞掉——它会红在那句 cap 断言上，
/// 「这条命比 16,000 帧还长」本身就是要抄进台账的读数。
const P263A_PROBE_CAP: u32 = 16_000;

/// 【P263a】把【P262a】那台三闸联合漏斗搬到**另一颗开机词**上：门槛①此前所有负读数都出自
/// 同一颗词 `$0000`，那还只是「**这条**命不交汇」；换成 `$291B` 才第一次问「换一条命会不会
/// 交汇」——那是「任何合法激励都不行」这句话里唯一还没被机器问过的那一半。
#[test]
fn p263a_a_second_word_never_brings_the_three_gates_together() {
    let r = p263_ride_joint(P263A_WORD, aim_at_the_lowest_bomb, P259B_CAP, None);
    let j = &r.joint;
    println!(
        "P263a 词 {P263A_WORD:#06x} 死亡 {} | 落笔格 {} | 视图 {} | 活槽视图 {} | 行闸绿 {} \
         | 列闸绿 {} | 行绿时最近列差 {:?} @ {:?} | 列绿时最近行差 {:?} @ {:?}",
        r.death,
        j.cells,
        j.views,
        j.status_live,
        j.row_green,
        j.col_green,
        j.closest_col_at_row,
        j.closest_col_at_row_at,
        j.closest_row_at_col,
        j.closest_row_at_col_at
    );
    println!(
        "P263a 行闸绿样本 (帧,槽,列差,掩码,墨) = {:?}",
        j.at_row_green
    );
    println!("P263a 列闸绿样本（前 24 条）= {:?}", j.at_col_green);
    println!(
        "P263a 三闸同帧全绿 (帧,地址,槽,墨) = {:?}",
        j.geometry_green
    );
    println!(
        "P263a 送墨：事件 {} | 活到落笔 {} | 过闸 {} | 未配上写流 {}",
        r.ink_events, r.ink_alive, r.inked.scan_entries, r.unmatched
    );
    // ① seed 真的接进了骑乘：这条命的死亡帧必须与 seed 0 那条不同（相同＝参数没落地）
    assert_eq!(
        r.death, P263A_DEATH_FRAME,
        "这颗词的死亡帧变了，下面的联合漏斗读数要重说"
    );
    assert_ne!(
        r.death, P263B_DEATH_FRAME_SEED_ZERO,
        "两颗词跑出一模一样的死亡帧——start_a_bot_ride 的 seed 没接上，本批什么都没量"
    );
    // ② 口径不变：视图必须仍是每格八槽
    assert_eq!(j.views, j.cells * 8, "视图不是每格八槽——扫描体的走法要重看");
    assert!(j.status_live <= j.views, "活槽视图比总视图还多");
    // ③ ★换一条命，两把闸仍然从没在同一帧对上；三闸同帧全绿更是一次没有
    assert_eq!(
        j.row_col_green, 0,
        "第二颗词上行、列两闸同帧绿过——『两把闸从没在同一帧对上』要改成『只在某些词上』：{:?}",
        j.geometry_green
    );
    assert!(
        j.geometry_green.is_empty(),
        "第二颗词上出现三闸同帧全绿 {:?}——门槛①的自然证人找到了，P262a/P263a 的结论都要改",
        j.geometry_green
    );
    // ④ 口径三尺（这颗词的命比 seed 0 短 342 帧，落笔格自然也更少）
    assert_eq!(
        (j.cells, j.views, j.status_live),
        (952, 7_616, 6_144),
        "第二颗词的联合漏斗口径变了"
    );
    // ⑤ 两把闸各自绿过的次数：行闸比 seed 0 多绿 12 次，列闸基本持平
    assert_eq!(
        (j.row_green, j.col_green),
        (22, 160),
        "第二颗词上两把闸各自绿过的次数变了"
    );
    // ⑥ ★绿的时候另一把闸差多少：行闸绿时列差最近 1 列（与 seed 0 同贴，但那格掩码**不亮**），
    //    列闸绿时行差最近 **4** 行——比 seed 0 的 14 行近了十倍，可仍然没对上过一帧
    assert_eq!(
        (j.closest_col_at_row, j.closest_col_at_row_at),
        (Some(1), Some((4_850, 2, false))),
        "行闸绿时列差最近的那一次变了：{:?} @ {:?}",
        j.closest_col_at_row,
        j.closest_col_at_row_at
    );
    assert_eq!(
        (j.closest_row_at_col, j.closest_row_at_col_at),
        (Some(4), Some((4_821, 6, false))),
        "列闸绿时行差最近的那一次变了——这颗词把最近行差从 14 行拉到 4 行，再近就要重看门槛①：{:?} @ {:?}",
        j.closest_row_at_col,
        j.closest_row_at_col_at
    );
    // ⑦ 行闸绿的 22 个视图逐条钉死：★与 seed 0 同一条形状——**全在暗格上**（第五位全 false）
    let at_row: &[(u32, usize, i32, bool, bool)] = &j.at_row_green;
    assert_eq!(
        at_row,
        &[
            (4817, 6, 16, false, false),
            (4817, 6, 15, false, false),
            (4839, 2, 13, false, false),
            (4839, 2, 12, false, false),
            (4839, 0, -2, false, false),
            (4839, 0, -3, false, false),
            (4850, 2, 2, false, false),
            (4850, 2, 1, false, false),
            (4854, 0, -1, false, false),
            (4854, 0, -2, false, false),
            (4854, 7, -16, false, false),
            (4854, 7, -17, true, false),
            (4953, 0, 8, false, false),
            (4953, 0, 7, false, false),
            (4969, 0, 2, false, false),
            (4969, 0, 1, false, false),
            (5017, 0, -4, false, false),
            (5017, 0, -5, true, false),
            (5033, 2, -5, false, false),
            (5033, 2, -6, true, false),
            (5037, 7, -15, false, false),
            (5037, 7, -16, true, false),
        ][..],
        "行闸绿的样本表变了——『换一颗词仍然全在暗格、最贴仍差一列』这条要重说"
    );
    assert!(
        at_row.iter().all(|&(_, _, _, _, ink_lit)| !ink_lit),
        "行闸绿的视图出现了**亮格**：那一格机器会真开窗扫描，门槛①要重量：{at_row:?}"
    );
    assert!(
        j.at_col_green.iter().all(|&(_, _, _, _, ink_lit)| !ink_lit),
        "列闸绿的视图出现了亮格：门槛①要重量：{:?}",
        j.at_col_green
    );
    // ⑧ 送墨这条轴：这颗词上别的画手只送过 3 笔，活到落笔 2 笔、过入口闸 2 笔
    assert_eq!(
        (r.ink_events, r.ink_alive, r.inked.scan_entries, r.unmatched),
        (3, 2, 2, 0),
        "送墨这条轴的读数变了——『这颗词只有 3 笔别的画手的墨』要重说"
    );
}

/// 【P263a】四颗开机词 × 两条律（送墨表行 21／行 22）的联合漏斗全表。★不进闸门：八条命逐帧
/// 对账 ≈ 2.5 分钟。这一张表才是「任何合法激励都不交汇」目前能拿出的全部证据面。
#[test]
#[ignore = "P263a 探针：四词 × 两律 = 八条命逐帧对账（每条约 12~25 s），成本高于一条 CI 证人"]
fn p263a_joint_funnel_over_four_words() {
    for seed in [0x0000u16, 0x291B, 0x8ACE, 0xFFFF] {
        for (name, law) in [
            ("行21", aim_at_the_lowest_bomb as BotLaw),
            (
                "行22",
                aim_at_the_lowest_bomb_and_fire_only_when_aimed as BotLaw,
            ),
        ] {
            let r = p263_ride_joint(seed, law, P263A_PROBE_CAP, None);
            let j = &r.joint;
            println!(
                "P263a 词 {seed:#06x} {name}：死亡 {} | 落笔格 {} | 视图 {} | 活槽 {} \
                 | 行闸绿 {} | 列闸绿 {} | 行列同帧 {} | 三闸同帧 {:?} \
                 | 行绿最近列差 {:?} @ {:?} | 列绿最近行差 {:?} @ {:?}",
                r.death,
                j.cells,
                j.views,
                j.status_live,
                j.row_green,
                j.col_green,
                j.row_col_green,
                j.geometry_green,
                j.closest_col_at_row,
                j.closest_col_at_row_at,
                j.closest_row_at_col,
                j.closest_row_at_col_at
            );
            println!(
                "P263a 词 {seed:#06x} {name}：行列同帧现场 (帧,地址,槽,掩码,墨) = {:?}",
                j.at_row_col
            );
            println!(
                "P264a 词 {seed:#06x} {name}：掩码绿 {} | 行∧掩码 {} | 列∧掩码 {} \
                 | 行列掩码全绿 {} | 槽 0 交汇位级现场 {:?}",
                j.mask_green, j.row_mask_green, j.col_mask_green, j.row_col_mask_green, r.cross264
            );
            println!(
                "P263a 词 {seed:#06x} {name}：送墨 {} | 活到落笔 {} | 过闸 {} | 未配上写流 {}",
                r.ink_events, r.ink_alive, r.inked.scan_entries, r.unmatched
            );
            assert_eq!(
                j.views,
                j.cells * 8,
                "词 {seed:#06x} {name} 的视图口径不是八槽"
            );
        }
    }
}

/// 【P266a】★那 11 枚「整条命没动过」的字段，在**别的命**上动不动？尤其 `ground`／
/// `saboteur`／`sabotage_side` 这三枚——域里 `check_sabotage` 那条轴（伞兵落地把那一列抬一格
/// ⇒  breached ⇒ 天空一空就武装会走的人）已经有单元测试（`clock::tests::
/// tick_arms_and_walks_the_saboteur_on_a_ground_breach`），但**从来没有一条机器逐帧对账的命**
/// 让它进过动态部分。★这一张表数的是「我们全部的 bot 激励里，有没有一条命让伞兵真落过地」。
/// 尺子就是【P265a】那本 `field_moves`（同一台 `diff_fields`，逐帧边界），零新机制。
#[test]
#[ignore = "P266a 探针：八条命逐帧对账（每条约 12~25 s ≈ 合计 2.5 分钟），成本高于一条 CI 证人"]
fn p266a_do_the_static_fields_ever_move_on_another_life() {
    const WATCH: [&str; 11] = [
        "high_score",
        "awaits_key",
        "printout",
        "is_steerable",
        "button_fire_counter",
        "paddle_prev",
        "paddle_sel_flag",
        "sabotage_side",
        "saboteur",
        "ground",
        "shell_window_tail",
    ];
    for seed in [0x0000u16, 0x291B, 0x8ACE, 0xFFFF] {
        for (name, law) in [
            ("行21", aim_at_the_lowest_bomb as BotLaw),
            (
                "行22",
                aim_at_the_lowest_bomb_and_fire_only_when_aimed as BotLaw,
            ),
        ] {
            let r = p263_ride_joint(seed, law, P263A_PROBE_CAP, None);
            let moved: Vec<&str> = WATCH
                .iter()
                .copied()
                .filter(|f| r.field_moves.contains_key(*f))
                .collect();
            println!(
                "P266a 词 {seed:#06x} {name}：死亡 {} | 帧边界 {} | 动过 {} 枚 | paras 动 {} 次 \
                 | 11 枚里动过的 {:?} | 没动过的 {:?}",
                r.death,
                r.field_boundaries,
                r.field_moves.len(),
                r.field_moves.get("paras").copied().unwrap_or_default(),
                moved,
                WATCH
                    .iter()
                    .copied()
                    .filter(|f| !r.field_moves.contains_key(*f))
                    .collect::<Vec<_>>()
            );
        }
    }
}

/// 【P266a】一条**没人扣扳机**的律：-boot 之后 steer key 开的那局里，玩家一个键都不按。
/// 这是【P255a】…【P265a】那一整条「换激励」的轴上唯一没试过的一个端点——那十八条变体律与
/// 闭环三行**全都在开枪**，而【P265a】的活跃度账显示这整个家族里 `ground`／`saboteur`／
/// `sabotage_side` 三枚**一次都没动过**（伞兵从没落过地 ⇒ 地面没被抬起来过 ⇒
/// `check_sabotage` 那条武装会走的人的轴从没进过领域逐帧差分）。
/// ★不按扳机不是「更笨的玩家」，是**另一条自然激励**：天上没人打 ⇒ 伞兵落得了地。
fn nobody_pulls_the_trigger(_view: &BotView, _history: &mut BotHistory, _frame: u32) -> Option<u8> {
    None
}

/// 【P266a】★**会走的人第一次进领域逐帧差分**：一条没人扣扳机的命（[`nobody_pulls_the_trigger`]）
/// 把【P265a】活跃度账里那 11 枚「整条命没动过」的 `ground`／`saboteur`／`sabotage_side`
/// **三枚全部搬到动过那一栏**，而且是在 `bot_ride_frame` 上——每帧整页 8 KiB 与机器逐字节相等、
/// 每帧 `diff_fields` 全量，⇒ 这三枚的动态相等从此是**机器在册**的，不是构造出来的。
///
/// 机理在域里早就有（`clock::tests::tick_arms_and_walks_the_saboteur_on_a_ground_breach`：
/// 伞兵把某一列抬起来 → `check_sabotage` 见 breach → 天空一空就武装会走的人 → 他逐列走向炮），
/// 机器侧也早就有（[`crate::domain_paddle_band_tests`] 把「一次会走的人到位 ＋ 99 帧」钉成
/// 那些命真正死因，boom 在 f621）——★缺的从来不是规则，是**一条同时带着领域会话与机器逐帧
/// 对账的命**：那十八条变体律与闭环三行全都在开枪，天上永远有东西可打 ⇒ 伞兵落不了地 ⇒
/// 地面抬不起来 ⇒ 这条轴在整个 bot 家族里一次没进过动态部分（【P265a】/【P266a】探针实测八条命）。
///
/// ★顺带把两家的**帧号口径**写清楚，免得被当成矛盾：机器取证那条命记 boom 621／death 720，
/// 这条领域命报 death **719**——差的那一帧是「离开 MAIN 的那一帧算不算进寿命」的口径差，
/// 两家的 boom 是同一帧（这里 `exploding_gun_counter` 动过 **99** 次＝boom 那一帧写 `$63`
/// ＋随后 98 次 DEC，719 − 98 ＝ **621**）。
#[test]
fn p266a_a_life_nobody_plays_walks_the_saboteur_into_the_frame_diff() {
    // 两条词各一条「没人玩」的命（成本 ≈ 4 s：这两条命分别只有 719／1,130 帧）
    let quiet = [(0x0000u16, 719_u32, 8_u32, 1_u32), (0x291B, 1_130, 68, 217)];
    let mut walked = Vec::new();
    for (seed, death, ground_moves, saboteur_moves) in quiet {
        let r = p263_ride_joint(seed, nobody_pulls_the_trigger, P263A_PROBE_CAP, None);
        println!(
            "P266a 词 {seed:#06x} 没人玩：死亡 {} | 帧边界 {} | 动过 {} 枚 | ground {:?} \
             | saboteur {:?} | sabotage_side {:?} | 计时器 {:?}",
            r.death,
            r.field_boundaries,
            r.field_moves.len(),
            r.field_moves.get("ground"),
            r.field_moves.get("saboteur"),
            r.field_moves.get("sabotage_side"),
            r.field_moves.get("exploding_gun_counter"),
        );
        assert_eq!(
            r.death, death,
            "词 {seed:#06x}：这条没人玩的命死得不是那一帧"
        );
        assert_eq!(r.field_boundaries, death, "词 {seed:#06x}：帧边界口径");
        assert_eq!(
            r.field_moves.get("ground").copied(),
            Some(ground_moves),
            "词 {seed:#06x}：地面被抬／被挖的次数变了——会走的人那条轴的形状改了"
        );
        assert_eq!(
            r.field_moves.get("saboteur").copied(),
            Some(saboteur_moves),
            "词 {seed:#06x}：会走的人动过的帧数变了"
        );
        assert_eq!(
            r.field_moves.get("sabotage_side").copied(),
            Some(1),
            "词 {seed:#06x}：`sabotage_side` 应当恰好被武装那一次写一次"
        );
        assert_eq!(
            r.field_moves.get("exploding_gun_counter").copied(),
            Some(99),
            "词 {seed:#06x}：死亡不再是「到位那一帧 ＋ 99 帧计时器」"
        );
        walked.push((seed, ground_moves, saboteur_moves));
    }
    // ★交叉口径（一把尺读两条命）：**同一本** `field_moves` 在开枪那条 CI 长命上读不到这三枚，
    // 在这条没人玩的命上读得到 ⇒ 「换激励」而不是「换尺子」把这条轴搬进了动态部分。
    let shooting = p259b_ride_ink_over_the_board();
    for name in ["ground", "saboteur", "sabotage_side"] {
        assert!(
            !shooting.field_moves.contains_key(name),
            "开枪那条命上 {name} 竟然动了：【P265a】钉下的那份「11 枚没动过」名单要重说"
        );
    }
    println!("P266a 交叉口径 OK：{walked:?} vs 开枪命 {}", shooting.death);
}

/// 【P267a】`$5B26` para_horiz_mvmt 的起点：一列走七步（`7..=1`，`0` 那帧交给下一列）。
const WALK_FRAMES_PER_COLUMN: u8 = 7;
/// 【P267a】`$5993` ExplodeGun 的两条到位列：side 1 从左逼近第 **16** 列，side 2 从右逼近第 **21** 列。
const GUN_COLUMN_LEFT: u8 = 16;
/// [`GUN_COLUMN_LEFT`] 的另一半（side 2）。
const GUN_COLUMN_RIGHT: u8 = 21;
/// 【P267a】`$41F7-$41F9` 给炮上弦 `$64`，同帧 `$41FC` 立刻 DEC ⇒ 快照能看见的**第一个**读数。
const GUN_TIMER_FIRST_READING: u8 = 99;
/// 【P267a】上弦之后到离开 MAIN 的帧数（`$41FC` 的 DEC 跑到 0 那一帧交 `warm_init`）。
const GUN_TIMER_FRAMES: u32 = 99;

/// 【P267a】一条 hands-off 命里**会走的人的形状**（纯域内读数；【P259a】已把「纯域内尺子量的是
/// 同一样东西」钉到对账层面，本批用它找形状，死亡帧那枚再拿【P266a】的机器命对一次口径）。
#[derive(Clone, Debug, Default)]
struct WalkShape {
    /// 离开 MAIN 那一帧（`awaits_key` 起来）
    death: u32,
    /// `exploding_gun_counter` 第一次离开 0 的那一帧＝`$5993` ExplodeGun
    arrival: u32,
    /// 到位那一帧快照上的计时器读数（`$41F7` 上弦 `$64` ＋同帧 `$41FC` DEC ⇒ 应是 99）
    timer_first_reading: u8,
    /// `$5B27` 旗子举着的帧数（到位之后那 99 帧计时器里它一直举着）
    present_frames: u32,
    /// `$5B26-$5B2D` 整块**变过**的帧数
    changed_frames: u32,
    /// 按列分组的相位：`(列, 起始帧, 帧数)`——同一列被反复占（reseat 每次重扫）就分多段
    phases: Vec<(u8, u32, u32)>,
    /// 每一步的现场 `(帧, 边, 列, 行, 水平步)`
    steps: Vec<(u32, u8, u8, u8, u8)>,
    /// 地面每一格的每一次升降 `(帧, 列, 前, 后)`
    ground_events: Vec<(u32, usize, u8, u8)>,
    /// 到位那一帧**前一帧**与**当帧**的武装门三枚读数（飞艇数／直升机数／`status|old_status`
    /// 非零的伞兵槽数——★不是「活伞兵数」，本批按 `$5949` 那圈 OR 的写法读）
    gate_before_arrival: (u8, u8, u32),
    gate_at_arrival: (u8, u8, u32),
}

/// 【P267a】纯域内 hands-off 骑一条命（一个键都不按），逐帧收 [`WalkShape`]。
fn walk_shape_hands_off(seed: u16) -> WalkShape {
    // ★三枚要按**门自己的写法**读：`$5949` 那一圈 OR 读的是 `status | old_status`，不是
    // 「活伞兵」——一具早就落地的伞兵靠 `old_status` 也能把武装门按住（本批量到的就是这条）。
    let gate_reads = |snapshot: &DomainSnapshot| {
        let latched = u32::try_from(
            snapshot
                .paras
                .iter()
                .filter(|para| para.status | para.old_status != 0)
                .count(),
        )
        .expect("para slots fit a u32");
        (
            snapshot.active_bomber_count,
            snapshot.helicopter_count,
            latched,
        )
    };
    let mut game = domain_opening_seeded(Bcd16::new(0x34, 0x12), seed);
    let mut prev = game.snapshot().clone();
    let mut shape = WalkShape::default();
    let mut frame = 0_u32;
    loop {
        game.tick(0, [false, false]);
        frame += 1;
        let now = game.snapshot().clone();
        if now.saboteur.walk_in_progress != 0 {
            shape.present_frames += 1;
        }
        if now.saboteur != prev.saboteur {
            shape.changed_frames += 1;
            shape.steps.push((
                frame,
                now.sabotage_side,
                now.saboteur.walk_x_hi,
                now.saboteur.walk_y,
                now.saboteur.horizontal_mvmt,
            ));
            let last = shape.phases.last_mut();
            match last {
                Some(phase) if phase.0 == now.saboteur.walk_x_hi => phase.2 += 1,
                _ => shape.phases.push((now.saboteur.walk_x_hi, frame, 1)),
            };
        }
        for column in 0..GROUND_COLUMNS {
            if now.ground[column] != prev.ground[column] {
                shape
                    .ground_events
                    .push((frame, column, prev.ground[column], now.ground[column]));
            }
        }
        if now.gun_exploding() && shape.arrival == 0 {
            shape.arrival = frame;
            shape.timer_first_reading = now.exploding_gun_counter;
            shape.gate_at_arrival = gate_reads(&now);
            shape.gate_before_arrival = gate_reads(&prev);
        }
        if now.awaits_key {
            shape.death = frame;
            break;
        }
        if frame >= 6_000 {
            panic!("词 {seed:#06x}: hands-off 这条命跑到 {frame} 帧还没死");
        }
        prev = now;
    }
    shape
}

/// 【P267a】★把【P266a】那条「没人玩的命」里会走的人**钉成形状**：三条命、五件事。
///
/// ① **到位即死亡计时**：六条命（探针）全部满足 `death == arrival + 99`（`$41F7` 上弦 `$64` ＋
/// 同帧 DEC ⇒ 快照第一个读数 **99**，之后 98 次 DEC 跑到 0 交 `warm_init`）。
/// ② ★**两条完全不同的到位形状**：词 `$0000`／`$ffff`／`$0000`×22 这一族里 `$5B27` 举旗与
/// ExplodeGun **在同一帧**（整块 `$5B26-$5B2D` 全零、一步没走）——缺口早就在炮跟前（`$0000` 的
/// 第 **16** 列在 f526 就被抬到 4，`sabo_detect` 的 `ground[16] >= 4` 从那一帧起就一直成立），
/// 缺的是**武装门**——`$5949` 那一圈 OR 读的是每一枚伞兵槽的 `status | old_status` ＋ 两枚飞艇计数，
/// 于是缺口在炮跟前**白站了 95 帧**（f526 → f621）；词 `$291B`／`$8ACE`／`$1234` 那一族才真走路。
/// ③ **一列七帧**（`$5B26` 从 6 数到 0）＋**每一列收尾做一对地面读写**：把**向炮那一侧的邻列抬 1**、
/// 把**自己站的这列挖 1**（`$5999/$59B1` NeedMove 与 `$59B4` PrepAnim）。
/// ④ ★**reseat 不是单调逼近**：每一列收尾时 `sabo_cycle_reseat` 重扫一遍缺口，所以会走的人
/// **会往回跳**——`$8ACE` 在 f828 还在第 **15** 列（离炮一列），f829 重扫后跳到第 **11** 列。
/// ⑤ ★**旗子举着的帧数 ≠ 走路的帧数**：到位之后 `$5B27` 在整段 99 帧计时器里一直为 1，
/// 所以【P266a】那句「`saboteur` 只动 1 帧」说的是**块变过**，不是「他只走了一帧」。
#[test]
fn p267a_the_walker_walks_seven_frames_per_column_and_digs_what_it_stands_on() {
    // ── 词 $291B：真走路那一族（骑机器那条命报 death 1,130；纯域内报 1,131＝【P266a】那句口径差）
    let walk = walk_shape_hands_off(0x291B);
    // ★**先问不变量，再钉数字**：违反边界形状的变异要报在不变量上，别被死亡帧那一条挡住
    // （【P267b】的牙 T4 原本先撞在死亡帧上，才把这两条挪到最前面）。
    assert!(
        walk.phases.iter().all(|phase| phase.0 >= GUN_COLUMN_RIGHT),
        "$291B：side 2 的人会站到炮列左边去——两半边的扫描边界不成立了"
    );
    assert_eq!(
        walk.timer_first_reading, GUN_TIMER_FIRST_READING,
        "$291B：到位那一帧的计时器读数不是「上弦再减一」"
    );
    assert_eq!(
        walk.death,
        walk.arrival + GUN_TIMER_FRAMES,
        "$291B：到位与死亡之间不再是 99 帧计时器"
    );
    assert_eq!(walk.death, 1_131, "$291B：纯域内死亡帧（机器命是 1,130）");
    assert_eq!(walk.arrival, 1_032, "$291B：到位帧变了");
    assert_eq!(
        walk.gate_at_arrival,
        (0, 0, 0),
        "$291B：到位那一帧武装门的三枚读数竟然不是全零"
    );
    assert_eq!(
        (walk.present_frames, walk.changed_frames),
        (317, 217),
        "$291B：举旗帧数／块变帧数变了（★两者不相等正是本批第 ⑤ 条；217 与【P266a】机器命上\n         `saboteur` 动过的帧数逐字相同）"
    );
    assert_eq!(
        walk.present_frames,
        walk.changed_frames + GUN_TIMER_FRAMES + 1,
        "$291B：举旗的帧数不再是「走路的帧数＋整段计时器＋到位那一帧」"
    );
    assert_eq!(
        walk.phases[0],
        (25, 815, 7),
        "$291B：第一段列相位不是 side 2 从第 25 列起走七帧"
    );
    assert_eq!(
        walk.phases[..4],
        [(25, 815, 7), (24, 822, 7), (23, 829, 7), (22, 836, 7)],
        "$291B：一列七帧、逐列向炮逼近这条 cadence 变了"
    );
    assert!(
        walk.phases
            .iter()
            .all(|phase| phase.2 == u32::from(WALK_FRAMES_PER_COLUMN)),
        "$291B：有不是七帧的列相位：{:?}",
        &walk.phases[..walk.phases.len().min(6)]
    );
    assert_eq!(
        walk.ground_events[6..14],
        [
            (815, 25, 0, 1),
            (815, 26, 1, 0),
            (822, 24, 0, 1),
            (822, 25, 1, 0),
            (829, 23, 0, 1),
            (829, 24, 1, 0),
            (836, 22, 0, 1),
            (836, 23, 1, 0),
        ],
        "$291B：每一列收尾那对读写（抬邻列向炮＋挖自己站的列）形状变了"
    );
    assert_eq!(
        walk.steps[0],
        (815, 2, 25, 184, WALK_FRAMES_PER_COLUMN - 1),
        "$291B：起步现场（帧／边／列／行／水平步）变了"
    );
    // ── 词 $0000：到位与武装同一帧那一族（缺口在炮跟前，等的是天空一空）
    let instant = walk_shape_hands_off(0x0000);
    assert_eq!(
        (instant.arrival, instant.death),
        (621, 720),
        "$0000：短形状变了"
    );
    assert_eq!(
        instant.changed_frames, 1,
        "$0000：会走的人竟然走了不止一帧——本批那条「同一帧到位」被否证"
    );
    assert_eq!(
        instant.steps,
        vec![(621, 1, 0, 0, 0)],
        "$0000：那一帧的整块读数不是「旗子举着、其余全零」"
    );
    assert_eq!(
        instant.present_frames,
        GUN_TIMER_FRAMES + 1,
        "$0000：旗子举着的帧数＝到位那一帧＋整段计时器"
    );
    assert_eq!(
        instant
            .ground_events
            .iter()
            .find(|event| event.1 == usize::from(GUN_COLUMN_LEFT))
            .copied(),
        Some((526, 16, 3, 4)),
        "$0000：第 16 列不是 f526 被抬到 4 ⇒ `sabo_detect` 的 `ground[16] >= 4` 这一句不是本批要找的开关"
    );
    assert_eq!(
        instant.timer_first_reading, GUN_TIMER_FIRST_READING,
        "$0000：同一帧到位那一族的计时器读数也不是 99"
    );
    assert_eq!(
        instant.arrival - 526,
        95,
        "$0000：缺口在炮跟前站了 95 帧才等到武装门开——「门比缺口稀缺」这条读数变了"
    );
    // ── 词 $8ACE：reseat 往回跳那一族
    let jump = walk_shape_hands_off(0x8ACE);
    assert_eq!(
        (jump.arrival, jump.death),
        (948, 1_047),
        "$8ACE：到位／死亡帧变了"
    );
    let at = jump
        .steps
        .iter()
        .position(|step| step.0 == 828)
        .expect("$8ACE：f828 那一步没了");
    assert_eq!(
        (jump.steps[at].2, jump.steps[at + 1].0, jump.steps[at + 1].2),
        (15, 829, 11),
        "$8ACE：reseat 那一次往回跳（15 列 → 11 列）不在了——会走的人不是单调逼近炮"
    );
    println!(
        "P267a OK：$291B 到位 f{} 死亡 f{}（举旗 {} 帧／块变 {} 帧／列相位 {} 段）；$0000 同一帧到位 f{}；$8ACE 回跳 f828 列15→f829 列11",
        walk.arrival,
        walk.death,
        walk.present_frames,
        walk.changed_frames,
        walk.phases.len(),
        instant.arrival
    );
}

/// 【P267a】探针：六个开机词的 hands-off 命里会走的人各是什么形状（纯域内，秒级）。
/// ★留着的原因：②「同一帧到位」那一族与③「真走路」那一族**各占一半**，再往外扩词要找的
/// 是**第三条**分支——`SaboCycle::LeftCity`（人走出城外，`ground[39]` 抬／左半挖到程序字节 `$44E5`），
/// 这六个词里一次没出现。
#[test]
#[ignore = "P267a 探针：六个开机词的 hands-off 形状（纯域内，找 LeftCity 那条分支）"]
fn p267a_probe_how_far_the_walker_walks_and_how_it_ends() {
    for seed in [0x0000u16, 0x291B, 0x8ACE, 0xFFFF, 0x1234, 0xBEEF] {
        let shape = walk_shape_hands_off(seed);
        let jumps: Vec<String> = shape
            .phases
            .windows(2)
            .filter(|pair| pair[0].0.abs_diff(pair[1].0) > 1)
            .map(|pair| format!("f{} 列{}→{}", pair[1].1, pair[0].0, pair[1].0))
            .collect();
        println!(
            "P267a 词 {seed:#06x}：到位 f{} 死亡 f{}（＝到位＋{}）| 举旗 {} 帧 | 块变 {} 帧 | 列相位 {} 段 | 地面读写 {} 笔 | 到位时天空 {:?}（前一帧 {:?}）",
            shape.arrival,
            shape.death,
            shape.death - shape.arrival,
            shape.present_frames,
            shape.changed_frames,
            shape.phases.len(),
            shape.ground_events.len(),
            shape.gate_at_arrival,
            shape.gate_before_arrival
        );
        println!(
            "    列相位前 8 段：{:?} | 往回跳 {} 次：{}",
            &shape.phases[..shape.phases.len().min(8)],
            jumps.len(),
            jumps.join(" ; ")
        );
    }
}

/// 【P263a】★同一颗词 `$0000`、换一条**更长的命**——送墨表行 **22**（多一道开火闸，纯域内
/// 10,210 帧＝seed 0 那条对账命的近两倍）。★这一趟把【P262a】那句「行、列两闸从没在同一帧
/// 对上过」**推翻在另一条命上**：这条命对上了 3 次，其中 1 次连掩码也相交。
///
/// 可那一次三闸同帧全绿的格，在 merge 时刻**是暗的**（机器的入口闸根本不开窗），而且对上的
/// 窗口槽是 **2**——按【P261a】只有槽 **0** 才是真弹壳记录，槽 2 是另一条记录的镜像字节。
/// ⇒ 门槛①的缺口从此换成更具体的一句：几何**能**交汇，缺的是「交汇那格此刻有墨」**且**
/// 「对上的是真弹壳记录」。
#[test]
fn p263a_the_longer_life_meets_all_three_gates_once_on_a_dark_mirror_cell() {
    let r = p263_ride_joint(
        0,
        aim_at_the_lowest_bomb_and_fire_only_when_aimed,
        P259B_CAP,
        None,
    );
    let j = &r.joint;
    println!(
        "P263a 长命 死亡 {} | 落笔格 {} | 视图 {} | 活槽 {} | 行闸绿 {} | 列闸绿 {} \
         | 行列同帧 {} | 三闸同帧 {:?} | 行绿最近列差 {:?} @ {:?} | 列绿最近行差 {:?} @ {:?}",
        r.death,
        j.cells,
        j.views,
        j.status_live,
        j.row_green,
        j.col_green,
        j.row_col_green,
        j.geometry_green,
        j.closest_col_at_row,
        j.closest_col_at_row_at,
        j.closest_row_at_col,
        j.closest_row_at_col_at
    );
    println!(
        "P263a 长命 行列同帧现场 (帧,地址,槽,掩码,墨) = {:?}",
        j.at_row_col
    );
    println!(
        "P264a 长命 三闸两两组合：掩码绿 {} | 行∧掩码 {} | 列∧掩码 {} | 行列掩码全绿 {}",
        j.mask_green, j.row_mask_green, j.col_mask_green, j.row_col_mask_green
    );
    println!("P264a 长命 槽 0 交汇位级现场 = {:?}", r.cross264);
    for (i, follow) in r.cross264_follow.iter().enumerate() {
        println!(
            "P264a 长命 交汇 #{} 之后 {} 帧 (行差,列差,掩码) = {:?}",
            i,
            follow.len(),
            follow
        );
    }
    println!(
        "P263a 长命 送墨 {} | 活到落笔 {} | 过闸 {} | 未配上写流 {}",
        r.ink_events, r.ink_alive, r.inked.scan_entries, r.unmatched
    );
    // ① 这条命本身：行 22 那条律在 seed 0 上机器逐帧对账的死亡帧（与【P259a】探针同数）
    assert_eq!(
        r.death, P263A_LONG_DEATH_FRAME,
        "这条长命变了，下面的交汇读数要重说"
    );
    // ② ★行列两闸同帧绿过（推翻「从没对上」在这个语料上的普适性）
    assert!(
        j.row_col_green > 0,
        "长命上行列两闸一次都没对上——那本现场账（at_row_col）与【P262a】的读数要重量"
    );
    // ③ ★三闸同帧全绿的那一次：墨是暗的 ⇒ 机器入口闸不会为它开窗；槽不是 0 ⇒ 不是真弹壳记录
    assert_eq!(
        j.geometry_green.len(),
        1,
        "三闸同帧全绿的次数变了：{:?}",
        j.geometry_green
    );
    // ④ 口径三尺：这条命比 seed 0 短 185 帧的落笔活动？不——落笔格反而更多（命长一倍）
    assert_eq!(
        (j.cells, j.views, j.status_live),
        (1_600, 12_800, 9_680),
        "长命的联合漏斗口径变了"
    );
    assert_eq!(
        (j.row_green, j.col_green),
        (28, 228),
        "长命上两把闸各自绿过的次数变了"
    );
    assert_eq!(j.row_col_green, 3, "行列两闸同帧绿的次数变了");
    // ⑤ ★三次交汇的现场逐条钉死：★其中**两次对上的正是窗口槽 0＝真弹壳记录**（f4,829 与
    //    f5,122），只是那一格的掩码没相交、且 merge 时刻是暗的
    let at_row_col: &[(u32, u16, usize, bool, bool)] = &j.at_row_col;
    assert_eq!(
        at_row_col,
        &[
            (4_829, 16_062, 0, false, false),
            (4_909, 15_804, 2, true, false),
            (5_122, 11_964, 0, false, false),
        ][..],
        "行列同帧的现场变了——门槛①缺的那一格要按这份账重说：{at_row_col:?}"
    );
    assert!(
        at_row_col.iter().any(|&(_, _, slot, _, _)| slot == 0),
        "三次交汇里没有一次落在窗口槽 0＝真弹壳记录上：那【P261a】的口径债要重量 {at_row_col:?}"
    );
    assert!(
        at_row_col.iter().all(|&(_, _, _, _, ink_lit)| !ink_lit),
        "交汇的那一格出现了**亮格**：机器会为它开窗，门槛①要重量：{at_row_col:?}"
    );
    // ⑥ 两把闸各自绿时另一把闸差多少：★这条命已经把两个方向都拉到 **0**（f4,829 槽 0）——
    //    合起来就是上一条的交汇，只是掩码与墨两闸还关着
    assert_eq!(
        (j.closest_col_at_row, j.closest_col_at_row_at),
        (Some(0), Some((4_829, 0, false))),
        "行闸绿时列差最近的一次不再是 0 列：{:?} @ {:?}",
        j.closest_col_at_row,
        j.closest_col_at_row_at
    );
    assert_eq!(
        (j.closest_row_at_col, j.closest_row_at_col_at),
        (Some(0), Some((4_829, 0, false))),
        "列闸绿时行差最近的一次不再是 0 行：{:?} @ {:?}",
        j.closest_row_at_col,
        j.closest_row_at_col_at
    );
    // ⑦ 送墨这条轴：命长一倍 ⇒ 别的画手送墨 9 笔（seed 0 短命是 5 笔）、活到落笔 4、过闸 4
    assert_eq!(
        (r.ink_events, r.ink_alive, r.inked.scan_entries, r.unmatched),
        (9, 4, 4, 0),
        "长命的送墨轴变了"
    );
    let (frame, _addr, slot, ink_lit) = j.geometry_green[0];
    assert!(
        !ink_lit,
        "交汇那一格此刻有墨（帧 {frame}）——机器会为它开窗，门槛①的自然证人就近了一大步：{:?}",
        j.geometry_green
    );
    assert_ne!(
        slot, 0,
        "交汇对上的是窗口槽 0＝真弹壳记录（帧 {frame}）——门槛①要按这条重量：{:?}",
        j.geometry_green
    );
}

/// 【P264a】★门槛①的最后一里量到**像素位**这一层：长命（`$0000` × 行 22）上那两次
/// 「行闸＋列闸同帧绿」（都在窗口槽 0＝真弹壳记录上）各自差多少才真的交人——
/// **一次差一个像素位，另一次那一格的 sprite 只带 hires 的 mode 位（一个像素都没点亮）**。
/// 配套的逐帧跟进给出另一半：**行闸是一帧宽的窗**（交汇后第一帧行差就跳到 `−4`，
/// 十二帧里跑到 `−99`），而列闸反而慢（同帧还开着 `0`，之后才漂到 `+3`）——
/// 所以「差的那一位」不可能靠等几帧补回来。
#[test]
fn p264a_the_last_mile_is_one_pixel_bit_and_the_row_gate_is_one_frame_wide() {
    let r = p263_ride_joint(
        0,
        aim_at_the_lowest_bomb_and_fire_only_when_aimed,
        P259B_CAP,
        None,
    );
    let j = &r.joint;
    println!(
        "P264a 三闸松紧：掩码 {} | 列 {} | 行 {} | 列∧掩码 {} | 行∧掩码 {} | 行列 {} | 三闸全绿 {}",
        j.mask_green,
        j.col_green,
        j.row_green,
        j.col_mask_green,
        j.row_mask_green,
        j.row_col_green,
        j.row_col_mask_green
    );
    println!("P264a 槽 0 交汇位级现场 = {:?}", r.cross264);
    for (i, follow) in r.cross264_follow.iter().enumerate() {
        println!(
            "P264a 交汇 #{} 之后 {} 帧 (行差,列差,掩码) = {:?}",
            i,
            follow.len(),
            follow
        );
    }
    assert_eq!(
        r.death, P263A_LONG_DEATH_FRAME,
        "这条长命变了，下面的位级读数要重说"
    );
    // ① ★三闸的松紧次序（活槽视图 9,680 把尺子上）：掩码 ≫ 列 ≫ 行
    assert_eq!(
        (j.mask_green, j.col_green, j.row_green),
        (2_690, 228, 28),
        "三闸的松紧次序或次数变了——『掩码是最松的一把闸』要重说"
    );
    // ② 两两组合：掩码与谁都能同时绿，行闸却几乎从不与任何人同帧绿
    assert_eq!(
        (j.col_mask_green, j.row_mask_green),
        (50, 7),
        "两两组合的次数变了"
    );
    assert_eq!(
        j.row_col_mask_green, 1,
        "三闸同帧全绿的次数变了（那一次在镜像槽 2，见【P263a】）"
    );
    // ③ ★位级现场逐条钉死：只有槽 0 的那两次进账（镜像槽 2 不进，见下条）
    let scenes: &[P264Scene] = &r.cross264;
    assert_eq!(
        scenes,
        &[
            (4_829, 16_062, 112, 22, 0x80, 151, 4, None, None),
            (5_122, 11_964, 108, 20, 0x87, 136, 3, Some(2), Some(1)),
        ][..],
        "交汇的位级现场变了——『差一个像素位』这条要重说：{scenes:?}"
    );
    // ③′ f4,829 那一格的 sprite 只有 bit7（hires 的 mode 位）⇒ 它一个像素都没点亮，
    //     掩码闸对**任何**弹壳像素都关着：这一格永远不可能交人，与弹壳怎么走无关。
    assert_eq!(
        scenes[0].4, 0x80,
        "f4,829 那一格的 sprite 不再是只有 mode 位——那条『永关』的结论要重说"
    );
    assert_eq!(
        scenes[0].7, None,
        "那一格现在点亮了 0..6 里的像素位：位差不再是『不存在』，要重量"
    );
    // ③″ ★f5,122 那一格：弹壳像素位 3、sprite 点亮 0/1/2 ⇒ 带符号位差 `+1`
    //     ——整个语料目前最近的 miss 就是**一个像素**
    assert_eq!(
        (scenes[1].6, scenes[1].7, scenes[1].8),
        (3, Some(2), Some(1)),
        "『差一个像素位』这条变了"
    );
    // ④ ★行闸一帧宽：交汇后第一帧行差就 `−4`，之后每帧再拉开 8~15 行，十二帧跑到 `−99`；
    //    同帧列差还是 `0`（列闸慢）⇒ 那一位没有「等一帧就补上」的机会
    let f0 = &r.cross264_follow[0];
    assert_eq!(f0.len(), P264A_FOLLOW, "第一次交汇的跟进窗口不是 12 帧");
    assert_eq!(
        f0[0],
        Some((-4, 0, false)),
        "交汇后第一帧：行闸已关（行差 −4）而列闸还开着——这条『行闸一帧宽』要重说"
    );
    assert_eq!(
        f0.iter()
            .filter_map(|sample| *sample)
            .map(|(row, _, _)| row)
            .max()
            .expect("跟进里一个读数都没有"),
        -4,
        "行差在跟进窗口里回到过 0——行闸不是一帧宽的窗，门槛①要重量：{f0:?}"
    );
    // ⑤ 第二次交汇之后弹壳退役（两个 `None`），换上来一枚新的从下面追：行差 44→9 在收，
    //    可列差同窗里从 `−1` 漂到 `+6`——两条闸在十二帧内没有再对上过一次
    let f1 = &r.cross264_follow[1];
    assert_eq!(
        (f1[1], f1[2]),
        (None, None),
        "交汇后弹壳没有退役——『换上一枚新弹壳』这条要重说：{f1:?}"
    );
    assert_eq!(
        f1.iter()
            .filter_map(|sample| *sample)
            .map(|(_, col, _)| col)
            .max()
            .expect("跟进里一个读数都没有"),
        6,
        "列差漂移的幅度变了：{f1:?}"
    );
    for (i, follow) in r.cross264_follow.iter().enumerate() {
        assert!(
            !follow
                .iter()
                .filter_map(|sample| *sample)
                .any(|(row, col, mask)| row == 0 && col == 0 && mask),
            "交汇之后 {} 帧内三闸又同帧全绿——那是一次真的自然证人候选：#{i} {follow:?}",
            P264A_FOLLOW
        );
    }
}

/// 【P265a】**字段面活跃度**：这条 CI 长命（开机词 `$0000` × 送墨表行 21，death `5,491`）上，
/// 逐帧差分那台尺 [`diff_fields`] 真能看见哪几枚字段？哪几枚整条命**一枚都没动过**？
///
/// ★【P268a】改口：【P265a】原本还问「哪一枚在机器侧**永远无人反驳**」，答案是
/// [`DomainSnapshot::printout`]——理由是「RAM 导不出来，机器侧恒 `None`」。那句话错在把
/// **导出的缺口**当成了机器的事实：这一页就是 `$0400-$07FF` 的 960 格，读数层补上之后
/// 这一栏是**空集**。现在这个函数钉的是「空集仍然成立」（①′）＋另外两栏照旧。
///
/// 口径：尺子不外借——就是骑乘每帧跑的那一台，只是两份快照都取自**会话自己**
/// （上一帧边界 vs 这一帧边界）。名单来自【P265a】那把字段面尺的同一份现采
/// （[`exported_fields`]），所以「没动过」的名单与「有没有点名」的名单是同一批 39 枚。
#[test]
fn p265a_the_long_life_shows_which_fields_the_frame_census_can_actually_see() {
    let r = p259b_ride_ink_over_the_board();
    println!(
        "P265a 帧边界 {} 个／printout 机器侧读不出 {} 帧（口径 A 之后应为 0）",
        r.field_boundaries, r.printout_unread_frames
    );
    let mut moves: Vec<(&String, &u32)> = r.field_moves.iter().collect();
    moves.sort_by_key(|(name, count)| (std::cmp::Reverse(**count), name.as_str()));
    println!("P265a 动过的字段 {} 枚 = {:?}", r.field_moves.len(), moves);
    let fields = exported_fields();
    let never: Vec<&str> = fields
        .iter()
        .copied()
        .filter(|f| !r.field_moves.contains_key(*f))
        .collect();
    println!("P265a 整条命没动过 {} 枚 = {:?}", never.len(), never);
    // ── ① 账的**长度**：5,492 帧骑过来 ⇒ 5,491 个可比边界
    assert_eq!(r.field_boundaries, 5_491, "这条 CI 长命的帧边界数变了");
    // ── ①′ ★【P268a】改口的就是这一条。【P265a】写着「5,492 帧里机器侧 printout 全是
    //        `None`」——那是**导出的缺口**，不是机器的事实：这一页本来就是 RAM。
    //        读数层补上之后，「机器从不反驳」那一栏是**空集**：一帧都不许再读不出。
    assert_eq!(
        r.printout_unread_frames, 0,
        "★口径 A 塌了：机器侧仍有 {0} 帧读不出 printout——那一栏又长出了无人反驳的字段",
        r.printout_unread_frames
    );
    // ── ② 三枚记录数组是这台尺的绝对主力（**按槽计**，一枚字段一行分歧＝一个槽）
    for (name, want) in [("shells", 40_438), ("shrapnel", 21_631), ("fliers", 20_222)] {
        assert_eq!(
            r.field_moves.get(name).copied().unwrap_or_default(),
            want,
            "{name} 的分歧行数变了——记录数组是逐帧差分吃得最饱的一面"
        );
    }
    // ── ③ 四枚**每个边界都动**的字段：这台尺对它们是逐帧必查
    for name in [
        "drop_event_counter",
        "flier_create_counter",
        "paddle_num",
        "rng_state",
    ] {
        assert_eq!(
            r.field_moves.get(name).copied().unwrap_or_default(),
            r.field_boundaries,
            "{name} 本该每个帧边界都动过"
        );
    }
    // ── ④ 39 枚里**动过的只有 28 枚**；没动过的 11 枚逐枚留名。★【P268a】口径 A 之后
    //        这十一枚**全都**是机器侧现读的读数（printout 也升格了：①′）——「没动」是
    //        真读数，一枚都不是空转。这条命没死 ⇒ 死亡重印没发生 ⇒ printout 停在原位，
    //        与「机器读不出」是两件事，①′ 与本条分别钉这两件事。
    assert_eq!(
        r.field_moves.len(),
        28,
        "长命上动过的字段枚数变了：{:?}",
        moves
    );
    assert_eq!(
        never,
        vec![
            "high_score",
            "awaits_key",
            "printout",
            "is_steerable",
            "button_fire_counter",
            "paddle_prev",
            "paddle_sel_flag",
            "sabotage_side",
            "saboteur",
            "ground",
            "shell_window_tail",
        ],
        "★这条命上逐帧差分**从没看见过动静**的那几枚换人了——门槛⑤要说清楚是哪几枚"
    );
    // ── ⑤ 名单同一份：尺子那边现采的 39 枚与这里的活跃度账是同一批，一枚不多一枚不少
    assert_eq!(
        fields.len(),
        r.field_moves.len() + never.len(),
        "动过的＋没动的不等于公开字段全集：口径漏了"
    );
}

/// 【P278a】★门槛①普查：【P263a】/【P264a】那台三闸联合漏斗此前只跑过**四词×两律**
/// （词 $0000／$291B／$8ACE／$FFFF × 行 21／22，共八条命），「画遍的击杀 store 从不自己
/// 开口」这句结论只在那八条命上量过。反解排队（【P211a】点名、【P277a】顺延）钉不住世界：
/// [`fire_shell_step`] 的三笔 `MuzzleMix` 混洗（`$5E38`／`$5E4A`／`$5E55`：`rng ^= x_hi`、
/// `rng ^= screen_hi << 8`、`rng ^= screen_lo`）写明**开火本身就烧 RNG**——激励是随机日程，
/// 与【P93a】那句「kill burns RNG」是同一把火。所以本批不做反解、做普查：十六个新词
/// （行 22 × 十二词 ＋ 行 21 × 四词）骑上同一台漏斗（同一把尺、同一套逐帧对账契约）。
///
/// ★唯一的新读数是候选检测器：`geometry_green` 里**槽 0 且墨亮**的一条——三闸同帧全绿
/// （行＝列＝掩码相交）且合并格在合并时刻已经亮着（入口闸不认送墨者：亮就进扫描）⇒
/// 域侧 `scan_for_kill` 在那一帧真的回了 `Some(0)` ⇒ 炸弹被画遍自己的弹壳检查退役
/// （`$6B06`）——门槛①要的「自然证人」就是这一条。
///
/// ★两种读数都是答案（【P259a】原话）：命中候选的命立即建证人（机器侧 pc 迹：`$6B06`
/// 退役＋`$6B09 JSR $6B1D` 落地）；全空则这张空集进台账，门槛①的问法从「没见过」升级为
/// 「这张普查空间的空集＋具名缺口」。
#[test]
#[ignore = "P278a 探针：十六个新词的漏斗普查（每条约 12~25 s），成本高于一条 CI 证人"]
fn p278a_the_draw_kill_census_over_sixteen_new_lives() {
    /// 普查的帧上限：行 22 在 seed 0 上的长命 10,210 帧，新词没有理由更短；20,000 给长命
    /// 留余量。★超上限不算吞掉——[`std::panic::catch_unwind`] 把它记成「cap 内没死」的读数
    /// （【P263a】原话：「这条命比 16,000 帧还长」本身就是要抄进台账的读数）。
    const CAP: u32 = 20_000;
    /// `geometry_green` 的一条：`(帧, 地址, 槽, 墨亮不亮)`。
    type Green = (u32, u16, usize, bool);
    let mut candidates: Vec<(u16, &'static str, Vec<Green>)> = Vec::new();
    // (词, 律, 死亡帧或 None, 落笔格, 行列同帧, 三闸全绿)——汇总表的行。
    let mut census: Vec<(u16, &'static str, Option<u32>, u32, u32, u32)> = Vec::new();
    for (law_name, law, words) in [
        (
            "行22",
            aim_at_the_lowest_bomb_and_fire_only_when_aimed as BotLaw,
            (0x0001u16..=0x000Cu16).collect::<Vec<_>>(),
        ),
        (
            "行21",
            aim_at_the_lowest_bomb as BotLaw,
            (0x0001u16..=0x0004u16).collect::<Vec<_>>(),
        ),
    ] {
        for word in words {
            let outcome = std::panic::catch_unwind(|| p263_ride_joint(word, law, CAP, None));
            match outcome {
                Ok(r) => {
                    let j = &r.joint;
                    assert_eq!(
                        j.views,
                        j.cells * 8,
                        "词 {word:#06x} {law_name} 的视图口径不是八槽"
                    );
                    // ★候选检测器：槽 0（真弹壳记录，【P261a】）且墨亮（入口闸放行）。
                    let hits: Vec<Green> = j
                        .geometry_green
                        .iter()
                        .copied()
                        .filter(|(_, _, slot, ink)| *slot == 0 && *ink)
                        .collect();
                    println!(
                        "P278a 词 {word:#06x} {law_name}：死亡 {} | 落笔格 {} | 活槽 {} | \
                         行绿 {} | 列绿 {} | 掩码绿 {} | 行列同帧 {} | 三闸全绿 {} | \
                         送墨 {} | 活到落笔 {}",
                        r.death,
                        j.cells,
                        j.status_live,
                        j.row_green,
                        j.col_green,
                        j.mask_green,
                        j.row_col_green,
                        j.row_col_mask_green,
                        r.ink_events,
                        r.ink_alive
                    );
                    if !j.geometry_green.is_empty() {
                        println!(
                            "P278a 词 {word:#06x} {law_name}：三闸全绿 (帧,地址,槽,墨) = {:?}",
                            j.geometry_green
                        );
                    }
                    if !j.at_row_col.is_empty() {
                        println!(
                            "P278a 词 {word:#06x} {law_name}：行列同帧现场 (帧,地址,槽,掩码,墨) = {:?}",
                            j.at_row_col
                        );
                    }
                    println!(
                        "P278a 词 {word:#06x} {law_name}：行绿最近列差 {:?} @ {:?} | 列绿最近行差 {:?} @ {:?}",
                        j.closest_col_at_row,
                        j.closest_col_at_row_at,
                        j.closest_row_at_col,
                        j.closest_row_at_col_at
                    );
                    if !hits.is_empty() {
                        println!(
                            "★★P278a 词 {word:#06x} {law_name}：候选！槽 0 三闸全绿且墨亮 = {hits:?}"
                        );
                        candidates.push((word, law_name, hits));
                    }
                    census.push((
                        word,
                        law_name,
                        Some(r.death),
                        j.cells,
                        j.row_col_green,
                        j.row_col_mask_green,
                    ));
                }
                Err(_) => {
                    println!(
                        "P278a 词 {word:#06x} {law_name}：没在 {CAP} 帧内给出可读的死亡 \
                         （cap／开机／离开 MAIN 去了别处都可能）——这是读数，记进台账"
                    );
                    census.push((word, law_name, None, 0, 0, 0));
                }
            }
        }
    }
    println!("P278a 普查汇总（词,律,死亡,落笔格,行列同帧,三闸全绿）= {census:?}");
    if candidates.is_empty() {
        println!(
            "★P278a 判定：十六个新词全部空集——槽 0 三闸全绿＋墨亮一次都没出现；\
             门槛①的问法从「没见过」升级为「这张普查空间的空集＋具名缺口」"
        );
    } else {
        println!(
            "★P278a 判定：候选命 {} 条，下一批建证人（机器侧 pc 迹：$6B06＋$6B09 JSR $6B1D）：{candidates:?}",
            candidates.len()
        );
    }
}

/// 【P280a】【P264a】排队②原话：「**同一格在哪一帧是亮的**」——词 `$0005` × 行 22
/// （律 `aim_at_the_lowest_bomb_and_fire_only_when_aimed`，长命 death **10,483** 帧）的
/// 合并格 addr 12388（`$3064`，f4,838）：【P278a】普查里槽 0 三闸同帧全绿、但合并那一刻
/// 格是**暗**的唯一一条（`geometry_green = [(4838, 12388, 0, false)]`）——几何能交汇，
/// 墨缺席。本探针给这一格挂 watch 骑同一条命，逐帧记 tick 前／tick 后字节＋写流，
/// 答三问：
///
/// 1. 这一格的墨这一辈子里**哪些帧亮着**（tick 前／tick 后两套口径都算）；
/// 2. 每笔墨是**谁送的、谁擦的**（写者槽点名），`ShellPixel` 可曾到过这一格；
/// 3. f4,838（三闸同帧全绿那帧）这一格的字节是什么、距最近的亮帧多远。
///
/// ★守卫三枚（防空转）：death == 10,483；`geometry_green` 恰是 P278a 那一条；写流非空。
/// 结构一致性（仪表自证）：帧数 = death + 1；tick 前字节帧间连续；每笔写的 before ==
/// 上一笔的 after（首笔 == 该帧 tick 前字节）；tick 后字节 == 该帧及之前最后一笔的
/// after（无笔 == tick 前字节）。其余读数走 println 进台账（P278a 模式），**不反调断言**。
#[test]
#[ignore = "P280a 探针：f4,838 合并格逐帧扫描（一条命，约 15~30 s）"]
fn p280a_the_ink_gap_cell_asks_which_frames_it_is_lit() {
    /// f4,838 的合并格：`$3064`（词 `$0005` × 行 22 长命的 geometry_green 唯一条目）。
    const WATCH: u16 = 12388;
    /// 这条命的死亡帧（P278a 普查原读数）。
    const DEATH: u32 = 10_483;
    /// 三闸同帧全绿那一帧（geometry_green 的帧号）。
    const GREEN_FRAME: u32 = 4838;
    let r = p263_ride_joint(
        0x0005,
        aim_at_the_lowest_bomb_and_fire_only_when_aimed,
        20_000,
        Some(WATCH),
    );
    // —— 守卫三枚（防空转）：这条命必须是 P278a 原读数的那条，watch 钩子不许空转 ——
    assert_eq!(r.death, DEATH, "命变了：本探针钉死在 P278a 的原读数上");
    assert_eq!(
        r.joint.geometry_green,
        vec![(GREEN_FRAME, WATCH, 0, false)],
        "geometry_green 不再是 P278a 那一条"
    );
    assert!(
        !r.watch_writes.is_empty(),
        "这一格的写流是空的——watch 钩子在空转"
    );
    // —— 结构一致性（仪表自证）——
    assert_eq!(
        r.watch_frames.len(),
        DEATH as usize + 1,
        "watch_frames 应每帧一条，含死亡帧"
    );
    for i in 1..r.watch_frames.len() {
        assert_eq!(
            r.watch_frames[i].0,
            r.watch_frames[i - 1].1,
            "f{i}：tick 前字节与上一帧 tick 后不连续——写流漏了一笔"
        );
    }
    // 写流按帧序推进，帧也按序迭代：`current` 恒指向第一笔未消费的写
    // （wframe ≥ frame）。★第一版在这里栽过跟头：跳过环写成「wframe ≠ frame
    // 就推进」，于是 f0 一趟把整本写流丢光，此后每帧都拿 pre 当期望——
    // f144 那格字节真变了一笔（有记录的写），却报成「写流对不上」。
    let mut writes = r.watch_writes.iter();
    let mut current = writes.next();
    for (index, &(pre, post)) in r.watch_frames.iter().enumerate() {
        let frame = index as u32;
        let mut byte = pre;
        while let Some(&(wframe, before, after, _)) = current {
            assert!(wframe >= frame, "写流帧号倒退：f{frame} 遇到 f{wframe}");
            if wframe > frame {
                break;
            }
            assert_eq!(
                before, byte,
                "f{frame}：这笔写的 before 与上一笔／tick 前字节不连续"
            );
            byte = after;
            current = writes.next();
        }
        assert_eq!(post, byte, "f{frame}：tick 后字节与写流对不上");
    }
    assert!(current.is_none(), "有写落在帧程之外");
    // —— 读数（进台账）——
    /// 帧号序列 → 连续段（起, 止）。
    fn runs(frames: &[u32]) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = Vec::new();
        for &f in frames {
            match out.last_mut() {
                Some((_, last)) if *last + 1 == f => *last = f,
                _ => out.push((f, f)),
            }
        }
        out
    }
    let show = |label: &str, frames: &[u32]| {
        let segs = runs(frames);
        println!(
            "P280a {label}亮帧：共 {} 帧｜首 {:?}｜末 {:?}｜段（至多列 64 段，共 {} 段）{:?}",
            frames.len(),
            frames.first(),
            frames.last(),
            segs.len(),
            &segs[..segs.len().min(64)]
        );
    };
    let pre_lit: Vec<u32> = r
        .watch_frames
        .iter()
        .enumerate()
        .filter(|(_, (pre, _))| *pre != 0)
        .map(|(i, _)| i as u32)
        .collect();
    let post_lit: Vec<u32> = r
        .watch_frames
        .iter()
        .enumerate()
        .filter(|(_, (_, post))| *post != 0)
        .map(|(i, _)| i as u32)
        .collect();
    show("tick 前（入口闸口径）", &pre_lit);
    show("tick 后（本帧擦／画遍之后）", &post_lit);
    println!(
        "P280a f{GREEN_FRAME}（三闸同帧全绿）本帧：watch (tick 前, tick 后)={:?}｜geometry_green 口径墨亮=false｜本帧写流={:?}",
        r.watch_frames[GREEN_FRAME as usize],
        r.watch_writes
            .iter()
            .filter(|w| w.0 == GREEN_FRAME)
            .collect::<Vec<_>>()
    );
    for (label, frames) in [("tick 前", &pre_lit), ("tick 后", &post_lit)] {
        println!(
            "P280a f{GREEN_FRAME} 距最近亮帧（{label}口径）＝{:?}",
            frames.iter().map(|f| f.abs_diff(GREEN_FRAME)).min()
        );
    }
    let mut count: BTreeMap<usize, u32> = BTreeMap::new();
    for w in &r.watch_writes {
        *count.entry(w.3).or_insert(0) += 1;
    }
    for (slot, n) in count {
        let frames: Vec<u32> = r
            .watch_writes
            .iter()
            .filter(|w| w.3 == slot)
            .map(|w| w.0)
            .collect();
        println!(
            "P280a 写流槽 {slot}（{:?}）：共 {n} 笔，帧段 {:?}",
            PageWriter::ALL[slot],
            runs(&frames)
        );
    }
    let shell_frames: Vec<u32> = r
        .watch_writes
        .iter()
        .filter(|w| w.3 == p252_slot(PageWriter::ShellPixel))
        .map(|w| w.0)
        .collect();
    let shell_note = if shell_frames.is_empty() {
        "ShellPixel（弹壳墨）整条命一笔都没写过这一格".to_string()
    } else {
        format!(
            "ShellPixel 写过这一格 {} 笔，帧段 {:?}",
            shell_frames.len(),
            runs(&shell_frames)
        )
    };
    let bomb_writes: Vec<(u32, String, PageWriter)> = r
        .watch_writes
        .iter()
        .filter(|w| {
            w.3 == p252_slot(PageWriter::BombErase) || w.3 == p252_slot(PageWriter::BombDraw)
        })
        .map(|w| {
            (
                w.0,
                format!("{:02X}->{:02X}", w.1, w.2),
                PageWriter::ALL[w.3],
            )
        })
        .collect();
    println!("P280a 炸弹自己对这一格的写（帧, before→after, 写者）＝{bomb_writes:?}");
    let lit_note = if pre_lit.contains(&GREEN_FRAME) {
        format!(
            "f{GREEN_FRAME} 合并那一刻（tick 前口径）其实是亮的（{:02X}）——geometry_green 的暗与 watch 打架，先查这个",
            r.watch_frames[GREEN_FRAME as usize].0
        )
    } else {
        format!(
            "f{GREEN_FRAME} 合并那一刻（tick 前口径）这一格是暗的（{:02X}）；整条命 tick 前亮帧共 {} 帧——入口闸从未在三闸全绿的时刻看见这一格有墨",
            r.watch_frames[GREEN_FRAME as usize].0,
            pre_lit.len()
        )
    };
    println!("★P280a 判定：{shell_note}；{lit_note}");
}

/// 【P281a】守卫骑乘：纯域（不挂机器对账——【P259a】已证行 21/22 纯域与机器给同一条命），
/// 与 [`bot_ride_variant`] 同一开口（seed 0），记下死亡帧与律答 `0x20` 的那些帧。开火间隔
/// 的下界由冷却逻辑决定（打出后重上 `volley_reset`，每帧减一，减到零才许再打），是确定性的
/// ——这条守卫红了就是参数表写错，不是世界出人意料。
fn p281a_fire_cadence(variant: u8, frames: u32) -> (u32, Vec<u32>) {
    let mut game = crate::domain_opening_tests::domain_opening(Bcd16::new(0x34, 0x12));
    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    let mut fires: Vec<u32> = Vec::new();
    for frame in 0..frames {
        let view = BotView::from_snapshot(game.snapshot());
        let key = crate::domain_survival_bot_tests::variant_key(
            variant,
            &view,
            &mut history,
            frame,
            latch.frame,
        );
        if let Some(key) = key {
            if key == 0x20 {
                fires.push(frame);
            }
            latch.issue(key);
            game.press_key(key);
        }
        latch.advance();
        game.tick(0, [false, false]);
        if game.snapshot().awaits_key {
            return (frame, fires);
        }
    }
    (frames, fires)
}

/// 【P281a】发射计划搜索的五行新律（行 23..=27），形状同 [`aim_at_the_lowest_bomb`]：
/// 直接调 `variant_key`，不复述指向逻辑。行 23..=25＝行 22 ＋发射节奏（重上弦 3/4/5 帧），
/// 行 26/27＝行 22 ＋开火闸容差（1／一整把键距）。
fn p281a_law_row_23(view: &BotView, history: &mut BotHistory, frame: u32) -> Option<u8> {
    crate::domain_survival_bot_tests::variant_key(23, view, history, frame, frame)
}
fn p281a_law_row_24(view: &BotView, history: &mut BotHistory, frame: u32) -> Option<u8> {
    crate::domain_survival_bot_tests::variant_key(24, view, history, frame, frame)
}
fn p281a_law_row_25(view: &BotView, history: &mut BotHistory, frame: u32) -> Option<u8> {
    crate::domain_survival_bot_tests::variant_key(25, view, history, frame, frame)
}
fn p281a_law_row_26(view: &BotView, history: &mut BotHistory, frame: u32) -> Option<u8> {
    crate::domain_survival_bot_tests::variant_key(26, view, history, frame, frame)
}
fn p281a_law_row_27(view: &BotView, history: &mut BotHistory, frame: u32) -> Option<u8> {
    crate::domain_survival_bot_tests::variant_key(27, view, history, frame, frame)
}

/// 【P281a】★【P279a】排队①「再建域侧发射计划搜索（发射帧／瞄准参数化，候选检测器当 oracle）」
/// 步兑现——【P280a】把墨缺口收窄成一句话（「入口闸从未在三闸全绿的时刻看见这一格有墨」），
/// 本批把那句话变成搜索：闭环开火闸一族新增五个发射计划参数（行 23..=25＝发射节奏 × 开火闸，
/// 【P257a】的节奏族第一次与火闸组合；行 26/27＝火闸容差收紧到 1／放宽到一整把键距），外加
/// 行 22 × 八个新词（【P278a】普查空间 `$0001..$000C` 的续篇），共十六条命骑同一台漏斗、
/// 同一把候选检测器（`geometry_green` 里槽 0 且墨亮＝三闸同帧全绿且合并时刻合并格已亮＝
/// 门槛①自然证人的域侧前提）。
///
/// ★为什么只能搜索不能反解：【P278a】的读码证据——`fire_shell_step` 的三笔 `MuzzleMix` 混洗
/// （开火本身就烧 RNG）与壳击杀破片爆发也烧 RNG ⇒ 换发射计划＝换 RNG 日程＝换世界；检测器
/// 是唯一的 oracle。
///
/// ★守卫三层（【P278a】/【P280a】模式）：
/// 1. 节奏守卫——纯域短骑上，行 23..=25 的连续开火最小间隔必须 ≥ 3/4/5（冷却逻辑的确定性
///    下界）；行 22 的守卫顺带重钉死亡帧 10,210（【P258a】/【P259a】的钉住读数），证明
///    `fire_gated_aim_key` 的共用身体没有从钉住的行 22 语义漂移。容差行（26/27）只打印不断言
///    ——一道从不打开的闸（严容差下炮口坐不住）是读数，不是探针故障。
/// 2. 漏斗不变量——每条命 `views == cells * 8`（同【P278a】）。
/// 3. 超上限的读数经 `catch_unwind` 记下、不吞（【P263a】原话）。
///
/// ★两种读数都是答案：命里出现候选，下一批建证人（机器侧 pc 迹：`$6B06` 退役＋`$6B09 JSR $6B1D` 落地）；
/// 全空则这张搜索空间的空集与两个具名缺口（墨 f4,838／一行 f10,698）一起进台账。
#[test]
#[ignore = "P281a 探针：十六条发射计划搜索命（每条约 12~25 s），成本高于一条 CI 证人"]
fn p281a_the_launch_plan_search_over_rates_gates_and_new_words() {
    const CAP: u32 = 20_000;
    /// `geometry_green` 的一条：`(帧, 地址, 槽, 墨亮不亮)`。
    type Green = (u32, u16, usize, bool);
    /// 普查汇总表的一行：`(律, 词, 死亡帧或 None, 落笔格, 行列同帧, 三闸全绿)`。
    /// ★别名不只是为了好看——`type_complexity` 这把尺在【P278a】的 census 行已经有一条既有读数，
    /// 本批必须零新增，别名让这一格不进那把尺的视野。
    type Row = (&'static str, u16, Option<u32>, u32, u32, u32);

    // ── 守卫第一层：节奏参数是活的＋共用身体没有漂移 ──
    for (variant, name, min_gap) in [
        (22u8, "行22", 2u32),
        (23, "行23", 3),
        (24, "行24", 4),
        (25, "行25", 5),
    ] {
        let (death, fires) = p281a_fire_cadence(variant, 12_000);
        let measured = fires.windows(2).map(|pair| pair[1] - pair[0]).min();
        println!(
            "P281a 守卫 {name}：12,000 帧纯域骑乘 死亡 {death} | 开火 {} 次 | 最小开火间隔 {measured:?}",
            fires.len()
        );
        assert!(
            fires.len() >= 2,
            "★{name} 在 12,000 帧里开火不足两次——节奏律没有开火，守卫测无可测"
        );
        assert!(
            measured.is_none_or(|gap| gap >= min_gap),
            "★{name} 的最小开火间隔 {measured:?} 低于本行的冷却 {min_gap}——参数表写错了"
        );
        if variant == 22 {
            assert_eq!(
                death, 10_210,
                "★行 22 的死亡帧必须仍是【P258a】/【P259a】钉住的 10,210——fire_gated_aim_key 的共用身体漂移了"
            );
        }
    }
    for (variant, name) in [(26u8, "行26"), (27, "行27")] {
        let (death, fires) = p281a_fire_cadence(variant, 12_000);
        println!(
            "P281a 守卫 {name}（容差行，只打印）：12,000 帧纯域骑乘 死亡 {death} | 开火 {} 次 | 最小开火间隔 {:?}",
            fires.len(),
            fires.windows(2).map(|pair| pair[1] - pair[0]).min()
        );
    }

    // ── 普查：十六条命，同一台漏斗，同一把候选检测器 ──
    let mut candidates: Vec<(&'static str, u16, Vec<Green>)> = Vec::new();
    let mut census: Vec<Row> = Vec::new();
    let plans: &[(&'static str, BotLaw, u16)] = &[
        // 甲臂：基准词（seed 0，与【P258a】那张表同一开口）上的五个新发射计划。
        ("行23", p281a_law_row_23, 0x0000),
        ("行24", p281a_law_row_24, 0x0000),
        ("行25", p281a_law_row_25, 0x0000),
        ("行26", p281a_law_row_26, 0x0000),
        ("行27", p281a_law_row_27, 0x0000),
        // 乙臂：同一条 f4,838 世界（词 $0005），换发射计划——【P280a】的 watch 挂在行 22 上，
        // 这里行 23/26 是同一世界换节奏／换容差，行 21 是同一世界去掉火闸的对照。
        ("行23", p281a_law_row_23, 0x0005),
        ("行26", p281a_law_row_26, 0x0005),
        ("行21", aim_at_the_lowest_bomb, 0x0005),
        // 丙臂：行 22 × 八个新词（【P278a】普查空间的续篇）。
        (
            "行22",
            aim_at_the_lowest_bomb_and_fire_only_when_aimed,
            0x000D,
        ),
        (
            "行22",
            aim_at_the_lowest_bomb_and_fire_only_when_aimed,
            0x000E,
        ),
        (
            "行22",
            aim_at_the_lowest_bomb_and_fire_only_when_aimed,
            0x000F,
        ),
        (
            "行22",
            aim_at_the_lowest_bomb_and_fire_only_when_aimed,
            0x0010,
        ),
        (
            "行22",
            aim_at_the_lowest_bomb_and_fire_only_when_aimed,
            0x0011,
        ),
        (
            "行22",
            aim_at_the_lowest_bomb_and_fire_only_when_aimed,
            0x0012,
        ),
        (
            "行22",
            aim_at_the_lowest_bomb_and_fire_only_when_aimed,
            0x0013,
        ),
        (
            "行22",
            aim_at_the_lowest_bomb_and_fire_only_when_aimed,
            0x0014,
        ),
    ];
    for &(law_name, law, word) in plans {
        let outcome = std::panic::catch_unwind(|| p263_ride_joint(word, law, CAP, None));
        match outcome {
            Ok(r) => {
                let j = &r.joint;
                assert_eq!(
                    j.views,
                    j.cells * 8,
                    "词 {word:#06x} {law_name} 的视图口径不是八槽"
                );
                // ★候选检测器：槽 0（真弹壳记录，【P261a】）且墨亮（入口闸放行）。
                let hits: Vec<Green> = j
                    .geometry_green
                    .iter()
                    .copied()
                    .filter(|(_, _, slot, ink)| *slot == 0 && *ink)
                    .collect();
                println!(
                    "P281a 词 {word:#06x} {law_name}：死亡 {} | 落笔格 {} | 活槽 {} | \
                     行绿 {} | 列绿 {} | 掩码绿 {} | 行列同帧 {} | 三闸全绿 {} | \
                     送墨 {} | 活到落笔 {}",
                    r.death,
                    j.cells,
                    j.status_live,
                    j.row_green,
                    j.col_green,
                    j.mask_green,
                    j.row_col_green,
                    j.row_col_mask_green,
                    r.ink_events,
                    r.ink_alive
                );
                if !j.geometry_green.is_empty() {
                    println!(
                        "P281a 词 {word:#06x} {law_name}：三闸全绿 (帧,地址,槽,墨) = {:?}",
                        j.geometry_green
                    );
                }
                if !j.at_row_col.is_empty() {
                    println!(
                        "P281a 词 {word:#06x} {law_name}：行列同帧现场 (帧,地址,槽,掩码,墨) = {:?}",
                        j.at_row_col
                    );
                }
                println!(
                    "P281a 词 {word:#06x} {law_name}：行绿最近列差 {:?} @ {:?} | 列绿最近行差 {:?} @ {:?}",
                    j.closest_col_at_row,
                    j.closest_col_at_row_at,
                    j.closest_row_at_col,
                    j.closest_row_at_col_at
                );
                if !hits.is_empty() {
                    println!(
                        "★★P281a 词 {word:#06x} {law_name}：候选！槽 0 三闸全绿且墨亮 = {hits:?}"
                    );
                    candidates.push((law_name, word, hits));
                }
                census.push((
                    law_name,
                    word,
                    Some(r.death),
                    j.cells,
                    j.row_col_green,
                    j.row_col_mask_green,
                ));
            }
            Err(_) => {
                println!(
                    "P281a 词 {word:#06x} {law_name}：没在 {CAP} 帧内给出可读的死亡 \
                     （cap／开机／离开 MAIN 去了别处都可能）——这是读数，记进台账"
                );
                census.push((law_name, word, None, 0, 0, 0));
            }
        }
    }
    println!("P281a 普查汇总（律,词,死亡,落笔格,行列同帧,三闸全绿）= {census:?}");
    if candidates.is_empty() {
        println!(
            "★P281a 判定：十六条命全部空集——槽 0 三闸全绿＋墨亮一次都没出现；与【P278a】的十六命空集、\
             【P280a】的墨缺口读数并案，门槛①的这张搜索空间进台账"
        );
    } else {
        println!(
            "★P281a 判定：候选命 {} 条，下一批建证人（机器侧 pc 迹：$6B06＋$6B09 JSR $6B1D）：{candidates:?}",
            candidates.len()
        );
    }
}

/// 【P282a】【P281a】排队①(a) 兑现：「先问」尺挂**第二个墨缺口**——词 `$0012` × 行 22
/// （律 `aim_at_the_lowest_bomb_and_fire_only_when_aimed`，death **5,632** 帧）的合并格
/// addr 12092（`$2F3C`，f5,275）：【P281a】普查里槽 0 三闸同帧全绿＋掩码亮、但合并那一刻
/// 格是**暗**的那一条（`geometry_green = [(5275, 12092, 0, false)]`，行列同帧现场
/// `(5275, 12092, 0, true, false)`）。第一个墨缺口（`$3064`，【P280a】）已经答过三问；
/// 本问同一格同一组问题，外加一问：**两个缺口的写流签名是不是同一个**——
///
/// 1. 这一格的墨这一辈子里**哪些帧亮着**（tick 前／tick 后两套口径都算）；
/// 2. 每笔墨是**谁送的、谁擦的**（写者槽点名），`ShellPixel` 可曾到过这一格、
///    离 f5,275 最近的一笔是哪笔；
/// 3. f5,275（三闸同帧全绿那帧）这一格的字节是什么、距最近的亮帧多远。
///
/// ★守卫三枚（防空转，【P280a】原样）：death == 5,632；`geometry_green` 恰是 P281a 那一条；
/// 写流非空。结构一致性（仪表自证）：帧数 = death + 1；tick 前字节帧间连续；每笔写的
/// before == 上一笔的 after（首笔 == 该帧 tick 前字节）；tick 后字节 == 该帧及之前最后一笔
/// 的 after（无笔 == tick 前字节）。写流跳过环用【P280a】修后的写法（`wframe > frame` 才
/// 推进、`== frame` 才消费）。其余读数走 println 进台账（P278a 模式），**不反调断言**。
#[test]
#[ignore = "P282a 探针：f5,275 合并格逐帧扫描（一条命，约 12~20 s）"]
fn p282a_the_second_ink_gap_cell_asks_which_frames_it_is_lit() {
    /// f5,275 的合并格：`$2F3C`（词 `$0012` × 行 22 的 geometry_green 唯一条目）。
    const WATCH: u16 = 12092;
    /// 这条命的死亡帧（P281a 普查原读数）。
    const DEATH: u32 = 5_632;
    /// 三闸同帧全绿那一帧（geometry_green 的帧号）。
    const GREEN_FRAME: u32 = 5275;
    let r = p263_ride_joint(
        0x0012,
        aim_at_the_lowest_bomb_and_fire_only_when_aimed,
        20_000,
        Some(WATCH),
    );
    // —— 守卫三枚（防空转）：这条命必须是 P281a 原读数的那条，watch 钩子不许空转 ——
    assert_eq!(r.death, DEATH, "命变了：本探针钉死在 P281a 的原读数上");
    assert_eq!(
        r.joint.geometry_green,
        vec![(GREEN_FRAME, WATCH, 0, false)],
        "geometry_green 不再是 P281a 那一条"
    );
    assert!(
        !r.watch_writes.is_empty(),
        "这一格的写流是空的——watch 钩子在空转"
    );
    // —— 结构一致性（仪表自证，【P280a】修后写法）——
    assert_eq!(
        r.watch_frames.len(),
        DEATH as usize + 1,
        "watch_frames 应每帧一条，含死亡帧"
    );
    for i in 1..r.watch_frames.len() {
        assert_eq!(
            r.watch_frames[i].0,
            r.watch_frames[i - 1].1,
            "f{i}：tick 前字节与上一帧 tick 后不连续——写流漏了一笔"
        );
    }
    let mut writes = r.watch_writes.iter();
    let mut current = writes.next();
    for (index, &(pre, post)) in r.watch_frames.iter().enumerate() {
        let frame = index as u32;
        let mut byte = pre;
        while let Some(&(wframe, before, after, _)) = current {
            assert!(wframe >= frame, "写流帧号倒退：f{frame} 遇到 f{wframe}");
            if wframe > frame {
                break;
            }
            assert_eq!(
                before, byte,
                "f{frame}：这笔写的 before 与上一笔／tick 前字节不连续"
            );
            byte = after;
            current = writes.next();
        }
        assert_eq!(post, byte, "f{frame}：tick 后字节与写流对不上");
    }
    assert!(current.is_none(), "有写落在帧程之外");
    // —— 读数（进台账）——
    /// 帧号序列 → 连续段（起, 止）。
    fn runs(frames: &[u32]) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = Vec::new();
        for &f in frames {
            match out.last_mut() {
                Some((_, last)) if *last + 1 == f => *last = f,
                _ => out.push((f, f)),
            }
        }
        out
    }
    let show = |label: &str, frames: &[u32]| {
        let segs = runs(frames);
        println!(
            "P282a {label}亮帧：共 {} 帧｜首 {:?}｜末 {:?}｜段（至多列 64 段，共 {} 段）{:?}",
            frames.len(),
            frames.first(),
            frames.last(),
            segs.len(),
            &segs[..segs.len().min(64)]
        );
    };
    let pre_lit: Vec<u32> = r
        .watch_frames
        .iter()
        .enumerate()
        .filter(|(_, (pre, _))| *pre != 0)
        .map(|(i, _)| i as u32)
        .collect();
    let post_lit: Vec<u32> = r
        .watch_frames
        .iter()
        .enumerate()
        .filter(|(_, (_, post))| *post != 0)
        .map(|(i, _)| i as u32)
        .collect();
    show("tick 前（入口闸口径）", &pre_lit);
    show("tick 后（本帧擦／画遍之后）", &post_lit);
    println!(
        "P282a f{GREEN_FRAME}（三闸同帧全绿）本帧：watch (tick 前, tick 后)={:?}｜geometry_green 口径墨亮=false｜本帧写流={:?}",
        r.watch_frames[GREEN_FRAME as usize],
        r.watch_writes
            .iter()
            .filter(|w| w.0 == GREEN_FRAME)
            .collect::<Vec<_>>()
    );
    for (label, frames) in [("tick 前", &pre_lit), ("tick 后", &post_lit)] {
        println!(
            "P282a f{GREEN_FRAME} 距最近亮帧（{label}口径）＝{:?}",
            frames.iter().map(|f| f.abs_diff(GREEN_FRAME)).min()
        );
    }
    let mut count: BTreeMap<usize, u32> = BTreeMap::new();
    for w in &r.watch_writes {
        *count.entry(w.3).or_insert(0) += 1;
    }
    for (slot, n) in count {
        let frames: Vec<u32> = r
            .watch_writes
            .iter()
            .filter(|w| w.3 == slot)
            .map(|w| w.0)
            .collect();
        println!(
            "P282a 写流槽 {slot}（{:?}）：共 {n} 笔，帧段 {:?}",
            PageWriter::ALL[slot],
            runs(&frames)
        );
    }
    let shell_writes: Vec<&(u32, u8, u8, usize)> = r
        .watch_writes
        .iter()
        .filter(|w| w.3 == p252_slot(PageWriter::ShellPixel))
        .collect();
    let shell_note = if shell_writes.is_empty() {
        "ShellPixel（弹壳墨）整条命一笔都没写过这一格".to_string()
    } else {
        let nearest = shell_writes
            .iter()
            .min_by_key(|w| w.0.abs_diff(GREEN_FRAME))
            .expect("非空");
        format!(
            "ShellPixel 写过这一格 {} 笔，帧段 {:?}；离 f{GREEN_FRAME} 最近的一笔＝(f{}, {:02X}->{:02X})，差 {} 帧",
            shell_writes.len(),
            runs(&shell_writes.iter().map(|w| w.0).collect::<Vec<_>>()),
            nearest.0,
            nearest.1,
            nearest.2,
            nearest.0.abs_diff(GREEN_FRAME)
        )
    };
    let bomb_writes: Vec<(u32, String, PageWriter)> = r
        .watch_writes
        .iter()
        .filter(|w| {
            w.3 == p252_slot(PageWriter::BombErase) || w.3 == p252_slot(PageWriter::BombDraw)
        })
        .map(|w| {
            (
                w.0,
                format!("{:02X}->{:02X}", w.1, w.2),
                PageWriter::ALL[w.3],
            )
        })
        .collect();
    println!("P282a 炸弹自己对这一格的写（帧, before→after, 写者）＝{bomb_writes:?}");
    let lit_note = if pre_lit.contains(&GREEN_FRAME) {
        format!(
            "f{GREEN_FRAME} 合并那一刻（tick 前口径）其实是亮的（{:02X}）——geometry_green 的暗与 watch 打架，先查这个",
            r.watch_frames[GREEN_FRAME as usize].0
        )
    } else {
        format!(
            "f{GREEN_FRAME} 合并那一刻（tick 前口径）这一格是暗的（{:02X}）；整条命 tick 前亮帧共 {} 帧——入口闸从未在三闸全绿的时刻看见这一格有墨",
            r.watch_frames[GREEN_FRAME as usize].0,
            pre_lit.len()
        )
    };
    println!("★P282a 判定：{shell_note}；{lit_note}");
}
/// 【P283a】【P282a】具名问题「记录 ≠ 像素」的读码续篇——读 `ShellPixel` 写点，
/// 并把结构读数升级成自然命上的测量。
///
/// ★读码结论（本批产物，全部 file:line 钉在 `sabotage-domain/src/updates.rs`，详见台账块）：
/// * `PageWriter::ShellPixel` 全域**唯一**写点＝`shell_pixel_pass`（updates.rs:2437，
///   `$5EAC` 的一像素 HIRES 遍），`shell_frame`（updates.rs:2511）里恰好**两处**调用：
///   ① 入口擦除 `$5ECA-$5ED0` @EraseShell（updates.rs:2539）：`feed.paint(shell.x.hi, shell.y.hi)`
///   ——记录的**运动前**位置，**每个活跃槽**都跑，在步进行**之前**；
///   ② 退出落笔 `$5F9B-$5FA0`（updates.rs:2694）：`feed.paint((x >> 8), (y >> 8))`——**最终**像素，
///   **只有活过预算的壳**有；退休的壳（绕回／出顶／命中）`$5FBB` 只写记录（updates.rs:2688），没有退出落笔。
///   中间步位像素**只探测不画**（`feed.lit`，`$5F72`）——弹壳的墨是**两点 XOR 翻转**，不是连续拖尾。
/// * 击杀扫描的窗口是 9 字节记录表上的**跨步距 5 视图**（`BOMB_SCAN_STRIDE=5` updates.rs:639 vs
///   `SHELL_RECORD_STRIDE=9` updates.rs:629）：只有扫描槽 0＝真记录 0（status=+0 active、
///   pixel=+1 x.hi、row=+3 y.hi），槽 1..7 跨界 alias（`ScanAlias`/`scan_slot_aliases`
///   updates.rs:731，`ScanRecord` updates.rs:591）——P261a「槽 0＝真弹壳记录、其余槽是别的记录的
///   镜像」那句话的机制在这里。
/// * `$6A9C inc $77` 在页存**之前**步进行 ⇒ 行闸比的是 `合并行 + 1`（【P210a】已在夹具层面钉死：
///   坐在合并字节上的壳 `y.hi == 合并行`，永远不等于 `合并行 + 1`——行闸坐在碰撞几何的**下一行**）。
///
/// ★于是「记录绿而像素不画」的答案既不是偏置、也不是陈旧、也不是抑制——是**构造**：
/// 记录（扫描的功劳视）回答「这功是谁的」（y.hi 必须＝合并行+1），像素（入口／退出两点 XOR）回答
/// 「墨是谁的」（记录位置映射 `pixel_addr(y.hi, x.hi)`——行闸绿时恰在合并格**正下一行**）。
/// 两套几何差着扫描的步进行，**同一帧上互斥**；入口闸的问题（「这一格有墨吗」）是第三套几何：
/// 合并格的 tick 前字节。
///
/// ★本探针把结构读数升级成测量：重骑 `$0012` × 行 22 那条命（与【P282a】同起点、同律、同上限），
/// 逐帧记 `shells[0]`（tick 前＝入口擦除口径、tick 后＝退出落笔口径），问三件事：
/// ① 记录尺 vs 写流尺：整条命记录位置映射到合并格 `$2F3C` 的帧数（预期 0——与【P282a】的
///    ShellPixel 0 笔互证；写流尺在本探针内**重测**，不是转抄）；
/// ② 空间缺口的子结构：合并格行 `L` 被跨过几帧（落笔位置在行 L、任意列）、列 `C` 被跨过几帧
///    （落笔位置在列 C、任意行）——「行没到过」还是「行到过、列没对上」；
/// ③ f5,275 三闸帧：tick 后记录 `y.hi == L + 1` ∧ 同列 `C`（【P210a】行闸律的**第一次自然命测量**），
///    且窗口槽 0 三字节 == 域记录 0 三字节（「槽 0＝真记录 0」上测量）。
///
/// 守卫（防空转）：pc == KEYLOOP；death == 5,632（【P282a】同一条命）；两本账每帧一条（含死亡帧）；
/// ①两尺全空；③四律（status 闸／槽0＝真记录0／行闸+1／列闸）。读数走 println 进台账（P278a 模式），
/// **不反调断言**。
#[test]
#[ignore = "P283a 探针：记录视 vs 像素两点翻（一条命，约 12~20 s）"]
fn p283a_the_record_is_a_view_the_pixel_is_two_toggles() {
    /// 【P282a】的合并格：`$2F3C`（词 `$0012` × 行 22 的 geometry_green 唯一条目）。
    const WATCH: u16 = 12092;
    /// 这条命的死亡帧（【P282a】原读数）。
    const DEATH: u32 = 5_632;
    /// 三闸同帧全绿那一帧（【P282a】原读数）。
    const GREEN_FRAME: u32 = 5_275;
    /// 帧上限（【P282a】原样）。
    const CAP: u32 = 20_000;
    // —— 合并格的行／列：从行表反推（HIRES 行交错，没有除法捷径）——
    let mut located = None;
    for row in 0..HIRES_ROWS {
        let base = hires_line(row as u8);
        if WATCH >= base && WATCH < base + 40 {
            located = Some((
                row as u8,
                u8::try_from(WATCH - base).expect("行内列字节恒 < 40"),
            ));
            break;
        }
    }
    let (line_row, column) = located.expect("$2F3C 应落在某个 HIRES 行内");
    // —— 重骑同一条命（与【P282a】同起点、同律、同上限）——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0012);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    game.arm_page_change_log();
    let mut pre: Vec<Shell> = Vec::new();
    let mut post: Vec<Shell> = Vec::new();
    let mut green_window: Option<BombScanWindow> = None;
    let mut shell_pixel_writes = 0usize;
    let mut frame: u32 = 0;
    loop {
        pre.push(game.snapshot().shells[0]);
        let out = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        );
        post.push(game.snapshot().shells[0]);
        // 写流尺（本探针内重测）：这一帧 ShellPixel 写这一格几笔。
        shell_pixel_writes += game
            .page()
            .page_changes()
            .iter()
            .filter(|c| c.addr == WATCH && c.writer == PageWriter::ShellPixel)
            .count();
        // 窗口尺：三闸帧上当场读机器的 `$42F5` 窗口（tick 后，与【P262a】harness 同口径）。
        if frame == GREEN_FRAME {
            green_window = Some(scan_window_from_machine(&m));
        }
        match out {
            Some(pc) => {
                assert_eq!(
                    pc, KEYLOOP,
                    "f{frame}: 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                );
                assert_eq!(frame, DEATH, "命变了：本探针钉死在【P282a】的原读数上");
                break;
            }
            None => {
                frame += 1;
                assert!(frame < CAP, "这条命在 {CAP} 帧内没死");
            }
        }
    }
    // —— 结构自证：两本账每帧一条，含死亡帧 ——
    assert_eq!(
        pre.len(),
        DEATH as usize + 1,
        "tick 前账应每帧一条、含死亡帧"
    );
    assert_eq!(post.len(), pre.len(), "tick 后账应每帧一条");
    // —— ① 记录尺：记录位置映射到合并格的帧数（只数活跃：退休记录的 x/y 是陈旧值，入口擦除不跑）——
    let maps_watch = |s: Shell| {
        s.is_active() && s.y.hi == line_row && x_pixel_to_column(u16::from(s.x.hi)) == column
    };
    let entry_hits: Vec<u32> = pre
        .iter()
        .enumerate()
        .filter(|(_, s)| maps_watch(**s))
        .map(|(i, _)| i as u32)
        .collect();
    let exit_hits: Vec<u32> = post
        .iter()
        .enumerate()
        .filter(|(_, s)| maps_watch(**s))
        .map(|(i, _)| i as u32)
        .collect();
    assert!(
        entry_hits.is_empty() && exit_hits.is_empty() && shell_pixel_writes == 0,
        "记录尺与写流尺打架：入口口径 {:?}、出口口径 {:?}、写流 {} 笔——\
         记录尺说在格上而写流说没画过（或反过来），「记录 ≠ 像素」这批读数就地塌方",
        entry_hits,
        exit_hits,
        shell_pixel_writes
    );
    // —— ② 空间缺口的子结构：落笔位置（pre ∪ post）在行 L／列 C 的帧数 ——
    let on_row = |s: Shell| s.is_active() && s.y.hi == line_row;
    let on_col = |s: Shell| s.is_active() && x_pixel_to_column(u16::from(s.x.hi)) == column;
    let row_frames: Vec<u32> = (0..pre.len())
        .filter(|&i| on_row(pre[i]) || on_row(post[i]))
        .map(|i| i as u32)
        .collect();
    let col_frames: Vec<u32> = (0..pre.len())
        .filter(|&i| on_col(pre[i]) || on_col(post[i]))
        .map(|i| i as u32)
        .collect();
    let active_frames: Vec<u32> = (0..pre.len())
        .filter(|&i| pre[i].is_active())
        .map(|i| i as u32)
        .collect();
    let ys: Vec<i32> = pre
        .iter()
        .filter(|s| s.is_active())
        .map(|s| i32::from(s.y.hi))
        .collect();
    let y_min = ys.iter().min().copied();
    let y_max = ys.iter().max().copied();
    /// 帧号序列 → 连续段（起, 止）（【P282a】同款）。
    fn runs(frames: &[u32]) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = Vec::new();
        for &f in frames {
            match out.last_mut() {
                Some((_, last)) if *last + 1 == f => *last = f,
                _ => out.push((f, f)),
            }
        }
        out
    }
    println!(
        "P283a 合并格 $2F3C＝行 {line_row} × 列 {column}（行表反推；HIRES_ROWS = {HIRES_ROWS}）"
    );
    println!(
        "P283a ① 记录尺：入口口径（tick 前位置在格上）{} 帧 {:?}、出口口径（tick 后位置在格上）{} 帧 {:?}；写流尺（本探针内重测）：ShellPixel 写这一格 {} 笔——两尺互证，与【P282a】的 0 笔一致",
        entry_hits.len(),
        entry_hits,
        exit_hits.len(),
        exit_hits,
        shell_pixel_writes
    );
    println!(
        "P283a ② 空间缺口子结构：壳活跃帧 {}（首 {:?}、末 {:?}）；落笔位置在行 {line_row} 共 {} 帧 {:?}；在列 {column} 共 {} 帧 {:?}；行列同帧共现 {} 帧（＝①）——{}",
        active_frames.len(),
        active_frames.first(),
        active_frames.last(),
        row_frames.len(),
        runs(&row_frames),
        col_frames.len(),
        runs(&col_frames),
        entry_hits.len() + exit_hits.len(),
        if row_frames.is_empty() {
            "行从没有到过：整条命没踩过合并格那一行（纯高度缺口）"
        } else if col_frames.is_empty() {
            "行到过、列从没对：整条命的列扫避开了合并格那一列（纯列缺口）"
        } else {
            "行到过、列也到过、但从不同帧：两个缺口在时间上错身"
        }
    );
    println!(
        "P283a ② 壳行距（活跃帧 y.hi）：{:?}..{:?} vs 合并格行 {line_row}",
        y_min, y_max
    );
    // —— ③ f5,275 三闸帧：行闸律＋槽0＝真记录0 ——
    let window = green_window.expect("三闸帧的窗口应已当场读下");
    let green_pre = pre[GREEN_FRAME as usize];
    let green_post = post[GREEN_FRAME as usize];
    let slot0 = window.slots[0];
    // status 闸：扫描跳过 status == 0 的槽，geometry_green 出在这一帧就说明槽 0 活着。
    assert!(
        green_post.is_active(),
        "f{GREEN_FRAME} tick 后记录 0 应活着（扫描的 status 闸）"
    );
    // 槽 0＝真记录 0：机器窗口三字节与域记录三字节逐字同。
    assert_eq!(
        slot0.status, green_post.active,
        "窗口槽 0 status 应 == 记录 0 active"
    );
    assert_eq!(
        slot0.pixel, green_post.x.hi,
        "窗口槽 0 pixel 应 == 记录 0 x.hi"
    );
    assert_eq!(slot0.row, green_post.y.hi, "窗口槽 0 row 应 == 记录 0 y.hi");
    // 行闸律（【P210a】）：三闸帧上记录恰在合并格正下一行。
    assert_eq!(
        i32::from(green_post.y.hi),
        i32::from(line_row) + 1,
        "行闸律：三闸帧上记录应恰在合并格正下一行"
    );
    // 列闸：同列。
    assert_eq!(
        x_pixel_to_column(u16::from(green_post.x.hi)),
        column,
        "列闸律：三闸帧上记录应与合并格同列"
    );
    println!(
        "P283a ③ f{GREEN_FRAME} 三闸帧：tick 前记录 0（active={}、x.hi=${:02X}、y.hi={}）→ tick 后（active={}、x.hi=${:02X}、y.hi={}）；窗口槽 0（status=${:02X}、pixel=${:02X}、row={}、twin=${:02X}）== 域记录 0 三字节；行闸 y.hi == L+1 = {}、列闸 column == {}——【P210a】「行闸坐在碰撞几何的下一行」第一次自然命测量",
        green_pre.active,
        green_pre.x.hi,
        green_pre.y.hi,
        green_post.active,
        green_post.x.hi,
        green_post.y.hi,
        slot0.status,
        slot0.pixel,
        slot0.row,
        slot0.twin,
        i32::from(line_row) + 1,
        column
    );
    println!(
        "★P283a 判定：记录是扫描的功劳视（跨步距 5 的窗口、槽 0＝真记录 0、行闸＝合并行+1），像素是入口／退出两点 XOR（中间步只探不画）；两套几何差着扫描的步进行、同一帧互斥——$2F3C 整条命记录从没坐在这一格上（行 {} 帧／列 {} 帧／同帧共现 0），两尺互证",
        row_frames.len(),
        col_frames.len()
    );
}

#[test]
#[ignore = "P283c 探针：交点之问——近失口径＋槽 0 发射盘点（一条命，约 12~20 s）"]
fn p283c_the_intersection_question_asks_near_miss_and_angle_repertoire() {
    /// 【P282a】的合并格：`$2F3C`（词 `$0012` × 行 22 的 geometry_green 唯一条目）。
    const WATCH: u16 = 12092;
    /// 这条命的死亡帧（【P282a】原读数，【P283a】复测）。
    const DEATH: u32 = 5_632;
    /// 三闸同帧全绿那一帧（【P282a】原读数）。
    const GREEN_FRAME: u32 = 5_275;
    /// 帧上限（【P282a】原样）。
    const CAP: u32 = 20_000;
    /// 近失窗的行半宽：【P159a】`test_bomb_shot` 的行窗宽到 4 行。
    const ROW_NEAR: i32 = 4;
    /// 近失窗的列半宽：【P159a】列容差 2 字节。
    const COL_NEAR: i32 = 2;
    // —— 合并格的行／列：从行表反推（与【P283a】同款）——
    let mut located = None;
    for row in 0..HIRES_ROWS {
        let base = hires_line(row as u8);
        if WATCH >= base && WATCH < base + 40 {
            located = Some((
                row as u8,
                u8::try_from(WATCH - base).expect("行内列字节恒 < 40"),
            ));
            break;
        }
    }
    let (line_row, column) = located.expect("$2F3C 应落在某个 HIRES 行内");
    // —— 重骑同一条命（与【P283a】同起点、同律、同上限）——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0012);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    game.arm_page_change_log();
    let mut pre: Vec<Shell> = Vec::new();
    let mut post: Vec<Shell> = Vec::new();
    let mut green_window: Option<BombScanWindow> = None;
    let mut shell_pixel_writes = 0usize;
    let mut frame: u32 = 0;
    loop {
        pre.push(game.snapshot().shells[0]);
        let out = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        );
        post.push(game.snapshot().shells[0]);
        // 写流尺（本探针内重测，与【P283a】互证）：这一帧 ShellPixel 写这一格几笔。
        shell_pixel_writes += game
            .page()
            .page_changes()
            .iter()
            .filter(|c| c.addr == WATCH && c.writer == PageWriter::ShellPixel)
            .count();
        // 窗口尺：三闸帧上当场读机器的 `$42F5` 窗口（tick 后，与【P283a】同口径）。
        if frame == GREEN_FRAME {
            green_window = Some(scan_window_from_machine(&m));
        }
        match out {
            Some(pc) => {
                assert_eq!(
                    pc, KEYLOOP,
                    "f{frame}: 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                );
                assert_eq!(
                    frame, DEATH,
                    "命变了：本探针钉死在【P282a】/【P283a】的原读数上"
                );
                break;
            }
            None => {
                frame += 1;
                assert!(frame < CAP, "这条命在 {CAP} 帧内没死");
            }
        }
    }
    // —— 结构自证：两本账每帧一条，含死亡帧（与【P283a】同款）——
    assert_eq!(
        pre.len(),
        DEATH as usize + 1,
        "tick 前账应每帧一条、含死亡帧"
    );
    assert_eq!(post.len(), pre.len(), "tick 后账应每帧一条");
    // —— 距离尺：记录位置到合并格的行／列距离 ——
    let row_dist = |s: Shell| (i32::from(s.y.hi) - i32::from(line_row)).abs();
    let col_dist =
        |s: Shell| (x_pixel_to_column(u16::from(s.x.hi)) as i32 - i32::from(column)).abs();
    // —— ① 槽 0 发射盘点：每一次 inactive→active 都是一位槽 0 住户（扫描的功劳视只认记录 0，【P283a】）——
    let mut fires: Vec<(u32, Shell)> = Vec::new();
    let mut retires: Vec<(u32, Shell)> = Vec::new();
    let mut fires_at = vec![false; pre.len()];
    let mut retires_at = vec![false; pre.len()];
    for i in 0..pre.len() {
        if !pre[i].is_active() && post[i].is_active() {
            fires.push((i as u32, post[i]));
            fires_at[i] = true;
        }
        if pre[i].is_active() && !post[i].is_active() {
            retires.push((i as u32, pre[i]));
            retires_at[i] = true;
        }
    }
    assert!(
        fires.len() == retires.len() || fires.len() == retires.len() + 1,
        "槽 0 应占用／退休交替：{} 发、{} 退（最后一位住户可随命死）",
        fires.len(),
        retires.len()
    );
    assert!(
        !fires.is_empty(),
        "槽 0 整条命应至少住过一位住户，否则盘点空转"
    );
    let mut angles: BTreeMap<(u8, u8, u8, u8), Vec<u32>> = BTreeMap::new();
    for (f, s) in &fires {
        angles
            .entry((s.dx.hi, s.dx.lo, s.dy.hi, s.dy.lo))
            .or_default()
            .push(*f);
    }
    // —— ② 近失口径：「轨迹接近过合并格」的帧数（对【P283a】的严口径「记录坐在格上」）——
    // 每帧看 tick 前（入口擦除位）与 tick 后（退出落笔位）两口径，只数活跃；两种读数都是答案。
    let mut row_hist = [0usize; 5];
    let mut col_hist = [0usize; 3];
    let mut near_frames: Vec<u32> = Vec::new();
    let mut strict_views = 0usize;
    let mut best: Option<(i32, i32, i32, u32, &'static str)> = None;
    for i in 0..pre.len() {
        let mut frame_near = false;
        for (view, label) in [(pre[i], "tick前"), (post[i], "tick后")] {
            if !view.is_active() {
                continue;
            }
            let rd = row_dist(view);
            let cd = col_dist(view);
            if rd < 5 {
                row_hist[rd as usize] += 1;
            }
            if cd < 3 {
                col_hist[cd as usize] += 1;
            }
            if rd == 0 && cd == 0 {
                strict_views += 1;
            }
            if rd <= ROW_NEAR && cd <= COL_NEAR {
                frame_near = true;
            }
            let combined = rd.max(cd);
            if best.map(|(bm, _, _, _, _)| combined < bm).unwrap_or(true) {
                best = Some((combined, rd, cd, i as u32, label));
            }
        }
        if frame_near {
            near_frames.push(i as u32);
        }
    }
    // 与【P283a】互证：严共现 0 视＋ShellPixel 这一格整条命 0 笔——变了就是世界不再是同一条命。
    assert_eq!(
        strict_views, 0,
        "严共现应为 0 视（【P283a】读数）：非零就是世界漂移了"
    );
    assert_eq!(
        shell_pixel_writes, 0,
        "ShellPixel 写这一格应仍是 0 笔（【P282a】/【P283a】读数）"
    );
    // —— ②′ 行步尺：同一住户连续帧间 |Δy.hi|（「快壳跳行」的机制读数）——
    // pre[i+1] == post[i]（两次 tick 之间无人动槽 0），故活跃且未换住户的相邻帧即同一发壳的步。
    let mut step_hist: BTreeMap<i32, usize> = BTreeMap::new();
    for i in 0..pre.len() - 1 {
        if pre[i].is_active() && pre[i + 1].is_active() {
            let dy_step = (i32::from(pre[i + 1].y.hi) - i32::from(pre[i].y.hi)).abs();
            *step_hist.entry(dy_step).or_insert(0) += 1;
        }
    }
    // —— ③ 每位槽 0 住户到交点的最近接近（角度→接近的对应）——
    let mut occupants: Vec<Occupant> = Vec::new();
    for (k, &(fire_f, fire_shell)) in fires.iter().enumerate() {
        let end = retires.get(k).map(|&(rf, _)| rf).unwrap_or(DEATH);
        let mut min_row = i32::MAX;
        let mut min_col = i32::MAX;
        let mut best = i32::MAX;
        let mut best_frame = fire_f;
        let mut near = false;
        for i in fire_f as usize..=end as usize {
            for view in [pre[i], post[i]] {
                if !view.is_active() {
                    continue;
                }
                let rd = row_dist(view);
                let cd = col_dist(view);
                min_row = min_row.min(rd);
                min_col = min_col.min(cd);
                if rd.max(cd) < best {
                    best = rd.max(cd);
                    best_frame = i as u32;
                }
                if rd <= ROW_NEAR && cd <= COL_NEAR {
                    near = true;
                }
            }
        }
        occupants.push(Occupant {
            start: fire_f,
            end,
            angle: (
                fire_shell.dx.hi,
                fire_shell.dx.lo,
                fire_shell.dy.hi,
                fire_shell.dy.lo,
            ),
            min_row,
            min_col,
            best,
            best_frame,
            near,
        });
    }
    let mut order: Vec<usize> = (0..occupants.len()).collect();
    order.sort_by_key(|&i| occupants[i].best);
    // —— ④ 三闸帧距离视（【P283a】三闸＋【P210a】行闸律复测）——
    let window = green_window.expect("三闸帧的窗口应已当场读下");
    let green_pre = pre[GREEN_FRAME as usize];
    let green_post = post[GREEN_FRAME as usize];
    let slot0 = window.slots[0];
    assert!(
        green_post.is_active(),
        "f{GREEN_FRAME} tick 后记录 0 应活着（扫描的 status 闸）"
    );
    assert_eq!(
        slot0.status, green_post.active,
        "窗口槽 0 status 应 == 记录 0 active"
    );
    assert_eq!(
        slot0.pixel, green_post.x.hi,
        "窗口槽 0 pixel 应 == 记录 0 x.hi"
    );
    assert_eq!(slot0.row, green_post.y.hi, "窗口槽 0 row 应 == 记录 0 y.hi");
    let green_row_dist = row_dist(green_post);
    let green_col_dist = col_dist(green_post);
    assert_eq!(
        (green_row_dist, green_col_dist),
        (1, 0),
        "行闸律（【P210a】）：三闸帧上记录应恰在合并格正下一行、同列"
    );
    // —— 帧号序列 → 连续段（起, 止）（【P282a】/【P283a】同款）——
    fn runs(frames: &[u32]) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = Vec::new();
        for &f in frames {
            match out.last_mut() {
                Some((_, last)) if *last + 1 == f => *last = f,
                _ => out.push((f, f)),
            }
        }
        out
    }
    // —— 读数 ——
    println!(
        "P283c 合并格 $2F3C＝行 {line_row} × 列 {column}（行表反推，同【P283a】；近失窗＝行 ≤{ROW_NEAR} 行 × 列 ≤{COL_NEAR} 字节，【P159a】口径）"
    );
    println!(
        "P283c ① 槽 0 发射盘点：{} 发（首 f{}、末 f{}）、{} 退；distinct 角度 (dx.hi,dx.lo,dy.hi,dy.lo) {} 种",
        fires.len(),
        fires.first().map(|(f, _)| *f).unwrap_or(0),
        fires.last().map(|(f, _)| *f).unwrap_or(0),
        retires.len(),
        angles.len()
    );
    for (angle, frames) in &angles {
        println!(
            "    角度 {:?} × {} 发：发帧 {:?}",
            angle,
            frames.len(),
            runs(frames)
        );
    }
    println!(
        "P283c ② 近失口径（tick前∪tick后、活跃、视数）：行距 0/1/2/3/4 视数 {:?}；列距 0/1/2 视数 {:?}；近失同帧共现 {} 帧 {:?}；严共现 {} 视（与【P283a】的 0 互证）；全局最近 max(行距,列距)＝{}（f{}、{}口径、行距 {}、列距 {}）",
        row_hist,
        col_hist,
        near_frames.len(),
        runs(&near_frames),
        strict_views,
        best.map(|(b, _, _, _, _)| b).unwrap_or(-1),
        best.map(|(_, _, _, f, _)| f).unwrap_or(0),
        best.map(|(_, _, _, _, l)| l).unwrap_or("?"),
        best.map(|(_, r, _, _, _)| r).unwrap_or(-1),
        best.map(|(_, _, c, _, _)| c).unwrap_or(-1),
    );
    let step_total: usize = step_hist.values().sum();
    let step_small: usize = step_hist.range(..=12).map(|(_, &c)| c).sum();
    println!(
        "P283c ②′ 行步尺：活跃帧间 |Δy.hi| 共 {} 步，≤12 的 {} 步：{:?}；>12 的 {} 步（换住户／退休伪影）",
        step_total,
        step_small,
        step_hist.range(..=12).collect::<Vec<_>>(),
        step_total - step_small
    );
    let near_occ = occupants.iter().filter(|o| o.near).count();
    println!(
        "P283c ③ 逐住户最近接近：{} 位槽 0 住户，{} 位到过近失窗；最近的五位（按 max(行距,列距) 升序）——",
        occupants.len(),
        near_occ
    );
    for &i in order.iter().take(5) {
        let o = &occupants[i];
        println!(
            "    f{}..f{} 角度 {:?}：行距 min {}、列距 min {}、最近 {}（f{}）{}",
            o.start,
            o.end,
            o.angle,
            o.min_row,
            o.min_col,
            o.best,
            o.best_frame,
            if o.near { "，到过近失窗" } else { "" }
        );
    }
    println!(
        "P283c ④ f{GREEN_FRAME} 三闸帧距离视：tick 前 (active={}、x.hi=${:02X}、y.hi={}) → tick 后 (active={}、x.hi=${:02X}、y.hi={})；行距 {}、列距 {}——行闸恰坐合并格下一行（【P210a】律复测），退出落笔在 ({}, {})，合并格在笔位正上一行",
        green_pre.active,
        green_pre.x.hi,
        green_pre.y.hi,
        green_post.active,
        green_post.x.hi,
        green_post.y.hi,
        green_row_dist,
        green_col_dist,
        i32::from(green_post.y.hi),
        x_pixel_to_column(u16::from(green_post.x.hi)),
    );
    println!(
        "★P283c 判定：交点（行 {}、列 {}）被快壳跳过——近失共现 {} 帧、严共现 {} 视、ShellPixel {} 笔；角度库 {} 种、{} 位住户最近 {}；三闸帧记录恰坐合并格下一行（行闸认 L+1），合并格本身从没被任何一笔落笔坐过",
        line_row,
        column,
        near_frames.len(),
        strict_views,
        shell_pixel_writes,
        angles.len(),
        occupants.len(),
        order.first().map(|&i| occupants[i].best).unwrap_or(-1),
    );
}

/// One slot-0 occupant's flight summary for 【P283c】: where it was fired from, at
/// what angle, and how close its two inked positions ever got to the merge cell.
struct Occupant {
    start: u32,
    end: u32,
    angle: (u8, u8, u8, u8),
    min_row: i32,
    min_col: i32,
    best: i32,
    best_frame: u32,
    near: bool,
}

#[test]
#[ignore = "P283d 探针：kill 链之问——cmp 之前谁能把这一格点亮（一条命，约 13~25 s）"]
fn p283d_the_kill_chain_asks_who_lights_the_cell_before_the_cmp() {
    /// 【P282a】的合并格：`$2F3C`（词 `$0012` × 行 22 的 geometry_green 唯一条目）。
    const WATCH: u16 = 12092;
    /// 这条命的死亡帧（【P282a】原读数，【P283a】/【P283c】复测）。
    const DEATH: u32 = 5_632;
    /// 三闸同帧全绿那一帧（【P282a】原读数）。
    const GREEN_FRAME: u32 = 5_275;
    /// 帧上限（【P282a】原样）。
    const CAP: u32 = 20_000;
    /// 接触账详单至多列几条，其余只进总数与地址直方。
    const CONTACT_PRINT_CAP: usize = 40;
    // —— 合并格的行／列：从行表反推（与【P283a】/【P283c】同款）——
    let mut located = None;
    for row in 0..HIRES_ROWS {
        let base = hires_line(row as u8);
        if WATCH >= base && WATCH < base + 40 {
            located = Some((
                row as u8,
                u8::try_from(WATCH - base).expect("行内列字节恒 < 40"),
            ));
            break;
        }
    }
    let (line_row, column) = located.expect("$2F3C 应落在某个 HIRES 行内");
    // —— 重骑同一条命（与【P283c】同起点、同律、同上限）——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0012);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    // 墨侧账挂上：arrivals 是机器 `$6A87` 逐遍看到的八格合并地址快照，`page_before` 就是
    // 接触条件（`$6AA7 cmp $6BCE,X`：非零＝合并前这格亮着）的字节因。挂账不写一个字节。
    game.arm_bomb_draw_log();
    // —— ① 接触账：(帧, 合并地址, page_before, sprite, own, 炸弹槽) ——
    let mut contacts: Vec<(u32, u16, u8, u8, bool, Option<usize>)> = Vec::new();
    // —— ② 匹配账（槽 0 四门绿，不要求接触）：(帧, 地址, 字节号, sprite, 接触否, page_before, 合并行) ——
    let mut greens: Vec<(u32, u16, usize, u8, bool, u8, u8)> = Vec::new();
    // —— ④ 单行偏移：四门绿字节上 record.row − 合并行 的直方 ——
    let mut offset_hist: BTreeMap<i32, usize> = BTreeMap::new();
    // —— ③′ 任意槽共现（机器本会在这里扣火）——
    let mut co_any_frames: Vec<u32> = Vec::new();
    // —— 整条命：有 ≥1 接触字节的 draw 遍数（`$6ADA sta $81` 类比，【P166a】的尺）——
    let mut passes_contacted = 0usize;
    // —— ⑤ f5275 现场：每一笔 draw 的八格，逐格一条 ——
    let mut green_bytes: Vec<GreenByte> = Vec::new();
    // —— ⑤ f5275 现场：整帧 draw 日志的每笔一笔（擦／画、位置、有没有亮格）——
    let mut green_arrivals_log: Vec<(bool, u8, u8, bool)> = Vec::new();
    let mut green_pre: Option<Shell> = None;
    let mut green_post: Option<Shell> = None;
    let mut green_window: Option<BombScanWindow> = None;
    let mut frame: u32 = 0;
    loop {
        let pre = game.snapshot().clone();
        game.clear_bomb_draw_log();
        let out = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        );
        // tick 后读窗口＝扫描所见（【P283a】/【P283c】口径：kill 只动 twin，不动 status/pixel/row）。
        let window = scan_window_from_machine(&m);
        let log = game.bomb_draw_log();
        assert_eq!(
            log.overflow(),
            0,
            "f{frame}: 两槽×两遍＝每帧至多四笔，draw 日志不该溢出"
        );
        if frame == GREEN_FRAME {
            for arrival in log.arrivals() {
                green_arrivals_log.push((
                    arrival.arm,
                    arrival.row,
                    arrival.col,
                    arrival.page_before.iter().any(|&byte| byte != 0),
                ));
            }
        }
        let mut frame_contacts = 0usize;
        let mut frame_own = 0usize;
        for arrival in log.arrivals() {
            if !arrival.arm {
                continue;
            }
            // 这一遍是哪枚炸弹的：tick 前同列同高的活炸弹（【P263a】同款归属）。
            let bomb_slot = pre
                .bombs
                .iter()
                .enumerate()
                .filter(|(_, bomb)| bomb.status != 0)
                .find(|(_, bomb)| bomb.y == arrival.row && bomb.x_hi == arrival.col)
                .map(|(slot, _)| slot);
            if arrival.page_before.iter().any(|&byte| byte != 0) {
                passes_contacted += 1;
            }
            for (index, &sprite) in arrival.sprite.iter().enumerate() {
                let row_off = u8::try_from(index / 2).expect("four rows per sprite");
                let side = u8::try_from(index % 2).expect("two bytes per row");
                let merged_row = arrival.row.wrapping_add(row_off);
                let row_after = merged_row.wrapping_add(1);
                let column_here = arrival.col.wrapping_add(side);
                let addr = hires_line(merged_row).wrapping_add(u16::from(column_here));
                let page_before = arrival.page_before[index];
                // ① 接触：`page_before != 0` 就是 `$6AA7 cmp` 的字节因——合并前这格亮着。
                if page_before != 0 {
                    frame_contacts += 1;
                    if page_before == sprite {
                        frame_own += 1;
                    }
                    contacts.push((
                        frame,
                        addr,
                        page_before,
                        sprite,
                        page_before == sprite,
                        bomb_slot,
                    ));
                    // ③′ 任意槽共现：这一笔接触且八槽里任一枚过四门，机器就会在这里扣火。
                    if window.slots.iter().any(|slot_record| {
                        slot_record.status != 0
                            && slot_record.row == row_after
                            && x_pixel_to_column(u16::from(slot_record.pixel)) == column_here
                            && x_pixel_mask(u16::from(slot_record.pixel)) & sprite != 0
                    }) && !co_any_frames.contains(&frame)
                    {
                        co_any_frames.push(frame);
                    }
                }
                if !is_hires_address(addr) {
                    continue;
                }
                // ② 槽 0 四门，机器序：status≠0 → record.row==row_after → 列同 → 掩码∩sprite≠0。
                let record = window.slots[0];
                let status_green = record.status != 0;
                let row_green = status_green && record.row == row_after;
                let col_green =
                    row_green && x_pixel_to_column(u16::from(record.pixel)) == column_here;
                let mask_green = col_green && x_pixel_mask(u16::from(record.pixel)) & sprite != 0;
                // ⑤ f5275 八格逐格（无论过没过闸都留档）。
                if frame == GREEN_FRAME {
                    green_bytes.push(GreenByte {
                        bomb_slot,
                        row: arrival.row,
                        col: arrival.col,
                        index,
                        row_off,
                        side,
                        sprite,
                        page_before,
                        addr,
                        contact: page_before != 0,
                        status_green,
                        row_green,
                        col_green,
                        mask_green,
                    });
                }
                // ② 匹配账＋④ 偏移直方（只记四门绿的字节）。
                if mask_green {
                    greens.push((
                        frame,
                        addr,
                        index,
                        sprite,
                        page_before != 0,
                        page_before,
                        merged_row,
                    ));
                    *offset_hist
                        .entry(i32::from(record.row) - i32::from(merged_row))
                        .or_insert(0) += 1;
                }
            }
        }
        // 与【P115a】的账互证：本探针的 page_before 盘点必须与 contacts_draw 逐帧逐字节一致——
        // 不一致就是世界漂了，或者 pass 中途有 repaint（kill 尾只写分数行，结构上到不了这八格）。
        assert_eq!(
            frame_contacts,
            log.contacts_draw() as usize,
            "f{frame}: page_before 盘点 vs contacts_draw"
        );
        assert_eq!(
            frame_own,
            log.contacts_draw_own() as usize,
            "f{frame}: own/mixed 分账 vs contacts_draw_own"
        );
        if frame == GREEN_FRAME {
            green_pre = Some(pre.shells[0]);
            green_post = Some(game.snapshot().shells[0]);
            green_window = Some(window);
        }
        match out {
            Some(pc) => {
                assert_eq!(
                    pc, KEYLOOP,
                    "f{frame}: 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                );
                assert_eq!(
                    frame, DEATH,
                    "命变了：本探针钉死在【P282a】/【P283a】/【P283c】的原读数上"
                );
                break;
            }
            None => {
                frame += 1;
                assert!(frame < CAP, "这条命在 {CAP} 帧内没死");
            }
        }
    }
    // —— 帧号序列 → 连续段（起, 止）（【P282a】/【P283a】/【P283c】同款）——
    fn runs(frames: &[u32]) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = Vec::new();
        for &f in frames {
            match out.last_mut() {
                Some((_, last)) if *last + 1 == f => *last = f,
                _ => out.push((f, f)),
            }
        }
        out
    }
    // —— 守卫：f5275 现场（与【P283c】④同款）——
    let green_window = green_window.expect("三闸帧的窗口应已当场读下");
    let green_pre = green_pre.expect("三闸帧的 tick 前 shell 0 应已当场读下");
    let green_post = green_post.expect("三闸帧的 tick 后 shell 0 应已当场读下");
    let slot0 = green_window.slots[0];
    assert_eq!(
        slot0.status, green_post.active,
        "窗口槽 0 status 应 == 记录 0 active"
    );
    assert_eq!(
        slot0.pixel, green_post.x.hi,
        "窗口槽 0 pixel 应 == 记录 0 x.hi"
    );
    assert_eq!(slot0.row, green_post.y.hi, "窗口槽 0 row 应 == 记录 0 y.hi");
    assert_eq!(
        (
            i32::from(slot0.row),
            i32::from(x_pixel_to_column(u16::from(slot0.pixel)))
        ),
        (i32::from(line_row) + 1, i32::from(column)),
        "f{GREEN_FRAME} 槽 0 应恰坐合并格正下一行、同列"
    );
    // —— ① 接触账汇总 ——
    let mut contact_frames: Vec<u32> = contacts.iter().map(|c| c.0).collect();
    contact_frames.sort_unstable();
    contact_frames.dedup();
    let own_total = contacts.iter().filter(|c| c.4).count();
    let mut contact_addr_hist: BTreeMap<u16, usize> = BTreeMap::new();
    for c in &contacts {
        *contact_addr_hist.entry(c.1).or_insert(0) += 1;
    }
    let mut addr_order: Vec<(u16, usize)> =
        contact_addr_hist.iter().map(|(&a, &n)| (a, n)).collect();
    addr_order.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    // —— ①′ 合并格 `$2F3C` 当过接触地址没有 ——
    let watch_details: Vec<(u32, u8, u8, bool)> = contacts
        .iter()
        .filter(|c| c.1 == WATCH)
        .map(|c| (c.0, c.2, c.3, c.4))
        .collect();
    // —— ② 匹配账汇总 ——
    let mut green_frame_list: Vec<u32> = greens.iter().map(|g| g.0).collect();
    green_frame_list.sort_unstable();
    green_frame_list.dedup();
    // —— ③ 槽 0 共现：四门绿字节里接触的那些帧 ——
    let mut co_frames: Vec<u32> = greens.iter().filter(|g| g.4).map(|g| g.0).collect();
    co_frames.sort_unstable();
    co_frames.dedup();
    // —— 读数 ——
    println!(
        "P283d 合并格 $2F3C＝行 {line_row} × 列 {column}（行表反推，同【P283a】/【P283c】）；kill 链＝接触 ∧ 扫描匹配，四门机器序：status≠0 → record.row==row_after → 列同 → 掩码∩sprite≠0（updates.rs scan_for_kill，即 `$6AE2-$6B0F`）"
    );
    println!(
        "P283d ① 接触盘点（只 draw 遍，整条命）：{} 字节 / {} 帧 {:?}；own {} / mixed {}（与 contacts_draw/contacts_draw_own 逐帧互证，环内断言）；有 ≥1 接触字节的 draw 遍 {} 笔（`$6ADA sta $81` 类比，【P166a】seed 0 那条命是 9）",
        contacts.len(),
        contact_frames.len(),
        runs(&contact_frames),
        own_total,
        contacts.len() - own_total,
        passes_contacted
    );
    for (addr, count) in addr_order.iter().take(8) {
        println!("    接触地址 ${:04X} × {}", addr, count);
    }
    for c in contacts.iter().take(CONTACT_PRINT_CAP) {
        println!(
            "    f{} addr=${:04X}: page_before=${:02X} sprite=${:02X}（{}）炸弹槽 {:?}",
            c.0,
            c.1,
            c.2,
            c.3,
            if c.4 { "own" } else { "mixed" },
            c.5
        );
    }
    println!(
        "P283d ①′ 合并格 $2F3C 当过接触地址：{} 帧（【P282a】：这一格破片墨 44/23 笔、壳墨 0 笔、BombDraw f5275 `00->F8`——draw 遍碰到过它没有，本尺第一次直答）",
        watch_details.len()
    );
    for (f, before, sprite, own) in &watch_details {
        println!(
            "    f{f}: page_before=${before:02X} sprite=${sprite:02X}（{}）",
            if *own { "own" } else { "mixed" }
        );
    }
    println!(
        "P283d ② 匹配盘点（槽 0 四门绿，整条命，不要求接触）：{} 帧 {:?}——期望【P282a】唯一条目 f{GREEN_FRAME}（geometry_green 口径含 status 闸，逐字节同构 scan_for_kill）",
        green_frame_list.len(),
        runs(&green_frame_list)
    );
    for g in greens.iter().take(24) {
        println!(
            "    f{} addr=${:04X} 字节 {} sprite=${:02X} page_before=${:02X} 合并行 {} 接触={}",
            g.0, g.1, g.2, g.3, g.5, g.6, g.4
        );
    }
    println!(
        "P283d ③ 共现（接触 ∧ 槽 0 四门绿，同字节）：{} 帧 {:?}；任意槽共现（机器本会扣火）：{} 帧 {:?}——【P166a】的 `$6B01`/`$6B06` 整命 0 是另一条命（seed 0、5,283 帧），这一条命（0x0012、5,632 帧）是第一次直测",
        co_frames.len(),
        runs(&co_frames),
        co_any_frames.len(),
        runs(&co_any_frames)
    );
    println!(
        "P283d ④ 单行偏移：四门绿字节的 record.row − 合并行 直方 {:?}——cmp 格（合并行）恒在记录（墨）行正上一行；扫描壳自己的墨永远点不亮它自己的行闸所测之格，要点亮 cmp 格只能靠别的墨（【P210a】行闸律 L+1 的字节级机制命名）",
        offset_hist
    );
    println!(
        "P283d ⑤ f{GREEN_FRAME} 现场：draw 日志 {} 笔（arm/行/列/有无亮格）{:?}；八格逐格——",
        green_arrivals_log.len(),
        green_arrivals_log
    );
    for g in &green_bytes {
        println!(
            "    炸弹槽 {:?} 顶行 {} 左列 ${:02X} 字节 {}（行 +{} 列 +{}）: sprite=${:02X} page_before=${:02X} addr=${:04X} 接触={} status闸={} 行闸={} 列闸={} 掩码闸={}{}",
            g.bomb_slot,
            g.row,
            g.col,
            g.index,
            g.row_off,
            g.side,
            g.sprite,
            g.page_before,
            g.addr,
            g.contact,
            g.status_green,
            g.row_green,
            g.col_green,
            g.mask_green,
            if g.addr == WATCH {
                "  ← 合并格 $2F3C"
            } else {
                ""
            }
        );
    }
    println!(
        "    窗口槽 0：status={} pixel=${:02X} row={} twin=${:02X}；shell 0 tick 前 (active={}、x.hi=${:02X}、y.hi={}) → tick 后 (active={}、x.hi=${:02X}、y.hi={})；墨位 ({}, {}) 坐在 cmp 格 ({}, {}) 正下一行",
        slot0.status,
        slot0.pixel,
        slot0.row,
        slot0.twin,
        green_pre.active,
        green_pre.x.hi,
        green_pre.y.hi,
        green_post.active,
        green_post.x.hi,
        green_post.y.hi,
        i32::from(green_post.y.hi),
        x_pixel_to_column(u16::from(green_post.x.hi)),
        line_row,
        column
    );
    println!(
        "★P283d 判定：kill 链两把尺整命实测——接触 {} 字节 / {} 帧（own {} / mixed {}、{} 笔 draw 遍），槽 0 四门绿 {} 帧、同字节共现 {} 帧、任意槽共现 {} 帧；$2F3C 当过接触地址 {} 帧；单行偏移直方 {:?} 恒为 1：扫描壳自己的墨永远坐在 cmp 格正下一行，能点亮 cmp 格的只能是别的墨（退休壳残墨／破片墨／另一发壳的墨）{}；门槛①{}",
        contacts.len(),
        contact_frames.len(),
        own_total,
        contacts.len() - own_total,
        passes_contacted,
        green_frame_list.len(),
        co_frames.len(),
        co_any_frames.len(),
        watch_details.len(),
        offset_hist,
        if watch_details.is_empty() {
            "——这一命的 draw 遍从没碰过 $2F3C，那格上的亮暗问题连被扫描问过的机会都没有"
        } else {
            "——$2F3C 被 draw 遍碰到过，见 ①′ 详单"
        },
        if co_frames.is_empty() && co_any_frames.is_empty() {
            "仍开：接触与匹配从没同帧，机器从没通过这条链扣过火"
        } else {
            "★共现非零：机器本会通过这条链扣火，现场见 ②/③——世界不再是同一条命或新律出现"
        }
    );
}

/// One merge byte's scene for 【P283d】⑤: which draw pass it belongs to, which cell it
/// merges into, what that cell held before the merge, and the four gates' verdicts one
/// by one.
struct GreenByte {
    /// Which bomb slot owns this draw pass (pre-tick same row/col); `None` = no live
    /// bomb matched this arrival.
    bomb_slot: Option<usize>,
    /// The sprite's top row at pass entry (`$77`).
    row: u8,
    /// The sprite's left column at pass entry (`Y`).
    col: u8,
    /// The byte's index in the sprite (0..8): row = index / 2, column = index % 2.
    index: usize,
    row_off: u8,
    side: u8,
    sprite: u8,
    /// The page byte at the merge address before the merge — `!= 0` is the contact
    /// condition (`$6AA7 cmp $6BCE,X`).
    page_before: u8,
    /// The merge address: `hires_line(row + row_off) + (col + side)`.
    addr: u16,
    contact: bool,
    status_green: bool,
    row_green: bool,
    col_green: bool,
    mask_green: bool,
}

#[test]
#[ignore = "P283e 探针：owner 账点名谁点亮了合并路径＋破片墨离合并帧多远（一条命，约 13~25 s）"]
fn p283e_the_owner_ledger_names_who_lit_the_merge_path_and_when_the_fragments_touched_watch() {
    /// 【P282a】/【P283d】的合并格：`$2F3C`。
    const WATCH: u16 = 12092;
    /// 这条命的死亡帧（【P282a】原读数，【P283a】/【P283c】/【P283d】复测）。
    const DEATH: u32 = 5_632;
    /// 三闸同帧全绿那一帧（【P282a】原读数）。
    const GREEN_FRAME: u32 = 5_275;
    /// 帧上限（【P282a】原样）。
    const CAP: u32 = 20_000;
    /// 要看写流的九个格：WATCH＋【P283d】八笔接触的合并地址。
    const WATCHED: [u16; 9] = [
        12092, 0x321A, 0x3299, 0x333C, 0x33BA, 0x35E3, 0x35E4, 0x39E3, 0x39E4,
    ];
    /// 【P282a】的 WATCH 写流总笔数（BombDraw 1＋BombErase 1＋Shrapnel 44）。
    const P282A_WATCH_TOTAL: usize = 46;
    /// 【P282a】的 WATCH 亮帧数（tick 前、tick 后同数）。
    const P282A_LIT_FRAMES: usize = 19;
    // —— 重骑同一条命（与【P283c】/【P283d】同起点、同律、同上限）——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0012);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    // 两本账都挂上（挂账都不写一个字节）：写流账点名写者，draw 日志给到达位置（写流下标）。
    game.arm_page_change_log();
    game.arm_bomb_draw_log();
    // —— ① owner 具名账：【P283d】八笔接触，每笔点名合并前这格是谁写的 ——
    let mut named: Vec<NamedContact> = Vec::new();
    // —— ② WATCH 写流账：(帧, 写流下标, before, after, 写者) ——
    let mut watch_writes: Vec<(u32, usize, u8, u8, PageWriter)> = Vec::new();
    // —— ② WATCH 逐帧字节：(tick 前, tick 后) ——
    let mut watch_frames: Vec<(u8, u8)> = Vec::new();
    // —— 持久底账：addr → 上一笔写（帧, 下标, 写者, before, after）——
    let mut last_write: BTreeMap<u16, (u32, usize, PageWriter, u8, u8)> = BTreeMap::new();
    let watch_idx = usize::from(WATCH - HIRES_PAGE_BASE);
    let mut frame: u32 = 0;
    loop {
        let pre = game.snapshot().clone();
        game.clear_bomb_draw_log();
        let watch_pre = game.page().page()[watch_idx];
        let out = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        );
        let watch_post = game.page().page()[watch_idx];
        watch_frames.push((watch_pre, watch_post));
        let changes = game.page_changes().to_vec();
        let positions = game.bomb_arrival_positions().positions().to_vec();
        let log = game.bomb_draw_log();
        assert_eq!(
            log.overflow(),
            0,
            "f{frame}: 两槽×两遍＝每帧至多四笔，draw 日志不该溢出"
        );
        assert_eq!(
            log.arrivals().len(),
            positions.len(),
            "f{frame}: 到达数与到达位置数应相等（溢出 0 时两账同序）"
        );
        // —— ② WATCH 本帧写流 ——
        for (idx, c) in changes.iter().enumerate() {
            if c.addr == WATCH {
                watch_writes.push((frame, idx, c.before, c.after, c.writer));
            }
        }
        // —— ① draw 接触逐格点名：owner＝本帧合并点之前最后一笔写这格的写者；没有＝前帧底账 ——
        for (i, arrival) in log.arrivals().iter().enumerate() {
            if !arrival.arm {
                continue;
            }
            let bomb_slot = pre
                .bombs
                .iter()
                .enumerate()
                .filter(|(_, bomb)| bomb.status != 0)
                .find(|(_, bomb)| bomb.y == arrival.row && bomb.x_hi == arrival.col)
                .map(|(slot, _)| slot);
            let pass_start = usize::try_from(positions[i]).expect("写流下标恒可转 usize");
            for (index, &sprite) in arrival.sprite.iter().enumerate() {
                let row_off = u8::try_from(index / 2).expect("four rows per sprite");
                let side = u8::try_from(index % 2).expect("two bytes per row");
                let merged_row = arrival.row.wrapping_add(row_off);
                let column_here = arrival.col.wrapping_add(side);
                let addr = hires_line(merged_row).wrapping_add(u16::from(column_here));
                let page_before = arrival.page_before[index];
                if page_before == 0 {
                    continue;
                }
                let (owner, owner_frame, owner_before, owner_after, same_frame) =
                    match changes[..pass_start].iter().rev().find(|c| c.addr == addr) {
                        Some(c) => (c.writer, frame, c.before, c.after, true),
                        None => match last_write.get(&addr) {
                            Some(&(of, _oi, ow, ob, oa)) => (ow, of, ob, oa, false),
                            None => {
                                panic!("f{frame} addr=${addr:04X}: 字节亮着而账上无写者——世界漂了")
                            }
                        },
                    };
                // 字节因一致性：owner 留下的字节必须==合并所见（page_before）。
                assert_eq!(
                    owner_after, page_before,
                    "f{frame} addr=${addr:04X}: owner 留下的字节应==合并所见"
                );
                named.push(NamedContact {
                    frame,
                    addr,
                    page_before,
                    sprite,
                    bomb_slot,
                    owner,
                    owner_frame,
                    owner_before,
                    owner_after,
                    same_frame,
                });
            }
        }
        // —— 底账更新放在点名之后：本帧的写对下一帧才是「上一笔」——
        for (idx, c) in changes.iter().enumerate() {
            if WATCHED.contains(&c.addr) {
                last_write.insert(c.addr, (frame, idx, c.writer, c.before, c.after));
            }
        }
        match out {
            Some(pc) => {
                assert_eq!(
                    pc, KEYLOOP,
                    "f{frame}: 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                );
                assert_eq!(
                    frame, DEATH,
                    "命变了：本探针钉死在【P282a】/【P283a】/【P283c】/【P283d】的原读数上"
                );
                break;
            }
            None => {
                frame += 1;
                assert!(frame < CAP, "这条命在 {CAP} 帧内没死");
            }
        }
    }
    // —— 帧号序列 → 连续段（起, 止）（【P282a】/【P283a】/【P283c】/【P283d】同款）——
    fn runs(frames: &[u32]) -> Vec<(u32, u32)> {
        let mut out: Vec<(u32, u32)> = Vec::new();
        for &f in frames {
            match out.last_mut() {
                Some((_, last)) if *last + 1 == f => *last = f,
                _ => out.push((f, f)),
            }
        }
        out
    }
    // —— 守卫 1：接触盘点与【P283d】逐字节同 ——
    let mut got: Vec<(u32, u16)> = named.iter().map(|n| (n.frame, n.addr)).collect();
    got.sort_unstable();
    let expected: Vec<(u32, u16)> = vec![
        (5251, 0x321A),
        (5254, 0x3299),
        (5275, 0x333C),
        (5526, 0x33BA),
        (5533, 0x35E3),
        (5533, 0x35E4),
        (5533, 0x39E3),
        (5533, 0x39E4),
    ];
    assert_eq!(got, expected, "接触盘点应与【P283d】逐字节同");
    // —— 守卫 2：WATCH 写流四槽账与【P282a】逐字节同 ——
    assert_eq!(
        watch_writes.len(),
        P282A_WATCH_TOTAL,
        "WATCH 写流总笔数应与【P282a】同"
    );
    let by_writer = |w: PageWriter| watch_writes.iter().filter(|x| x.4 == w).count();
    assert_eq!(
        by_writer(PageWriter::BombDraw),
        1,
        "【P282a】：BombDraw 1 笔"
    );
    assert_eq!(
        by_writer(PageWriter::BombErase),
        1,
        "【P282a】：BombErase 1 笔"
    );
    assert_eq!(
        by_writer(PageWriter::Shrapnel),
        44,
        "【P282a】：Shrapnel 44 笔"
    );
    assert_eq!(
        by_writer(PageWriter::ShellPixel),
        0,
        "【P282a】：ShellPixel 0 笔"
    );
    let others = watch_writes
        .iter()
        .filter(|x| {
            !matches!(
                x.4,
                PageWriter::BombDraw
                    | PageWriter::BombErase
                    | PageWriter::Shrapnel
                    | PageWriter::ShellPixel
            )
        })
        .count();
    assert_eq!(others, 0, "其余写者对这一格应 0 笔");
    let bomb_draw = watch_writes
        .iter()
        .find(|x| x.4 == PageWriter::BombDraw)
        .expect("BombDraw 应有一笔");
    assert_eq!(
        (bomb_draw.0, bomb_draw.2, bomb_draw.3),
        (GREEN_FRAME, 0x00, 0xF8),
        "【P282a】：BombDraw f5,275 `00->F8`"
    );
    let bomb_erase = watch_writes
        .iter()
        .find(|x| x.4 == PageWriter::BombErase)
        .expect("BombErase 应有一笔");
    assert_eq!(
        (bomb_erase.0, bomb_erase.2, bomb_erase.3),
        (5276, 0xF8, 0x00),
        "【P282a】：BombErase f5,276 `F8->00`（炸弹自己下一帧抹掉）"
    );
    // —— 守卫 3：亮帧数与【P282a】同 ——
    let pre_lit: Vec<u32> = watch_frames
        .iter()
        .enumerate()
        .filter(|(_, p)| p.0 != 0)
        .map(|(f, _)| f as u32)
        .collect();
    let post_lit: Vec<u32> = watch_frames
        .iter()
        .enumerate()
        .filter(|(_, p)| p.1 != 0)
        .map(|(f, _)| f as u32)
        .collect();
    assert_eq!(pre_lit.len(), P282A_LIT_FRAMES, "【P282a】：tick 前亮帧 19");
    assert_eq!(
        (pre_lit.first().copied(), pre_lit.last().copied()),
        (Some(745), Some(5546)),
        "【P282a】：tick 前亮帧首 f745、末 f5546"
    );
    assert_eq!(runs(&pre_lit).len(), 16, "【P282a】：tick 前亮帧 16 段");
    assert_eq!(
        post_lit.len(),
        P282A_LIT_FRAMES,
        "【P282a】：tick 后亮帧 19"
    );
    assert_eq!(
        post_lit.first().copied(),
        Some(744),
        "【P282a】：tick 后亮帧首 f744"
    );
    // —— 守卫 4：合并帧上 WATCH 的现场字节（【P282a】/【P283d】：(00, F8)）——
    assert_eq!(
        watch_frames[GREEN_FRAME as usize],
        (0x00, 0xF8),
        "f{GREEN_FRAME}：tick 前应暗（$00）、tick 后应亮（$F8）"
    );
    // —— 守卫 5：写流连续性（每笔的 before==上一笔的 after；累计值==末帧 tick 后字节，【P282a】结构一致性同款）——
    let mut value = watch_frames[0].0;
    let mut last_lit_before_green: Option<(u32, PageWriter, u8)> = None;
    let mut last_dark_before_green: Option<(u32, PageWriter, u8)> = None;
    let mut shrapnel_lit_before_green: Vec<u32> = Vec::new();
    for (f, _idx, before, after, writer) in &watch_writes {
        assert_eq!(*before, value, "写流不连续：f{f}");
        if *f < GREEN_FRAME {
            if *after != 0 {
                last_lit_before_green = Some((*f, *writer, *after));
                if *writer == PageWriter::Shrapnel {
                    shrapnel_lit_before_green.push(*f);
                }
            } else {
                last_dark_before_green = Some((*f, *writer, *after));
            }
        }
        value = *after;
    }
    assert_eq!(
        value,
        watch_frames[watch_frames.len() - 1].1,
        "写流累计值应==末帧 tick 后字节"
    );
    // —— 读数 ——
    println!(
        "P283e ① owner 具名（【P283d】八笔接触；字节因＝owner 的 after==合并所见 page_before，逐笔环内断言；owner＝本帧合并点前最后一笔写这格的写者，否则前帧底账）："
    );
    for n in &named {
        println!(
            "    f{} addr=${:04X} page_before=${:02X} sprite=${:02X}（{}）炸弹槽 {:?}：owner={:?}（槽 {}，f{}，${:02X}->${:02X}，{}）",
            n.frame,
            n.addr,
            n.page_before,
            n.sprite,
            if n.page_before == n.sprite { "own" } else { "mixed" },
            n.bomb_slot,
            n.owner,
            p252_slot(n.owner),
            n.owner_frame,
            n.owner_before,
            n.owner_after,
            if n.same_frame {
                "本帧写、合并点之前"
            } else {
                "前帧底账"
            }
        );
    }
    let green_contact = named
        .iter()
        .find(|n| n.frame == GREEN_FRAME && n.addr == 0x333C)
        .expect("f5,275 的 $333C 接触应在账");
    println!(
        "P283e ①′ f{GREEN_FRAME} $333C（【P283d】推断为壳 0 退出墨格）：owner={:?}（槽 {}）、owner 帧 f{}、${:02X}->${:02X}、{}——结构推断对上了页账",
        green_contact.owner,
        p252_slot(green_contact.owner),
        green_contact.owner_frame,
        green_contact.owner_before,
        green_contact.owner_after,
        if green_contact.same_frame {
            "本帧写、合并点之前"
        } else {
            "前帧底账"
        }
    );
    println!(
        "P283e ② WATCH $2F3C 写流账：{} 笔（BombDraw 1／BombErase 1／Shrapnel 44／ShellPixel 0／其余 0——与【P282a】四槽账逐字节同，守卫断言）；亮帧 tick 前 {}（首 f{}、末 f{}、{} 段）／tick 后 {}（首 f{}）——【P282a】：19/19",
        watch_writes.len(),
        pre_lit.len(),
        pre_lit.first().copied().unwrap_or(0),
        pre_lit.last().copied().unwrap_or(0),
        runs(&pre_lit).len(),
        post_lit.len(),
        post_lit.first().copied().unwrap_or(0)
    );
    for (f, idx, before, after, writer) in &watch_writes {
        println!(
            "    f{} 写流#{}：{:?} ${:02X}->${:02X}",
            f, idx, writer, before, after
        );
    }
    let shrapnel_writes: Vec<&(u32, usize, u8, u8, PageWriter)> = watch_writes
        .iter()
        .filter(|w| w.4 == PageWriter::Shrapnel)
        .collect();
    let mut shrapnel_frames: Vec<u32> = shrapnel_writes.iter().map(|w| w.0).collect();
    shrapnel_frames.sort_unstable();
    shrapnel_frames.dedup();
    let nearest = shrapnel_frames
        .iter()
        .min_by_key(|f| (i64::from(**f) - i64::from(GREEN_FRAME)).abs())
        .copied()
        .unwrap_or(0);
    println!(
        "P283e ③ 破片×合并帧交叉表：破片墨 {} 笔／{} 段（首 f{}、末 f{}）；离合并帧 f{GREEN_FRAME} 最近的破片写＝f{}（差 {} 帧）；合并那一刻 WATCH＝tick 前 $00（暗）；合并帧前最后一笔点亮＝{:?}、之后压暗这格的最后一笔＝{:?}",
        shrapnel_writes.len(),
        runs(&shrapnel_frames).len(),
        shrapnel_frames.first().copied().unwrap_or(0),
        shrapnel_frames.last().copied().unwrap_or(0),
        nearest,
        (i64::from(nearest) - i64::from(GREEN_FRAME)).abs(),
        last_lit_before_green,
        last_dark_before_green
    );
    println!(
        "P283e ③′ 破片点亮 WATCH 且在合并帧之前的帧（{} 帧）：{:?}",
        shrapnel_lit_before_green.len(),
        runs(&shrapnel_lit_before_green)
    );
    let tail_writes: Vec<&(u32, usize, u8, u8, PageWriter)> =
        watch_writes.iter().filter(|w| w.0 < GREEN_FRAME).collect();
    println!("P283e ③″ 合并帧之前的最后六笔写（这格的近史）：");
    for w in tail_writes.iter().rev().take(6) {
        println!(
            "    f{} 写流#{}：{:?} ${:02X}->${:02X}",
            w.0, w.1, w.4, w.2, w.3
        );
    }
    let mut owners: Vec<PageWriter> = Vec::new();
    for n in &named {
        if !owners.contains(&n.owner) {
            owners.push(n.owner);
        }
    }
    println!(
        "★P283e 判定：八笔接触的 owner 全点名（{:?}）——【P283d】对 f5,275 $333C 的结构推断经页账确认为 {:?}；合并格 WATCH 的整命写流只有三种写者（破片 44 笔自灭、炸弹自己 2 笔、其余 0），破片离合并帧最近 {} 帧、合并那一刻格暗——「破片×合并帧对齐」路线在这条命的语料里差 {} 帧；门槛①仍开",
        owners
            .iter()
            .map(|w| format!("{w:?}"))
            .collect::<Vec<_>>(),
        green_contact.owner,
        (i64::from(nearest) - i64::from(GREEN_FRAME)).abs(),
        (i64::from(nearest) - i64::from(GREEN_FRAME)).abs()
    );
}

/// One draw-pass contact's named owner for 【P283e】: which byte the merge saw, and
/// whose write put it there — named from the page's own write-stream ledger, with the
/// byte-cause consistency (`owner_after == page_before`) asserted in the loop.
struct NamedContact {
    /// The frame the contact happened in.
    frame: u32,
    /// The merge address the contact byte landed on.
    addr: u16,
    /// The page byte before the merge — the contact condition, and what the owner must have left.
    page_before: u8,
    /// The sprite byte this pass merged.
    sprite: u8,
    /// Which bomb slot owns this draw pass (pre-tick same row/col).
    bomb_slot: Option<usize>,
    /// Who the page ledger says wrote the byte before this merge.
    owner: PageWriter,
    /// The frame that write happened in.
    owner_frame: u32,
    /// The byte before that write.
    owner_before: u8,
    /// The byte that write left — must equal [`Self::page_before`].
    owner_after: u8,
    /// `true` = the owner wrote **this** frame, before the pass; `false` = carried over from an earlier frame.
    same_frame: bool,
}
/// 【P283e】排队①(c) 兑现——词空间续篇：【P278a】/【P281a】的普查空间 `$0001..$000C`（十六命）→
/// `$000D..$0014`（十六命）→ 本批 `$0015..$001C`（八命），全部行 22（`aim_at_the_lowest_bomb_and_fire_only_when_aimed`），
/// 同一台漏斗（[`p263_ride_joint`]）、同一把候选检测器（`geometry_green` 里槽 0 且墨亮＝三闸同帧全绿
/// 且合并时刻合并格已亮＝门槛①自然证人的域侧前提）。
///
/// ★为什么续普查而不是转发射帧轴：【P283e】的读数把「破片×合并帧对齐」路线量化成差 2 帧
/// （$0012 命里最近的破片写 f5,277 在合并帧之后 2 帧），且那簇破片归属 f5,275 那枚炸弹还只是
/// 时间邻近推断；发射帧对齐搜索（【P283c】原岔 (a''')）动工之前，词空间这一维自己还有没有候选
/// 是更便宜的一问——32 命空集不是空集的证明（RNG 耦合，换发射计划＝换世界，【P277a】口径），
/// 普查是唯一 oracle。
///
/// ★守卫两枚（防空转，【P281a】模式）：
/// 1. 复确认 pin——重骑一遍 $0012 行 22：死亡必须仍是 5,632、三闸同帧全绿必须仍是【P282a】
///    钉住的那一条 (5275, $2F3C, 槽 0, 墨暗)——漏斗漂了，本批普查就没有参照；
/// 2. 漏斗不变量——每条命 `views == cells * 8`（同【P278a】/【P281a】）；超上限的读数经
///    `catch_unwind` 记下、不吞（【P263a】原话）。
///
/// ★两种读数都是答案：命里出现候选，下一批建证人（机器侧 pc 迹：`$6B06` 退役＋`$6B09 JSR $6B1D`
/// 落地）；全空则本批八命并入空集（40 命），新墨缺口（槽 0 三闸全绿而格暗）进下一批「先问」
/// 尺的排队（$0012 模式：【P281a】普查→【P282a】先问→【P283a】..【P283e】五批深读）。
#[test]
#[ignore = "P283f 探针：词空间续篇普查（八条新命＋一枚复确认 pin，每条约 12~25 s），成本高于一条 CI 证人"]
fn p283f_the_word_space_sequel_census_over_eight_more_words_on_row_22() {
    /// 【P278a】/【P281a】普查空间的再续篇：`$0001..$000C`（十六命）→ `$000D..$0014`（十六命）
    /// → 本批 `$0015..$001C`（八命），全部行 22（`aim_at_the_lowest_bomb_and_fire_only_when_aimed`）。
    const CAP: u32 = 20_000;
    /// `geometry_green` 的一条：`(帧, 地址, 槽, 墨亮不亮)`。
    type Green = (u32, u16, usize, bool);
    /// 普查汇总表的一行：`(律, 词, 死亡帧或 None, 落笔格, 行列同帧, 三闸全绿)`。
    /// ★别名口径同【P281a】——`type_complexity` 这把尺不进新账。
    type Row = (&'static str, u16, Option<u32>, u32, u32, u32);

    // —— 守卫一：复确认 pin——漏斗必须还读出【P282a】/【P283e】钉住的那条命 ——
    let pin = p263_ride_joint(
        0x0012,
        aim_at_the_lowest_bomb_and_fire_only_when_aimed,
        CAP,
        None,
    );
    assert_eq!(
        pin.death, 5_632,
        "★词 $0012 的死亡帧必须仍是【P282a】/【P283e】钉住的 5,632——漏斗漂了，本批普查失去参照"
    );
    assert_eq!(
        pin.joint.geometry_green,
        vec![(5275, 12092, 0, false)],
        "★词 $0012 的三闸同帧全绿必须仍是【P282a】钉住的那一条 (f5,275, $2F3C, 槽 0, 墨暗)"
    );
    println!(
        "P283f 守卫 $0012 复确认 pin：死亡 {}｜三闸同帧全绿 (帧,地址,槽,墨) = {:?}——与【P282a】/【P283e】逐字同",
        pin.death, pin.joint.geometry_green
    );

    // —— 普查：行 22 × 八个新词，同一台漏斗、同一把候选检测器 ——
    let mut candidates: Vec<(u16, Vec<Green>)> = Vec::new();
    let mut census: Vec<Row> = Vec::new();
    let mut new_gaps: Vec<Green> = Vec::new();
    for word in 0x0015u16..=0x001C {
        let outcome = std::panic::catch_unwind(|| {
            p263_ride_joint(
                word,
                aim_at_the_lowest_bomb_and_fire_only_when_aimed,
                CAP,
                None,
            )
        });
        match outcome {
            Ok(r) => {
                let j = &r.joint;
                assert_eq!(j.views, j.cells * 8, "词 {word:#06x} 的视图口径不是八槽");
                // ★候选检测器（【P281a】同款）：槽 0（真弹壳记录，【P261a】）且墨亮
                // ＝三闸同帧全绿且合并时刻合并格已亮＝门槛①自然证人的域侧前提。
                let hits: Vec<Green> = j
                    .geometry_green
                    .iter()
                    .copied()
                    .filter(|(_, _, slot, ink)| *slot == 0 && *ink)
                    .collect();
                println!(
                    "P283f 词 {word:#06x} 行22：死亡 {} | 落笔格 {} | 活槽 {} | \
                     行绿 {} | 列绿 {} | 掩码绿 {} | 行列同帧 {} | 三闸全绿 {} | \
                     送墨 {} | 活到落笔 {}",
                    r.death,
                    j.cells,
                    j.status_live,
                    j.row_green,
                    j.col_green,
                    j.mask_green,
                    j.row_col_green,
                    j.row_col_mask_green,
                    r.ink_events,
                    r.ink_alive
                );
                if !j.geometry_green.is_empty() {
                    println!(
                        "P283f 词 {word:#06x}：三闸同帧全绿 (帧,地址,槽,墨) = {:?}",
                        j.geometry_green
                    );
                }
                if !j.at_row_col.is_empty() {
                    println!(
                        "P283f 词 {word:#06x}：行列同帧现场 (帧,地址,槽,掩码,墨) = {:?}",
                        j.at_row_col
                    );
                }
                println!(
                    "P283f 词 {word:#06x}：行绿最近列差 {:?} @ {:?} | 列绿最近行差 {:?} @ {:?}",
                    j.closest_col_at_row,
                    j.closest_col_at_row_at,
                    j.closest_row_at_col,
                    j.closest_row_at_col_at
                );
                if !hits.is_empty() {
                    println!("★★P283f 词 {word:#06x}：候选！槽 0 三闸全绿且墨亮 = {hits:?}");
                    candidates.push((word, hits));
                }
                for g in &j.geometry_green {
                    if g.2 == 0 && !g.3 {
                        new_gaps.push(*g);
                    }
                }
                census.push((
                    "行22",
                    word,
                    Some(r.death),
                    j.cells,
                    j.row_col_green,
                    j.row_col_mask_green,
                ));
            }
            Err(_) => {
                println!(
                    "P283f 词 {word:#06x}：没在 {CAP} 帧内给出可读的死亡\
                     （cap／开机／离开 MAIN 去了别处都可能）——这是读数，记进台账"
                );
                census.push(("行22", word, None, 0, 0, 0));
            }
        }
    }
    println!("P283f 普查汇总（律,词,死亡,落笔格,行列同帧,三闸全绿）= {census:?}");
    if candidates.is_empty() {
        println!(
            "★P283f 判定：八个新词全空——槽 0 三闸同帧全绿＋墨亮一次都没出现；与【P278a】的十六命、\
             【P281a】的十六命并案，空集至此 40 命；新墨缺口（槽 0 三闸全绿而格暗）= {new_gaps:?}\
             ——下一批的「先问」尺挂这些格（$0012 模式：普查→先问→五批深读）"
        );
    } else {
        println!(
            "★P283f 判定：候选命 {} 条，下一批建证人（机器侧 pc 迹：$6B06 退役＋$6B09 JSR $6B1D 落地）：{candidates:?}",
            candidates.len()
        );
    }
}

/// 【P287c】排队①线新兑现（逐写日志仪器①世界首用——槽级归因）——
/// 【P286b】④ 的 13 条「仅事件无足迹」是**帧级**归类：同帧有 add ≥1 笔 ⇒ 判同速重写，
/// 槽歧义没排（帧里可能有多笔 add，各打各的槽），「同速」也是机械推断（快照端点速度
/// 未变），不是逐笔见证。本批把观察集从 12 点扩到 12＋14（add 侧全部 store 点——记录块
/// 的 store 全是 `abs,X`，X 就是槽号），`bot_ride_frame` 原样复用（观察集只多记停点、
/// 不改机器行为、不改域会话），三件事升级成**槽级直接见证**：
/// ① 13 条逐条点名：哪一帧、哪个槽、add 侧哪些 store 点落上去（pc＋X=槽）、是哪一家
///    caller 的 add——帧级歧义排掉；
/// ② 每帧该槽 xvel store 笔数点数：配合帧端点速度未变（仅事件的定义）与速度律（xvel
///    唯 add 写、update 段不写 xvel——【P286a】指纹前提），笔数＝1 时「那一笔写了同速」
///    是机械结论；笔数＝0 时「同速重写」正名「add 没碰 xvel」；笔数≥2 时照登笔数
///    （【P286b】的「不可分」从此有数）；
/// ③ f10,132 同帧双 add：两停 $510E 各有 caller（炸弹·引爆／枪炸），两笔 add 的
///    add 侧 store 序列各落各的槽——同帧多 add 一笔一案，【P286c】的引爆＋枪炸双 add
///    从事件账升级成逐笔账。
/// 世界 pin：死帧 10,231、写流 116 笔四槽账、ev/fp 交叉五数（1214/2874/1201/13/1673）、
/// 八家族 add 计数、seq/dump 双 FNV 与【P285f】逐字同——全中才是同一个世界。
#[test]
#[ignore = "P287d 探针：槽级逐写日志 13 条＋f10,132 双 add（defused 整命骑，约 90~150 s）"]
fn p287d_the_slot_level_write_log_names_the_thirteen_strokes_and_the_double_add() {
    const CAP: u32 = 20_000;
    const WATCH_W2: u16 = 12_388;
    const W2_DEATH: u32 = 10_231;
    const W2_WATCH_TOTAL: usize = 116;
    const SLOT_BOMB_ERASE: usize = 1;
    const SLOT_BOMB_DRAW: usize = 2;
    const SLOT_SHRAPNEL: usize = 3;
    const SLOT_SHELL_PIXEL: usize = 11;
    const N_BOMB_DRAW: usize = 2;
    const N_SHELL_PIXEL: usize = 28;
    const N_BOMB_ERASE: usize = 2;
    const N_SHRAPNEL: usize = 84;
    const P_SHELL_KILL: u16 = 0x6010;
    const P_SHELL_FX: u16 = 0x6013;
    const P_FX_ENTRY: u16 = 0x6B1D;
    const P_DETONATE_KILL: u16 = 0x6A6F;
    const P_BOMB_SHRAPNEL: u16 = 0x6B2F;
    const P_SHRAPNEL_ALLOC: u16 = 0x510E;
    const P_CALL_EXPLODE_PARA: u16 = 0x4D46;
    const P_CALL_SHRP_HIT_PARA_A: u16 = 0x553B;
    const P_CALL_SHRP_HIT_PARA_B: u16 = 0x5628;
    const P_CALL_PARA_SHOT: u16 = 0x6089;
    const P_CALL_FLIER_HIT: u16 = 0x690F;
    const P_CALL_EXPLODE_GUN: u16 = 0x6C2D;
    /// 【P285f】原始读数的两枚 FNV-1a 64 校验和（与【P286b】② 同款同尺）。
    const P285F_SEQ_FNV: u64 = 0xa268c41a855406aa;
    const P285F_DUMP_FNV: u64 = 0x41bfd8e768021ea4;
    /// 【P286a】③／【P286b】③ 交叉 pin：本批复算必须逐数复现。
    const P286A_EVENT_TOTAL: usize = 1_214;
    const P286A_ACTIVATE: usize = 1_149;
    const P286A_PASS_AFTER: usize = 0;
    const P286A_PASS_BEFORE: usize = 65;
    const P286A_FP_TOTAL: usize = 2_874;
    const P286A_BOTH: usize = 1_201;
    const P286A_EV_ONLY: usize = 13;
    const P286A_FP_ONLY: usize = 1_673;
    /// f10,132：【P285f】同帧双 add（炸弹·引爆＋枪炸）、【P286c】引爆↔炸枪同帧因果。
    const F_DOUBLE_ADD: u32 = 10_132;
    /// 枪炸 add 的 caller 停点 X＝draw_gun_base 循环出口残值（【P286b】互证读数）。
    const GUN_RESIDUE_X: u8 = 168;

    /// add 侧 14 枚 store 点（pc、字段基址、字段名）——【P287c】SITES 表 add 段的子集，
    /// 逐字同款（19 STA＋7 RMW 里的 add 侧 7 枚全在：0x51C5/0x51C8 ASL、0x51F8 INC）。
    /// 记录块的 store 全是 `abs,X`：X＝槽号，停点的 X 直接读槽。
    const ADD_SITES: [(u16, u16, &str); 14] = [
        (0x51A0, 0x5896, "status"),
        (0x51AA, 0x586C, "xvel"),
        (0x51BB, 0x5888, "yvel"),
        (0x51C5, 0x5888, "yvel"),
        (0x51C8, 0x586C, "xvel"),
        (0x51CE, 0x585E, "xhi"),
        (0x51EB, 0x586C, "xvel"),
        (0x51F8, 0x585E, "xhi"),
        (0x5202, 0x5850, "xlo"),
        (0x521E, 0x5888, "yvel"),
        (0x5226, 0x587A, "y"),
        (0x5230, 0x586C, "xvel"),
        (0x523A, 0x5888, "yvel"),
        (0x5257, 0x58A4, "color"),
    ];
    const XVEL_PCS: [u16; 4] = [0x51AA, 0x51C8, 0x51EB, 0x5230];
    const STATUS_PC: u16 = 0x51A0;
    const POS_PCS: [u16; 4] = [0x51CE, 0x51F8, 0x5202, 0x5226];

    /// FNV-1a 64——跨批校验和的尺（与算【P285f】原始读数的那把同尺）。
    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    /// 前一停点名成来源名（【P285f】／【P286b】同映射，历史名照登）。
    fn caller_name(pc: u16) -> &'static str {
        match pc {
            p if p == P_BOMB_SHRAPNEL => "炸弹",
            p if p == P_CALL_EXPLODE_PARA => "伞兵爆炸",
            p if p == P_CALL_SHRP_HIT_PARA_A => "破片打伞兵A",
            p if p == P_CALL_SHRP_HIT_PARA_B => "破片打伞兵B",
            p if p == P_CALL_PARA_SHOT => "伞兵被击",
            p if p == P_CALL_FLIER_HIT => "飞行器被击",
            p if p == P_CALL_EXPLODE_GUN => "枪炸",
            _ => "其他",
        }
    }

    // —— 骑乘：seed 0x0015、同律、defused、观察集＝【P286b】12 点＋add 侧 14 点 ——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0015);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    let mut watch_set: Vec<u16> = vec![
        P_SHELL_KILL,
        P_SHELL_FX,
        P_FX_ENTRY,
        P_DETONATE_KILL,
        P_BOMB_SHRAPNEL,
        P_SHRAPNEL_ALLOC,
        P_CALL_EXPLODE_PARA,
        P_CALL_SHRP_HIT_PARA_A,
        P_CALL_SHRP_HIT_PARA_B,
        P_CALL_PARA_SHOT,
        P_CALL_FLIER_HIT,
        P_CALL_EXPLODE_GUN,
    ];
    watch_set.extend(ADD_SITES.iter().map(|(pc, _, _)| *pc));
    state.watch_pcs = watch_set;
    m.defuse_routines(true);
    game.arm_page_change_log();
    let mut watch_writes: Vec<(u32, u8, u8, usize)> = Vec::new();
    let mut frames: Vec<([Shrapnel; SHRAPNEL_SLOTS], [Shrapnel; SHRAPNEL_SLOTS])> = Vec::new();
    let mut frame = 0u32;
    let death = loop {
        let pre_shrapnel = game.snapshot().shrapnel;
        let out = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut NoTap,
        );
        for change in game.page().page_changes() {
            if change.addr == WATCH_W2 {
                watch_writes.push((frame, change.before, change.after, p252_slot(change.writer)));
            }
        }
        let post_shrapnel = game.snapshot().shrapnel;
        frames.push((pre_shrapnel, post_shrapnel));
        match out {
            Some(pc) => {
                assert_eq!(
                    pc, KEYLOOP,
                    "★defused 骑：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
                );
                break frame;
            }
            None => {
                frame += 1;
                assert!(frame < CAP, "★defused 骑：这条命在 {CAP} 帧内没死");
            }
        }
    };

    // —— ① 世界 pin：死帧／写流四槽账（【P285g】①／【P286a】①／【P286b】①同款）——
    assert_eq!(
        death, W2_DEATH,
        "★defused 骑死在 f{death} 不是 {W2_DEATH}——漏斗漂了，本批读数失去参照"
    );
    assert_eq!(
        frames.len(),
        (death + 1) as usize,
        "★帧账必须是 death+1（0..={death} 帧）——实际 {}",
        frames.len()
    );
    assert_eq!(
        watch_writes.len(),
        W2_WATCH_TOTAL,
        "★W2 对照骑 $3064 写流必须仍是 {W2_WATCH_TOTAL} 笔——漏斗漂了"
    );
    let n_bomb_draw = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .count();
    let n_shell_pixel = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHELL_PIXEL)
        .count();
    let n_bomb_erase = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_ERASE)
        .count();
    let shrap_writes: Vec<(u32, u8, u8)> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHRAPNEL)
        .map(|w| (w.0, w.1, w.2))
        .collect();
    let n_shrapnel = shrap_writes.len();
    assert_eq!(
        n_bomb_draw, N_BOMB_DRAW,
        "★BombDraw 必须仍是 {N_BOMB_DRAW} 笔"
    );
    assert_eq!(
        n_shell_pixel, N_SHELL_PIXEL,
        "★ShellPixel 必须仍是 {N_SHELL_PIXEL} 笔"
    );
    assert_eq!(
        n_bomb_erase, N_BOMB_ERASE,
        "★BombErase 必须仍是 {N_BOMB_ERASE} 笔"
    );
    assert_eq!(
        n_shrapnel, N_SHRAPNEL,
        "★Shrapnel 必须仍是 {N_SHRAPNEL} 笔——本批对账对象漂了"
    );
    println!(
        "P287d ① 世界 pin：死 {death}／帧 {}／写流 {W2_WATCH_TOTAL} 笔＝BombDraw {n_bomb_draw}＋ShellPixel {n_shell_pixel}＋BombErase {n_bomb_erase}＋Shrapnel {n_shrapnel}——与【P286b】同一世界",
        frames.len()
    );

    // —— ② add 全账＋八家族计数＋窗划分双 FNV（【P286b】② 同款同尺）——
    let hits = &state.watch_hits;
    let mut bomb_sources: Vec<(u32, u8, &'static str)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_BOMB_SHRAPNEL {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let kind: &'static str = if caller_pc == P_FX_ENTRY {
            "壳杀"
        } else if caller_pc == P_DETONATE_KILL {
            "引爆"
        } else {
            "其他"
        };
        bomb_sources.push((hit.0, hit.2, kind));
    }
    assert_eq!(
        bomb_sources.iter().filter(|s| s.2 == "其他").count(),
        0,
        "★每笔 $6B2F 都必须有观察集内的 caller（前一停 $6B1D 或 $6A6F）"
    );
    assert_eq!(
        bomb_sources.len(),
        7,
        "★炸弹 add 事件应恰 7 笔（壳杀 6＋引爆 1）——【P285e】／【P285f】读数漂了"
    );
    let mut alloc_sources: Vec<(u32, String, u8)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_SHRAPNEL_ALLOC {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let name = caller_name(caller_pc);
        if name == "炸弹" {
            let kind = bomb_sources
                .iter()
                .find(|s| s.0 == hit.0)
                .map(|s| s.2)
                .unwrap_or("其他");
            alloc_sources.push((hit.0, format!("炸弹·{kind}"), hit.2));
        } else {
            alloc_sources.push((hit.0, name.to_string(), hit.2));
        }
    }
    let n_alloc = alloc_sources.len();
    assert_eq!(
        alloc_sources.iter().filter(|s| s.1 == "其他").count(),
        0,
        "★每笔 $510E 都必须有 ROM 名册内的 caller——「其他」＝名册不完备"
    );
    assert_eq!(
        n_alloc, 330,
        "★add 全账必须仍是 330 笔（【P285f】）——实际 {n_alloc}"
    );
    let mut family_counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, label, _) in &alloc_sources {
        *family_counts.entry(label.as_str()).or_insert(0) += 1;
    }
    let expected_family: BTreeMap<&str, usize> = BTreeMap::from([
        ("伞兵爆炸", 1),
        ("伞兵被击", 150),
        ("枪炸", 1),
        ("炸弹·壳杀", 6),
        ("炸弹·引爆", 1),
        ("破片打伞兵A", 11),
        ("破片打伞兵B", 9),
        ("飞行器被击", 151),
    ]);
    assert_eq!(
        family_counts, expected_family,
        "★家族计数漂了——【P285f】读数失去参照（实际 {family_counts:?}）"
    );
    let mut per_source: Vec<Vec<u32>> = vec![Vec::new(); n_alloc];
    let mut orphan_frames: Vec<u32> = Vec::new();
    for w in &shrap_writes {
        let mut owner: Option<usize> = None;
        for (si, src) in alloc_sources.iter().enumerate() {
            if src.0 <= w.0 {
                owner = Some(si);
            } else {
                break;
            }
        }
        match owner {
            Some(si) => per_source[si].push(w.0),
            None => orphan_frames.push(w.0),
        }
    }
    assert_eq!(
        orphan_frames.len(),
        0,
        "★每笔破片墨都必须落在某个 add 事件的窗内——孤笔 {orphan_frames:?}"
    );
    let mut seq: Vec<u8> = Vec::new();
    for ((src_frame, label, _), strokes) in alloc_sources.iter().zip(per_source.iter()) {
        seq.extend_from_slice(&src_frame.to_le_bytes());
        seq.extend_from_slice(label.as_bytes());
        seq.extend_from_slice(&(strokes.len() as u16).to_le_bytes());
    }
    let seq_fnv = fnv1a64(&seq);
    assert_eq!(
        seq_fnv, P285F_SEQ_FNV,
        "★add 账校验和与【P285f】原始读数不同（0x{seq_fnv:016x}）——本批不是同一个世界"
    );
    let dump: Vec<String> = shrap_writes
        .iter()
        .map(|(f, b, a)| format!("f{f}:{b:#04x}->{a:#04x}"))
        .collect();
    let dump_fnv = fnv1a64(dump.join(" ").as_bytes());
    assert_eq!(
        dump_fnv, P285F_DUMP_FNV,
        "★84 笔全清单校验和与【P285f】原始读数不同（0x{dump_fnv:016x}）"
    );
    println!(
        "P287d ② add 全账：{n_alloc} 笔＝炸弹 7（壳杀 6＋引爆 1）＋非炸弹 323；八家族计数与【P286b】逐数同；校验和 seq 0x{seq_fnv:016x}／dump 0x{dump_fnv:016x} 与【P285f】逐字同——跨批确定性成立"
    );

    // —— ③ 写事件×写足迹复算（【P286b】③ 逐字同款）＋仅事件 13 条 ——
    let mut write_events: Vec<(u32, usize, u8)> = Vec::new();
    for (f, (pre_shrapnel, post_shrapnel)) in frames.iter().enumerate() {
        for i in 0..SHRAPNEL_SLOTS {
            let pre = &pre_shrapnel[i];
            let post = &post_shrapnel[i];
            if pre.status < 3 && post.status >= 3 {
                write_events.push((f as u32, i, b'a'));
            } else if pre.status >= 3 && post.status >= 3 {
                let mirror_synced = (post.old_x_column, post.old_y) == (pre.x_column, pre.y);
                let mirror_frozen =
                    (post.old_x_column, post.old_y) == (pre.old_x_column, pre.old_y);
                let new_moved = (post.x_column, post.y) != (pre.x_column, pre.y);
                if !mirror_synced && mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'b'));
                } else if !mirror_synced && !mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'c'));
                }
            }
        }
    }
    let n_activate = write_events.iter().filter(|e| e.2 == b'a').count();
    let n_pass_after = write_events.iter().filter(|e| e.2 == b'b').count();
    let n_pass_before = write_events.iter().filter(|e| e.2 == b'c').count();
    let mut fp: Vec<Vec<usize>> = vec![Vec::new(); frames.len()];
    for (f, (pre_shrapnel, post_shrapnel)) in frames.iter().enumerate() {
        for (i, (pre, post)) in pre_shrapnel.iter().zip(post_shrapnel.iter()).enumerate() {
            if pre.x_velocity != post.x_velocity {
                fp[f].push(i);
            }
        }
    }
    let n_fp: usize = fp.iter().map(|row| row.len()).sum();
    let ev_set: BTreeSet<(u32, usize)> = write_events.iter().map(|&(f, s, _)| (f, s)).collect();
    let fp_set: BTreeSet<(u32, usize)> = fp
        .iter()
        .enumerate()
        .flat_map(|(f, row)| row.iter().map(move |&slot| (f as u32, slot)))
        .collect();
    let ev_with_fp = ev_set.iter().filter(|k| fp_set.contains(k)).count();
    let ev_without_fp = ev_set.len() - ev_with_fp;
    let fp_without_ev = fp_set.len() - ev_with_fp;
    assert_eq!(
        write_events.len(),
        P286A_EVENT_TOTAL,
        "★⑦ 事件总数必须复现【P286a】③ 的 {P286A_EVENT_TOTAL}——实际 {}",
        write_events.len()
    );
    assert_eq!(
        (n_activate, n_pass_after, n_pass_before),
        (P286A_ACTIVATE, P286A_PASS_AFTER, P286A_PASS_BEFORE),
        "★a/b/c 构成必须复现【P286a】③——实际 {n_activate}/{n_pass_after}/{n_pass_before}"
    );
    assert_eq!(
        n_fp, P286A_FP_TOTAL,
        "★写足迹必须复现【P286a】③ 的 {P286A_FP_TOTAL}——实际 {n_fp}"
    );
    assert_eq!(
        ev_with_fp, P286A_BOTH,
        "★「两者」必须复现 {P286A_BOTH}——实际 {ev_with_fp}"
    );
    assert_eq!(
        ev_without_fp, P286A_EV_ONLY,
        "★「仅事件」必须复现 {P286A_EV_ONLY}——实际 {ev_without_fp}"
    );
    assert_eq!(
        fp_without_ev, P286A_FP_ONLY,
        "★「仅足迹」必须复现 {P286A_FP_ONLY}——实际 {fp_without_ev}"
    );
    println!(
        "P287d ③ 交叉复算：⑦ 事件 {}（a {n_activate}／b {n_pass_after}／c {n_pass_before}）× x_velocity 足迹 {n_fp}；两者 {ev_with_fp}、仅事件 {ev_without_fp}、仅足迹 {fp_without_ev}——与【P286a】③／【P286b】③ 逐数同",
        write_events.len(),
    );
    let ev_only: Vec<(u32, usize)> = ev_set
        .iter()
        .filter(|k| !fp_set.contains(k))
        .copied()
        .collect();
    assert_eq!(
        ev_only.len(),
        P286A_EV_ONLY,
        "★仅事件样本必须 {P286A_EV_ONLY} 条——实际 {}",
        ev_only.len()
    );

    // —— ④ 槽接触表：hits 单遍——$510E 停点换 caller、add 侧 store 停点记（帧, 槽, pc, 字段, caller）——
    // 记录块 store 全是 `abs,X`：X＝槽号。每段 add 侧停点必在其 $510E 停点之后
    // （add 只能经 $510E 进入），caller 归属与【P285f】前一停机制同款。
    let site_pcs: BTreeSet<u16> = ADD_SITES.iter().map(|(pc, _, _)| *pc).collect();
    let mut current_caller = String::from("无");
    let mut slot_touches: Vec<(usize, u32, usize, u16, &'static str, String)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 == P_SHRAPNEL_ALLOC {
            let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
            let name = caller_name(caller_pc);
            current_caller = if name == "炸弹" {
                let kind = bomb_sources
                    .iter()
                    .find(|s| s.0 == hit.0)
                    .map(|s| s.2)
                    .unwrap_or("其他");
                format!("炸弹·{kind}")
            } else {
                name.to_string()
            };
        } else if site_pcs.contains(&hit.1) {
            let (_, base, field) = ADD_SITES.iter().find(|(pc, _, _)| *pc == hit.1).unwrap();
            let slot = hit.2 as usize;
            let target = base.wrapping_add(hit.2 as u16);
            assert!(
                slot < SHRAPNEL_SLOTS,
                "★停点 {:#06X} 的 X={} 不是槽号——abs,X 前提塌",
                hit.1,
                hit.2
            );
            assert!(
                (0x5850..0x58F8).contains(&target),
                "★停点 {:#06X} X={} 的目标 {target:#06X} 不在记录块——表或读法错",
                hit.1,
                hit.2
            );
            slot_touches.push((i, hit.0, slot, hit.1, field, current_caller.clone()));
        }
    }
    println!(
        "P287d ④ 槽接触表：add 侧 store 停点 {} 笔（330 笔 add 的逐笔落点）、hits 总停点 {}",
        slot_touches.len(),
        hits.len()
    );

    // —— ⑤ 13 条仅事件：槽级逐条点名 ——
    let mut kind_hist: BTreeMap<char, usize> = BTreeMap::new();
    let mut family_hist: BTreeMap<&str, usize> = BTreeMap::new();
    let mut n_xvel_zero = 0usize;
    let mut n_xvel_many = 0usize;
    for (case_no, &(f, slot)) in ev_only.iter().enumerate() {
        let kinds: Vec<u8> = write_events
            .iter()
            .filter(|e| e.0 == f && e.1 == slot)
            .map(|e| e.2)
            .collect();
        for &k in &kinds {
            *kind_hist.entry(k as char).or_insert(0) += 1;
        }
        let touches: Vec<&(usize, u32, usize, u16, &'static str, String)> = slot_touches
            .iter()
            .filter(|t| t.1 == f && t.2 == slot)
            .collect();
        assert!(
            !touches.is_empty(),
            "★第 {} 条 f{f} 槽 {slot}：没有任何 add 侧 store 落在它身上——【P286b】的帧级归因在槽级不成立，这是发现",
            case_no + 1
        );
        let xvel_sites: Vec<u16> = touches
            .iter()
            .filter(|t| XVEL_PCS.contains(&t.3))
            .map(|t| t.3)
            .collect();
        let n_xvel = xvel_sites.len();
        let n_status = touches.iter().filter(|t| t.3 == STATUS_PC).count();
        let n_pos = touches.iter().filter(|t| POS_PCS.contains(&t.3)).count();
        let callers: BTreeSet<&str> = touches.iter().map(|t| t.5.as_str()).collect();
        assert_eq!(
            callers.len(),
            1,
            "★第 {} 条 f{f} 槽 {slot}：槽级 caller 不唯一 {callers:?}——一笔一槽归因塌",
            case_no + 1
        );
        *family_hist
            .entry(callers.iter().next().unwrap())
            .or_insert(0) += 1;
        let pre = frames[f as usize].0[slot];
        let post = frames[f as usize].1[slot];
        assert_eq!(
            pre.x_velocity,
            post.x_velocity,
            "★第 {} 条按「仅事件」定义速度必未变",
            case_no + 1
        );
        if kinds.contains(&b'a') {
            assert!(
                n_status >= 1,
                "★第 {} 条 f{f} 槽 {slot} kind 'a'：status 抬升没有具名的 0x51A0——机械前提塌",
                case_no + 1
            );
        }
        let verdict = if n_xvel == 0 {
            "add 没碰 xvel——「同速重写」正名「add 未写 xvel」（槽级更精）"
        } else {
            "单笔 add 的 xvel 多笔净变零——【P286b】「多 add 抵消」排除（槽级单 add），逐笔同值留 P287e"
        };
        match n_xvel {
            0 => n_xvel_zero += 1,
            _ => n_xvel_many += 1,
        }
        println!(
            "  - 第 {} 条 f{f} 槽 {slot} kind {}：add 侧 {} 笔（xvel {n_xvel} 点 {xvel_sites:04X?}／status {n_status}／pos {n_pos}）、caller {callers:?} ⇒ {verdict}",
            case_no + 1,
            String::from_utf8(kinds).unwrap_or_else(|_| "?".to_string()),
            touches.len(),
        );
    }
    assert_eq!(
        kind_hist,
        BTreeMap::from([('a', 12), ('c', 1)]),
        "★kind 构成必须复现【P286b】的 a×12／c×1——实际 {kind_hist:?}"
    );
    assert_eq!(
        family_hist,
        BTreeMap::from([("飞行器被击", 13)]),
        "★13 条的槽级 add 必须全是飞行器被击（【P286b】「13 条同帧 add 全是飞行器被击」的槽级复现）——实际 {family_hist:?}"
    );
    println!(
        "P287d ⑤ 13 条槽级点名完成：xvel 零笔（add 未写 xvel）{n_xvel_zero} 条／多笔净变零 {n_xvel_many} 条；kind 构成 {kind_hist:?}；槽级 caller 全飞行器被击——帧级歧义 0 条例外，「多 add 抵消」说排除（每条都是单笔 add 写的）"
    );

    // —— ⑥ f10,132 同帧双 add：pc 级确认＋spray 观察 ——
    // 【P285f】「f10,132 同帧双 add（炸弹·引爆＋枪炸）」＋【P286c】引爆↔炸枪同帧因果。
    // 本批用停点表把这笔双 add 钉到 pc 级：两停 $510E、前一停各是 $6B2F（炸弹，经 $6A6F
    // 引爆路）与 $6C2D（枪炸，X=168 draw_gun_base 出口残值）。★观察（照实登记、不当强断言）：
    // 炸弹 add 与枪炸 add 的 $510E 调用各是一遍多槽 spray（同落 11 槽、各 206 笔 add 侧
    // store）——【P286a】「炸弹 add 写满全部 14 槽」的同形；两 spray 同槽集＝这些槽同帧收
    // 两笔 add（【P287c】盲区②同帧多 add 的实材料）。spray 的 ROM 机理（为何 add 调用铺满
    // 槽集）不在本批证明范围，留 P287e。
    let entry_idx: Vec<usize> = hits
        .iter()
        .enumerate()
        .filter(|(_, h)| h.0 == F_DOUBLE_ADD && h.1 == P_SHRAPNEL_ALLOC)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        entry_idx.len(),
        2,
        "★f{F_DOUBLE_ADD} 必须恰两停 $510E（【P285f】同帧双 add：炸弹·引爆＋枪炸）——实际 {}",
        entry_idx.len()
    );
    let mut add_events: Vec<(String, u8, usize, BTreeSet<usize>)> = Vec::new();
    for (k, &ei) in entry_idx.iter().enumerate() {
        let end = if k + 1 < entry_idx.len() {
            entry_idx[k + 1]
        } else {
            hits.len()
        };
        let my_touches: Vec<&(usize, u32, usize, u16, &'static str, String)> = slot_touches
            .iter()
            .filter(|t| t.0 >= ei && t.0 < end && t.1 == F_DOUBLE_ADD)
            .collect();
        assert!(
            !my_touches.is_empty(),
            "★f{F_DOUBLE_ADD} 第 {} 笔 add 没有任何 add 侧 store——归因塌",
            k + 1
        );
        let family = my_touches[0].5.clone();
        assert!(
            my_touches.iter().all(|t| t.5 == family),
            "★f{F_DOUBLE_ADD} 第 {} 笔 add 的 store caller 不一致——一笔一 caller 前提塌",
            k + 1
        );
        let slots: BTreeSet<usize> = my_touches.iter().map(|t| t.2).collect();
        add_events.push((family, hits[ei].2, my_touches.len(), slots));
    }
    let families: BTreeSet<&str> = add_events.iter().map(|e| e.0.as_str()).collect();
    assert_eq!(
        families,
        BTreeSet::from(["炸弹·引爆", "枪炸"]),
        "★f{F_DOUBLE_ADD} 双 add 的家族必须是炸弹·引爆＋枪炸（【P285f】/【P286c】）——实际 {families:?}"
    );
    let gun = add_events.iter().find(|e| e.0 == "枪炸").unwrap();
    let bomb = add_events.iter().find(|e| e.0 == "炸弹·引爆").unwrap();
    assert_eq!(
        gun.1, GUN_RESIDUE_X,
        "★枪炸 add 的 $510E 停 X 必须仍是 draw_gun_base 出口残值 {GUN_RESIDUE_X}（【P286b】互证）——实际 {}",
        gun.1
    );
    let shared: Vec<usize> = bomb
        .3
        .iter()
        .filter(|s| gun.3.contains(s))
        .copied()
        .collect();
    println!(
        "P287d ⑥ f{F_DOUBLE_ADD} 双 add pc 级确认：炸弹·引爆（$510E 停 X={}、add 侧 {} 笔 → {} 槽）＋枪炸（$510E 停 X={} 残值互证、add 侧 {} 笔 → {} 槽）；两 spray 共槽 {} 个（同帧多 add，【P287c】盲区②实材料）——spray 机理留 P287e",
        bomb.1,
        bomb.2,
        bomb.3.len(),
        gun.1,
        gun.2,
        gun.3.len(),
        shared.len()
    );

    // —— ⑦ 判定 ——
    println!(
        "★P287d 判定：13 条仅事件全部拿到槽级具名单笔 add（caller 全飞行器被击；xvel 零笔 {n_xvel_zero}／多笔净变零 {n_xvel_many}；kind a×12／c×1；0 条例外，「多 add 抵消」说排除——逐笔同值留 P287e），\
         f{F_DOUBLE_ADD} 双 add pc 级确认（炸弹·引爆＋枪炸、残值 X={GUN_RESIDUE_X} 互证；两 add 皆多槽 spray、共槽 {} 个＝同帧多 add 实材料）——\
         ① 线两处残余盲区（同速重写笔数／指纹链同帧多 add）在 ① 世界上都由逐写日志仪器闭合到槽级；【P287c】仪器两世界通用成立",
        shared.len()
    );
}

/// 【P287d】排队①线新兑现（逐笔 before/after——13 条同速重写的每一笔＋f10,132 spray 画像）——
/// 【P287d】把 13 条仅事件写到槽级具名单笔 add（caller 全飞行器被击、帧级歧义 0 例外），
/// 并把 f10,132 双 add 钉到 pc 级（炸弹·引爆 X=1＋枪炸 X=168 残值互证、两 spray 各 206 笔
/// 同落 11 槽）。两处都停在「每一笔 store 写了什么值」：【P287d】⑤ 的 xvel 多笔（2–7 笔）
/// 只证「单笔 add 多笔存储且帧界净变零」，逐笔同值（before==after）要逐笔仪器。本批把
/// 【P287c】的逐写日志仪器（26 枚具名记录 store、逐笔 before/after）搬上 ① 世界的骑乘：
/// 帧循环**镜像 [`bot_ride_frame`] 的驱动契约**（同律同键门、同 `game.tick`、同帧体步进
/// 契约——同一指令序列、同边界），世界同一性由【P285f】/【P286b】/【P287d】的 pin 逐字
/// 复验（死 10,231、写流 116 四槽账、add 330＋八家族＋seq/dump 双 FNV、ev/fp 交叉五数、
/// 仅事件 13 条）——任何一钉漂了，逐笔读数失去参照，测试当场红。
///
/// 三件事升级成**逐笔见证**：
/// ① 13 条的每笔 xvel store 的 before/after：同值重写（before==after）还是改动（!=）——
///    「同速重写」从帧端点推断升级成逐笔机械见证；
/// ② 跨仪器一致性：13 条的 add 侧笔数（11/12/12/34/…）与【P287d】⑤ 逐条对拍——
///    停点仪器与逐笔仪器在同一世界上必须数出同一批 store；
/// ③ f10,132 两 spray 的逐笔画像：各 206 笔的同值/改动构成、pc 直方图、跳过槽
///    {3,5,11} 的 pre 状态——spray 机理的观察材料（不当强断言）。
#[test]
#[ignore = "P287e 探针：① 世界逐笔日志（defused 整命骑＋逐指令步进，约 3~10 min）"]
fn p287e_the_per_store_log_on_the_first_world_names_every_stroke_of_the_thirteen_and_the_spray() {
    use crate::domain_shrapnel_write_log_tests::{site_table, ShrapnelWrite, SITES};

    const CAP: u32 = 20_000;
    const WATCH_W2: u16 = 12_388;
    const W2_DEATH: u32 = 10_231;
    const W2_WATCH_TOTAL: usize = 116;
    const SLOT_BOMB_ERASE: usize = 1;
    const SLOT_BOMB_DRAW: usize = 2;
    const SLOT_SHRAPNEL: usize = 3;
    const SLOT_SHELL_PIXEL: usize = 11;
    const N_BOMB_DRAW: usize = 2;
    const N_SHELL_PIXEL: usize = 28;
    const N_BOMB_ERASE: usize = 2;
    const N_SHRAPNEL: usize = 84;
    const P_SHELL_KILL: u16 = 0x6010;
    const P_SHELL_FX: u16 = 0x6013;
    const P_FX_ENTRY: u16 = 0x6B1D;
    const P_DETONATE_KILL: u16 = 0x6A6F;
    const P_BOMB_SHRAPNEL: u16 = 0x6B2F;
    const P_SHRAPNEL_ALLOC: u16 = 0x510E;
    const P_CALL_EXPLODE_PARA: u16 = 0x4D46;
    const P_CALL_SHRP_HIT_PARA_A: u16 = 0x553B;
    const P_CALL_SHRP_HIT_PARA_B: u16 = 0x5628;
    const P_CALL_PARA_SHOT: u16 = 0x6089;
    const P_CALL_FLIER_HIT: u16 = 0x690F;
    const P_CALL_EXPLODE_GUN: u16 = 0x6C2D;
    const P285F_SEQ_FNV: u64 = 0xa268c41a855406aa;
    const P285F_DUMP_FNV: u64 = 0x41bfd8e768021ea4;
    const P286A_EVENT_TOTAL: usize = 1_214;
    const P286A_ACTIVATE: usize = 1_149;
    const P286A_PASS_AFTER: usize = 0;
    const P286A_PASS_BEFORE: usize = 65;
    const P286A_FP_TOTAL: usize = 2_874;
    const P286A_BOTH: usize = 1_201;
    const P286A_EV_ONLY: usize = 13;
    const P286A_FP_ONLY: usize = 1_673;
    const F_DOUBLE_ADD: u32 = 10_132;
    const GUN_RESIDUE_X: u8 = 168;
    const XVEL_PCS: [u16; 4] = [0x51AA, 0x51C8, 0x51EB, 0x5230];
    const STATUS_PC: u16 = 0x51A0;
    /// 【P287d】⑤ 13 条的 add 侧停点笔数（跨仪器一致性 pin：停点仪器＝逐笔仪器）。
    const P287D_TOUCHES: [usize; 13] = [11, 12, 12, 34, 11, 11, 11, 11, 12, 10, 12, 12, 12];
    /// 【P287d】⑤ 13 条的 xvel 停点笔数。
    const P287D_XVEL_COUNTS: [usize; 13] = [2, 2, 3, 7, 2, 3, 3, 2, 3, 3, 2, 2, 2];
    /// 【P287d】⑥ f10,132 两 spray：各 206 笔、共槽 11。
    const P287D_SPRAY_TOUCHES: usize = 206;
    const P287D_SPRAY_SLOTS: usize = 11;

    /// FNV-1a 64——跨批校验和的尺（与算【P285f】原始读数的那把同尺）。
    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    /// 前一停点名成来源名（【P285f】／【P286b】／【P287d】同映射，历史名照登）。
    fn caller_name(pc: u16) -> &'static str {
        match pc {
            p if p == P_BOMB_SHRAPNEL => "炸弹",
            p if p == P_CALL_EXPLODE_PARA => "伞兵爆炸",
            p if p == P_CALL_SHRP_HIT_PARA_A => "破片打伞兵A",
            p if p == P_CALL_SHRP_HIT_PARA_B => "破片打伞兵B",
            p if p == P_CALL_PARA_SHOT => "伞兵被击",
            p if p == P_CALL_FLIER_HIT => "飞行器被击",
            p if p == P_CALL_EXPLODE_GUN => "枪炸",
            _ => "其他",
        }
    }

    // —— 骑乘：seed 0x0015、同律、defused；帧循环镜像 bot_ride_frame 的驱动契约 ——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0015);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    let boundary_pcs: [u16; 12] = [
        P_SHELL_KILL,
        P_SHELL_FX,
        P_FX_ENTRY,
        P_DETONATE_KILL,
        P_BOMB_SHRAPNEL,
        P_SHRAPNEL_ALLOC,
        P_CALL_EXPLODE_PARA,
        P_CALL_SHRP_HIT_PARA_A,
        P_CALL_SHRP_HIT_PARA_B,
        P_CALL_PARA_SHOT,
        P_CALL_FLIER_HIT,
        P_CALL_EXPLODE_GUN,
    ];
    let table = site_table();
    m.defuse_routines(true);
    game.arm_page_change_log();
    let mut writes: Vec<ShrapnelWrite> = Vec::new();
    let mut hits: Vec<(u32, u16, u8, u64)> = Vec::new();
    let mut watch_writes: Vec<(u32, u8, u8, usize)> = Vec::new();
    let mut frames: Vec<([Shrapnel; SHRAPNEL_SLOTS], [Shrapnel; SHRAPNEL_SLOTS])> = Vec::new();
    let mut frame = 0u32;
    let death = loop {
        let pre_shrapnel = game.snapshot().shrapnel;
        // —— bot_ride_frame 契约（AtRest、律驱动）：两个读者在策略动手前 ——
        let domain_view = BotView::from_snapshot(game.snapshot());
        let machine_view = BotView::from_snapshot(&m.domain_snapshot());
        assert_eq!(
            domain_view, machine_view,
            "frame {frame}: the two readers disagree about what the policy is allowed to see"
        );
        let key = match state.law {
            Some(law) => law(&domain_view, &mut history, latch.frame),
            None => unreachable!("P287e 骑乘是律驱动的"),
        };
        if let Some(key) = key {
            m.key_down(key);
            latch.issue(key);
            game.press_key(key);
        }
        let reading = m.device_readings();
        assert_eq!(
            reading,
            latch.input(),
            "frame {frame}: the device ports did not hand over the byte the latch predicts"
        );
        let board_num = m.domain_snapshot().paddle_num;
        let session_num = game.snapshot().paddle_num;
        assert_eq!(
            session_num, board_num,
            "frame {frame}: the session is about to read port {session_num} while the board's `$42DE` names port {board_num}"
        );
        let ran = game.tick(reading.paddle_count, reading.paddle_buttons);
        assert_eq!(
            ran.paddle_count, reading.paddle_count,
            "frame {frame}: the session derived a different count for its own port"
        );
        assert_eq!(
            ran.keyboard, reading.keyboard,
            "frame {frame}: the session's own latch answered a different keyboard byte"
        );
        assert_eq!(
            game.reseat_report(),
            None,
            "frame {frame}: the reseat cycle declined the frame (city edge or stop-row debt)"
        );
        assert_eq!(
            game.para_landing_debt(),
            None,
            "frame {frame}: the para pass declined the frame — a $4B04 landing read left the ground or the stop-row tables"
        );
        latch.advance();
        let spkr_before = m.bus.spkr;
        // —— 帧体步进：与 ride_frame_body_watched 同一指令序列、同边界；
        //    另记 26 枚具名 store 的逐笔 before/after 与 12 枚边界停点（含步号）——
        //    与【P287c】step_logged 同款结构（stop 条件 steps>0 ∧ 边界）。——
        let mut steps = 0u64;
        let pc = loop {
            let pc = m.cpu.pc;
            if steps > 0 && (pc == MAIN || pc == KEYLOOP) {
                break pc;
            }
            if boundary_pcs.contains(&pc) {
                hits.push((frame, pc, m.cpu.x, steps));
            }
            let idx = table[pc as usize];
            if idx >= 0 {
                let s = &SITES[idx as usize];
                let slot = m.cpu.x as usize;
                let target = s.abs.wrapping_add(m.cpu.x as u16);
                let before = m.ram()[target as usize];
                m.step();
                let after = m.ram()[target as usize];
                writes.push(ShrapnelWrite {
                    frame,
                    step: steps,
                    pc,
                    field: s.field,
                    routine: s.routine,
                    slot,
                    target,
                    before,
                    after,
                });
            } else {
                m.step();
            }
            steps += 1;
            assert!(
                steps < 4_000_000,
                "frame {frame}: no frame boundary in 4M steps"
            );
        };
        m.key_up();
        let spkr_delta = m.bus.spkr - spkr_before;
        let predicted = game
            .frame_sound()
            .expect("Game::tick ran a frame body, so the frame has a speaker axis")
            .spkr_reads();
        assert_eq!(
            spkr_delta, predicted,
            "frame {frame}: the board strobed the speaker {spkr_delta} times inside `MAIN` while the frame body predicted {predicted}"
        );
        for change in game.page().page_changes() {
            if change.addr == WATCH_W2 {
                watch_writes.push((frame, change.before, change.after, p252_slot(change.writer)));
            }
        }
        let post_shrapnel = game.snapshot().shrapnel;
        frames.push((pre_shrapnel, post_shrapnel));
        if pc != MAIN {
            assert_eq!(
                pc, KEYLOOP,
                "★defused 骑：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
            );
            break frame;
        }
        frame += 1;
        assert!(frame < CAP, "★defused 骑：这条命在 {CAP} 帧内没死");
    };

    // —— ① 世界 pin（【P287d】① 逐字同款）——
    assert_eq!(
        death, W2_DEATH,
        "★defused 骑死在 f{death} 不是 {W2_DEATH}——漏斗漂了，本批逐笔读数失去参照"
    );
    assert_eq!(
        frames.len(),
        (death + 1) as usize,
        "★帧账必须是 death+1（0..={death} 帧）——实际 {}",
        frames.len()
    );
    assert_eq!(
        watch_writes.len(),
        W2_WATCH_TOTAL,
        "★W2 对照骑 $3064 写流必须仍是 {W2_WATCH_TOTAL} 笔——漏斗漂了"
    );
    let n_bomb_draw = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .count();
    let n_shell_pixel = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHELL_PIXEL)
        .count();
    let n_bomb_erase = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_ERASE)
        .count();
    let shrap_writes: Vec<(u32, u8, u8)> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHRAPNEL)
        .map(|w| (w.0, w.1, w.2))
        .collect();
    let n_shrapnel = shrap_writes.len();
    assert_eq!(
        n_bomb_draw, N_BOMB_DRAW,
        "★BombDraw 必须仍是 {N_BOMB_DRAW} 笔"
    );
    assert_eq!(
        n_shell_pixel, N_SHELL_PIXEL,
        "★ShellPixel 必须仍是 {N_SHELL_PIXEL} 笔"
    );
    assert_eq!(
        n_bomb_erase, N_BOMB_ERASE,
        "★BombErase 必须仍是 {N_BOMB_ERASE} 笔"
    );
    assert_eq!(n_shrapnel, N_SHRAPNEL, "★Shrapnel 必须仍是 {N_SHRAPNEL} 笔");
    println!(
        "P287e ① 世界 pin：死 {death}／帧 {}／写流 {W2_WATCH_TOTAL} 笔＝BombDraw {n_bomb_draw}＋ShellPixel {n_shell_pixel}＋BombErase {n_bomb_erase}＋Shrapnel {n_shrapnel}；逐笔日志 {} 笔 store（26 枚具名点）",
        frames.len(),
        writes.len()
    );

    // —— ② add 全账＋八家族计数＋窗划分双 FNV（【P287d】② 逐字同款；hits 换成本批边界停点流）——
    let mut bomb_sources: Vec<(u32, u8, &'static str)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_BOMB_SHRAPNEL {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let kind: &'static str = if caller_pc == P_FX_ENTRY {
            "壳杀"
        } else if caller_pc == P_DETONATE_KILL {
            "引爆"
        } else {
            "其他"
        };
        bomb_sources.push((hit.0, hit.2, kind));
    }
    assert_eq!(
        bomb_sources.iter().filter(|s| s.2 == "其他").count(),
        0,
        "★每笔 $6B2F 都必须有观察集内的 caller（前一停 $6B1D 或 $6A6F）"
    );
    assert_eq!(
        bomb_sources.len(),
        7,
        "★炸弹 add 事件应恰 7 笔（壳杀 6＋引爆 1）"
    );
    let mut alloc_sources: Vec<(u32, String, u8)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_SHRAPNEL_ALLOC {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let name = caller_name(caller_pc);
        if name == "炸弹" {
            let kind = bomb_sources
                .iter()
                .find(|s| s.0 == hit.0)
                .map(|s| s.2)
                .unwrap_or("其他");
            alloc_sources.push((hit.0, format!("炸弹·{kind}"), hit.2));
        } else {
            alloc_sources.push((hit.0, name.to_string(), hit.2));
        }
    }
    let n_alloc = alloc_sources.len();
    assert_eq!(
        alloc_sources.iter().filter(|s| s.1 == "其他").count(),
        0,
        "★每笔 $510E 都必须有 ROM 名册内的 caller"
    );
    assert_eq!(
        n_alloc, 330,
        "★add 全账必须仍是 330 笔（【P285f】）——实际 {n_alloc}"
    );
    let mut family_counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, label, _) in &alloc_sources {
        *family_counts.entry(label.as_str()).or_insert(0) += 1;
    }
    let expected_family: BTreeMap<&str, usize> = BTreeMap::from([
        ("伞兵爆炸", 1),
        ("伞兵被击", 150),
        ("枪炸", 1),
        ("炸弹·壳杀", 6),
        ("炸弹·引爆", 1),
        ("破片打伞兵A", 11),
        ("破片打伞兵B", 9),
        ("飞行器被击", 151),
    ]);
    assert_eq!(
        family_counts, expected_family,
        "★家族计数漂了（实际 {family_counts:?}）"
    );
    let mut per_source: Vec<Vec<u32>> = vec![Vec::new(); n_alloc];
    let mut orphan_frames: Vec<u32> = Vec::new();
    for w in &shrap_writes {
        let mut owner: Option<usize> = None;
        for (si, src) in alloc_sources.iter().enumerate() {
            if src.0 <= w.0 {
                owner = Some(si);
            } else {
                break;
            }
        }
        match owner {
            Some(si) => per_source[si].push(w.0),
            None => orphan_frames.push(w.0),
        }
    }
    assert_eq!(
        orphan_frames.len(),
        0,
        "★每笔破片墨都必须落在某个 add 事件的窗内——孤笔 {orphan_frames:?}"
    );
    let mut seq: Vec<u8> = Vec::new();
    for ((src_frame, label, _), strokes) in alloc_sources.iter().zip(per_source.iter()) {
        seq.extend_from_slice(&src_frame.to_le_bytes());
        seq.extend_from_slice(label.as_bytes());
        seq.extend_from_slice(&(strokes.len() as u16).to_le_bytes());
    }
    let seq_fnv = fnv1a64(&seq);
    assert_eq!(
        seq_fnv, P285F_SEQ_FNV,
        "★add 账校验和与【P285f】原始读数不同（0x{seq_fnv:016x}）——本批不是同一个世界"
    );
    let dump: Vec<String> = shrap_writes
        .iter()
        .map(|(f, b, a)| format!("f{f}:{b:#04x}->{a:#04x}"))
        .collect();
    let dump_fnv = fnv1a64(dump.join(" ").as_bytes());
    assert_eq!(
        dump_fnv, P285F_DUMP_FNV,
        "★84 笔全清单校验和与【P285f】原始读数不同（0x{dump_fnv:016x}）"
    );
    println!(
        "P287e ② add 全账：{n_alloc} 笔＝炸弹 7（壳杀 6＋引爆 1）＋非炸弹 323；八家族逐数同；校验和 seq 0x{seq_fnv:016x}／dump 0x{dump_fnv:016x} 与【P285f】逐字同"
    );

    // —— ③ 写事件×写足迹复算（【P287d】③ 逐字同款）＋仅事件 13 条 ——
    let mut write_events: Vec<(u32, usize, u8)> = Vec::new();
    for (f, (pre_shrapnel, post_shrapnel)) in frames.iter().enumerate() {
        for i in 0..SHRAPNEL_SLOTS {
            let pre = &pre_shrapnel[i];
            let post = &post_shrapnel[i];
            if pre.status < 3 && post.status >= 3 {
                write_events.push((f as u32, i, b'a'));
            } else if pre.status >= 3 && post.status >= 3 {
                let mirror_synced = (post.old_x_column, post.old_y) == (pre.x_column, pre.y);
                let mirror_frozen =
                    (post.old_x_column, post.old_y) == (pre.old_x_column, pre.old_y);
                let new_moved = (post.x_column, post.y) != (pre.x_column, pre.y);
                if !mirror_synced && mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'b'));
                } else if !mirror_synced && !mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'c'));
                }
            }
        }
    }
    let n_activate = write_events.iter().filter(|e| e.2 == b'a').count();
    let n_pass_after = write_events.iter().filter(|e| e.2 == b'b').count();
    let n_pass_before = write_events.iter().filter(|e| e.2 == b'c').count();
    let mut fp: Vec<Vec<usize>> = vec![Vec::new(); frames.len()];
    for (f, (pre_shrapnel, post_shrapnel)) in frames.iter().enumerate() {
        for (i, (pre, post)) in pre_shrapnel.iter().zip(post_shrapnel.iter()).enumerate() {
            if pre.x_velocity != post.x_velocity {
                fp[f].push(i);
            }
        }
    }
    let n_fp: usize = fp.iter().map(|row| row.len()).sum();
    let ev_set: BTreeSet<(u32, usize)> = write_events.iter().map(|&(f, s, _)| (f, s)).collect();
    let fp_set: BTreeSet<(u32, usize)> = fp
        .iter()
        .enumerate()
        .flat_map(|(f, row)| row.iter().map(move |&slot| (f as u32, slot)))
        .collect();
    let ev_with_fp = ev_set.iter().filter(|k| fp_set.contains(k)).count();
    let ev_without_fp = ev_set.len() - ev_with_fp;
    let fp_without_ev = fp_set.len() - ev_with_fp;
    assert_eq!(
        write_events.len(),
        P286A_EVENT_TOTAL,
        "★⑦ 事件总数必须复现 {P286A_EVENT_TOTAL}——实际 {}",
        write_events.len()
    );
    assert_eq!(
        (n_activate, n_pass_after, n_pass_before),
        (P286A_ACTIVATE, P286A_PASS_AFTER, P286A_PASS_BEFORE),
        "★a/b/c 构成必须复现——实际 {n_activate}/{n_pass_after}/{n_pass_before}"
    );
    assert_eq!(
        n_fp, P286A_FP_TOTAL,
        "★写足迹必须复现 {P286A_FP_TOTAL}——实际 {n_fp}"
    );
    assert_eq!(ev_with_fp, P286A_BOTH, "★「两者」必须复现 {P286A_BOTH}");
    assert_eq!(
        ev_without_fp, P286A_EV_ONLY,
        "★「仅事件」必须复现 {P286A_EV_ONLY}——实际 {ev_without_fp}"
    );
    assert_eq!(
        fp_without_ev, P286A_FP_ONLY,
        "★「仅足迹」必须复现 {P286A_FP_ONLY}——实际 {fp_without_ev}"
    );
    let ev_only: Vec<(u32, usize)> = ev_set
        .iter()
        .filter(|k| !fp_set.contains(k))
        .copied()
        .collect();
    assert_eq!(
        ev_only.len(),
        P286A_EV_ONLY,
        "★仅事件样本必须 {P286A_EV_ONLY} 条——实际 {}",
        ev_only.len()
    );
    println!(
        "P287e ③ 交叉复算：事件 {}（a {n_activate}／b {n_pass_after}／c {n_pass_before}）× 足迹 {n_fp}；两者 {ev_with_fp}、仅事件 {ev_without_fp}、仅足迹 {fp_without_ev}——逐数同",
        write_events.len(),
    );

    // —— ④ 13 条逐笔：每笔 add 侧 store 的 before/after（跨仪器 pin＝【P287d】⑤ 笔数）——
    // $510E 入口按帧分组（步号升序）；一笔 add 侧 store 的 owner＝同帧内步号 ≤ 它的
    // 最大入口（add 只能经 $510E 进入，同帧两入口之间无嵌套）。
    let mut entries_by_frame: BTreeMap<u32, Vec<(u64, u8)>> = BTreeMap::new();
    for &(f, pc, x, step) in &hits {
        if pc == P_SHRAPNEL_ALLOC {
            entries_by_frame.entry(f).or_default().push((step, x));
        }
    }
    let mut total_xvel = 0usize;
    let mut total_xvel_same = 0usize;
    let mut all_same_cases = 0usize;
    for (case_no, &(f, slot)) in ev_only.iter().enumerate() {
        let case_writes: Vec<&ShrapnelWrite> = writes
            .iter()
            .filter(|w| w.frame == f && w.slot == slot && w.routine == "add")
            .collect();
        assert_eq!(
            case_writes.len(),
            P287D_TOUCHES[case_no],
            "★第 {} 条 f{f} 槽 {slot}：逐笔仪器数出 {} 笔 add 侧 store，【P287d】⑤ 停点仪器是 {} 笔——两仪器在同一世界上不一致，这是发现",
            case_no + 1,
            case_writes.len(),
            P287D_TOUCHES[case_no]
        );
        let entries = entries_by_frame
            .get(&f)
            .unwrap_or_else(|| panic!("★第 {} 条 f{f}：帧内没有 $510E 入口——归因塌", case_no + 1));
        let owners: BTreeSet<usize> = case_writes
            .iter()
            .map(|w| {
                let mut owner = None;
                for (i, &(s0, _)) in entries.iter().enumerate() {
                    if s0 <= w.step {
                        owner = Some(i);
                    } else {
                        break;
                    }
                }
                owner.unwrap_or_else(|| {
                    panic!(
                        "★第 {} 条 f{f} 槽 {slot} step {}：没有任何 $510E 入口在它之前——归因塌",
                        case_no + 1,
                        w.step
                    )
                })
            })
            .collect();
        assert_eq!(
            owners.len(),
            1,
            "★第 {} 条 f{f} 槽 {slot}：add 侧 store 跨 {} 个 $510E 入口 {owners:?}——【P287d】「单笔 add」在逐笔仪器下塌了，这是发现",
            case_no + 1,
            owners.len()
        );
        let owner = *owners.iter().next().unwrap();
        let (entry_step, entry_x) = entries[owner];
        let xvel_ws: Vec<&&ShrapnelWrite> = case_writes
            .iter()
            .filter(|w| XVEL_PCS.contains(&w.pc))
            .collect();
        assert_eq!(
            xvel_ws.len(),
            P287D_XVEL_COUNTS[case_no],
            "★第 {} 条 f{f} 槽 {slot}：xvel 笔数 {}≠【P287d】⑤ 的 {}——仪器不一致",
            case_no + 1,
            xvel_ws.len(),
            P287D_XVEL_COUNTS[case_no]
        );
        let n_same = xvel_ws.iter().filter(|w| w.before == w.after).count();
        let n_status = case_writes.iter().filter(|w| w.pc == STATUS_PC).count();
        let kinds: Vec<u8> = write_events
            .iter()
            .filter(|e| e.0 == f && e.1 == slot)
            .map(|e| e.2)
            .collect();
        if kinds.contains(&b'a') {
            assert!(
                n_status >= 1,
                "★第 {} 条 f{f} 槽 {slot}：kind 'a' 没有具名的 {STATUS_PC:#06X} status store——机械前提塌",
                case_no + 1
            );
        }
        total_xvel += xvel_ws.len();
        total_xvel_same += n_same;
        if n_same == xvel_ws.len() {
            all_same_cases += 1;
        }
        println!(
            "  - 第 {} 条 f{f} 槽 {slot} kind {}：add#{owner}（$510E 入口 step {entry_step}、入口 X={entry_x}）add 侧 {} 笔＝xvel {}（同值 {n_same}／改动 {}）＋status {n_status}——{}",
            case_no + 1,
            String::from_utf8(kinds).unwrap_or_else(|_| "?".to_string()),
            case_writes.len(),
            xvel_ws.len(),
            xvel_ws.len() - n_same,
            if n_same == xvel_ws.len() {
                "逐笔全同值——「同速重写」逐笔成立"
            } else {
                "有改动笔——逐笔画像见下"
            },
        );
        for w in xvel_ws {
            println!(
                "      xvel @{:#06X} step {}：{:#04x} -> {:#04x}（{}）",
                w.pc,
                w.step,
                w.before,
                w.after,
                if w.before == w.after {
                    "同值"
                } else {
                    "改动"
                }
            );
        }
    }
    println!(
        "P287e ④ 13 条逐笔完成：xvel 共 {total_xvel} 笔＝同值 {total_xvel_same}／改动 {}；逐笔全同值 {} 条；add 侧笔数与【P287d】⑤ 逐条一致（跨仪器一致）",
        total_xvel - total_xvel_same,
        all_same_cases
    );

    // —— ⑤ f10,132 双 add：两 spray 的逐笔画像（跨仪器 pin＝【P287d】⑥ 的 206 笔／11 槽）——
    let double_entries = entries_by_frame
        .get(&F_DOUBLE_ADD)
        .unwrap_or_else(|| panic!("★f{F_DOUBLE_ADD} 帧内没有 $510E 入口"));
    assert_eq!(
        double_entries.len(),
        2,
        "★f{F_DOUBLE_ADD} 必须恰两停 $510E（【P285f】同帧双 add）——实际 {}",
        double_entries.len()
    );
    let mut spray_slots: Vec<BTreeSet<usize>> = Vec::new();
    let mut spray_same: Vec<usize> = Vec::new();
    let mut spray_total: Vec<usize> = Vec::new();
    for (k, &(s0, _)) in double_entries.iter().enumerate() {
        let s1 = if k + 1 < double_entries.len() {
            double_entries[k + 1].0
        } else {
            u64::MAX
        };
        let call_writes: Vec<&ShrapnelWrite> = writes
            .iter()
            .filter(|w| {
                w.frame == F_DOUBLE_ADD && w.routine == "add" && w.step >= s0 && w.step < s1
            })
            .collect();
        let slots: BTreeSet<usize> = call_writes.iter().map(|w| w.slot).collect();
        let n_same = call_writes.iter().filter(|w| w.before == w.after).count();
        let mut pc_hist: BTreeMap<u16, usize> = BTreeMap::new();
        for w in &call_writes {
            *pc_hist.entry(w.pc).or_insert(0) += 1;
        }
        let mut field_hist: BTreeMap<(&'static str, bool), usize> = BTreeMap::new();
        for w in &call_writes {
            *field_hist
                .entry((w.field, w.before == w.after))
                .or_insert(0) += 1;
        }
        let family = alloc_sources
            .iter()
            .filter(|(af, _, _)| *af == F_DOUBLE_ADD)
            .nth(k)
            .map(|(_, label, _)| label.as_str())
            .unwrap_or("未知");
        spray_slots.push(slots.clone());
        spray_same.push(n_same);
        spray_total.push(call_writes.len());
        println!(
            "  - spray #{}（{family}、$510E 入口 step {s0}）：add 侧 {} 笔＝同值 {n_same}／改动 {}；落 {} 槽 {slots:?}；pc 直方图 {:?}",
            k + 1,
            call_writes.len(),
            call_writes.len() - n_same,
            slots.len(),
            pc_hist
        );
        println!("      字段×同值构成：{field_hist:?}");
        assert_eq!(
            call_writes.len(),
            P287D_SPRAY_TOUCHES,
            "★spray #{} 笔数 {}≠【P287d】⑥ 的 {}——仪器不一致，这是发现",
            k + 1,
            call_writes.len(),
            P287D_SPRAY_TOUCHES
        );
        assert_eq!(
            slots.len(),
            P287D_SPRAY_SLOTS,
            "★spray #{} 槽数 {}≠【P287d】⑥ 的 {}——仪器不一致",
            k + 1,
            slots.len(),
            P287D_SPRAY_SLOTS
        );
    }
    assert_eq!(
        spray_slots[0], spray_slots[1],
        "★两 spray 的槽集必须相同（【P287d】⑥ 共槽 11）"
    );
    let shared: Vec<usize> = spray_slots[0].iter().copied().collect();
    let skipped: Vec<usize> = (0..SHRAPNEL_SLOTS)
        .filter(|s| !shared.contains(s))
        .collect();
    let pre = &frames[F_DOUBLE_ADD as usize].0;
    for &s in &skipped {
        let p = &pre[s];
        println!(
            "  - 跳过槽 {s}：pre status={} xvel={} yvel={} x={} y={} old_status={}",
            p.status, p.x_velocity, p.y_velocity, p.x_column, p.y, p.old_status
        );
    }
    let gun_entry_x = {
        let gun_hit = hits
            .iter()
            .find(|h| h.0 == F_DOUBLE_ADD && h.1 == P_SHRAPNEL_ALLOC && h.2 == GUN_RESIDUE_X)
            .expect("★枪炸 add 的 $510E 停 X 必须是残值 168（【P286b】互证）");
        gun_hit.2
    };
    println!(
        "P287e ⑤ f{F_DOUBLE_ADD} 双 spray：各 {} 笔（同值 {}／{}）同落 {} 槽 {shared:?}；跳过槽 {skipped:?}；枪炸入口 X={gun_entry_x} 残值互证",
        spray_total[0],
        spray_same[0],
        spray_total[0] - spray_same[0],
        shared.len()
    );

    // —— ⑥ 判定 ——
    println!(
        "★P287e 判定：13 条仅事件的 xvel 逐笔见证完成——xvel 共 {total_xvel} 笔＝同值 {total_xvel_same}／改动 {}，逐笔全同值 {all_same_cases}/13 条；\
         跨仪器一致（add 侧笔数与【P287d】⑤ 逐条同）；f{F_DOUBLE_ADD} 两 spray 各 {} 笔（同值 {}／{}）同落 {} 槽、跳过槽 {skipped:?}——\
         【P287c】逐写仪器在 ① 世界成立，世界 pin（死帧／写流／add 账／双 FNV／ev-fp 交叉）逐字复验",
        total_xvel - total_xvel_same,
        spray_total[0],
        spray_same[0],
        spray_total[0] - spray_same[0],
        shared.len()
    );
}

/// 【P287f】排队①兑现（13 条链的前 writer 闭合＋add 内重访实锤）——P287f 用纯反汇编证了
/// 「旧值＝±W＋C（C＝8×飞行器横速、W＝RNG&vel_mask）」的算术恒等式（13/13 闭合），但留下
/// 两件事没证：① 前 writer 是谁——旧值是不是同速飞行器的 add 留的（同 C？同带号 W？RNG
/// 为何重访同一值？）；② 第 4 条 f3240 槽 8 的真实结构——P287f 台账写成「同帧 3 add」，
/// 而【P287e】的 owner 单入口断言（全 13 条 add 侧 store 归一个 $510E 入口）已经通过：
/// 真相只能是**同 add 的 3 遍重访**——扫描预算尽回卷＋status<3（frag_type∈{1,2}）的槽
/// 对后续 fragment 仍是「空槽」，一笔 add 可以多次写同一槽。
/// 本批把逐笔仪器再搬上 ① 世界的骑乘：每枚 $51AA 抽 W 点快照 $42E4/$42E5；13 条链每条
/// 找出前 writer P（时序上紧邻 N 之前的那笔 add 侧 xvel store 所属的 add），逐笔画像
/// （C_P/C_N、带号 W、caller 归因、RNG 同余）；再把 f10,132 两 spray 的 16 枚 status
/// 按槽分解——重访槽＝「status<3 可复用」机理的直接证据。世界 pin（死帧／写流／add 账／
/// 双 FNV／ev-fp 交叉五数／仅事件 13 条）逐字复验作守卫。
#[test]
#[ignore = "P287g 探针：① 世界前 writer 闭合（defused 整命骑＋逐指令步进，约 3~10 min）"]
fn p287g_the_previous_writer_closure_of_the_thirteen_chains_and_the_intra_add_revisit() {
    use crate::domain_shrapnel_write_log_tests::{site_table, ShrapnelWrite, SITES};

    const CAP: u32 = 20_000;
    const WATCH_W2: u16 = 12_388;
    const W2_DEATH: u32 = 10_231;
    const W2_WATCH_TOTAL: usize = 116;
    const SLOT_BOMB_ERASE: usize = 1;
    const SLOT_BOMB_DRAW: usize = 2;
    const SLOT_SHRAPNEL: usize = 3;
    const SLOT_SHELL_PIXEL: usize = 11;
    const N_BOMB_DRAW: usize = 2;
    const N_SHELL_PIXEL: usize = 28;
    const N_BOMB_ERASE: usize = 2;
    const N_SHRAPNEL: usize = 84;
    const P_SHELL_KILL: u16 = 0x6010;
    const P_SHELL_FX: u16 = 0x6013;
    const P_FX_ENTRY: u16 = 0x6B1D;
    const P_DETONATE_KILL: u16 = 0x6A6F;
    const P_BOMB_SHRAPNEL: u16 = 0x6B2F;
    const P_SHRAPNEL_ALLOC: u16 = 0x510E;
    const P_CALL_EXPLODE_PARA: u16 = 0x4D46;
    const P_CALL_SHRP_HIT_PARA_A: u16 = 0x553B;
    const P_CALL_SHRP_HIT_PARA_B: u16 = 0x5628;
    const P_CALL_PARA_SHOT: u16 = 0x6089;
    const P_CALL_FLIER_HIT: u16 = 0x690F;
    const P_CALL_EXPLODE_GUN: u16 = 0x6C2D;
    const P285F_SEQ_FNV: u64 = 0xa268c41a855406aa;
    const P285F_DUMP_FNV: u64 = 0x41bfd8e768021ea4;
    const P286A_EVENT_TOTAL: usize = 1_214;
    const P286A_ACTIVATE: usize = 1_149;
    const P286A_PASS_AFTER: usize = 0;
    const P286A_PASS_BEFORE: usize = 65;
    const P286A_FP_TOTAL: usize = 2_874;
    const P286A_BOTH: usize = 1_201;
    const P286A_EV_ONLY: usize = 13;
    const P286A_FP_ONLY: usize = 1_673;
    const F_DOUBLE_ADD: u32 = 10_132;
    const GUN_RESIDUE_X: u8 = 168;
    const XVEL_PCS: [u16; 4] = [0x51AA, 0x51C8, 0x51EB, 0x5230];
    const STATUS_PC: u16 = 0x51A0;
    /// 【P287d】⑤ 13 条的 add 侧停点笔数（跨仪器一致性 pin：停点仪器＝逐笔仪器）。
    const P287D_TOUCHES: [usize; 13] = [11, 12, 12, 34, 11, 11, 11, 11, 12, 10, 12, 12, 12];
    /// 【P287d】⑤ 13 条的 xvel 停点笔数。
    const P287D_XVEL_COUNTS: [usize; 13] = [2, 2, 3, 7, 2, 3, 3, 2, 3, 3, 2, 2, 2];
    /// 【P287d】⑥ f10,132 两 spray：各 206 笔、共槽 11。
    const P287D_SPRAY_TOUCHES: usize = 206;
    const P287D_SPRAY_SLOTS: usize = 11;
    /// $51AA＝抽 W 点（xvel←RNG&mask）；$5230＝继承加（xvel←$52EB+xvel）。
    const W_DRAW_PC: u16 = 0x51AA;
    const C_ADD_PC: u16 = 0x5230;

    /// FNV-1a 64——跨批校验和的尺（与算【P285f】原始读数的那把同尺）。
    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    /// 前一停点名成来源名（【P285f】／【P286b】／【P287d】同映射，历史名照登）。
    fn caller_name(pc: u16) -> &'static str {
        match pc {
            p if p == P_BOMB_SHRAPNEL => "炸弹",
            p if p == P_CALL_EXPLODE_PARA => "伞兵爆炸",
            p if p == P_CALL_SHRP_HIT_PARA_A => "破片打伞兵A",
            p if p == P_CALL_SHRP_HIT_PARA_B => "破片打伞兵B",
            p if p == P_CALL_PARA_SHOT => "伞兵被击",
            p if p == P_CALL_FLIER_HIT => "飞行器被击",
            p if p == P_CALL_EXPLODE_GUN => "枪炸",
            _ => "其他",
        }
    }

    // —— 骑乘：seed 0x0015、同律、defused；帧循环镜像 bot_ride_frame 的驱动契约 ——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0015);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    let boundary_pcs: [u16; 12] = [
        P_SHELL_KILL,
        P_SHELL_FX,
        P_FX_ENTRY,
        P_DETONATE_KILL,
        P_BOMB_SHRAPNEL,
        P_SHRAPNEL_ALLOC,
        P_CALL_EXPLODE_PARA,
        P_CALL_SHRP_HIT_PARA_A,
        P_CALL_SHRP_HIT_PARA_B,
        P_CALL_PARA_SHOT,
        P_CALL_FLIER_HIT,
        P_CALL_EXPLODE_GUN,
    ];
    let table = site_table();
    m.defuse_routines(true);
    game.arm_page_change_log();
    let mut writes: Vec<ShrapnelWrite> = Vec::new();
    let mut rng_snaps: Vec<(u32, u64, usize, u8, u8)> = Vec::new();
    let mut hits: Vec<(u32, u16, u8, u64)> = Vec::new();
    let mut watch_writes: Vec<(u32, u8, u8, usize)> = Vec::new();
    let mut frames: Vec<([Shrapnel; SHRAPNEL_SLOTS], [Shrapnel; SHRAPNEL_SLOTS])> = Vec::new();
    let mut frame = 0u32;
    let death = loop {
        let pre_shrapnel = game.snapshot().shrapnel;
        // —— bot_ride_frame 契约（AtRest、律驱动）：两个读者在策略动手前 ——
        let domain_view = BotView::from_snapshot(game.snapshot());
        let machine_view = BotView::from_snapshot(&m.domain_snapshot());
        assert_eq!(
            domain_view, machine_view,
            "frame {frame}: the two readers disagree about what the policy is allowed to see"
        );
        let key = match state.law {
            Some(law) => law(&domain_view, &mut history, latch.frame),
            None => unreachable!("P287e 骑乘是律驱动的"),
        };
        if let Some(key) = key {
            m.key_down(key);
            latch.issue(key);
            game.press_key(key);
        }
        let reading = m.device_readings();
        assert_eq!(
            reading,
            latch.input(),
            "frame {frame}: the device ports did not hand over the byte the latch predicts"
        );
        let board_num = m.domain_snapshot().paddle_num;
        let session_num = game.snapshot().paddle_num;
        assert_eq!(
            session_num, board_num,
            "frame {frame}: the session is about to read port {session_num} while the board's `$42DE` names port {board_num}"
        );
        let ran = game.tick(reading.paddle_count, reading.paddle_buttons);
        assert_eq!(
            ran.paddle_count, reading.paddle_count,
            "frame {frame}: the session derived a different count for its own port"
        );
        assert_eq!(
            ran.keyboard, reading.keyboard,
            "frame {frame}: the session's own latch answered a different keyboard byte"
        );
        assert_eq!(
            game.reseat_report(),
            None,
            "frame {frame}: the reseat cycle declined the frame (city edge or stop-row debt)"
        );
        assert_eq!(
            game.para_landing_debt(),
            None,
            "frame {frame}: the para pass declined the frame — a $4B04 landing read left the ground or the stop-row tables"
        );
        latch.advance();
        let spkr_before = m.bus.spkr;
        // —— 帧体步进：与 ride_frame_body_watched 同一指令序列、同边界；
        //    另记 26 枚具名 store 的逐笔 before/after 与 12 枚边界停点（含步号）——
        //    与【P287c】step_logged 同款结构（stop 条件 steps>0 ∧ 边界）。——
        let mut steps = 0u64;
        let pc = loop {
            let pc = m.cpu.pc;
            if steps > 0 && (pc == MAIN || pc == KEYLOOP) {
                break pc;
            }
            if boundary_pcs.contains(&pc) {
                hits.push((frame, pc, m.cpu.x, steps));
            }
            let idx = table[pc as usize];
            if idx >= 0 {
                let s = &SITES[idx as usize];
                let slot = m.cpu.x as usize;
                let target = s.abs.wrapping_add(m.cpu.x as u16);
                let before = m.ram()[target as usize];
                m.step();
                let after = m.ram()[target as usize];
                writes.push(ShrapnelWrite {
                    frame,
                    step: steps,
                    pc,
                    field: s.field,
                    routine: s.routine,
                    slot,
                    target,
                    before,
                    after,
                });
                if pc == W_DRAW_PC {
                    rng_snaps.push((frame, steps, slot, m.ram()[0x42E4], m.ram()[0x42E5]));
                }
            } else {
                m.step();
            }
            steps += 1;
            assert!(
                steps < 4_000_000,
                "frame {frame}: no frame boundary in 4M steps"
            );
        };
        m.key_up();
        let spkr_delta = m.bus.spkr - spkr_before;
        let predicted = game
            .frame_sound()
            .expect("Game::tick ran a frame body, so the frame has a speaker axis")
            .spkr_reads();
        assert_eq!(
            spkr_delta, predicted,
            "frame {frame}: the board strobed the speaker {spkr_delta} times inside `MAIN` while the frame body predicted {predicted}"
        );
        for change in game.page().page_changes() {
            if change.addr == WATCH_W2 {
                watch_writes.push((frame, change.before, change.after, p252_slot(change.writer)));
            }
        }
        let post_shrapnel = game.snapshot().shrapnel;
        frames.push((pre_shrapnel, post_shrapnel));
        if pc != MAIN {
            assert_eq!(
                pc, KEYLOOP,
                "★defused 骑：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
            );
            break frame;
        }
        frame += 1;
        assert!(frame < CAP, "★defused 骑：这条命在 {CAP} 帧内没死");
    };

    // —— ① 世界 pin（【P287d】① 逐字同款）——
    assert_eq!(
        death, W2_DEATH,
        "★defused 骑死在 f{death} 不是 {W2_DEATH}——漏斗漂了，本批逐笔读数失去参照"
    );
    assert_eq!(
        frames.len(),
        (death + 1) as usize,
        "★帧账必须是 death+1（0..={death} 帧）——实际 {}",
        frames.len()
    );
    assert_eq!(
        watch_writes.len(),
        W2_WATCH_TOTAL,
        "★W2 对照骑 $3064 写流必须仍是 {W2_WATCH_TOTAL} 笔——漏斗漂了"
    );
    let n_bomb_draw = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .count();
    let n_shell_pixel = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHELL_PIXEL)
        .count();
    let n_bomb_erase = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_ERASE)
        .count();
    let shrap_writes: Vec<(u32, u8, u8)> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHRAPNEL)
        .map(|w| (w.0, w.1, w.2))
        .collect();
    let n_shrapnel = shrap_writes.len();
    assert_eq!(
        n_bomb_draw, N_BOMB_DRAW,
        "★BombDraw 必须仍是 {N_BOMB_DRAW} 笔"
    );
    assert_eq!(
        n_shell_pixel, N_SHELL_PIXEL,
        "★ShellPixel 必须仍是 {N_SHELL_PIXEL} 笔"
    );
    assert_eq!(
        n_bomb_erase, N_BOMB_ERASE,
        "★BombErase 必须仍是 {N_BOMB_ERASE} 笔"
    );
    assert_eq!(n_shrapnel, N_SHRAPNEL, "★Shrapnel 必须仍是 {N_SHRAPNEL} 笔");
    println!(
        "P287g ① 世界 pin：死 {death}／帧 {}／写流 {W2_WATCH_TOTAL} 笔＝BombDraw {n_bomb_draw}＋ShellPixel {n_shell_pixel}＋BombErase {n_bomb_erase}＋Shrapnel {n_shrapnel}；逐笔日志 {} 笔 store（26 枚具名点）",
        frames.len(),
        writes.len()
    );

    // —— ② add 全账＋八家族计数＋窗划分双 FNV（【P287d】② 逐字同款；hits 换成本批边界停点流）——
    let mut bomb_sources: Vec<(u32, u8, &'static str)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_BOMB_SHRAPNEL {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let kind: &'static str = if caller_pc == P_FX_ENTRY {
            "壳杀"
        } else if caller_pc == P_DETONATE_KILL {
            "引爆"
        } else {
            "其他"
        };
        bomb_sources.push((hit.0, hit.2, kind));
    }
    assert_eq!(
        bomb_sources.iter().filter(|s| s.2 == "其他").count(),
        0,
        "★每笔 $6B2F 都必须有观察集内的 caller（前一停 $6B1D 或 $6A6F）"
    );
    assert_eq!(
        bomb_sources.len(),
        7,
        "★炸弹 add 事件应恰 7 笔（壳杀 6＋引爆 1）"
    );
    let mut alloc_sources: Vec<(u32, String, u8)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_SHRAPNEL_ALLOC {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let name = caller_name(caller_pc);
        if name == "炸弹" {
            let kind = bomb_sources
                .iter()
                .find(|s| s.0 == hit.0)
                .map(|s| s.2)
                .unwrap_or("其他");
            alloc_sources.push((hit.0, format!("炸弹·{kind}"), hit.2));
        } else {
            alloc_sources.push((hit.0, name.to_string(), hit.2));
        }
    }
    let n_alloc = alloc_sources.len();
    assert_eq!(
        alloc_sources.iter().filter(|s| s.1 == "其他").count(),
        0,
        "★每笔 $510E 都必须有 ROM 名册内的 caller"
    );
    assert_eq!(
        n_alloc, 330,
        "★add 全账必须仍是 330 笔（【P285f】）——实际 {n_alloc}"
    );
    let mut family_counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, label, _) in &alloc_sources {
        *family_counts.entry(label.as_str()).or_insert(0) += 1;
    }
    let expected_family: BTreeMap<&str, usize> = BTreeMap::from([
        ("伞兵爆炸", 1),
        ("伞兵被击", 150),
        ("枪炸", 1),
        ("炸弹·壳杀", 6),
        ("炸弹·引爆", 1),
        ("破片打伞兵A", 11),
        ("破片打伞兵B", 9),
        ("飞行器被击", 151),
    ]);
    assert_eq!(
        family_counts, expected_family,
        "★家族计数漂了（实际 {family_counts:?}）"
    );
    let mut per_source: Vec<Vec<u32>> = vec![Vec::new(); n_alloc];
    let mut orphan_frames: Vec<u32> = Vec::new();
    for w in &shrap_writes {
        let mut owner: Option<usize> = None;
        for (si, src) in alloc_sources.iter().enumerate() {
            if src.0 <= w.0 {
                owner = Some(si);
            } else {
                break;
            }
        }
        match owner {
            Some(si) => per_source[si].push(w.0),
            None => orphan_frames.push(w.0),
        }
    }
    assert_eq!(
        orphan_frames.len(),
        0,
        "★每笔破片墨都必须落在某个 add 事件的窗内——孤笔 {orphan_frames:?}"
    );
    let mut seq: Vec<u8> = Vec::new();
    for ((src_frame, label, _), strokes) in alloc_sources.iter().zip(per_source.iter()) {
        seq.extend_from_slice(&src_frame.to_le_bytes());
        seq.extend_from_slice(label.as_bytes());
        seq.extend_from_slice(&(strokes.len() as u16).to_le_bytes());
    }
    let seq_fnv = fnv1a64(&seq);
    assert_eq!(
        seq_fnv, P285F_SEQ_FNV,
        "★add 账校验和与【P285f】原始读数不同（0x{seq_fnv:016x}）——本批不是同一个世界"
    );
    let dump: Vec<String> = shrap_writes
        .iter()
        .map(|(f, b, a)| format!("f{f}:{b:#04x}->{a:#04x}"))
        .collect();
    let dump_fnv = fnv1a64(dump.join(" ").as_bytes());
    assert_eq!(
        dump_fnv, P285F_DUMP_FNV,
        "★84 笔全清单校验和与【P285f】原始读数不同（0x{dump_fnv:016x}）"
    );
    println!(
        "P287g ② add 全账：{n_alloc} 笔＝炸弹 7（壳杀 6＋引爆 1）＋非炸弹 323；八家族逐数同；校验和 seq 0x{seq_fnv:016x}／dump 0x{dump_fnv:016x} 与【P285f】逐字同"
    );

    // —— ③ 写事件×写足迹复算（【P287d】③ 逐字同款）＋仅事件 13 条 ——
    let mut write_events: Vec<(u32, usize, u8)> = Vec::new();
    for (f, (pre_shrapnel, post_shrapnel)) in frames.iter().enumerate() {
        for i in 0..SHRAPNEL_SLOTS {
            let pre = &pre_shrapnel[i];
            let post = &post_shrapnel[i];
            if pre.status < 3 && post.status >= 3 {
                write_events.push((f as u32, i, b'a'));
            } else if pre.status >= 3 && post.status >= 3 {
                let mirror_synced = (post.old_x_column, post.old_y) == (pre.x_column, pre.y);
                let mirror_frozen =
                    (post.old_x_column, post.old_y) == (pre.old_x_column, pre.old_y);
                let new_moved = (post.x_column, post.y) != (pre.x_column, pre.y);
                if !mirror_synced && mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'b'));
                } else if !mirror_synced && !mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'c'));
                }
            }
        }
    }
    let n_activate = write_events.iter().filter(|e| e.2 == b'a').count();
    let n_pass_after = write_events.iter().filter(|e| e.2 == b'b').count();
    let n_pass_before = write_events.iter().filter(|e| e.2 == b'c').count();
    let mut fp: Vec<Vec<usize>> = vec![Vec::new(); frames.len()];
    for (f, (pre_shrapnel, post_shrapnel)) in frames.iter().enumerate() {
        for (i, (pre, post)) in pre_shrapnel.iter().zip(post_shrapnel.iter()).enumerate() {
            if pre.x_velocity != post.x_velocity {
                fp[f].push(i);
            }
        }
    }
    let n_fp: usize = fp.iter().map(|row| row.len()).sum();
    let ev_set: BTreeSet<(u32, usize)> = write_events.iter().map(|&(f, s, _)| (f, s)).collect();
    let fp_set: BTreeSet<(u32, usize)> = fp
        .iter()
        .enumerate()
        .flat_map(|(f, row)| row.iter().map(move |&slot| (f as u32, slot)))
        .collect();
    let ev_with_fp = ev_set.iter().filter(|k| fp_set.contains(k)).count();
    let ev_without_fp = ev_set.len() - ev_with_fp;
    let fp_without_ev = fp_set.len() - ev_with_fp;
    assert_eq!(
        write_events.len(),
        P286A_EVENT_TOTAL,
        "★⑦ 事件总数必须复现 {P286A_EVENT_TOTAL}——实际 {}",
        write_events.len()
    );
    assert_eq!(
        (n_activate, n_pass_after, n_pass_before),
        (P286A_ACTIVATE, P286A_PASS_AFTER, P286A_PASS_BEFORE),
        "★a/b/c 构成必须复现——实际 {n_activate}/{n_pass_after}/{n_pass_before}"
    );
    assert_eq!(
        n_fp, P286A_FP_TOTAL,
        "★写足迹必须复现 {P286A_FP_TOTAL}——实际 {n_fp}"
    );
    assert_eq!(ev_with_fp, P286A_BOTH, "★「两者」必须复现 {P286A_BOTH}");
    assert_eq!(
        ev_without_fp, P286A_EV_ONLY,
        "★「仅事件」必须复现 {P286A_EV_ONLY}——实际 {ev_without_fp}"
    );
    assert_eq!(
        fp_without_ev, P286A_FP_ONLY,
        "★「仅足迹」必须复现 {P286A_FP_ONLY}——实际 {fp_without_ev}"
    );
    let ev_only: Vec<(u32, usize)> = ev_set
        .iter()
        .filter(|k| !fp_set.contains(k))
        .copied()
        .collect();
    assert_eq!(
        ev_only.len(),
        P286A_EV_ONLY,
        "★仅事件样本必须 {P286A_EV_ONLY} 条——实际 {}",
        ev_only.len()
    );
    println!(
        "P287g ③ 交叉复算：事件 {}（a {n_activate}／b {n_pass_after}／c {n_pass_before}）× 足迹 {n_fp}；两者 {ev_with_fp}、仅事件 {ev_without_fp}、仅足迹 {fp_without_ev}——逐数同",
        write_events.len(),
    );

    // —— ④ 13 条逐笔：每笔 add 侧 store 的 before/after（跨仪器 pin＝【P287d】⑤ 笔数）——
    // $510E 入口按帧分组（步号升序）；一笔 add 侧 store 的 owner＝同帧内步号 ≤ 它的
    // 最大入口（add 只能经 $510E 进入，同帧两入口之间无嵌套）。
    let mut entries_by_frame: BTreeMap<u32, Vec<(u64, u8)>> = BTreeMap::new();
    for &(f, pc, x, step) in &hits {
        if pc == P_SHRAPNEL_ALLOC {
            entries_by_frame.entry(f).or_default().push((step, x));
        }
    }
    let mut total_xvel = 0usize;
    let mut total_xvel_same = 0usize;
    let mut all_same_cases = 0usize;
    for (case_no, &(f, slot)) in ev_only.iter().enumerate() {
        let case_writes: Vec<&ShrapnelWrite> = writes
            .iter()
            .filter(|w| w.frame == f && w.slot == slot && w.routine == "add")
            .collect();
        assert_eq!(
            case_writes.len(),
            P287D_TOUCHES[case_no],
            "★第 {} 条 f{f} 槽 {slot}：逐笔仪器数出 {} 笔 add 侧 store，【P287d】⑤ 停点仪器是 {} 笔——两仪器在同一世界上不一致，这是发现",
            case_no + 1,
            case_writes.len(),
            P287D_TOUCHES[case_no]
        );
        let entries = entries_by_frame
            .get(&f)
            .unwrap_or_else(|| panic!("★第 {} 条 f{f}：帧内没有 $510E 入口——归因塌", case_no + 1));
        let owners: BTreeSet<usize> = case_writes
            .iter()
            .map(|w| {
                let mut owner = None;
                for (i, &(s0, _)) in entries.iter().enumerate() {
                    if s0 <= w.step {
                        owner = Some(i);
                    } else {
                        break;
                    }
                }
                owner.unwrap_or_else(|| {
                    panic!(
                        "★第 {} 条 f{f} 槽 {slot} step {}：没有任何 $510E 入口在它之前——归因塌",
                        case_no + 1,
                        w.step
                    )
                })
            })
            .collect();
        assert_eq!(
            owners.len(),
            1,
            "★第 {} 条 f{f} 槽 {slot}：add 侧 store 跨 {} 个 $510E 入口 {owners:?}——【P287d】「单笔 add」在逐笔仪器下塌了，这是发现",
            case_no + 1,
            owners.len()
        );
        let owner = *owners.iter().next().unwrap();
        let (entry_step, entry_x) = entries[owner];
        let xvel_ws: Vec<&&ShrapnelWrite> = case_writes
            .iter()
            .filter(|w| XVEL_PCS.contains(&w.pc))
            .collect();
        assert_eq!(
            xvel_ws.len(),
            P287D_XVEL_COUNTS[case_no],
            "★第 {} 条 f{f} 槽 {slot}：xvel 笔数 {}≠【P287d】⑤ 的 {}——仪器不一致",
            case_no + 1,
            xvel_ws.len(),
            P287D_XVEL_COUNTS[case_no]
        );
        let n_same = xvel_ws.iter().filter(|w| w.before == w.after).count();
        let n_status = case_writes.iter().filter(|w| w.pc == STATUS_PC).count();
        let kinds: Vec<u8> = write_events
            .iter()
            .filter(|e| e.0 == f && e.1 == slot)
            .map(|e| e.2)
            .collect();
        if kinds.contains(&b'a') {
            assert!(
                n_status >= 1,
                "★第 {} 条 f{f} 槽 {slot}：kind 'a' 没有具名的 {STATUS_PC:#06X} status store——机械前提塌",
                case_no + 1
            );
        }
        total_xvel += xvel_ws.len();
        total_xvel_same += n_same;
        if n_same == xvel_ws.len() {
            all_same_cases += 1;
        }
        println!(
            "  - 第 {} 条 f{f} 槽 {slot} kind {}：add#{owner}（$510E 入口 step {entry_step}、入口 X={entry_x}）add 侧 {} 笔＝xvel {}（同值 {n_same}／改动 {}）＋status {n_status}——{}",
            case_no + 1,
            String::from_utf8(kinds).unwrap_or_else(|_| "?".to_string()),
            case_writes.len(),
            xvel_ws.len(),
            xvel_ws.len() - n_same,
            if n_same == xvel_ws.len() {
                "逐笔全同值——「同速重写」逐笔成立"
            } else {
                "有改动笔——逐笔画像见下"
            },
        );
        for w in xvel_ws {
            println!(
                "      xvel @{:#06X} step {}：{:#04x} -> {:#04x}（{}）",
                w.pc,
                w.step,
                w.before,
                w.after,
                if w.before == w.after {
                    "同值"
                } else {
                    "改动"
                }
            );
        }
    }
    println!(
        "P287g ④ 13 条逐笔完成：xvel 共 {total_xvel} 笔＝同值 {total_xvel_same}／改动 {}；逐笔全同值 {} 条；add 侧笔数与【P287d】⑤ 逐条一致（跨仪器一致）",
        total_xvel - total_xvel_same,
        all_same_cases
    );

    // —— ⑤ f10,132 双 add：两 spray 的逐笔画像（跨仪器 pin＝【P287d】⑥ 的 206 笔／11 槽）——
    let double_entries = entries_by_frame
        .get(&F_DOUBLE_ADD)
        .unwrap_or_else(|| panic!("★f{F_DOUBLE_ADD} 帧内没有 $510E 入口"));
    assert_eq!(
        double_entries.len(),
        2,
        "★f{F_DOUBLE_ADD} 必须恰两停 $510E（【P285f】同帧双 add）——实际 {}",
        double_entries.len()
    );
    let mut spray_slots: Vec<BTreeSet<usize>> = Vec::new();
    let mut spray_same: Vec<usize> = Vec::new();
    let mut spray_total: Vec<usize> = Vec::new();
    for (k, &(s0, _)) in double_entries.iter().enumerate() {
        let s1 = if k + 1 < double_entries.len() {
            double_entries[k + 1].0
        } else {
            u64::MAX
        };
        let call_writes: Vec<&ShrapnelWrite> = writes
            .iter()
            .filter(|w| {
                w.frame == F_DOUBLE_ADD && w.routine == "add" && w.step >= s0 && w.step < s1
            })
            .collect();
        let slots: BTreeSet<usize> = call_writes.iter().map(|w| w.slot).collect();
        let n_same = call_writes.iter().filter(|w| w.before == w.after).count();
        let mut pc_hist: BTreeMap<u16, usize> = BTreeMap::new();
        for w in &call_writes {
            *pc_hist.entry(w.pc).or_insert(0) += 1;
        }
        let mut field_hist: BTreeMap<(&'static str, bool), usize> = BTreeMap::new();
        for w in &call_writes {
            *field_hist
                .entry((w.field, w.before == w.after))
                .or_insert(0) += 1;
        }
        let family = alloc_sources
            .iter()
            .filter(|(af, _, _)| *af == F_DOUBLE_ADD)
            .nth(k)
            .map(|(_, label, _)| label.as_str())
            .unwrap_or("未知");
        spray_slots.push(slots.clone());
        spray_same.push(n_same);
        spray_total.push(call_writes.len());
        println!(
            "  - spray #{}（{family}、$510E 入口 step {s0}）：add 侧 {} 笔＝同值 {n_same}／改动 {}；落 {} 槽 {slots:?}；pc 直方图 {:?}",
            k + 1,
            call_writes.len(),
            call_writes.len() - n_same,
            slots.len(),
            pc_hist
        );
        println!("      字段×同值构成：{field_hist:?}");
        assert_eq!(
            call_writes.len(),
            P287D_SPRAY_TOUCHES,
            "★spray #{} 笔数 {}≠【P287d】⑥ 的 {}——仪器不一致，这是发现",
            k + 1,
            call_writes.len(),
            P287D_SPRAY_TOUCHES
        );
        assert_eq!(
            slots.len(),
            P287D_SPRAY_SLOTS,
            "★spray #{} 槽数 {}≠【P287d】⑥ 的 {}——仪器不一致",
            k + 1,
            slots.len(),
            P287D_SPRAY_SLOTS
        );
    }
    assert_eq!(
        spray_slots[0], spray_slots[1],
        "★两 spray 的槽集必须相同（【P287d】⑥ 共槽 11）"
    );
    let shared: Vec<usize> = spray_slots[0].iter().copied().collect();
    let skipped: Vec<usize> = (0..SHRAPNEL_SLOTS)
        .filter(|s| !shared.contains(s))
        .collect();
    let pre = &frames[F_DOUBLE_ADD as usize].0;
    for &s in &skipped {
        let p = &pre[s];
        println!(
            "  - 跳过槽 {s}：pre status={} xvel={} yvel={} x={} y={} old_status={}",
            p.status, p.x_velocity, p.y_velocity, p.x_column, p.y, p.old_status
        );
    }
    let gun_entry_x = {
        let gun_hit = hits
            .iter()
            .find(|h| h.0 == F_DOUBLE_ADD && h.1 == P_SHRAPNEL_ALLOC && h.2 == GUN_RESIDUE_X)
            .expect("★枪炸 add 的 $510E 停 X 必须是残值 168（【P286b】互证）");
        gun_hit.2
    };
    println!(
        "P287g ⑤ f{F_DOUBLE_ADD} 双 spray：各 {} 笔（同值 {}／{}）同落 {} 槽 {shared:?}；跳过槽 {skipped:?}；枪炸入口 X={gun_entry_x} 残值互证",
        spray_total[0],
        spray_same[0],
        spray_total[0] - spray_same[0],
        shared.len()
    );

    // —— ⑥ 前 writer 闭合（P287f 排队①）：13 条链每条找出「把旧值留在槽里的那笔 add」（P），
    //    对比继承常数 C、带号随机速度、以及两枚抽 W 点的 $42E5 快照同余；
    //    顺带数 add 内重访（每枚 51AA＝一遍；预算尽回卷＋status<3 可复用——P287f「同帧 3 add」
    //    的误读在此被 owner 单入口事实＋逐笔重访计数纠正）。——
    let mut xvel_by_slot: BTreeMap<usize, Vec<&ShrapnelWrite>> = BTreeMap::new();
    for w in writes
        .iter()
        .filter(|w| w.routine == "add" && XVEL_PCS.contains(&w.pc))
    {
        xvel_by_slot.entry(w.slot).or_default().push(w);
    }
    for v in xvel_by_slot.values_mut() {
        v.sort_by_key(|w| (w.frame, w.step));
    }
    let mut rng_by_draw: BTreeMap<(u32, u64, usize), (u8, u8)> = BTreeMap::new();
    for &(f, s, slot, hi, lo) in &rng_snaps {
        rng_by_draw.insert((f, s, slot), (hi, lo));
    }
    let mut same_c = 0usize;
    let mut same_signed = 0usize;
    let mut congruent16 = 0usize;
    let mut p_flier = 0usize;
    let mut visits_hist: BTreeMap<usize, usize> = BTreeMap::new();
    for (case_no, &(f, slot)) in ev_only.iter().enumerate() {
        let hist = xvel_by_slot.get(&slot).unwrap_or_else(|| {
            panic!(
                "★第 {} 条 槽 {slot} 没有任何 add 侧 xvel store——归因塌",
                case_no + 1
            )
        });
        let first_n = hist.iter().position(|w| w.frame == f).unwrap_or_else(|| {
            panic!(
                "★第 {} 条 f{f} 槽 {slot} 没有 add 侧 xvel store",
                case_no + 1
            )
        });
        let mut last_n = first_n;
        while last_n + 1 < hist.len() && hist[last_n + 1].frame == f {
            last_n += 1;
        }
        let n_stores = &hist[first_n..=last_n];
        let visits = n_stores.iter().filter(|w| w.pc == W_DRAW_PC).count();
        *visits_hist.entry(visits).or_insert(0) += 1;
        let c_stores: Vec<&ShrapnelWrite> = n_stores
            .iter()
            .filter(|w| w.pc == C_ADD_PC)
            .copied()
            .collect();
        assert!(
            !c_stores.is_empty(),
            "★第 {} 条没有 $5230——visit 划分假设塌",
            case_no + 1
        );
        let c_n = c_stores[0].after.wrapping_sub(c_stores[0].before);
        assert!(
            c_stores
                .iter()
                .all(|w| w.after.wrapping_sub(w.before) == c_n),
            "★第 {} 条各 visit 的 C 不一致——「同一 add」假设塌了，这是发现",
            case_no + 1
        );
        let pre_val = frames[f as usize].0[slot].x_velocity;
        let post_val = frames[f as usize].1[slot].x_velocity;
        assert_eq!(
            (pre_val, post_val),
            (n_stores[0].before, c_stores[c_stores.len() - 1].after),
            "★第 {} 条帧界 pre/post ≠ 链首 before／链尾 after——「仅事件」条件或速度律塌了",
            case_no + 1
        );
        assert!(
            first_n > 0,
            "★第 {} 条没有前 writer——该槽 xvel 从未被 add 写过",
            case_no + 1
        );
        let mut p_start = first_n - 1;
        while p_start > 0 && hist[p_start].pc != W_DRAW_PC {
            p_start -= 1;
        }
        assert_eq!(
            hist[p_start].pc,
            W_DRAW_PC,
            "★第 {} 条 P 末 visit 无 $51AA 起点——visit 划分假设塌",
            case_no + 1
        );
        let p_group = &hist[p_start..first_n];
        let p_c_stores: Vec<&ShrapnelWrite> = p_group
            .iter()
            .filter(|w| w.pc == C_ADD_PC)
            .copied()
            .collect();
        assert!(
            !p_c_stores.is_empty(),
            "★第 {} 条 P 末 visit 没有 $5230",
            case_no + 1
        );
        let p_last = *p_c_stores.last().unwrap();
        assert_eq!(
            p_last.after,
            n_stores[0].before,
            "★第 {} 条 P 末 $5230 的 after ≠ N 链首旧值——速度律塌了，这是发现",
            case_no + 1
        );
        let c_p = p_last.after.wrapping_sub(p_last.before);
        let signed_p = p_last.before;
        let n_last = *c_stores.last().unwrap();
        let signed_n = n_last.before;
        let w_n = n_stores.iter().rfind(|w| w.pc == W_DRAW_PC).unwrap().after;
        let w_p = hist[p_start].after;
        let n_draw_step = n_stores.iter().rfind(|w| w.pc == W_DRAW_PC).unwrap().step;
        let rng_n = *rng_by_draw
            .get(&(f, n_draw_step, slot))
            .unwrap_or_else(|| panic!("★第 {} 条 N 抽 W 点没有 RNG 快照", case_no + 1));
        let rng_p = *rng_by_draw
            .get(&(p_group[0].frame, p_group[0].step, slot))
            .unwrap_or_else(|| panic!("★第 {} 条 P 抽 W 点没有 RNG 快照", case_no + 1));
        let p_frame = p_group[0].frame;
        let p_step = p_group[0].step;
        let mut p_caller = "其他";
        let mut found_entry = false;
        for (i, h) in hits.iter().enumerate() {
            if h.1 == P_SHRAPNEL_ALLOC && h.0 == p_frame && h.3 <= p_step {
                p_caller = caller_name(if i == 0 { 0 } else { hits[i - 1].1 });
                found_entry = true;
            }
        }
        assert!(
            found_entry,
            "★第 {} 条 P 的 add 找不到 $510E 入口——归因塌",
            case_no + 1
        );
        let sc = c_p == c_n;
        let ss = signed_p == signed_n;
        let cg = rng_n.1 % 16 == rng_p.1 % 16;
        if sc {
            same_c += 1;
        }
        if ss {
            same_signed += 1;
        }
        if cg {
            congruent16 += 1;
        }
        if p_caller == "飞行器被击" {
            p_flier += 1;
        }
        let vx = |c: u8| ((c as i8) as i16) / 8;
        println!(
            "  - 第 {} 条 f{f} 槽 {slot}：N {visits} 遍 C={c_n:#04x}（vx={:>3}）｜P f{p_frame} {p_caller} C={c_p:#04x}（vx={:>3}）｜W {w_p:#04x}->{w_n:#04x} 带号 {signed_p:#04x}->{signed_n:#04x}｜$42E5 {:#04x}->{:#04x} Δ%16={}",
            case_no + 1,
            vx(c_n),
            vx(c_p),
            rng_p.1,
            rng_n.1,
            (rng_n.1.wrapping_sub(rng_p.1)) % 16,
        );
        println!(
            "    对比：同C={sc} 同带号={ss} mod16同余={cg}（$42E4 N={:#04x} P={:#04x}）",
            rng_n.0, rng_p.0
        );
    }
    println!(
        "P287g ⑥ 前 writer 闭合：同 C {same_c}/13、同带号速度 {same_signed}/13、$42E5 mod 16 同余 {congruent16}/13、P 为飞行器被击 {p_flier}/13；N 的 add 内重访分布 {visits_hist:?}——3 遍那条＝同 add 重访（P287f「同帧 3 add」勘正于此）"
    );
    // spray 重访分解：16 枚 status store 落 11 槽——每槽计数，重访槽＝机理直证
    let double_entries = entries_by_frame
        .get(&F_DOUBLE_ADD)
        .unwrap_or_else(|| panic!("★f{F_DOUBLE_ADD} 帧内没有 $510E 入口"));
    let mut doubled_total = 0usize;
    for (k, &(s0, _)) in double_entries.iter().enumerate() {
        let s1 = if k + 1 < double_entries.len() {
            double_entries[k + 1].0
        } else {
            u64::MAX
        };
        let mut per_slot: BTreeMap<usize, usize> = BTreeMap::new();
        for w in writes.iter().filter(|w| {
            w.frame == F_DOUBLE_ADD
                && w.routine == "add"
                && w.step >= s0
                && w.step < s1
                && w.pc == STATUS_PC
        }) {
            *per_slot.entry(w.slot).or_insert(0) += 1;
        }
        let doubled: Vec<(usize, usize)> = per_slot
            .iter()
            .filter(|(_, c)| **c > 1)
            .map(|(s, c)| (*s, *c))
            .collect();
        doubled_total += doubled.iter().map(|&(_, c)| c - 1).sum::<usize>();
        println!(
            "  - spray #{} status 每槽计数：{per_slot:?}；重访槽（次数）{doubled:?}",
            k + 1
        );
    }

    // —— ⑦ 判定 ——
    println!(
        "★P287g 判定：13 条链的前 writer 闭合完成——同 C {same_c}/13、同带号速度 {same_signed}/13、$42E5 mod 16 同余 {congruent16}/13、P 为飞行器被击 {p_flier}/13；\
         add 内重访实锤（重访分布 {visits_hist:?}、两 spray 双访槽余笔 {doubled_total}）——P287f「同帧 3 add」勘正为「同 add 3 遍重访」；\
         世界 pin（死帧／写流／add 账／双 FNV／ev-fp 交叉）逐字复验"
    );
}

/// 【P287g】排队①兑现——mask-aware W 闭合（提取式世界验证＋Δ≡8 悖论消解）：P287f 证了
/// 旧值＝±W＋C 的算术恒等式，P287g 证了前 writer 闭合（同 C 13/13、同带号 13/13），但留下
/// 悖论：$42E5 mod 16 同余仅 7/13，余 6 条 Δ≡8 mod 16 而 W 仍同。本批把「W 从哪来」拆到
/// 逐 draw：W_raw＝$42E5 & vel_mask[frag_type]，vel_mask（$52D5）按 frag_type 索引（frag 1/2→
/// $0F、≥3→$07——bit3 被掩）；frag_type＝$526C[($42E4&$0F)＋ctype×16]——type=2 行在 $528C，
/// frag 随 offset 取 1-6；flip＝(($42E4^$42E5) & xpos_mask[ctype]) < xpos_half[ctype]——xpos 表
/// 按 caller type 索引（与 vel 表是两个 Y）；ctype≥3 先 $51C8 内存 ASL 再进 flip。13 链 26 抽取点
/// （＋第 4 条 3 遍共 28 draw）与 f10,132 双 spray 32 draw 共 60 枚，每枚快照 $42E4/$42E5/
/// $52E2/Y 后全律验证：W_raw≡$51AA.after、frag≡$51A0 status≡Y、signed≡配对 $5230.before；
/// 机器 RAM 表字节与 DISASSEMBLY.md 逐字节对账。预期：26 抽取点 mask 全 $07（frag 3-6）→
/// Δ≡8 六链的 bit3 被掩→真不变量＝$42E5 mod 8 同余 13/13（mod 16 同余 7/13 是巧合不是律）。
/// 世界 pin（P287g ①-⑥：死帧／写流／add 账／双 FNV／ev-fp 交叉／逐笔画像）逐字复验作守卫。
#[test]
#[ignore = "P288a 探针：① 世界 mask-aware W 闭合（defused 整命骑＋逐指令步进，约 3~10 min）"]
fn p288a_the_mask_aware_w_closure_of_the_thirteen_chains_and_the_spray_frag_census() {
    use crate::domain_shrapnel_write_log_tests::{site_table, ShrapnelWrite, SITES};

    const CAP: u32 = 20_000;
    const WATCH_W2: u16 = 12_388;
    const W2_DEATH: u32 = 10_231;
    const W2_WATCH_TOTAL: usize = 116;
    const SLOT_BOMB_ERASE: usize = 1;
    const SLOT_BOMB_DRAW: usize = 2;
    const SLOT_SHRAPNEL: usize = 3;
    const SLOT_SHELL_PIXEL: usize = 11;
    const N_BOMB_DRAW: usize = 2;
    const N_SHELL_PIXEL: usize = 28;
    const N_BOMB_ERASE: usize = 2;
    const N_SHRAPNEL: usize = 84;
    const P_SHELL_KILL: u16 = 0x6010;
    const P_SHELL_FX: u16 = 0x6013;
    const P_FX_ENTRY: u16 = 0x6B1D;
    const P_DETONATE_KILL: u16 = 0x6A6F;
    const P_BOMB_SHRAPNEL: u16 = 0x6B2F;
    const P_SHRAPNEL_ALLOC: u16 = 0x510E;
    const P_CALL_EXPLODE_PARA: u16 = 0x4D46;
    const P_CALL_SHRP_HIT_PARA_A: u16 = 0x553B;
    const P_CALL_SHRP_HIT_PARA_B: u16 = 0x5628;
    const P_CALL_PARA_SHOT: u16 = 0x6089;
    const P_CALL_FLIER_HIT: u16 = 0x690F;
    const P_CALL_EXPLODE_GUN: u16 = 0x6C2D;
    const P285F_SEQ_FNV: u64 = 0xa268c41a855406aa;
    const P285F_DUMP_FNV: u64 = 0x41bfd8e768021ea4;
    const P286A_EVENT_TOTAL: usize = 1_214;
    const P286A_ACTIVATE: usize = 1_149;
    const P286A_PASS_AFTER: usize = 0;
    const P286A_PASS_BEFORE: usize = 65;
    const P286A_FP_TOTAL: usize = 2_874;
    const P286A_BOTH: usize = 1_201;
    const P286A_EV_ONLY: usize = 13;
    const P286A_FP_ONLY: usize = 1_673;
    const F_DOUBLE_ADD: u32 = 10_132;
    const GUN_RESIDUE_X: u8 = 168;
    const XVEL_PCS: [u16; 4] = [0x51AA, 0x51C8, 0x51EB, 0x5230];
    const STATUS_PC: u16 = 0x51A0;
    /// 【P287d】⑤ 13 条的 add 侧停点笔数（跨仪器一致性 pin：停点仪器＝逐笔仪器）。
    const P287D_TOUCHES: [usize; 13] = [11, 12, 12, 34, 11, 11, 11, 11, 12, 10, 12, 12, 12];
    /// 【P287d】⑤ 13 条的 xvel 停点笔数。
    const P287D_XVEL_COUNTS: [usize; 13] = [2, 2, 3, 7, 2, 3, 3, 2, 3, 3, 2, 2, 2];
    /// 【P287d】⑥ f10,132 两 spray：各 206 笔、共槽 11。
    const P287D_SPRAY_TOUCHES: usize = 206;
    const P287D_SPRAY_SLOTS: usize = 11;
    /// $51AA＝抽 W 点（xvel←RNG&mask）；$5230＝继承加（xvel←$52EB+xvel）。
    const W_DRAW_PC: u16 = 0x51AA;
    const C_ADD_PC: u16 = 0x5230;

    /// FNV-1a 64——跨批校验和的尺（与算【P285f】原始读数的那把同尺）。
    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    /// 前一停点名成来源名（【P285f】／【P286b】／【P287d】同映射，历史名照登）。
    fn caller_name(pc: u16) -> &'static str {
        match pc {
            p if p == P_BOMB_SHRAPNEL => "炸弹",
            p if p == P_CALL_EXPLODE_PARA => "伞兵爆炸",
            p if p == P_CALL_SHRP_HIT_PARA_A => "破片打伞兵A",
            p if p == P_CALL_SHRP_HIT_PARA_B => "破片打伞兵B",
            p if p == P_CALL_PARA_SHOT => "伞兵被击",
            p if p == P_CALL_FLIER_HIT => "飞行器被击",
            p if p == P_CALL_EXPLODE_GUN => "枪炸",
            _ => "其他",
        }
    }

    // —— 骑乘：seed 0x0015、同律、defused；帧循环镜像 bot_ride_frame 的驱动契约 ——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0015);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    let boundary_pcs: [u16; 12] = [
        P_SHELL_KILL,
        P_SHELL_FX,
        P_FX_ENTRY,
        P_DETONATE_KILL,
        P_BOMB_SHRAPNEL,
        P_SHRAPNEL_ALLOC,
        P_CALL_EXPLODE_PARA,
        P_CALL_SHRP_HIT_PARA_A,
        P_CALL_SHRP_HIT_PARA_B,
        P_CALL_PARA_SHOT,
        P_CALL_FLIER_HIT,
        P_CALL_EXPLODE_GUN,
    ];
    let table = site_table();
    m.defuse_routines(true);
    game.arm_page_change_log();
    let mut writes: Vec<ShrapnelWrite> = Vec::new();
    let mut rng_snaps: Vec<(u32, u64, usize, u8, u8, u8, u8)> = Vec::new();
    let mut hits: Vec<(u32, u16, u8, u64)> = Vec::new();
    let mut watch_writes: Vec<(u32, u8, u8, usize)> = Vec::new();
    let mut frames: Vec<([Shrapnel; SHRAPNEL_SLOTS], [Shrapnel; SHRAPNEL_SLOTS])> = Vec::new();
    let mut frame = 0u32;
    let death = loop {
        let pre_shrapnel = game.snapshot().shrapnel;
        // —— bot_ride_frame 契约（AtRest、律驱动）：两个读者在策略动手前 ——
        let domain_view = BotView::from_snapshot(game.snapshot());
        let machine_view = BotView::from_snapshot(&m.domain_snapshot());
        assert_eq!(
            domain_view, machine_view,
            "frame {frame}: the two readers disagree about what the policy is allowed to see"
        );
        let key = match state.law {
            Some(law) => law(&domain_view, &mut history, latch.frame),
            None => unreachable!("P287e 骑乘是律驱动的"),
        };
        if let Some(key) = key {
            m.key_down(key);
            latch.issue(key);
            game.press_key(key);
        }
        let reading = m.device_readings();
        assert_eq!(
            reading,
            latch.input(),
            "frame {frame}: the device ports did not hand over the byte the latch predicts"
        );
        let board_num = m.domain_snapshot().paddle_num;
        let session_num = game.snapshot().paddle_num;
        assert_eq!(
            session_num, board_num,
            "frame {frame}: the session is about to read port {session_num} while the board's `$42DE` names port {board_num}"
        );
        let ran = game.tick(reading.paddle_count, reading.paddle_buttons);
        assert_eq!(
            ran.paddle_count, reading.paddle_count,
            "frame {frame}: the session derived a different count for its own port"
        );
        assert_eq!(
            ran.keyboard, reading.keyboard,
            "frame {frame}: the session's own latch answered a different keyboard byte"
        );
        assert_eq!(
            game.reseat_report(),
            None,
            "frame {frame}: the reseat cycle declined the frame (city edge or stop-row debt)"
        );
        assert_eq!(
            game.para_landing_debt(),
            None,
            "frame {frame}: the para pass declined the frame — a $4B04 landing read left the ground or the stop-row tables"
        );
        latch.advance();
        let spkr_before = m.bus.spkr;
        // —— 帧体步进：与 ride_frame_body_watched 同一指令序列、同边界；
        //    另记 26 枚具名 store 的逐笔 before/after 与 12 枚边界停点（含步号）——
        //    与【P287c】step_logged 同款结构（stop 条件 steps>0 ∧ 边界）。——
        let mut steps = 0u64;
        let pc = loop {
            let pc = m.cpu.pc;
            if steps > 0 && (pc == MAIN || pc == KEYLOOP) {
                break pc;
            }
            if boundary_pcs.contains(&pc) {
                hits.push((frame, pc, m.cpu.x, steps));
            }
            let idx = table[pc as usize];
            if idx >= 0 {
                let s = &SITES[idx as usize];
                let slot = m.cpu.x as usize;
                let target = s.abs.wrapping_add(m.cpu.x as u16);
                let before = m.ram()[target as usize];
                m.step();
                let after = m.ram()[target as usize];
                writes.push(ShrapnelWrite {
                    frame,
                    step: steps,
                    pc,
                    field: s.field,
                    routine: s.routine,
                    slot,
                    target,
                    before,
                    after,
                });
                if pc == W_DRAW_PC {
                    rng_snaps.push((
                        frame,
                        steps,
                        slot,
                        m.ram()[0x42E4],
                        m.ram()[0x42E5],
                        m.ram()[0x52E2],
                        m.cpu.y,
                    ));
                }
            } else {
                m.step();
            }
            steps += 1;
            assert!(
                steps < 4_000_000,
                "frame {frame}: no frame boundary in 4M steps"
            );
        };
        m.key_up();
        let spkr_delta = m.bus.spkr - spkr_before;
        let predicted = game
            .frame_sound()
            .expect("Game::tick ran a frame body, so the frame has a speaker axis")
            .spkr_reads();
        assert_eq!(
            spkr_delta, predicted,
            "frame {frame}: the board strobed the speaker {spkr_delta} times inside `MAIN` while the frame body predicted {predicted}"
        );
        for change in game.page().page_changes() {
            if change.addr == WATCH_W2 {
                watch_writes.push((frame, change.before, change.after, p252_slot(change.writer)));
            }
        }
        let post_shrapnel = game.snapshot().shrapnel;
        frames.push((pre_shrapnel, post_shrapnel));
        if pc != MAIN {
            assert_eq!(
                pc, KEYLOOP,
                "★defused 骑：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
            );
            break frame;
        }
        frame += 1;
        assert!(frame < CAP, "★defused 骑：这条命在 {CAP} 帧内没死");
    };

    // —— ① 世界 pin（【P287d】① 逐字同款）——
    assert_eq!(
        death, W2_DEATH,
        "★defused 骑死在 f{death} 不是 {W2_DEATH}——漏斗漂了，本批逐笔读数失去参照"
    );
    assert_eq!(
        frames.len(),
        (death + 1) as usize,
        "★帧账必须是 death+1（0..={death} 帧）——实际 {}",
        frames.len()
    );
    assert_eq!(
        watch_writes.len(),
        W2_WATCH_TOTAL,
        "★W2 对照骑 $3064 写流必须仍是 {W2_WATCH_TOTAL} 笔——漏斗漂了"
    );
    let n_bomb_draw = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .count();
    let n_shell_pixel = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHELL_PIXEL)
        .count();
    let n_bomb_erase = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_ERASE)
        .count();
    let shrap_writes: Vec<(u32, u8, u8)> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHRAPNEL)
        .map(|w| (w.0, w.1, w.2))
        .collect();
    let n_shrapnel = shrap_writes.len();
    assert_eq!(
        n_bomb_draw, N_BOMB_DRAW,
        "★BombDraw 必须仍是 {N_BOMB_DRAW} 笔"
    );
    assert_eq!(
        n_shell_pixel, N_SHELL_PIXEL,
        "★ShellPixel 必须仍是 {N_SHELL_PIXEL} 笔"
    );
    assert_eq!(
        n_bomb_erase, N_BOMB_ERASE,
        "★BombErase 必须仍是 {N_BOMB_ERASE} 笔"
    );
    assert_eq!(n_shrapnel, N_SHRAPNEL, "★Shrapnel 必须仍是 {N_SHRAPNEL} 笔");
    println!(
        "P287g ① 世界 pin：死 {death}／帧 {}／写流 {W2_WATCH_TOTAL} 笔＝BombDraw {n_bomb_draw}＋ShellPixel {n_shell_pixel}＋BombErase {n_bomb_erase}＋Shrapnel {n_shrapnel}；逐笔日志 {} 笔 store（26 枚具名点）",
        frames.len(),
        writes.len()
    );

    // —— ② add 全账＋八家族计数＋窗划分双 FNV（【P287d】② 逐字同款；hits 换成本批边界停点流）——
    let mut bomb_sources: Vec<(u32, u8, &'static str)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_BOMB_SHRAPNEL {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let kind: &'static str = if caller_pc == P_FX_ENTRY {
            "壳杀"
        } else if caller_pc == P_DETONATE_KILL {
            "引爆"
        } else {
            "其他"
        };
        bomb_sources.push((hit.0, hit.2, kind));
    }
    assert_eq!(
        bomb_sources.iter().filter(|s| s.2 == "其他").count(),
        0,
        "★每笔 $6B2F 都必须有观察集内的 caller（前一停 $6B1D 或 $6A6F）"
    );
    assert_eq!(
        bomb_sources.len(),
        7,
        "★炸弹 add 事件应恰 7 笔（壳杀 6＋引爆 1）"
    );
    let mut alloc_sources: Vec<(u32, String, u8)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_SHRAPNEL_ALLOC {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let name = caller_name(caller_pc);
        if name == "炸弹" {
            let kind = bomb_sources
                .iter()
                .find(|s| s.0 == hit.0)
                .map(|s| s.2)
                .unwrap_or("其他");
            alloc_sources.push((hit.0, format!("炸弹·{kind}"), hit.2));
        } else {
            alloc_sources.push((hit.0, name.to_string(), hit.2));
        }
    }
    let n_alloc = alloc_sources.len();
    assert_eq!(
        alloc_sources.iter().filter(|s| s.1 == "其他").count(),
        0,
        "★每笔 $510E 都必须有 ROM 名册内的 caller"
    );
    assert_eq!(
        n_alloc, 330,
        "★add 全账必须仍是 330 笔（【P285f】）——实际 {n_alloc}"
    );
    let mut family_counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, label, _) in &alloc_sources {
        *family_counts.entry(label.as_str()).or_insert(0) += 1;
    }
    let expected_family: BTreeMap<&str, usize> = BTreeMap::from([
        ("伞兵爆炸", 1),
        ("伞兵被击", 150),
        ("枪炸", 1),
        ("炸弹·壳杀", 6),
        ("炸弹·引爆", 1),
        ("破片打伞兵A", 11),
        ("破片打伞兵B", 9),
        ("飞行器被击", 151),
    ]);
    assert_eq!(
        family_counts, expected_family,
        "★家族计数漂了（实际 {family_counts:?}）"
    );
    let mut per_source: Vec<Vec<u32>> = vec![Vec::new(); n_alloc];
    let mut orphan_frames: Vec<u32> = Vec::new();
    for w in &shrap_writes {
        let mut owner: Option<usize> = None;
        for (si, src) in alloc_sources.iter().enumerate() {
            if src.0 <= w.0 {
                owner = Some(si);
            } else {
                break;
            }
        }
        match owner {
            Some(si) => per_source[si].push(w.0),
            None => orphan_frames.push(w.0),
        }
    }
    assert_eq!(
        orphan_frames.len(),
        0,
        "★每笔破片墨都必须落在某个 add 事件的窗内——孤笔 {orphan_frames:?}"
    );
    let mut seq: Vec<u8> = Vec::new();
    for ((src_frame, label, _), strokes) in alloc_sources.iter().zip(per_source.iter()) {
        seq.extend_from_slice(&src_frame.to_le_bytes());
        seq.extend_from_slice(label.as_bytes());
        seq.extend_from_slice(&(strokes.len() as u16).to_le_bytes());
    }
    let seq_fnv = fnv1a64(&seq);
    assert_eq!(
        seq_fnv, P285F_SEQ_FNV,
        "★add 账校验和与【P285f】原始读数不同（0x{seq_fnv:016x}）——本批不是同一个世界"
    );
    let dump: Vec<String> = shrap_writes
        .iter()
        .map(|(f, b, a)| format!("f{f}:{b:#04x}->{a:#04x}"))
        .collect();
    let dump_fnv = fnv1a64(dump.join(" ").as_bytes());
    assert_eq!(
        dump_fnv, P285F_DUMP_FNV,
        "★84 笔全清单校验和与【P285f】原始读数不同（0x{dump_fnv:016x}）"
    );
    println!(
        "P287g ② add 全账：{n_alloc} 笔＝炸弹 7（壳杀 6＋引爆 1）＋非炸弹 323；八家族逐数同；校验和 seq 0x{seq_fnv:016x}／dump 0x{dump_fnv:016x} 与【P285f】逐字同"
    );

    // —— ③ 写事件×写足迹复算（【P287d】③ 逐字同款）＋仅事件 13 条 ——
    let mut write_events: Vec<(u32, usize, u8)> = Vec::new();
    for (f, (pre_shrapnel, post_shrapnel)) in frames.iter().enumerate() {
        for i in 0..SHRAPNEL_SLOTS {
            let pre = &pre_shrapnel[i];
            let post = &post_shrapnel[i];
            if pre.status < 3 && post.status >= 3 {
                write_events.push((f as u32, i, b'a'));
            } else if pre.status >= 3 && post.status >= 3 {
                let mirror_synced = (post.old_x_column, post.old_y) == (pre.x_column, pre.y);
                let mirror_frozen =
                    (post.old_x_column, post.old_y) == (pre.old_x_column, pre.old_y);
                let new_moved = (post.x_column, post.y) != (pre.x_column, pre.y);
                if !mirror_synced && mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'b'));
                } else if !mirror_synced && !mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'c'));
                }
            }
        }
    }
    let n_activate = write_events.iter().filter(|e| e.2 == b'a').count();
    let n_pass_after = write_events.iter().filter(|e| e.2 == b'b').count();
    let n_pass_before = write_events.iter().filter(|e| e.2 == b'c').count();
    let mut fp: Vec<Vec<usize>> = vec![Vec::new(); frames.len()];
    for (f, (pre_shrapnel, post_shrapnel)) in frames.iter().enumerate() {
        for (i, (pre, post)) in pre_shrapnel.iter().zip(post_shrapnel.iter()).enumerate() {
            if pre.x_velocity != post.x_velocity {
                fp[f].push(i);
            }
        }
    }
    let n_fp: usize = fp.iter().map(|row| row.len()).sum();
    let ev_set: BTreeSet<(u32, usize)> = write_events.iter().map(|&(f, s, _)| (f, s)).collect();
    let fp_set: BTreeSet<(u32, usize)> = fp
        .iter()
        .enumerate()
        .flat_map(|(f, row)| row.iter().map(move |&slot| (f as u32, slot)))
        .collect();
    let ev_with_fp = ev_set.iter().filter(|k| fp_set.contains(k)).count();
    let ev_without_fp = ev_set.len() - ev_with_fp;
    let fp_without_ev = fp_set.len() - ev_with_fp;
    assert_eq!(
        write_events.len(),
        P286A_EVENT_TOTAL,
        "★⑦ 事件总数必须复现 {P286A_EVENT_TOTAL}——实际 {}",
        write_events.len()
    );
    assert_eq!(
        (n_activate, n_pass_after, n_pass_before),
        (P286A_ACTIVATE, P286A_PASS_AFTER, P286A_PASS_BEFORE),
        "★a/b/c 构成必须复现——实际 {n_activate}/{n_pass_after}/{n_pass_before}"
    );
    assert_eq!(
        n_fp, P286A_FP_TOTAL,
        "★写足迹必须复现 {P286A_FP_TOTAL}——实际 {n_fp}"
    );
    assert_eq!(ev_with_fp, P286A_BOTH, "★「两者」必须复现 {P286A_BOTH}");
    assert_eq!(
        ev_without_fp, P286A_EV_ONLY,
        "★「仅事件」必须复现 {P286A_EV_ONLY}——实际 {ev_without_fp}"
    );
    assert_eq!(
        fp_without_ev, P286A_FP_ONLY,
        "★「仅足迹」必须复现 {P286A_FP_ONLY}——实际 {fp_without_ev}"
    );
    let ev_only: Vec<(u32, usize)> = ev_set
        .iter()
        .filter(|k| !fp_set.contains(k))
        .copied()
        .collect();
    assert_eq!(
        ev_only.len(),
        P286A_EV_ONLY,
        "★仅事件样本必须 {P286A_EV_ONLY} 条——实际 {}",
        ev_only.len()
    );
    println!(
        "P287g ③ 交叉复算：事件 {}（a {n_activate}／b {n_pass_after}／c {n_pass_before}）× 足迹 {n_fp}；两者 {ev_with_fp}、仅事件 {ev_without_fp}、仅足迹 {fp_without_ev}——逐数同",
        write_events.len(),
    );

    // —— ④ 13 条逐笔：每笔 add 侧 store 的 before/after（跨仪器 pin＝【P287d】⑤ 笔数）——
    // $510E 入口按帧分组（步号升序）；一笔 add 侧 store 的 owner＝同帧内步号 ≤ 它的
    // 最大入口（add 只能经 $510E 进入，同帧两入口之间无嵌套）。
    let mut entries_by_frame: BTreeMap<u32, Vec<(u64, u8)>> = BTreeMap::new();
    for &(f, pc, x, step) in &hits {
        if pc == P_SHRAPNEL_ALLOC {
            entries_by_frame.entry(f).or_default().push((step, x));
        }
    }
    let mut total_xvel = 0usize;
    let mut total_xvel_same = 0usize;
    let mut all_same_cases = 0usize;
    for (case_no, &(f, slot)) in ev_only.iter().enumerate() {
        let case_writes: Vec<&ShrapnelWrite> = writes
            .iter()
            .filter(|w| w.frame == f && w.slot == slot && w.routine == "add")
            .collect();
        assert_eq!(
            case_writes.len(),
            P287D_TOUCHES[case_no],
            "★第 {} 条 f{f} 槽 {slot}：逐笔仪器数出 {} 笔 add 侧 store，【P287d】⑤ 停点仪器是 {} 笔——两仪器在同一世界上不一致，这是发现",
            case_no + 1,
            case_writes.len(),
            P287D_TOUCHES[case_no]
        );
        let entries = entries_by_frame
            .get(&f)
            .unwrap_or_else(|| panic!("★第 {} 条 f{f}：帧内没有 $510E 入口——归因塌", case_no + 1));
        let owners: BTreeSet<usize> = case_writes
            .iter()
            .map(|w| {
                let mut owner = None;
                for (i, &(s0, _)) in entries.iter().enumerate() {
                    if s0 <= w.step {
                        owner = Some(i);
                    } else {
                        break;
                    }
                }
                owner.unwrap_or_else(|| {
                    panic!(
                        "★第 {} 条 f{f} 槽 {slot} step {}：没有任何 $510E 入口在它之前——归因塌",
                        case_no + 1,
                        w.step
                    )
                })
            })
            .collect();
        assert_eq!(
            owners.len(),
            1,
            "★第 {} 条 f{f} 槽 {slot}：add 侧 store 跨 {} 个 $510E 入口 {owners:?}——【P287d】「单笔 add」在逐笔仪器下塌了，这是发现",
            case_no + 1,
            owners.len()
        );
        let owner = *owners.iter().next().unwrap();
        let (entry_step, entry_x) = entries[owner];
        let xvel_ws: Vec<&&ShrapnelWrite> = case_writes
            .iter()
            .filter(|w| XVEL_PCS.contains(&w.pc))
            .collect();
        assert_eq!(
            xvel_ws.len(),
            P287D_XVEL_COUNTS[case_no],
            "★第 {} 条 f{f} 槽 {slot}：xvel 笔数 {}≠【P287d】⑤ 的 {}——仪器不一致",
            case_no + 1,
            xvel_ws.len(),
            P287D_XVEL_COUNTS[case_no]
        );
        let n_same = xvel_ws.iter().filter(|w| w.before == w.after).count();
        let n_status = case_writes.iter().filter(|w| w.pc == STATUS_PC).count();
        let kinds: Vec<u8> = write_events
            .iter()
            .filter(|e| e.0 == f && e.1 == slot)
            .map(|e| e.2)
            .collect();
        if kinds.contains(&b'a') {
            assert!(
                n_status >= 1,
                "★第 {} 条 f{f} 槽 {slot}：kind 'a' 没有具名的 {STATUS_PC:#06X} status store——机械前提塌",
                case_no + 1
            );
        }
        total_xvel += xvel_ws.len();
        total_xvel_same += n_same;
        if n_same == xvel_ws.len() {
            all_same_cases += 1;
        }
        println!(
            "  - 第 {} 条 f{f} 槽 {slot} kind {}：add#{owner}（$510E 入口 step {entry_step}、入口 X={entry_x}）add 侧 {} 笔＝xvel {}（同值 {n_same}／改动 {}）＋status {n_status}——{}",
            case_no + 1,
            String::from_utf8(kinds).unwrap_or_else(|_| "?".to_string()),
            case_writes.len(),
            xvel_ws.len(),
            xvel_ws.len() - n_same,
            if n_same == xvel_ws.len() {
                "逐笔全同值——「同速重写」逐笔成立"
            } else {
                "有改动笔——逐笔画像见下"
            },
        );
        for w in xvel_ws {
            println!(
                "      xvel @{:#06X} step {}：{:#04x} -> {:#04x}（{}）",
                w.pc,
                w.step,
                w.before,
                w.after,
                if w.before == w.after {
                    "同值"
                } else {
                    "改动"
                }
            );
        }
    }
    println!(
        "P287g ④ 13 条逐笔完成：xvel 共 {total_xvel} 笔＝同值 {total_xvel_same}／改动 {}；逐笔全同值 {} 条；add 侧笔数与【P287d】⑤ 逐条一致（跨仪器一致）",
        total_xvel - total_xvel_same,
        all_same_cases
    );

    // —— ⑤ f10,132 双 add：两 spray 的逐笔画像（跨仪器 pin＝【P287d】⑥ 的 206 笔／11 槽）——
    let double_entries = entries_by_frame
        .get(&F_DOUBLE_ADD)
        .unwrap_or_else(|| panic!("★f{F_DOUBLE_ADD} 帧内没有 $510E 入口"));
    assert_eq!(
        double_entries.len(),
        2,
        "★f{F_DOUBLE_ADD} 必须恰两停 $510E（【P285f】同帧双 add）——实际 {}",
        double_entries.len()
    );
    let mut spray_slots: Vec<BTreeSet<usize>> = Vec::new();
    let mut spray_same: Vec<usize> = Vec::new();
    let mut spray_total: Vec<usize> = Vec::new();
    for (k, &(s0, _)) in double_entries.iter().enumerate() {
        let s1 = if k + 1 < double_entries.len() {
            double_entries[k + 1].0
        } else {
            u64::MAX
        };
        let call_writes: Vec<&ShrapnelWrite> = writes
            .iter()
            .filter(|w| {
                w.frame == F_DOUBLE_ADD && w.routine == "add" && w.step >= s0 && w.step < s1
            })
            .collect();
        let slots: BTreeSet<usize> = call_writes.iter().map(|w| w.slot).collect();
        let n_same = call_writes.iter().filter(|w| w.before == w.after).count();
        let mut pc_hist: BTreeMap<u16, usize> = BTreeMap::new();
        for w in &call_writes {
            *pc_hist.entry(w.pc).or_insert(0) += 1;
        }
        let mut field_hist: BTreeMap<(&'static str, bool), usize> = BTreeMap::new();
        for w in &call_writes {
            *field_hist
                .entry((w.field, w.before == w.after))
                .or_insert(0) += 1;
        }
        let family = alloc_sources
            .iter()
            .filter(|(af, _, _)| *af == F_DOUBLE_ADD)
            .nth(k)
            .map(|(_, label, _)| label.as_str())
            .unwrap_or("未知");
        spray_slots.push(slots.clone());
        spray_same.push(n_same);
        spray_total.push(call_writes.len());
        println!(
            "  - spray #{}（{family}、$510E 入口 step {s0}）：add 侧 {} 笔＝同值 {n_same}／改动 {}；落 {} 槽 {slots:?}；pc 直方图 {:?}",
            k + 1,
            call_writes.len(),
            call_writes.len() - n_same,
            slots.len(),
            pc_hist
        );
        println!("      字段×同值构成：{field_hist:?}");
        assert_eq!(
            call_writes.len(),
            P287D_SPRAY_TOUCHES,
            "★spray #{} 笔数 {}≠【P287d】⑥ 的 {}——仪器不一致，这是发现",
            k + 1,
            call_writes.len(),
            P287D_SPRAY_TOUCHES
        );
        assert_eq!(
            slots.len(),
            P287D_SPRAY_SLOTS,
            "★spray #{} 槽数 {}≠【P287d】⑥ 的 {}——仪器不一致",
            k + 1,
            slots.len(),
            P287D_SPRAY_SLOTS
        );
    }
    assert_eq!(
        spray_slots[0], spray_slots[1],
        "★两 spray 的槽集必须相同（【P287d】⑥ 共槽 11）"
    );
    let shared: Vec<usize> = spray_slots[0].iter().copied().collect();
    let skipped: Vec<usize> = (0..SHRAPNEL_SLOTS)
        .filter(|s| !shared.contains(s))
        .collect();
    let pre = &frames[F_DOUBLE_ADD as usize].0;
    for &s in &skipped {
        let p = &pre[s];
        println!(
            "  - 跳过槽 {s}：pre status={} xvel={} yvel={} x={} y={} old_status={}",
            p.status, p.x_velocity, p.y_velocity, p.x_column, p.y, p.old_status
        );
    }
    let gun_entry_x = {
        let gun_hit = hits
            .iter()
            .find(|h| h.0 == F_DOUBLE_ADD && h.1 == P_SHRAPNEL_ALLOC && h.2 == GUN_RESIDUE_X)
            .expect("★枪炸 add 的 $510E 停 X 必须是残值 168（【P286b】互证）");
        gun_hit.2
    };
    println!(
        "P287g ⑤ f{F_DOUBLE_ADD} 双 spray：各 {} 笔（同值 {}／{}）同落 {} 槽 {shared:?}；跳过槽 {skipped:?}；枪炸入口 X={gun_entry_x} 残值互证",
        spray_total[0],
        spray_same[0],
        spray_total[0] - spray_same[0],
        shared.len()
    );

    // —— ⑥ 前 writer 闭合（P287f 排队①）：13 条链每条找出「把旧值留在槽里的那笔 add」（P），
    //    对比继承常数 C、带号随机速度、以及两枚抽 W 点的 $42E5 快照同余；
    //    顺带数 add 内重访（每枚 51AA＝一遍；预算尽回卷＋status<3 可复用——P287f「同帧 3 add」
    //    的误读在此被 owner 单入口事实＋逐笔重访计数纠正）。——
    let mut xvel_by_slot: BTreeMap<usize, Vec<&ShrapnelWrite>> = BTreeMap::new();
    for w in writes
        .iter()
        .filter(|w| w.routine == "add" && XVEL_PCS.contains(&w.pc))
    {
        xvel_by_slot.entry(w.slot).or_default().push(w);
    }
    for v in xvel_by_slot.values_mut() {
        v.sort_by_key(|w| (w.frame, w.step));
    }
    type RngKey = (u32, u64, usize);
    type RngSnap = (u8, u8, u8, u8);
    let mut rng_by_draw: BTreeMap<RngKey, RngSnap> = BTreeMap::new();
    for &(f, s, slot, hi, lo, ctype_snap, frag_snap) in &rng_snaps {
        rng_by_draw.insert((f, s, slot), (hi, lo, ctype_snap, frag_snap));
    }
    let mut same_c = 0usize;
    let mut same_signed = 0usize;
    let mut congruent16 = 0usize;
    let mut p_flier = 0usize;
    let mut visits_hist: BTreeMap<usize, usize> = BTreeMap::new();
    for (case_no, &(f, slot)) in ev_only.iter().enumerate() {
        let hist = xvel_by_slot.get(&slot).unwrap_or_else(|| {
            panic!(
                "★第 {} 条 槽 {slot} 没有任何 add 侧 xvel store——归因塌",
                case_no + 1
            )
        });
        let first_n = hist.iter().position(|w| w.frame == f).unwrap_or_else(|| {
            panic!(
                "★第 {} 条 f{f} 槽 {slot} 没有 add 侧 xvel store",
                case_no + 1
            )
        });
        let mut last_n = first_n;
        while last_n + 1 < hist.len() && hist[last_n + 1].frame == f {
            last_n += 1;
        }
        let n_stores = &hist[first_n..=last_n];
        let visits = n_stores.iter().filter(|w| w.pc == W_DRAW_PC).count();
        *visits_hist.entry(visits).or_insert(0) += 1;
        let c_stores: Vec<&ShrapnelWrite> = n_stores
            .iter()
            .filter(|w| w.pc == C_ADD_PC)
            .copied()
            .collect();
        assert!(
            !c_stores.is_empty(),
            "★第 {} 条没有 $5230——visit 划分假设塌",
            case_no + 1
        );
        let c_n = c_stores[0].after.wrapping_sub(c_stores[0].before);
        assert!(
            c_stores
                .iter()
                .all(|w| w.after.wrapping_sub(w.before) == c_n),
            "★第 {} 条各 visit 的 C 不一致——「同一 add」假设塌了，这是发现",
            case_no + 1
        );
        let pre_val = frames[f as usize].0[slot].x_velocity;
        let post_val = frames[f as usize].1[slot].x_velocity;
        assert_eq!(
            (pre_val, post_val),
            (n_stores[0].before, c_stores[c_stores.len() - 1].after),
            "★第 {} 条帧界 pre/post ≠ 链首 before／链尾 after——「仅事件」条件或速度律塌了",
            case_no + 1
        );
        assert!(
            first_n > 0,
            "★第 {} 条没有前 writer——该槽 xvel 从未被 add 写过",
            case_no + 1
        );
        let mut p_start = first_n - 1;
        while p_start > 0 && hist[p_start].pc != W_DRAW_PC {
            p_start -= 1;
        }
        assert_eq!(
            hist[p_start].pc,
            W_DRAW_PC,
            "★第 {} 条 P 末 visit 无 $51AA 起点——visit 划分假设塌",
            case_no + 1
        );
        let p_group = &hist[p_start..first_n];
        let p_c_stores: Vec<&ShrapnelWrite> = p_group
            .iter()
            .filter(|w| w.pc == C_ADD_PC)
            .copied()
            .collect();
        assert!(
            !p_c_stores.is_empty(),
            "★第 {} 条 P 末 visit 没有 $5230",
            case_no + 1
        );
        let p_last = *p_c_stores.last().unwrap();
        assert_eq!(
            p_last.after,
            n_stores[0].before,
            "★第 {} 条 P 末 $5230 的 after ≠ N 链首旧值——速度律塌了，这是发现",
            case_no + 1
        );
        let c_p = p_last.after.wrapping_sub(p_last.before);
        let signed_p = p_last.before;
        let n_last = *c_stores.last().unwrap();
        let signed_n = n_last.before;
        let w_n = n_stores.iter().rfind(|w| w.pc == W_DRAW_PC).unwrap().after;
        let w_p = hist[p_start].after;
        let n_draw_step = n_stores.iter().rfind(|w| w.pc == W_DRAW_PC).unwrap().step;
        let rng_n = *rng_by_draw
            .get(&(f, n_draw_step, slot))
            .unwrap_or_else(|| panic!("★第 {} 条 N 抽 W 点没有 RNG 快照", case_no + 1));
        let rng_p = *rng_by_draw
            .get(&(p_group[0].frame, p_group[0].step, slot))
            .unwrap_or_else(|| panic!("★第 {} 条 P 抽 W 点没有 RNG 快照", case_no + 1));
        let p_frame = p_group[0].frame;
        let p_step = p_group[0].step;
        let mut p_caller = "其他";
        let mut found_entry = false;
        for (i, h) in hits.iter().enumerate() {
            if h.1 == P_SHRAPNEL_ALLOC && h.0 == p_frame && h.3 <= p_step {
                p_caller = caller_name(if i == 0 { 0 } else { hits[i - 1].1 });
                found_entry = true;
            }
        }
        assert!(
            found_entry,
            "★第 {} 条 P 的 add 找不到 $510E 入口——归因塌",
            case_no + 1
        );
        let sc = c_p == c_n;
        let ss = signed_p == signed_n;
        let cg = rng_n.1 % 16 == rng_p.1 % 16;
        if sc {
            same_c += 1;
        }
        if ss {
            same_signed += 1;
        }
        if cg {
            congruent16 += 1;
        }
        if p_caller == "飞行器被击" {
            p_flier += 1;
        }
        let vx = |c: u8| ((c as i8) as i16) / 8;
        println!(
            "  - 第 {} 条 f{f} 槽 {slot}：N {visits} 遍 C={c_n:#04x}（vx={:>3}）｜P f{p_frame} {p_caller} C={c_p:#04x}（vx={:>3}）｜W {w_p:#04x}->{w_n:#04x} 带号 {signed_p:#04x}->{signed_n:#04x}｜$42E5 {:#04x}->{:#04x} Δ%16={}",
            case_no + 1,
            vx(c_n),
            vx(c_p),
            rng_p.1,
            rng_n.1,
            (rng_n.1.wrapping_sub(rng_p.1)) % 16,
        );
        println!(
            "    对比：同C={sc} 同带号={ss} mod16同余={cg}（$42E4 N={:#04x} P={:#04x}）",
            rng_n.0, rng_p.0
        );
    }
    println!(
        "P287g ⑥ 前 writer 闭合：同 C {same_c}/13、同带号速度 {same_signed}/13、$42E5 mod 16 同余 {congruent16}/13、P 为飞行器被击 {p_flier}/13；N 的 add 内重访分布 {visits_hist:?}——3 遍那条＝同 add 重访（P287f「同帧 3 add」勘正于此）"
    );
    // spray 重访分解：16 枚 status store 落 11 槽——每槽计数，重访槽＝机理直证
    let double_entries = entries_by_frame
        .get(&F_DOUBLE_ADD)
        .unwrap_or_else(|| panic!("★f{F_DOUBLE_ADD} 帧内没有 $510E 入口"));
    for (k, &(s0, _)) in double_entries.iter().enumerate() {
        let s1 = if k + 1 < double_entries.len() {
            double_entries[k + 1].0
        } else {
            u64::MAX
        };
        let mut per_slot: BTreeMap<usize, usize> = BTreeMap::new();
        for w in writes.iter().filter(|w| {
            w.frame == F_DOUBLE_ADD
                && w.routine == "add"
                && w.step >= s0
                && w.step < s1
                && w.pc == STATUS_PC
        }) {
            *per_slot.entry(w.slot).or_insert(0) += 1;
        }
        let doubled: Vec<(usize, usize)> = per_slot
            .iter()
            .filter(|(_, c)| **c > 1)
            .map(|(s, c)| (*s, *c))
            .collect();
        println!(
            "  - spray #{} status 每槽计数：{per_slot:?}；重访槽（次数）{doubled:?}",
            k + 1
        );
    }

    // —— ⑦ mask-aware W 闭合（P287g 排队①兑现）：提取式的世界验证 ——
    //    P287f 的算术恒等式（旧值＝±W＋C）里 W 的来路在此逐 draw 验证：
    //    W_raw＝$42E5 & vel_mask[frag_type]；frag_type＝$526C[($42E4&$0F)＋ctype×16]
    //    （type=2 行在 $528C：offset 0-2→frag 1、3-5→frag 2、6-8→frag 3、9-11→frag 4、
    //    12-13→frag 5、14-15→frag 6）；vel_mask（$52D5）按 frag_type 索引：frag 1/2→$0F、
    //    frag 3-6→$07——bit3 被掩掉。flip＝(($42E4^$42E5) & xpos_mask[ctype]) < xpos_half[ctype]
    //    ——xpos 表按 caller type 索引（与 vel 表是两个 Y）；ctype≥3 时 xvel 先经 $51C8 内存
    //    ASL（×2）再进 flip 判定；signed＝flip ? −xvel : xvel；xvel_final＝signed＋C
    //    （$52EB＝caller vel_x×8）。机器 RAM 的表字节先与 DISASSEMBLY.md 逐字节对账——
    //    数据以原盘字节为准，文档漂移在此红。
    /// $526C frag_type 表：行＝caller type（×16），列＝$42E4&$0F（DISASSEMBLY.md，下方机器对账）。
    const FRAG_TAB: [u8; 80] = [
        0x01, 0x01, 0x01, 0x01, 0x02, 0x02, 0x02, 0x02, 0x01, 0x01, 0x01, 0x01, 0x02, 0x02, 0x02,
        0x02, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01,
        0x01, 0x01, 0x01, 0x01, 0x01, 0x02, 0x02, 0x02, 0x03, 0x03, 0x03, 0x04, 0x04, 0x04, 0x05,
        0x05, 0x06, 0x06, 0x01, 0x01, 0x01, 0x01, 0x02, 0x02, 0x02, 0x02, 0x01, 0x01, 0x01, 0x01,
        0x02, 0x02, 0x02, 0x02, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x01, 0x02, 0x03, 0x04, 0x05,
        0x06, 0x01, 0x02, 0x03, 0x04,
    ];
    /// $52D5 vel_mask：frag_type 索引（frag 0→$00 不出现；frag 1/2→$0F；frag 3-6→$07）。
    const VEL_MASK: [u8; 7] = [0x00, 0x0F, 0x0F, 0x07, 0x07, 0x07, 0x07];
    /// $52C6 xpos_mask／$52CB xpos_half：caller type 索引（flip 测试用这两张表，不是 vel 表）。
    const XPOS_MASK: [u8; 5] = [0x07, 0x07, 0x0F, 0x03, 0x07];
    const XPOS_HALF: [u8; 5] = [0x04, 0x04, 0x08, 0x02, 0x04];
    /// $52D0 count_tab：caller type 索引（碎片数＝count_tab[ctype]＋$42E4&$03）。
    const COUNT_TAB: [u8; 5] = [0x06, 0x03, 0x0B, 0x0E, 0x0E];

    let machine_frag_tab: Vec<u8> = (0x526C..0x52BC)
        .map(|addr| m.ram()[addr as usize])
        .collect();
    assert_eq!(
        machine_frag_tab, FRAG_TAB,
        "★机器 RAM $526C frag_type 表 ≠ DISASSEMBLY.md——反汇编文档与原盘字节漂移，这是发现"
    );
    let machine_vel_mask: Vec<u8> = (0x52D5..0x52DC)
        .map(|addr| m.ram()[addr as usize])
        .collect();
    assert_eq!(
        machine_vel_mask, VEL_MASK,
        "★机器 RAM $52D5 vel_mask 表 ≠ DISASSEMBLY.md——这是发现"
    );
    let machine_xpos_mask: Vec<u8> = (0x52C6..0x52CB)
        .map(|addr| m.ram()[addr as usize])
        .collect();
    assert_eq!(
        machine_xpos_mask, XPOS_MASK,
        "★机器 RAM $52C6 xpos_mask 表 ≠ DISASSEMBLY.md——这是发现"
    );
    let machine_xpos_half: Vec<u8> = (0x52CB..0x52D0)
        .map(|addr| m.ram()[addr as usize])
        .collect();
    assert_eq!(
        machine_xpos_half, XPOS_HALF,
        "★机器 RAM $52CB xpos_half 表 ≠ DISASSEMBLY.md——这是发现"
    );
    let machine_count_tab: Vec<u8> = (0x52D0..0x52D5)
        .map(|addr| m.ram()[addr as usize])
        .collect();
    assert_eq!(
        machine_count_tab, COUNT_TAB,
        "★机器 RAM $52D0 count_tab 表 ≠ DISASSEMBLY.md——这是发现"
    );
    println!(
        "P288a ⑦ 表对账：$526C 80 字节／$52C6 5／$52CB 5／$52D0 5／$52D5 7——机器 RAM 与 DISASSEMBLY.md 逐字节一致"
    );

    // $51A0 status store 索引：slot → 按 (frame, step) 升序的列表（抽 W 点的 frag 交叉证据用）。
    let mut status_by_slot: BTreeMap<usize, Vec<&ShrapnelWrite>> = BTreeMap::new();
    for w in writes.iter().filter(|w| w.pc == STATUS_PC) {
        status_by_slot.entry(w.slot).or_default().push(w);
    }

    // 一枚抽 W 点（$51AA）的全律验证：RNG/ctype/Y 快照→frag 双证→W 提取式→flip→signed→
    // 配对同 visit 的 $5230。返回 (frag_type, vel_mask, W_raw, flip, signed)。红＝发现。
    let check_draw = |hist: &[&ShrapnelWrite],
                      draw_pos: usize,
                      draw: &ShrapnelWrite,
                      label: &str|
     -> (u8, u8, u8, bool, u8) {
        let (hi, lo, ctype, yfrag) = *rng_by_draw
            .get(&(draw.frame, draw.step, draw.slot))
            .unwrap_or_else(|| panic!("★{label} step {} 抽 W 点没有 RNG 快照——仪器塌", draw.step));
        assert!(
            ctype <= 4,
            "★{label} step {}：caller type {ctype} 超出 xpos/count 表 5 项——约定塌",
            draw.step
        );
        assert!(
            (1..=6).contains(&yfrag),
            "★{label} step {}：frag_type {yfrag} 超出 1..=6——表行塌",
            draw.step
        );
        let list = status_by_slot
            .get(&draw.slot)
            .unwrap_or_else(|| panic!("★{label} 槽 {} 没有任何 $51A0 status store", draw.slot));
        let pos = list.partition_point(|w| (w.frame, w.step) < (draw.frame, draw.step));
        assert!(
            pos > 0,
            "★{label} step {}：没有时序紧邻在前的 $51A0 status store——归因塌",
            draw.step
        );
        let frag_status = list[pos - 1].after;
        assert_eq!(
            frag_status, yfrag,
            "★{label} step {}：$51A0 status {frag_status:#04x} ≠ Y 寄存器 frag {yfrag:#04x}——status 语义塌",
            draw.step
        );
        let mask = VEL_MASK[yfrag as usize];
        let wraw = lo & mask;
        assert_eq!(
            wraw, draw.after,
            "★{label} step {}：W 提取式塌——$42E5 {lo:#04x} & vel_mask[{yfrag}]={mask:#04x} = {wraw:#04x} ≠ $51AA.after {:#04x}",
            draw.step, draw.after
        );
        let flip = ((hi ^ lo) & XPOS_MASK[ctype as usize]) < XPOS_HALF[ctype as usize];
        let mut sgn = wraw;
        if ctype >= 3 {
            sgn <<= 1;
        }
        if flip {
            sgn = sgn.wrapping_neg();
        }
        let cadd = hist[draw_pos + 1..]
            .iter()
            .find(|w| w.pc == C_ADD_PC)
            .unwrap_or_else(|| {
                panic!(
                    "★{label} step {} 抽 W 点后没有 $5230——visit 划分塌",
                    draw.step
                )
            });
        assert_eq!(
            cadd.frame, draw.frame,
            "★{label} step {} 的配对 $5230 跨帧——visit 划分塌",
            draw.step
        );
        assert_eq!(
            sgn, cadd.before,
            "★{label} step {}：signed 重算 {sgn:#04x} ≠ 配对 $5230.before {:#04x}——flip/ASL 律塌",
            draw.step, cadd.before
        );
        (yfrag, mask, wraw, flip, sgn)
    };

    // 13 链：P 末 visit＋N 各遍的全律验证＋mask-aware 闭合报告（第 4 条 N＝3 遍 3 draw）。
    let mut law_chain_draws = 0usize;
    let mut mask07_points = 0usize;
    let mut zero_flip_points = 0usize;
    let mut w_congruent = 0usize;
    let mut congruent8 = 0usize;
    let mut congruent16 = 0usize;
    let mut delta8_cases: Vec<usize> = Vec::new();
    for (case_no, &(f, slot)) in ev_only.iter().enumerate() {
        let label_base = case_no + 1;
        let hist = xvel_by_slot.get(&slot).unwrap_or_else(|| {
            panic!("★第 {label_base} 条槽 {slot} 没有任何 add 侧 xvel store——归因塌")
        });
        let first_n = hist
            .iter()
            .position(|w| w.frame == f)
            .unwrap_or_else(|| panic!("★第 {label_base} 条 f{f} 槽 {slot} 没有 add 侧 xvel store"));
        let mut last_n = first_n;
        while last_n + 1 < hist.len() && hist[last_n + 1].frame == f {
            last_n += 1;
        }
        let n_draws: Vec<usize> = (first_n..=last_n)
            .filter(|&idx| hist[idx].pc == W_DRAW_PC)
            .collect();
        assert!(
            !n_draws.is_empty(),
            "★第 {label_base} 条 N 组没有 $51AA——visit 划分塌"
        );
        let mut p_start = first_n - 1;
        while p_start > 0 && hist[p_start].pc != W_DRAW_PC {
            p_start -= 1;
        }
        assert_eq!(
            hist[p_start].pc, W_DRAW_PC,
            "★第 {label_base} 条 P 末 visit 无 $51AA 起点——visit 划分塌"
        );
        // N 的 caller 归因（与⑥的 P 归因同款：帧内步号 ≤ N 末抽 W 点的最大 $510E 入口的前一停点）
        let n_draw_step = hist[*n_draws.last().unwrap()].step;
        let mut n_caller = "其他";
        let mut n_found = false;
        for (i, h) in hits.iter().enumerate() {
            if h.1 == P_SHRAPNEL_ALLOC && h.0 == f && h.3 <= n_draw_step {
                n_caller = caller_name(if i == 0 { 0 } else { hits[i - 1].1 });
                n_found = true;
            }
        }
        assert!(
            n_found,
            "★第 {label_base} 条 N 的 add 找不到 $510E 入口——归因塌"
        );
        // P 末 visit 全律
        let (frag_p, mask_p, wraw_p, flip_p, sgn_p) = check_draw(
            hist,
            p_start,
            hist[p_start],
            &format!("第 {label_base} 条 P"),
        );
        law_chain_draws += 1;
        // N 各遍全律
        let mut frag_n = 0u8;
        let mut mask_n = 0u8;
        let mut wraw_n = 0u8;
        let mut flip_n = false;
        let mut sgn_n = 0u8;
        for &draw_pos in &n_draws {
            (frag_n, mask_n, wraw_n, flip_n, sgn_n) = check_draw(
                hist,
                draw_pos,
                hist[draw_pos],
                &format!("第 {label_base} 条 N"),
            );
            law_chain_draws += 1;
        }
        // 抽取点（P 末＋N 末）mask 统计与 W=0 flip 不可观测计数
        for mask in [mask_p, mask_n] {
            if mask == 0x07 {
                mask07_points += 1;
            }
        }
        if wraw_p == 0 {
            zero_flip_points += 1;
        }
        if wraw_n == 0 {
            zero_flip_points += 1;
        }
        // mask-aware W 一致（真不变量：$42E5_P & mask_P == $42E5_N & mask_N）
        if wraw_p == wraw_n {
            w_congruent += 1;
        }
        // RNG 快照：offset/Δ 报告用
        let p_snap = *rng_by_draw
            .get(&(hist[p_start].frame, hist[p_start].step, slot))
            .unwrap_or_else(|| panic!("★第 {label_base} 条 P 抽 W 点没有 RNG 快照"));
        let n_snap = *rng_by_draw
            .get(&(hist[*n_draws.last().unwrap()].frame, n_draw_step, slot))
            .unwrap_or_else(|| panic!("★第 {label_base} 条 N 抽 W 点没有 RNG 快照"));
        let (hi_p, lo_p, ctype_p) = (p_snap.0, p_snap.1, p_snap.2);
        let (hi_n, lo_n, ctype_n) = (n_snap.0, n_snap.1, n_snap.2);
        let delta16 = lo_n.wrapping_sub(lo_p) % 16;
        let delta8 = lo_n.wrapping_sub(lo_p) % 8;
        let delta_hi = hi_n.wrapping_sub(hi_p);
        if lo_p % 8 == lo_n % 8 {
            congruent8 += 1;
        }
        if lo_p % 16 == lo_n % 16 {
            congruent16 += 1;
        }
        if delta16 == 8 {
            delta8_cases.push(label_base);
        }
        println!(
            "  - 第 {label_base} 条 f{f} 槽 {slot} N caller {n_caller}：P ctype={ctype_p} off={:#04x} frag={frag_p} mask={mask_p:#04x} W_raw={wraw_p:#04x} flip={flip_p} sgn={sgn_p:#04x}｜N ctype={ctype_n} off={:#04x} frag={frag_n} mask={mask_n:#04x} W_raw={wraw_n:#04x} flip={flip_n} sgn={sgn_n:#04x}｜$42E5 {lo_p:#04x}->{lo_n:#04x} Δ%16={delta16} Δ%8={delta8} Δ$42E4={delta_hi:#04x}",
            hi_p & 0x0F,
            hi_n & 0x0F,
        );
    }
    assert_eq!(
        w_congruent, 13,
        "★mask-aware W 一致必须 13/13（$42E5_P & mask_P == $42E5_N & mask_N）——实际 {w_congruent}——真不变量塌了，这是发现"
    );
    assert_eq!(
        congruent8, 13,
        "★$42E5 mod 8 同余必须 13/13——实际 {congruent8}——mod 8 不变量塌了，这是发现"
    );

    // f10,132 双 spray：32 枚抽 W 点的 frag/mask 普查＋同款全律（ctype 3/4 的 ASL 路在此实证）
    let spray_draws: Vec<(usize, &ShrapnelWrite)> = writes
        .iter()
        .enumerate()
        .filter(|(_, w)| w.frame == F_DOUBLE_ADD && w.routine == "add" && w.pc == W_DRAW_PC)
        .collect();
    assert_eq!(
        spray_draws.len(),
        32,
        "★f{F_DOUBLE_ADD} 的 $51AA 抽 W 点必须是 32 枚（两 spray×16）——实际 {}——仪器漂了",
        spray_draws.len()
    );
    let mut spray_ctypes: BTreeMap<usize, BTreeMap<u8, usize>> = BTreeMap::new();
    let mut spray_frags: BTreeMap<usize, BTreeMap<u8, usize>> = BTreeMap::new();
    let mut spray_masks: BTreeMap<usize, BTreeMap<u8, usize>> = BTreeMap::new();
    let mut spray_offsets: BTreeMap<usize, BTreeMap<u8, usize>> = BTreeMap::new();
    let mut spray_flips: BTreeMap<usize, usize> = BTreeMap::new();
    let mut law_spray_draws = 0usize;
    for (.., draw) in &spray_draws {
        let spray_no = double_entries
            .iter()
            .take_while(|&&(entry_step, _)| entry_step <= draw.step)
            .count();
        assert!(
            (1..=2).contains(&spray_no),
            "★spray 编号 {spray_no} 越界——入口账塌"
        );
        let hist = xvel_by_slot
            .get(&draw.slot)
            .unwrap_or_else(|| panic!("★spray #{spray_no} 抽 W 点槽 {} 没有 xvel 历史", draw.slot));
        let draw_pos = hist
            .iter()
            .position(|w| w.frame == draw.frame && w.step == draw.step && w.pc == W_DRAW_PC)
            .unwrap_or_else(|| {
                panic!(
                    "★spray #{spray_no} step {} 的抽 W 点不在槽 {} 的 xvel 历史里",
                    draw.step, draw.slot
                )
            });
        let (frag, mask, _wraw, flip, _sgn) =
            check_draw(hist, draw_pos, draw, &format!("spray #{spray_no}"));
        law_spray_draws += 1;
        let snap = *rng_by_draw
            .get(&(draw.frame, draw.step, draw.slot))
            .unwrap_or_else(|| panic!("★spray #{spray_no} step {} 没有 RNG 快照", draw.step));
        *spray_ctypes
            .entry(spray_no)
            .or_default()
            .entry(snap.2)
            .or_insert(0) += 1;
        *spray_frags
            .entry(spray_no)
            .or_default()
            .entry(frag)
            .or_insert(0) += 1;
        *spray_masks
            .entry(spray_no)
            .or_default()
            .entry(mask)
            .or_insert(0) += 1;
        *spray_offsets
            .entry(spray_no)
            .or_default()
            .entry(snap.0 & 0x0F)
            .or_insert(0) += 1;
        if flip {
            *spray_flips.entry(spray_no).or_insert(0) += 1;
        }
    }
    for spray_no in 1..=2 {
        let census_total: usize = spray_ctypes
            .get(&spray_no)
            .map(|hist| hist.values().sum())
            .unwrap_or(0);
        assert_eq!(
            census_total, 16,
            "★spray #{spray_no} 抽 W 点必须 16 枚——实际 {census_total}——普查塌"
        );
        println!(
            "  - spray #{spray_no}：16 枚抽 W 点全律绿；ctype 直方图 {:?}；frag 直方图 {:?}；mask 直方图 {:?}；offset 直方图 {:?}；flip {} 枚",
            spray_ctypes[&spray_no],
            spray_frags[&spray_no],
            spray_masks[&spray_no],
            spray_offsets[&spray_no],
            spray_flips.get(&spray_no).copied().unwrap_or(0),
        );
    }
    let law_total = law_chain_draws + law_spray_draws;
    println!(
        "P288a ⑦ mask-aware W 闭合：全律 {law_total} 枚 draw 绿（13 链 {law_chain_draws}＋spray {law_spray_draws}）——W_raw=$42E5&vel_mask[frag]≡$51AA.after、frag=$51A0 status≡Y 寄存器、signed≡配对 $5230.before 逐枚验证；抽取点 mask $07 {mask07_points}/26、W=0 flip 不可观测 {zero_flip_points} 枚；mask-aware W 一致 {w_congruent}/13；$42E5 mod 8 同余 {congruent8}/13（mod 16 仅 {congruent16}/13）；Δ≡8 链 {delta8_cases:?}"
    );
    // —— ⑧ 判定 ——
    println!(
        "★P288a 判定：mask-aware W 闭合——提取式世界验证 {law_total} 枚 draw 全绿（W_raw＝$42E5 & vel_mask[frag_type]、frag_type＝$526C[ctype×16＋($42E4&$0F)]、flip＝(($42E4^$42E5)&xpos_mask[ctype])<xpos_half[ctype]、ctype≥3 加一 ASL）；26 抽取点 mask $07 {mask07_points}/26（frag 3-6 随 offset）→ Δ≡8 mod 16 六链（{delta8_cases:?}）的 bit3 全被 $07 掩掉——「mod 16 同余」从不变量降级为巧合，真不变量＝$42E5 mod 8 同余 {congruent8}/13；flip 律与 ctype≥3 ASL 路逐枚实证；spray 普查：bomb/gun 的 frag/mask 构成见逐 spray 行；机器 RAM 表字节＝DISASSEMBLY.md；世界 pin（P287g ①-⑥：死帧／写流／add 账／双 FNV／ev-fp 交叉／逐笔画像）逐字复验"
    );
}
/// 【P287g】排队②兑现（P288a 台账再登记为②）——flier x_vel 值域闭合（ROM 静态穷举＋整命双普查）：P287g 证了
/// 「同 C」13/13、P288a 证了 mask-aware W 全律 60 枚，但「C 仅 {0xE8,0x18}」仍是世界级证明、vx 值域普查未做。
/// 本批两侧闭合：静态——$434D（flier_x_vel）写点在整支程序里只有两处：$6238（LDA #$FD→STA，向左飞，x_hi=$26）
/// 与 $6247（LDA #$03→STA，向右飞，x_hi=$FE），方向标志 $76（LDY $76/BEQ 分支）只选左右不改幅度（$76 写点 8 处
/// 是波次设置）；记录 $0A 步长 4 槽（X∈{0,10,20,30}，$621C ADC #$0A/CPX #$28）；证据＝generated.rs 编译段
/// 字面量（$6236=A9 $FD/$6245=A9 $03，两枚 STA $434D,X 臂）＋DISASSEMBLY.md 全盘 5 引用 2 写。动态——整命
/// （defused，死帧 pin 10,231）双普查：spawn 点（$6238/$6247）逐枚 A/after/方向标志/x_hi/站点五重对账＋
/// flier-hit（$690F，与 $510E 1:1）逐枚 x_vel/y_vel/槽读数，命中数绑八家族 pin「飞行器被击」151。预期：
/// 全部写 ∈ {$FD,$03}、全部读 ∈ {$FD,$03}、C=vel×8 ∈ {0xE8,0x18} 与 13 链 C 互证。
/// 世界 pin（P287g ①-⑥＋P288a ⑦ 全律 60 枚）逐字复验作守卫。
#[test]
#[ignore = "P288b 探针：① 世界 flier x_vel 值域闭合（defused 整命骑＋逐指令步进，约 3~10 min）"]
fn p288b_the_flier_x_vel_value_range_closure_spawn_sites_and_the_full_life_hit_census() {
    use crate::domain_shrapnel_write_log_tests::{site_table, ShrapnelWrite, SITES};

    const CAP: u32 = 20_000;
    const WATCH_W2: u16 = 12_388;
    const W2_DEATH: u32 = 10_231;
    const W2_WATCH_TOTAL: usize = 116;
    const SLOT_BOMB_ERASE: usize = 1;
    const SLOT_BOMB_DRAW: usize = 2;
    const SLOT_SHRAPNEL: usize = 3;
    const SLOT_SHELL_PIXEL: usize = 11;
    const N_BOMB_DRAW: usize = 2;
    const N_SHELL_PIXEL: usize = 28;
    const N_BOMB_ERASE: usize = 2;
    const N_SHRAPNEL: usize = 84;
    const P_SHELL_KILL: u16 = 0x6010;
    const P_SHELL_FX: u16 = 0x6013;
    const P_FX_ENTRY: u16 = 0x6B1D;
    const P_DETONATE_KILL: u16 = 0x6A6F;
    const P_BOMB_SHRAPNEL: u16 = 0x6B2F;
    const P_SHRAPNEL_ALLOC: u16 = 0x510E;
    const P_CALL_EXPLODE_PARA: u16 = 0x4D46;
    const P_CALL_SHRP_HIT_PARA_A: u16 = 0x553B;
    const P_CALL_SHRP_HIT_PARA_B: u16 = 0x5628;
    const P_CALL_PARA_SHOT: u16 = 0x6089;
    const P_CALL_FLIER_HIT: u16 = 0x690F;
    const P_CALL_EXPLODE_GUN: u16 = 0x6C2D;
    const P285F_SEQ_FNV: u64 = 0xa268c41a855406aa;
    const P285F_DUMP_FNV: u64 = 0x41bfd8e768021ea4;
    const P286A_EVENT_TOTAL: usize = 1_214;
    const P286A_ACTIVATE: usize = 1_149;
    const P286A_PASS_AFTER: usize = 0;
    const P286A_PASS_BEFORE: usize = 65;
    const P286A_FP_TOTAL: usize = 2_874;
    const P286A_BOTH: usize = 1_201;
    const P286A_EV_ONLY: usize = 13;
    const P286A_FP_ONLY: usize = 1_673;
    const F_DOUBLE_ADD: u32 = 10_132;
    const GUN_RESIDUE_X: u8 = 168;
    const XVEL_PCS: [u16; 4] = [0x51AA, 0x51C8, 0x51EB, 0x5230];
    const STATUS_PC: u16 = 0x51A0;
    /// 【P287d】⑤ 13 条的 add 侧停点笔数（跨仪器一致性 pin：停点仪器＝逐笔仪器）。
    const P287D_TOUCHES: [usize; 13] = [11, 12, 12, 34, 11, 11, 11, 11, 12, 10, 12, 12, 12];
    /// 【P287d】⑤ 13 条的 xvel 停点笔数。
    const P287D_XVEL_COUNTS: [usize; 13] = [2, 2, 3, 7, 2, 3, 3, 2, 3, 3, 2, 2, 2];
    /// 【P287d】⑥ f10,132 两 spray：各 206 笔、共槽 11。
    const P287D_SPRAY_TOUCHES: usize = 206;
    const P287D_SPRAY_SLOTS: usize = 11;
    /// $51AA＝抽 W 点（xvel←RNG&mask）；$5230＝继承加（xvel←$52EB+xvel）。
    const W_DRAW_PC: u16 = 0x51AA;
    const C_ADD_PC: u16 = 0x5230;
    const P_SPAWN_WRITE_LEFT: u16 = 0x6238;
    const P_SPAWN_WRITE_RIGHT: u16 = 0x6247;
    const FIER_X_VEL: usize = 0x434D;
    const FIER_Y_VEL: usize = 0x434E;
    const FIER_X_HI: usize = 0x434B;
    const DIR_FLAG: usize = 0x76;

    /// FNV-1a 64——跨批校验和的尺（与算【P285f】原始读数的那把同尺）。
    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    /// 前一停点名成来源名（【P285f】／【P286b】／【P287d】同映射，历史名照登）。
    fn caller_name(pc: u16) -> &'static str {
        match pc {
            p if p == P_BOMB_SHRAPNEL => "炸弹",
            p if p == P_CALL_EXPLODE_PARA => "伞兵爆炸",
            p if p == P_CALL_SHRP_HIT_PARA_A => "破片打伞兵A",
            p if p == P_CALL_SHRP_HIT_PARA_B => "破片打伞兵B",
            p if p == P_CALL_PARA_SHOT => "伞兵被击",
            p if p == P_CALL_FLIER_HIT => "飞行器被击",
            p if p == P_CALL_EXPLODE_GUN => "枪炸",
            _ => "其他",
        }
    }

    // —— 骑乘：seed 0x0015、同律、defused；帧循环镜像 bot_ride_frame 的驱动契约 ——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0015);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    let boundary_pcs: [u16; 12] = [
        P_SHELL_KILL,
        P_SHELL_FX,
        P_FX_ENTRY,
        P_DETONATE_KILL,
        P_BOMB_SHRAPNEL,
        P_SHRAPNEL_ALLOC,
        P_CALL_EXPLODE_PARA,
        P_CALL_SHRP_HIT_PARA_A,
        P_CALL_SHRP_HIT_PARA_B,
        P_CALL_PARA_SHOT,
        P_CALL_FLIER_HIT,
        P_CALL_EXPLODE_GUN,
    ];
    let table = site_table();
    m.defuse_routines(true);
    game.arm_page_change_log();
    let mut writes: Vec<ShrapnelWrite> = Vec::new();
    let mut rng_snaps: Vec<(u32, u64, usize, u8, u8, u8, u8)> = Vec::new();
    type SpawnSnap = (u32, u64, u16, u8, u8, u8, u8, u8);
    let mut spawn_snaps: Vec<SpawnSnap> = Vec::new();
    let mut hit_snaps: Vec<(u32, u64, u8, u8, u8)> = Vec::new();
    let mut hits: Vec<(u32, u16, u8, u64)> = Vec::new();
    let mut watch_writes: Vec<(u32, u8, u8, usize)> = Vec::new();
    let mut frames: Vec<([Shrapnel; SHRAPNEL_SLOTS], [Shrapnel; SHRAPNEL_SLOTS])> = Vec::new();
    let mut frame = 0u32;
    let death = loop {
        let pre_shrapnel = game.snapshot().shrapnel;
        // —— bot_ride_frame 契约（AtRest、律驱动）：两个读者在策略动手前 ——
        let domain_view = BotView::from_snapshot(game.snapshot());
        let machine_view = BotView::from_snapshot(&m.domain_snapshot());
        assert_eq!(
            domain_view, machine_view,
            "frame {frame}: the two readers disagree about what the policy is allowed to see"
        );
        let key = match state.law {
            Some(law) => law(&domain_view, &mut history, latch.frame),
            None => unreachable!("P287e 骑乘是律驱动的"),
        };
        if let Some(key) = key {
            m.key_down(key);
            latch.issue(key);
            game.press_key(key);
        }
        let reading = m.device_readings();
        assert_eq!(
            reading,
            latch.input(),
            "frame {frame}: the device ports did not hand over the byte the latch predicts"
        );
        let board_num = m.domain_snapshot().paddle_num;
        let session_num = game.snapshot().paddle_num;
        assert_eq!(
            session_num, board_num,
            "frame {frame}: the session is about to read port {session_num} while the board's `$42DE` names port {board_num}"
        );
        let ran = game.tick(reading.paddle_count, reading.paddle_buttons);
        assert_eq!(
            ran.paddle_count, reading.paddle_count,
            "frame {frame}: the session derived a different count for its own port"
        );
        assert_eq!(
            ran.keyboard, reading.keyboard,
            "frame {frame}: the session's own latch answered a different keyboard byte"
        );
        assert_eq!(
            game.reseat_report(),
            None,
            "frame {frame}: the reseat cycle declined the frame (city edge or stop-row debt)"
        );
        assert_eq!(
            game.para_landing_debt(),
            None,
            "frame {frame}: the para pass declined the frame — a $4B04 landing read left the ground or the stop-row tables"
        );
        latch.advance();
        let spkr_before = m.bus.spkr;
        // —— 帧体步进：与 ride_frame_body_watched 同一指令序列、同边界；
        //    另记 26 枚具名 store 的逐笔 before/after 与 12 枚边界停点（含步号）——
        //    与【P287c】step_logged 同款结构（stop 条件 steps>0 ∧ 边界）。——
        let mut steps = 0u64;
        let pc = loop {
            let pc = m.cpu.pc;
            if steps > 0 && (pc == MAIN || pc == KEYLOOP) {
                break pc;
            }
            if boundary_pcs.contains(&pc) {
                hits.push((frame, pc, m.cpu.x, steps));
            }
            if pc == P_CALL_FLIER_HIT {
                let x = m.cpu.x as usize;
                hit_snaps.push((
                    frame,
                    steps,
                    m.cpu.x,
                    m.ram()[FIER_X_VEL + x],
                    m.ram()[FIER_Y_VEL + x],
                ));
            }
            let idx = table[pc as usize];
            if idx >= 0 {
                let s = &SITES[idx as usize];
                let slot = m.cpu.x as usize;
                let target = s.abs.wrapping_add(m.cpu.x as u16);
                let before = m.ram()[target as usize];
                m.step();
                let after = m.ram()[target as usize];
                writes.push(ShrapnelWrite {
                    frame,
                    step: steps,
                    pc,
                    field: s.field,
                    routine: s.routine,
                    slot,
                    target,
                    before,
                    after,
                });
                if pc == W_DRAW_PC {
                    rng_snaps.push((
                        frame,
                        steps,
                        slot,
                        m.ram()[0x42E4],
                        m.ram()[0x42E5],
                        m.ram()[0x52E2],
                        m.cpu.y,
                    ));
                }
            } else {
                m.step();
            }
            if pc == P_SPAWN_WRITE_LEFT || pc == P_SPAWN_WRITE_RIGHT {
                let x = m.cpu.x as usize;
                spawn_snaps.push((
                    frame,
                    steps,
                    pc,
                    m.cpu.x,
                    m.cpu.a,
                    m.ram()[DIR_FLAG],
                    m.ram()[FIER_X_HI + x],
                    m.ram()[FIER_X_VEL + x],
                ));
            }
            steps += 1;
            assert!(
                steps < 4_000_000,
                "frame {frame}: no frame boundary in 4M steps"
            );
        };
        m.key_up();
        let spkr_delta = m.bus.spkr - spkr_before;
        let predicted = game
            .frame_sound()
            .expect("Game::tick ran a frame body, so the frame has a speaker axis")
            .spkr_reads();
        assert_eq!(
            spkr_delta, predicted,
            "frame {frame}: the board strobed the speaker {spkr_delta} times inside `MAIN` while the frame body predicted {predicted}"
        );
        for change in game.page().page_changes() {
            if change.addr == WATCH_W2 {
                watch_writes.push((frame, change.before, change.after, p252_slot(change.writer)));
            }
        }
        let post_shrapnel = game.snapshot().shrapnel;
        frames.push((pre_shrapnel, post_shrapnel));
        if pc != MAIN {
            assert_eq!(
                pc, KEYLOOP,
                "★defused 骑：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
            );
            break frame;
        }
        frame += 1;
        assert!(frame < CAP, "★defused 骑：这条命在 {CAP} 帧内没死");
    };

    // —— ① 世界 pin（【P287d】① 逐字同款）——
    assert_eq!(
        death, W2_DEATH,
        "★defused 骑死在 f{death} 不是 {W2_DEATH}——漏斗漂了，本批逐笔读数失去参照"
    );
    assert_eq!(
        frames.len(),
        (death + 1) as usize,
        "★帧账必须是 death+1（0..={death} 帧）——实际 {}",
        frames.len()
    );
    assert_eq!(
        watch_writes.len(),
        W2_WATCH_TOTAL,
        "★W2 对照骑 $3064 写流必须仍是 {W2_WATCH_TOTAL} 笔——漏斗漂了"
    );
    let n_bomb_draw = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .count();
    let n_shell_pixel = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHELL_PIXEL)
        .count();
    let n_bomb_erase = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_ERASE)
        .count();
    let shrap_writes: Vec<(u32, u8, u8)> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHRAPNEL)
        .map(|w| (w.0, w.1, w.2))
        .collect();
    let n_shrapnel = shrap_writes.len();
    assert_eq!(
        n_bomb_draw, N_BOMB_DRAW,
        "★BombDraw 必须仍是 {N_BOMB_DRAW} 笔"
    );
    assert_eq!(
        n_shell_pixel, N_SHELL_PIXEL,
        "★ShellPixel 必须仍是 {N_SHELL_PIXEL} 笔"
    );
    assert_eq!(
        n_bomb_erase, N_BOMB_ERASE,
        "★BombErase 必须仍是 {N_BOMB_ERASE} 笔"
    );
    assert_eq!(n_shrapnel, N_SHRAPNEL, "★Shrapnel 必须仍是 {N_SHRAPNEL} 笔");
    println!(
        "P287g ① 世界 pin：死 {death}／帧 {}／写流 {W2_WATCH_TOTAL} 笔＝BombDraw {n_bomb_draw}＋ShellPixel {n_shell_pixel}＋BombErase {n_bomb_erase}＋Shrapnel {n_shrapnel}；逐笔日志 {} 笔 store（26 枚具名点）",
        frames.len(),
        writes.len()
    );

    // —— ② add 全账＋八家族计数＋窗划分双 FNV（【P287d】② 逐字同款；hits 换成本批边界停点流）——
    let mut bomb_sources: Vec<(u32, u8, &'static str)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_BOMB_SHRAPNEL {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let kind: &'static str = if caller_pc == P_FX_ENTRY {
            "壳杀"
        } else if caller_pc == P_DETONATE_KILL {
            "引爆"
        } else {
            "其他"
        };
        bomb_sources.push((hit.0, hit.2, kind));
    }
    assert_eq!(
        bomb_sources.iter().filter(|s| s.2 == "其他").count(),
        0,
        "★每笔 $6B2F 都必须有观察集内的 caller（前一停 $6B1D 或 $6A6F）"
    );
    assert_eq!(
        bomb_sources.len(),
        7,
        "★炸弹 add 事件应恰 7 笔（壳杀 6＋引爆 1）"
    );
    let mut alloc_sources: Vec<(u32, String, u8)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_SHRAPNEL_ALLOC {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let name = caller_name(caller_pc);
        if name == "炸弹" {
            let kind = bomb_sources
                .iter()
                .find(|s| s.0 == hit.0)
                .map(|s| s.2)
                .unwrap_or("其他");
            alloc_sources.push((hit.0, format!("炸弹·{kind}"), hit.2));
        } else {
            alloc_sources.push((hit.0, name.to_string(), hit.2));
        }
    }
    let n_alloc = alloc_sources.len();
    assert_eq!(
        alloc_sources.iter().filter(|s| s.1 == "其他").count(),
        0,
        "★每笔 $510E 都必须有 ROM 名册内的 caller"
    );
    assert_eq!(
        n_alloc, 330,
        "★add 全账必须仍是 330 笔（【P285f】）——实际 {n_alloc}"
    );
    let mut family_counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, label, _) in &alloc_sources {
        *family_counts.entry(label.as_str()).or_insert(0) += 1;
    }
    let expected_family: BTreeMap<&str, usize> = BTreeMap::from([
        ("伞兵爆炸", 1),
        ("伞兵被击", 150),
        ("枪炸", 1),
        ("炸弹·壳杀", 6),
        ("炸弹·引爆", 1),
        ("破片打伞兵A", 11),
        ("破片打伞兵B", 9),
        ("飞行器被击", 151),
    ]);
    assert_eq!(
        family_counts, expected_family,
        "★家族计数漂了（实际 {family_counts:?}）"
    );
    let mut per_source: Vec<Vec<u32>> = vec![Vec::new(); n_alloc];
    let mut orphan_frames: Vec<u32> = Vec::new();
    for w in &shrap_writes {
        let mut owner: Option<usize> = None;
        for (si, src) in alloc_sources.iter().enumerate() {
            if src.0 <= w.0 {
                owner = Some(si);
            } else {
                break;
            }
        }
        match owner {
            Some(si) => per_source[si].push(w.0),
            None => orphan_frames.push(w.0),
        }
    }
    assert_eq!(
        orphan_frames.len(),
        0,
        "★每笔破片墨都必须落在某个 add 事件的窗内——孤笔 {orphan_frames:?}"
    );
    let mut seq: Vec<u8> = Vec::new();
    for ((src_frame, label, _), strokes) in alloc_sources.iter().zip(per_source.iter()) {
        seq.extend_from_slice(&src_frame.to_le_bytes());
        seq.extend_from_slice(label.as_bytes());
        seq.extend_from_slice(&(strokes.len() as u16).to_le_bytes());
    }
    let seq_fnv = fnv1a64(&seq);
    assert_eq!(
        seq_fnv, P285F_SEQ_FNV,
        "★add 账校验和与【P285f】原始读数不同（0x{seq_fnv:016x}）——本批不是同一个世界"
    );
    let dump: Vec<String> = shrap_writes
        .iter()
        .map(|(f, b, a)| format!("f{f}:{b:#04x}->{a:#04x}"))
        .collect();
    let dump_fnv = fnv1a64(dump.join(" ").as_bytes());
    assert_eq!(
        dump_fnv, P285F_DUMP_FNV,
        "★84 笔全清单校验和与【P285f】原始读数不同（0x{dump_fnv:016x}）"
    );
    println!(
        "P287g ② add 全账：{n_alloc} 笔＝炸弹 7（壳杀 6＋引爆 1）＋非炸弹 323；八家族逐数同；校验和 seq 0x{seq_fnv:016x}／dump 0x{dump_fnv:016x} 与【P285f】逐字同"
    );

    // —— ③ 写事件×写足迹复算（【P287d】③ 逐字同款）＋仅事件 13 条 ——
    let mut write_events: Vec<(u32, usize, u8)> = Vec::new();
    for (f, (pre_shrapnel, post_shrapnel)) in frames.iter().enumerate() {
        for i in 0..SHRAPNEL_SLOTS {
            let pre = &pre_shrapnel[i];
            let post = &post_shrapnel[i];
            if pre.status < 3 && post.status >= 3 {
                write_events.push((f as u32, i, b'a'));
            } else if pre.status >= 3 && post.status >= 3 {
                let mirror_synced = (post.old_x_column, post.old_y) == (pre.x_column, pre.y);
                let mirror_frozen =
                    (post.old_x_column, post.old_y) == (pre.old_x_column, pre.old_y);
                let new_moved = (post.x_column, post.y) != (pre.x_column, pre.y);
                if !mirror_synced && mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'b'));
                } else if !mirror_synced && !mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'c'));
                }
            }
        }
    }
    let n_activate = write_events.iter().filter(|e| e.2 == b'a').count();
    let n_pass_after = write_events.iter().filter(|e| e.2 == b'b').count();
    let n_pass_before = write_events.iter().filter(|e| e.2 == b'c').count();
    let mut fp: Vec<Vec<usize>> = vec![Vec::new(); frames.len()];
    for (f, (pre_shrapnel, post_shrapnel)) in frames.iter().enumerate() {
        for (i, (pre, post)) in pre_shrapnel.iter().zip(post_shrapnel.iter()).enumerate() {
            if pre.x_velocity != post.x_velocity {
                fp[f].push(i);
            }
        }
    }
    let n_fp: usize = fp.iter().map(|row| row.len()).sum();
    let ev_set: BTreeSet<(u32, usize)> = write_events.iter().map(|&(f, s, _)| (f, s)).collect();
    let fp_set: BTreeSet<(u32, usize)> = fp
        .iter()
        .enumerate()
        .flat_map(|(f, row)| row.iter().map(move |&slot| (f as u32, slot)))
        .collect();
    let ev_with_fp = ev_set.iter().filter(|k| fp_set.contains(k)).count();
    let ev_without_fp = ev_set.len() - ev_with_fp;
    let fp_without_ev = fp_set.len() - ev_with_fp;
    assert_eq!(
        write_events.len(),
        P286A_EVENT_TOTAL,
        "★⑦ 事件总数必须复现 {P286A_EVENT_TOTAL}——实际 {}",
        write_events.len()
    );
    assert_eq!(
        (n_activate, n_pass_after, n_pass_before),
        (P286A_ACTIVATE, P286A_PASS_AFTER, P286A_PASS_BEFORE),
        "★a/b/c 构成必须复现——实际 {n_activate}/{n_pass_after}/{n_pass_before}"
    );
    assert_eq!(
        n_fp, P286A_FP_TOTAL,
        "★写足迹必须复现 {P286A_FP_TOTAL}——实际 {n_fp}"
    );
    assert_eq!(ev_with_fp, P286A_BOTH, "★「两者」必须复现 {P286A_BOTH}");
    assert_eq!(
        ev_without_fp, P286A_EV_ONLY,
        "★「仅事件」必须复现 {P286A_EV_ONLY}——实际 {ev_without_fp}"
    );
    assert_eq!(
        fp_without_ev, P286A_FP_ONLY,
        "★「仅足迹」必须复现 {P286A_FP_ONLY}——实际 {fp_without_ev}"
    );
    let ev_only: Vec<(u32, usize)> = ev_set
        .iter()
        .filter(|k| !fp_set.contains(k))
        .copied()
        .collect();
    assert_eq!(
        ev_only.len(),
        P286A_EV_ONLY,
        "★仅事件样本必须 {P286A_EV_ONLY} 条——实际 {}",
        ev_only.len()
    );
    println!(
        "P287g ③ 交叉复算：事件 {}（a {n_activate}／b {n_pass_after}／c {n_pass_before}）× 足迹 {n_fp}；两者 {ev_with_fp}、仅事件 {ev_without_fp}、仅足迹 {fp_without_ev}——逐数同",
        write_events.len(),
    );

    // —— ④ 13 条逐笔：每笔 add 侧 store 的 before/after（跨仪器 pin＝【P287d】⑤ 笔数）——
    // $510E 入口按帧分组（步号升序）；一笔 add 侧 store 的 owner＝同帧内步号 ≤ 它的
    // 最大入口（add 只能经 $510E 进入，同帧两入口之间无嵌套）。
    let mut entries_by_frame: BTreeMap<u32, Vec<(u64, u8)>> = BTreeMap::new();
    for &(f, pc, x, step) in &hits {
        if pc == P_SHRAPNEL_ALLOC {
            entries_by_frame.entry(f).or_default().push((step, x));
        }
    }
    let mut total_xvel = 0usize;
    let mut total_xvel_same = 0usize;
    let mut all_same_cases = 0usize;
    for (case_no, &(f, slot)) in ev_only.iter().enumerate() {
        let case_writes: Vec<&ShrapnelWrite> = writes
            .iter()
            .filter(|w| w.frame == f && w.slot == slot && w.routine == "add")
            .collect();
        assert_eq!(
            case_writes.len(),
            P287D_TOUCHES[case_no],
            "★第 {} 条 f{f} 槽 {slot}：逐笔仪器数出 {} 笔 add 侧 store，【P287d】⑤ 停点仪器是 {} 笔——两仪器在同一世界上不一致，这是发现",
            case_no + 1,
            case_writes.len(),
            P287D_TOUCHES[case_no]
        );
        let entries = entries_by_frame
            .get(&f)
            .unwrap_or_else(|| panic!("★第 {} 条 f{f}：帧内没有 $510E 入口——归因塌", case_no + 1));
        let owners: BTreeSet<usize> = case_writes
            .iter()
            .map(|w| {
                let mut owner = None;
                for (i, &(s0, _)) in entries.iter().enumerate() {
                    if s0 <= w.step {
                        owner = Some(i);
                    } else {
                        break;
                    }
                }
                owner.unwrap_or_else(|| {
                    panic!(
                        "★第 {} 条 f{f} 槽 {slot} step {}：没有任何 $510E 入口在它之前——归因塌",
                        case_no + 1,
                        w.step
                    )
                })
            })
            .collect();
        assert_eq!(
            owners.len(),
            1,
            "★第 {} 条 f{f} 槽 {slot}：add 侧 store 跨 {} 个 $510E 入口 {owners:?}——【P287d】「单笔 add」在逐笔仪器下塌了，这是发现",
            case_no + 1,
            owners.len()
        );
        let owner = *owners.iter().next().unwrap();
        let (entry_step, entry_x) = entries[owner];
        let xvel_ws: Vec<&&ShrapnelWrite> = case_writes
            .iter()
            .filter(|w| XVEL_PCS.contains(&w.pc))
            .collect();
        assert_eq!(
            xvel_ws.len(),
            P287D_XVEL_COUNTS[case_no],
            "★第 {} 条 f{f} 槽 {slot}：xvel 笔数 {}≠【P287d】⑤ 的 {}——仪器不一致",
            case_no + 1,
            xvel_ws.len(),
            P287D_XVEL_COUNTS[case_no]
        );
        let n_same = xvel_ws.iter().filter(|w| w.before == w.after).count();
        let n_status = case_writes.iter().filter(|w| w.pc == STATUS_PC).count();
        let kinds: Vec<u8> = write_events
            .iter()
            .filter(|e| e.0 == f && e.1 == slot)
            .map(|e| e.2)
            .collect();
        if kinds.contains(&b'a') {
            assert!(
                n_status >= 1,
                "★第 {} 条 f{f} 槽 {slot}：kind 'a' 没有具名的 {STATUS_PC:#06X} status store——机械前提塌",
                case_no + 1
            );
        }
        total_xvel += xvel_ws.len();
        total_xvel_same += n_same;
        if n_same == xvel_ws.len() {
            all_same_cases += 1;
        }
        println!(
            "  - 第 {} 条 f{f} 槽 {slot} kind {}：add#{owner}（$510E 入口 step {entry_step}、入口 X={entry_x}）add 侧 {} 笔＝xvel {}（同值 {n_same}／改动 {}）＋status {n_status}——{}",
            case_no + 1,
            String::from_utf8(kinds).unwrap_or_else(|_| "?".to_string()),
            case_writes.len(),
            xvel_ws.len(),
            xvel_ws.len() - n_same,
            if n_same == xvel_ws.len() {
                "逐笔全同值——「同速重写」逐笔成立"
            } else {
                "有改动笔——逐笔画像见下"
            },
        );
        for w in xvel_ws {
            println!(
                "      xvel @{:#06X} step {}：{:#04x} -> {:#04x}（{}）",
                w.pc,
                w.step,
                w.before,
                w.after,
                if w.before == w.after {
                    "同值"
                } else {
                    "改动"
                }
            );
        }
    }
    println!(
        "P287g ④ 13 条逐笔完成：xvel 共 {total_xvel} 笔＝同值 {total_xvel_same}／改动 {}；逐笔全同值 {} 条；add 侧笔数与【P287d】⑤ 逐条一致（跨仪器一致）",
        total_xvel - total_xvel_same,
        all_same_cases
    );

    // —— ⑤ f10,132 双 add：两 spray 的逐笔画像（跨仪器 pin＝【P287d】⑥ 的 206 笔／11 槽）——
    let double_entries = entries_by_frame
        .get(&F_DOUBLE_ADD)
        .unwrap_or_else(|| panic!("★f{F_DOUBLE_ADD} 帧内没有 $510E 入口"));
    assert_eq!(
        double_entries.len(),
        2,
        "★f{F_DOUBLE_ADD} 必须恰两停 $510E（【P285f】同帧双 add）——实际 {}",
        double_entries.len()
    );
    let mut spray_slots: Vec<BTreeSet<usize>> = Vec::new();
    let mut spray_same: Vec<usize> = Vec::new();
    let mut spray_total: Vec<usize> = Vec::new();
    for (k, &(s0, _)) in double_entries.iter().enumerate() {
        let s1 = if k + 1 < double_entries.len() {
            double_entries[k + 1].0
        } else {
            u64::MAX
        };
        let call_writes: Vec<&ShrapnelWrite> = writes
            .iter()
            .filter(|w| {
                w.frame == F_DOUBLE_ADD && w.routine == "add" && w.step >= s0 && w.step < s1
            })
            .collect();
        let slots: BTreeSet<usize> = call_writes.iter().map(|w| w.slot).collect();
        let n_same = call_writes.iter().filter(|w| w.before == w.after).count();
        let mut pc_hist: BTreeMap<u16, usize> = BTreeMap::new();
        for w in &call_writes {
            *pc_hist.entry(w.pc).or_insert(0) += 1;
        }
        let mut field_hist: BTreeMap<(&'static str, bool), usize> = BTreeMap::new();
        for w in &call_writes {
            *field_hist
                .entry((w.field, w.before == w.after))
                .or_insert(0) += 1;
        }
        let family = alloc_sources
            .iter()
            .filter(|(af, _, _)| *af == F_DOUBLE_ADD)
            .nth(k)
            .map(|(_, label, _)| label.as_str())
            .unwrap_or("未知");
        spray_slots.push(slots.clone());
        spray_same.push(n_same);
        spray_total.push(call_writes.len());
        println!(
            "  - spray #{}（{family}、$510E 入口 step {s0}）：add 侧 {} 笔＝同值 {n_same}／改动 {}；落 {} 槽 {slots:?}；pc 直方图 {:?}",
            k + 1,
            call_writes.len(),
            call_writes.len() - n_same,
            slots.len(),
            pc_hist
        );
        println!("      字段×同值构成：{field_hist:?}");
        assert_eq!(
            call_writes.len(),
            P287D_SPRAY_TOUCHES,
            "★spray #{} 笔数 {}≠【P287d】⑥ 的 {}——仪器不一致，这是发现",
            k + 1,
            call_writes.len(),
            P287D_SPRAY_TOUCHES
        );
        assert_eq!(
            slots.len(),
            P287D_SPRAY_SLOTS,
            "★spray #{} 槽数 {}≠【P287d】⑥ 的 {}——仪器不一致",
            k + 1,
            slots.len(),
            P287D_SPRAY_SLOTS
        );
    }
    assert_eq!(
        spray_slots[0], spray_slots[1],
        "★两 spray 的槽集必须相同（【P287d】⑥ 共槽 11）"
    );
    let shared: Vec<usize> = spray_slots[0].iter().copied().collect();
    let skipped: Vec<usize> = (0..SHRAPNEL_SLOTS)
        .filter(|s| !shared.contains(s))
        .collect();
    let pre = &frames[F_DOUBLE_ADD as usize].0;
    for &s in &skipped {
        let p = &pre[s];
        println!(
            "  - 跳过槽 {s}：pre status={} xvel={} yvel={} x={} y={} old_status={}",
            p.status, p.x_velocity, p.y_velocity, p.x_column, p.y, p.old_status
        );
    }
    let gun_entry_x = {
        let gun_hit = hits
            .iter()
            .find(|h| h.0 == F_DOUBLE_ADD && h.1 == P_SHRAPNEL_ALLOC && h.2 == GUN_RESIDUE_X)
            .expect("★枪炸 add 的 $510E 停 X 必须是残值 168（【P286b】互证）");
        gun_hit.2
    };
    println!(
        "P287g ⑤ f{F_DOUBLE_ADD} 双 spray：各 {} 笔（同值 {}／{}）同落 {} 槽 {shared:?}；跳过槽 {skipped:?}；枪炸入口 X={gun_entry_x} 残值互证",
        spray_total[0],
        spray_same[0],
        spray_total[0] - spray_same[0],
        shared.len()
    );

    // —— ⑥ 前 writer 闭合（P287f 排队①）：13 条链每条找出「把旧值留在槽里的那笔 add」（P），
    //    对比继承常数 C、带号随机速度、以及两枚抽 W 点的 $42E5 快照同余；
    //    顺带数 add 内重访（每枚 51AA＝一遍；预算尽回卷＋status<3 可复用——P287f「同帧 3 add」
    //    的误读在此被 owner 单入口事实＋逐笔重访计数纠正）。——
    let mut xvel_by_slot: BTreeMap<usize, Vec<&ShrapnelWrite>> = BTreeMap::new();
    for w in writes
        .iter()
        .filter(|w| w.routine == "add" && XVEL_PCS.contains(&w.pc))
    {
        xvel_by_slot.entry(w.slot).or_default().push(w);
    }
    for v in xvel_by_slot.values_mut() {
        v.sort_by_key(|w| (w.frame, w.step));
    }
    type RngKey = (u32, u64, usize);
    type RngSnap = (u8, u8, u8, u8);
    let mut rng_by_draw: BTreeMap<RngKey, RngSnap> = BTreeMap::new();
    for &(f, s, slot, hi, lo, ctype_snap, frag_snap) in &rng_snaps {
        rng_by_draw.insert((f, s, slot), (hi, lo, ctype_snap, frag_snap));
    }
    let mut same_c = 0usize;
    let mut same_signed = 0usize;
    let mut congruent16 = 0usize;
    let mut p_flier = 0usize;
    let mut visits_hist: BTreeMap<usize, usize> = BTreeMap::new();
    for (case_no, &(f, slot)) in ev_only.iter().enumerate() {
        let hist = xvel_by_slot.get(&slot).unwrap_or_else(|| {
            panic!(
                "★第 {} 条 槽 {slot} 没有任何 add 侧 xvel store——归因塌",
                case_no + 1
            )
        });
        let first_n = hist.iter().position(|w| w.frame == f).unwrap_or_else(|| {
            panic!(
                "★第 {} 条 f{f} 槽 {slot} 没有 add 侧 xvel store",
                case_no + 1
            )
        });
        let mut last_n = first_n;
        while last_n + 1 < hist.len() && hist[last_n + 1].frame == f {
            last_n += 1;
        }
        let n_stores = &hist[first_n..=last_n];
        let visits = n_stores.iter().filter(|w| w.pc == W_DRAW_PC).count();
        *visits_hist.entry(visits).or_insert(0) += 1;
        let c_stores: Vec<&ShrapnelWrite> = n_stores
            .iter()
            .filter(|w| w.pc == C_ADD_PC)
            .copied()
            .collect();
        assert!(
            !c_stores.is_empty(),
            "★第 {} 条没有 $5230——visit 划分假设塌",
            case_no + 1
        );
        let c_n = c_stores[0].after.wrapping_sub(c_stores[0].before);
        assert!(
            c_stores
                .iter()
                .all(|w| w.after.wrapping_sub(w.before) == c_n),
            "★第 {} 条各 visit 的 C 不一致——「同一 add」假设塌了，这是发现",
            case_no + 1
        );
        let pre_val = frames[f as usize].0[slot].x_velocity;
        let post_val = frames[f as usize].1[slot].x_velocity;
        assert_eq!(
            (pre_val, post_val),
            (n_stores[0].before, c_stores[c_stores.len() - 1].after),
            "★第 {} 条帧界 pre/post ≠ 链首 before／链尾 after——「仅事件」条件或速度律塌了",
            case_no + 1
        );
        assert!(
            first_n > 0,
            "★第 {} 条没有前 writer——该槽 xvel 从未被 add 写过",
            case_no + 1
        );
        let mut p_start = first_n - 1;
        while p_start > 0 && hist[p_start].pc != W_DRAW_PC {
            p_start -= 1;
        }
        assert_eq!(
            hist[p_start].pc,
            W_DRAW_PC,
            "★第 {} 条 P 末 visit 无 $51AA 起点——visit 划分假设塌",
            case_no + 1
        );
        let p_group = &hist[p_start..first_n];
        let p_c_stores: Vec<&ShrapnelWrite> = p_group
            .iter()
            .filter(|w| w.pc == C_ADD_PC)
            .copied()
            .collect();
        assert!(
            !p_c_stores.is_empty(),
            "★第 {} 条 P 末 visit 没有 $5230",
            case_no + 1
        );
        let p_last = *p_c_stores.last().unwrap();
        assert_eq!(
            p_last.after,
            n_stores[0].before,
            "★第 {} 条 P 末 $5230 的 after ≠ N 链首旧值——速度律塌了，这是发现",
            case_no + 1
        );
        let c_p = p_last.after.wrapping_sub(p_last.before);
        let signed_p = p_last.before;
        let n_last = *c_stores.last().unwrap();
        let signed_n = n_last.before;
        let w_n = n_stores.iter().rfind(|w| w.pc == W_DRAW_PC).unwrap().after;
        let w_p = hist[p_start].after;
        let n_draw_step = n_stores.iter().rfind(|w| w.pc == W_DRAW_PC).unwrap().step;
        let rng_n = *rng_by_draw
            .get(&(f, n_draw_step, slot))
            .unwrap_or_else(|| panic!("★第 {} 条 N 抽 W 点没有 RNG 快照", case_no + 1));
        let rng_p = *rng_by_draw
            .get(&(p_group[0].frame, p_group[0].step, slot))
            .unwrap_or_else(|| panic!("★第 {} 条 P 抽 W 点没有 RNG 快照", case_no + 1));
        let p_frame = p_group[0].frame;
        let p_step = p_group[0].step;
        let mut p_caller = "其他";
        let mut found_entry = false;
        for (i, h) in hits.iter().enumerate() {
            if h.1 == P_SHRAPNEL_ALLOC && h.0 == p_frame && h.3 <= p_step {
                p_caller = caller_name(if i == 0 { 0 } else { hits[i - 1].1 });
                found_entry = true;
            }
        }
        assert!(
            found_entry,
            "★第 {} 条 P 的 add 找不到 $510E 入口——归因塌",
            case_no + 1
        );
        let sc = c_p == c_n;
        let ss = signed_p == signed_n;
        let cg = rng_n.1 % 16 == rng_p.1 % 16;
        if sc {
            same_c += 1;
        }
        if ss {
            same_signed += 1;
        }
        if cg {
            congruent16 += 1;
        }
        if p_caller == "飞行器被击" {
            p_flier += 1;
        }
        let vx = |c: u8| ((c as i8) as i16) / 8;
        println!(
            "  - 第 {} 条 f{f} 槽 {slot}：N {visits} 遍 C={c_n:#04x}（vx={:>3}）｜P f{p_frame} {p_caller} C={c_p:#04x}（vx={:>3}）｜W {w_p:#04x}->{w_n:#04x} 带号 {signed_p:#04x}->{signed_n:#04x}｜$42E5 {:#04x}->{:#04x} Δ%16={}",
            case_no + 1,
            vx(c_n),
            vx(c_p),
            rng_p.1,
            rng_n.1,
            (rng_n.1.wrapping_sub(rng_p.1)) % 16,
        );
        println!(
            "    对比：同C={sc} 同带号={ss} mod16同余={cg}（$42E4 N={:#04x} P={:#04x}）",
            rng_n.0, rng_p.0
        );
    }
    println!(
        "P287g ⑥ 前 writer 闭合：同 C {same_c}/13、同带号速度 {same_signed}/13、$42E5 mod 16 同余 {congruent16}/13、P 为飞行器被击 {p_flier}/13；N 的 add 内重访分布 {visits_hist:?}——3 遍那条＝同 add 重访（P287f「同帧 3 add」勘正于此）"
    );
    // spray 重访分解：16 枚 status store 落 11 槽——每槽计数，重访槽＝机理直证
    let double_entries = entries_by_frame
        .get(&F_DOUBLE_ADD)
        .unwrap_or_else(|| panic!("★f{F_DOUBLE_ADD} 帧内没有 $510E 入口"));
    for (k, &(s0, _)) in double_entries.iter().enumerate() {
        let s1 = if k + 1 < double_entries.len() {
            double_entries[k + 1].0
        } else {
            u64::MAX
        };
        let mut per_slot: BTreeMap<usize, usize> = BTreeMap::new();
        for w in writes.iter().filter(|w| {
            w.frame == F_DOUBLE_ADD
                && w.routine == "add"
                && w.step >= s0
                && w.step < s1
                && w.pc == STATUS_PC
        }) {
            *per_slot.entry(w.slot).or_insert(0) += 1;
        }
        let doubled: Vec<(usize, usize)> = per_slot
            .iter()
            .filter(|(_, c)| **c > 1)
            .map(|(s, c)| (*s, *c))
            .collect();
        println!(
            "  - spray #{} status 每槽计数：{per_slot:?}；重访槽（次数）{doubled:?}",
            k + 1
        );
    }

    // —— ⑦ mask-aware W 闭合（P287g 排队①兑现）：提取式的世界验证 ——
    //    P287f 的算术恒等式（旧值＝±W＋C）里 W 的来路在此逐 draw 验证：
    //    W_raw＝$42E5 & vel_mask[frag_type]；frag_type＝$526C[($42E4&$0F)＋ctype×16]
    //    （type=2 行在 $528C：offset 0-2→frag 1、3-5→frag 2、6-8→frag 3、9-11→frag 4、
    //    12-13→frag 5、14-15→frag 6）；vel_mask（$52D5）按 frag_type 索引：frag 1/2→$0F、
    //    frag 3-6→$07——bit3 被掩掉。flip＝(($42E4^$42E5) & xpos_mask[ctype]) < xpos_half[ctype]
    //    ——xpos 表按 caller type 索引（与 vel 表是两个 Y）；ctype≥3 时 xvel 先经 $51C8 内存
    //    ASL（×2）再进 flip 判定；signed＝flip ? −xvel : xvel；xvel_final＝signed＋C
    //    （$52EB＝caller vel_x×8）。机器 RAM 的表字节先与 DISASSEMBLY.md 逐字节对账——
    //    数据以原盘字节为准，文档漂移在此红。
    /// $526C frag_type 表：行＝caller type（×16），列＝$42E4&$0F（DISASSEMBLY.md，下方机器对账）。
    const FRAG_TAB: [u8; 80] = [
        0x01, 0x01, 0x01, 0x01, 0x02, 0x02, 0x02, 0x02, 0x01, 0x01, 0x01, 0x01, 0x02, 0x02, 0x02,
        0x02, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01,
        0x01, 0x01, 0x01, 0x01, 0x01, 0x02, 0x02, 0x02, 0x03, 0x03, 0x03, 0x04, 0x04, 0x04, 0x05,
        0x05, 0x06, 0x06, 0x01, 0x01, 0x01, 0x01, 0x02, 0x02, 0x02, 0x02, 0x01, 0x01, 0x01, 0x01,
        0x02, 0x02, 0x02, 0x02, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x01, 0x02, 0x03, 0x04, 0x05,
        0x06, 0x01, 0x02, 0x03, 0x04,
    ];
    /// $52D5 vel_mask：frag_type 索引（frag 0→$00 不出现；frag 1/2→$0F；frag 3-6→$07）。
    const VEL_MASK: [u8; 7] = [0x00, 0x0F, 0x0F, 0x07, 0x07, 0x07, 0x07];
    /// $52C6 xpos_mask／$52CB xpos_half：caller type 索引（flip 测试用这两张表，不是 vel 表）。
    const XPOS_MASK: [u8; 5] = [0x07, 0x07, 0x0F, 0x03, 0x07];
    const XPOS_HALF: [u8; 5] = [0x04, 0x04, 0x08, 0x02, 0x04];
    /// $52D0 count_tab：caller type 索引（碎片数＝count_tab[ctype]＋$42E4&$03）。
    const COUNT_TAB: [u8; 5] = [0x06, 0x03, 0x0B, 0x0E, 0x0E];

    let machine_frag_tab: Vec<u8> = (0x526C..0x52BC)
        .map(|addr| m.ram()[addr as usize])
        .collect();
    assert_eq!(
        machine_frag_tab, FRAG_TAB,
        "★机器 RAM $526C frag_type 表 ≠ DISASSEMBLY.md——反汇编文档与原盘字节漂移，这是发现"
    );
    let machine_vel_mask: Vec<u8> = (0x52D5..0x52DC)
        .map(|addr| m.ram()[addr as usize])
        .collect();
    assert_eq!(
        machine_vel_mask, VEL_MASK,
        "★机器 RAM $52D5 vel_mask 表 ≠ DISASSEMBLY.md——这是发现"
    );
    let machine_xpos_mask: Vec<u8> = (0x52C6..0x52CB)
        .map(|addr| m.ram()[addr as usize])
        .collect();
    assert_eq!(
        machine_xpos_mask, XPOS_MASK,
        "★机器 RAM $52C6 xpos_mask 表 ≠ DISASSEMBLY.md——这是发现"
    );
    let machine_xpos_half: Vec<u8> = (0x52CB..0x52D0)
        .map(|addr| m.ram()[addr as usize])
        .collect();
    assert_eq!(
        machine_xpos_half, XPOS_HALF,
        "★机器 RAM $52CB xpos_half 表 ≠ DISASSEMBLY.md——这是发现"
    );
    let machine_count_tab: Vec<u8> = (0x52D0..0x52D5)
        .map(|addr| m.ram()[addr as usize])
        .collect();
    assert_eq!(
        machine_count_tab, COUNT_TAB,
        "★机器 RAM $52D0 count_tab 表 ≠ DISASSEMBLY.md——这是发现"
    );
    println!(
        "P288a ⑦ 表对账：$526C 80 字节／$52C6 5／$52CB 5／$52D0 5／$52D5 7——机器 RAM 与 DISASSEMBLY.md 逐字节一致"
    );

    // $51A0 status store 索引：slot → 按 (frame, step) 升序的列表（抽 W 点的 frag 交叉证据用）。
    let mut status_by_slot: BTreeMap<usize, Vec<&ShrapnelWrite>> = BTreeMap::new();
    for w in writes.iter().filter(|w| w.pc == STATUS_PC) {
        status_by_slot.entry(w.slot).or_default().push(w);
    }

    // 一枚抽 W 点（$51AA）的全律验证：RNG/ctype/Y 快照→frag 双证→W 提取式→flip→signed→
    // 配对同 visit 的 $5230。返回 (frag_type, vel_mask, W_raw, flip, signed)。红＝发现。
    let check_draw = |hist: &[&ShrapnelWrite],
                      draw_pos: usize,
                      draw: &ShrapnelWrite,
                      label: &str|
     -> (u8, u8, u8, bool, u8) {
        let (hi, lo, ctype, yfrag) = *rng_by_draw
            .get(&(draw.frame, draw.step, draw.slot))
            .unwrap_or_else(|| panic!("★{label} step {} 抽 W 点没有 RNG 快照——仪器塌", draw.step));
        assert!(
            ctype <= 4,
            "★{label} step {}：caller type {ctype} 超出 xpos/count 表 5 项——约定塌",
            draw.step
        );
        assert!(
            (1..=6).contains(&yfrag),
            "★{label} step {}：frag_type {yfrag} 超出 1..=6——表行塌",
            draw.step
        );
        let list = status_by_slot
            .get(&draw.slot)
            .unwrap_or_else(|| panic!("★{label} 槽 {} 没有任何 $51A0 status store", draw.slot));
        let pos = list.partition_point(|w| (w.frame, w.step) < (draw.frame, draw.step));
        assert!(
            pos > 0,
            "★{label} step {}：没有时序紧邻在前的 $51A0 status store——归因塌",
            draw.step
        );
        let frag_status = list[pos - 1].after;
        assert_eq!(
            frag_status, yfrag,
            "★{label} step {}：$51A0 status {frag_status:#04x} ≠ Y 寄存器 frag {yfrag:#04x}——status 语义塌",
            draw.step
        );
        let mask = VEL_MASK[yfrag as usize];
        let wraw = lo & mask;
        assert_eq!(
            wraw, draw.after,
            "★{label} step {}：W 提取式塌——$42E5 {lo:#04x} & vel_mask[{yfrag}]={mask:#04x} = {wraw:#04x} ≠ $51AA.after {:#04x}",
            draw.step, draw.after
        );
        let flip = ((hi ^ lo) & XPOS_MASK[ctype as usize]) < XPOS_HALF[ctype as usize];
        let mut sgn = wraw;
        if ctype >= 3 {
            sgn <<= 1;
        }
        if flip {
            sgn = sgn.wrapping_neg();
        }
        let cadd = hist[draw_pos + 1..]
            .iter()
            .find(|w| w.pc == C_ADD_PC)
            .unwrap_or_else(|| {
                panic!(
                    "★{label} step {} 抽 W 点后没有 $5230——visit 划分塌",
                    draw.step
                )
            });
        assert_eq!(
            cadd.frame, draw.frame,
            "★{label} step {} 的配对 $5230 跨帧——visit 划分塌",
            draw.step
        );
        assert_eq!(
            sgn, cadd.before,
            "★{label} step {}：signed 重算 {sgn:#04x} ≠ 配对 $5230.before {:#04x}——flip/ASL 律塌",
            draw.step, cadd.before
        );
        (yfrag, mask, wraw, flip, sgn)
    };

    // 13 链：P 末 visit＋N 各遍的全律验证＋mask-aware 闭合报告（第 4 条 N＝3 遍 3 draw）。
    let mut law_chain_draws = 0usize;
    let mut mask07_points = 0usize;
    let mut zero_flip_points = 0usize;
    let mut w_congruent = 0usize;
    let mut congruent8 = 0usize;
    let mut congruent16 = 0usize;
    let mut delta8_cases: Vec<usize> = Vec::new();
    for (case_no, &(f, slot)) in ev_only.iter().enumerate() {
        let label_base = case_no + 1;
        let hist = xvel_by_slot.get(&slot).unwrap_or_else(|| {
            panic!("★第 {label_base} 条槽 {slot} 没有任何 add 侧 xvel store——归因塌")
        });
        let first_n = hist
            .iter()
            .position(|w| w.frame == f)
            .unwrap_or_else(|| panic!("★第 {label_base} 条 f{f} 槽 {slot} 没有 add 侧 xvel store"));
        let mut last_n = first_n;
        while last_n + 1 < hist.len() && hist[last_n + 1].frame == f {
            last_n += 1;
        }
        let n_draws: Vec<usize> = (first_n..=last_n)
            .filter(|&idx| hist[idx].pc == W_DRAW_PC)
            .collect();
        assert!(
            !n_draws.is_empty(),
            "★第 {label_base} 条 N 组没有 $51AA——visit 划分塌"
        );
        let mut p_start = first_n - 1;
        while p_start > 0 && hist[p_start].pc != W_DRAW_PC {
            p_start -= 1;
        }
        assert_eq!(
            hist[p_start].pc, W_DRAW_PC,
            "★第 {label_base} 条 P 末 visit 无 $51AA 起点——visit 划分塌"
        );
        // N 的 caller 归因（与⑥的 P 归因同款：帧内步号 ≤ N 末抽 W 点的最大 $510E 入口的前一停点）
        let n_draw_step = hist[*n_draws.last().unwrap()].step;
        let mut n_caller = "其他";
        let mut n_found = false;
        for (i, h) in hits.iter().enumerate() {
            if h.1 == P_SHRAPNEL_ALLOC && h.0 == f && h.3 <= n_draw_step {
                n_caller = caller_name(if i == 0 { 0 } else { hits[i - 1].1 });
                n_found = true;
            }
        }
        assert!(
            n_found,
            "★第 {label_base} 条 N 的 add 找不到 $510E 入口——归因塌"
        );
        // P 末 visit 全律
        let (frag_p, mask_p, wraw_p, flip_p, sgn_p) = check_draw(
            hist,
            p_start,
            hist[p_start],
            &format!("第 {label_base} 条 P"),
        );
        law_chain_draws += 1;
        // N 各遍全律
        let mut frag_n = 0u8;
        let mut mask_n = 0u8;
        let mut wraw_n = 0u8;
        let mut flip_n = false;
        let mut sgn_n = 0u8;
        for &draw_pos in &n_draws {
            (frag_n, mask_n, wraw_n, flip_n, sgn_n) = check_draw(
                hist,
                draw_pos,
                hist[draw_pos],
                &format!("第 {label_base} 条 N"),
            );
            law_chain_draws += 1;
        }
        // 抽取点（P 末＋N 末）mask 统计与 W=0 flip 不可观测计数
        for mask in [mask_p, mask_n] {
            if mask == 0x07 {
                mask07_points += 1;
            }
        }
        if wraw_p == 0 {
            zero_flip_points += 1;
        }
        if wraw_n == 0 {
            zero_flip_points += 1;
        }
        // mask-aware W 一致（真不变量：$42E5_P & mask_P == $42E5_N & mask_N）
        if wraw_p == wraw_n {
            w_congruent += 1;
        }
        // RNG 快照：offset/Δ 报告用
        let p_snap = *rng_by_draw
            .get(&(hist[p_start].frame, hist[p_start].step, slot))
            .unwrap_or_else(|| panic!("★第 {label_base} 条 P 抽 W 点没有 RNG 快照"));
        let n_snap = *rng_by_draw
            .get(&(hist[*n_draws.last().unwrap()].frame, n_draw_step, slot))
            .unwrap_or_else(|| panic!("★第 {label_base} 条 N 抽 W 点没有 RNG 快照"));
        let (hi_p, lo_p, ctype_p) = (p_snap.0, p_snap.1, p_snap.2);
        let (hi_n, lo_n, ctype_n) = (n_snap.0, n_snap.1, n_snap.2);
        let delta16 = lo_n.wrapping_sub(lo_p) % 16;
        let delta8 = lo_n.wrapping_sub(lo_p) % 8;
        let delta_hi = hi_n.wrapping_sub(hi_p);
        if lo_p % 8 == lo_n % 8 {
            congruent8 += 1;
        }
        if lo_p % 16 == lo_n % 16 {
            congruent16 += 1;
        }
        if delta16 == 8 {
            delta8_cases.push(label_base);
        }
        println!(
            "  - 第 {label_base} 条 f{f} 槽 {slot} N caller {n_caller}：P ctype={ctype_p} off={:#04x} frag={frag_p} mask={mask_p:#04x} W_raw={wraw_p:#04x} flip={flip_p} sgn={sgn_p:#04x}｜N ctype={ctype_n} off={:#04x} frag={frag_n} mask={mask_n:#04x} W_raw={wraw_n:#04x} flip={flip_n} sgn={sgn_n:#04x}｜$42E5 {lo_p:#04x}->{lo_n:#04x} Δ%16={delta16} Δ%8={delta8} Δ$42E4={delta_hi:#04x}",
            hi_p & 0x0F,
            hi_n & 0x0F,
        );
    }
    assert_eq!(
        w_congruent, 13,
        "★mask-aware W 一致必须 13/13（$42E5_P & mask_P == $42E5_N & mask_N）——实际 {w_congruent}——真不变量塌了，这是发现"
    );
    assert_eq!(
        congruent8, 13,
        "★$42E5 mod 8 同余必须 13/13——实际 {congruent8}——mod 8 不变量塌了，这是发现"
    );

    // f10,132 双 spray：32 枚抽 W 点的 frag/mask 普查＋同款全律（ctype 3/4 的 ASL 路在此实证）
    let spray_draws: Vec<(usize, &ShrapnelWrite)> = writes
        .iter()
        .enumerate()
        .filter(|(_, w)| w.frame == F_DOUBLE_ADD && w.routine == "add" && w.pc == W_DRAW_PC)
        .collect();
    assert_eq!(
        spray_draws.len(),
        32,
        "★f{F_DOUBLE_ADD} 的 $51AA 抽 W 点必须是 32 枚（两 spray×16）——实际 {}——仪器漂了",
        spray_draws.len()
    );
    let mut spray_ctypes: BTreeMap<usize, BTreeMap<u8, usize>> = BTreeMap::new();
    let mut spray_frags: BTreeMap<usize, BTreeMap<u8, usize>> = BTreeMap::new();
    let mut spray_masks: BTreeMap<usize, BTreeMap<u8, usize>> = BTreeMap::new();
    let mut spray_offsets: BTreeMap<usize, BTreeMap<u8, usize>> = BTreeMap::new();
    let mut spray_flips: BTreeMap<usize, usize> = BTreeMap::new();
    let mut law_spray_draws = 0usize;
    for (.., draw) in &spray_draws {
        let spray_no = double_entries
            .iter()
            .take_while(|&&(entry_step, _)| entry_step <= draw.step)
            .count();
        assert!(
            (1..=2).contains(&spray_no),
            "★spray 编号 {spray_no} 越界——入口账塌"
        );
        let hist = xvel_by_slot
            .get(&draw.slot)
            .unwrap_or_else(|| panic!("★spray #{spray_no} 抽 W 点槽 {} 没有 xvel 历史", draw.slot));
        let draw_pos = hist
            .iter()
            .position(|w| w.frame == draw.frame && w.step == draw.step && w.pc == W_DRAW_PC)
            .unwrap_or_else(|| {
                panic!(
                    "★spray #{spray_no} step {} 的抽 W 点不在槽 {} 的 xvel 历史里",
                    draw.step, draw.slot
                )
            });
        let (frag, mask, _wraw, flip, _sgn) =
            check_draw(hist, draw_pos, draw, &format!("spray #{spray_no}"));
        law_spray_draws += 1;
        let snap = *rng_by_draw
            .get(&(draw.frame, draw.step, draw.slot))
            .unwrap_or_else(|| panic!("★spray #{spray_no} step {} 没有 RNG 快照", draw.step));
        *spray_ctypes
            .entry(spray_no)
            .or_default()
            .entry(snap.2)
            .or_insert(0) += 1;
        *spray_frags
            .entry(spray_no)
            .or_default()
            .entry(frag)
            .or_insert(0) += 1;
        *spray_masks
            .entry(spray_no)
            .or_default()
            .entry(mask)
            .or_insert(0) += 1;
        *spray_offsets
            .entry(spray_no)
            .or_default()
            .entry(snap.0 & 0x0F)
            .or_insert(0) += 1;
        if flip {
            *spray_flips.entry(spray_no).or_insert(0) += 1;
        }
    }
    for spray_no in 1..=2 {
        let census_total: usize = spray_ctypes
            .get(&spray_no)
            .map(|hist| hist.values().sum())
            .unwrap_or(0);
        assert_eq!(
            census_total, 16,
            "★spray #{spray_no} 抽 W 点必须 16 枚——实际 {census_total}——普查塌"
        );
        println!(
            "  - spray #{spray_no}：16 枚抽 W 点全律绿；ctype 直方图 {:?}；frag 直方图 {:?}；mask 直方图 {:?}；offset 直方图 {:?}；flip {} 枚",
            spray_ctypes[&spray_no],
            spray_frags[&spray_no],
            spray_masks[&spray_no],
            spray_offsets[&spray_no],
            spray_flips.get(&spray_no).copied().unwrap_or(0),
        );
    }
    let law_total = law_chain_draws + law_spray_draws;
    println!(
        "P288a ⑦ mask-aware W 闭合：全律 {law_total} 枚 draw 绿（13 链 {law_chain_draws}＋spray {law_spray_draws}）——W_raw=$42E5&vel_mask[frag]≡$51AA.after、frag=$51A0 status≡Y 寄存器、signed≡配对 $5230.before 逐枚验证；抽取点 mask $07 {mask07_points}/26、W=0 flip 不可观测 {zero_flip_points} 枚；mask-aware W 一致 {w_congruent}/13；$42E5 mod 8 同余 {congruent8}/13（mod 16 仅 {congruent16}/13）；Δ≡8 链 {delta8_cases:?}"
    );
    // —— ⑧ flier x_vel 值域闭合（P287g 排队②兑现）：spawn 点普查＋整命 hit 普查 ——
    //    ROM 静态：$434D 写点整支程序只有 $6238（A=$FD、向左飞、x_hi=$26）／$6247（A=$03、向右飞、
    //    x_hi=$FE）两处（generated.rs 编译段字面量＋DISASSEMBLY.md 全盘 5 引用 2 写）；方向标志 $76
    //    只选左右、不改幅度。动态：整命双普查——全部 spawn 写与全部 hit 读必须 ∈ {$FD,$03}，
    //    命中数绑八家族 pin「飞行器被击」。红＝发现。
    let mut spawn_left = 0usize;
    let mut spawn_right = 0usize;
    let mut spawn_slots: BTreeMap<u8, usize> = BTreeMap::new();
    for &(f, s, pc, x, a, dir, xhi, written) in &spawn_snaps {
        assert!(
            matches!(x, 0 | 10 | 20 | 30),
            "★spawn f{f} step {s}：槽 X={x} 不在 {{0,10,20,30}}——记录步长 $0A 漂了"
        );
        if pc == P_SPAWN_WRITE_LEFT {
            spawn_left += 1;
            assert_eq!(a, 0xFD, "★spawn f{f} step {s}：左写点 A={a:#04x}≠$FD");
            assert_eq!(
                written, 0xFD,
                "★spawn f{f} step {s}：$434D+X after={written:#04x}≠$FD"
            );
            assert_eq!(
                xhi, 0x26,
                "★spawn f{f} step {s}：向左飞 x_hi={xhi:#04x}≠$26"
            );
            assert_ne!(
                dir, 0,
                "★spawn f{f} step {s}：左写点但 $76={dir} 为 0——方向标志与站点不符"
            );
        } else {
            spawn_right += 1;
            assert_eq!(a, 0x03, "★spawn f{f} step {s}：右写点 A={a:#04x}≠$03");
            assert_eq!(
                written, 0x03,
                "★spawn f{f} step {s}：$434D+X after={written:#04x}≠$03"
            );
            assert_eq!(
                xhi, 0xFE,
                "★spawn f{f} step {s}：向右飞 x_hi={xhi:#04x}≠$FE"
            );
            assert_eq!(
                dir, 0,
                "★spawn f{f} step {s}：右写点但 $76={dir}≠0——方向标志与站点不符"
            );
        }
        *spawn_slots.entry(x).or_insert(0) += 1;
    }
    assert!(
        !spawn_snaps.is_empty(),
        "★整命没有 spawn 记录——hook 点漂了或世界漂了"
    );
    let mut hit_vel: BTreeMap<u8, usize> = BTreeMap::new();
    let mut hit_yvel: BTreeMap<u8, usize> = BTreeMap::new();
    let mut hit_slots: BTreeMap<u8, usize> = BTreeMap::new();
    for &(f, s, x, vel, yvel) in &hit_snaps {
        assert!(
            matches!(x, 0 | 10 | 20 | 30),
            "★hit f{f} step {s}：槽 X={x} 不在 {{0,10,20,30}}"
        );
        assert!(
            matches!(vel, 0xFD | 0x03),
            "★hit f{f} step {s}：x_vel={vel:#04x} 不在值域 {{$FD,$03}}——值域闭合塌了，这是发现"
        );
        *hit_vel.entry(vel).or_insert(0) += 1;
        *hit_yvel.entry(yvel).or_insert(0) += 1;
        *hit_slots.entry(x).or_insert(0) += 1;
    }
    let hit_total = hit_snaps.len();
    let flier_hits_pinned = *family_counts
        .get("飞行器被击")
        .expect("八家族 pin 必须含「飞行器被击」");
    assert_eq!(
        hit_total, flier_hits_pinned,
        "★hit 普查 {hit_total} 枚与八家族 pin「飞行器被击」{flier_hits_pinned} 不绑——$690F hook 与 add 账不是同批"
    );
    let spawn_total = spawn_snaps.len();
    println!(
        "P288b ⑧ spawn 普查：{spawn_total} 枚（左写 $6238 {spawn_left}／右写 $6247 {spawn_right}）；每槽 {spawn_slots:?}；逐枚 A/after/方向标志/x_hi/站点五重对账全绿——左 ⇔ A=$FD ∧ x_hi=$26 ∧ $76≠0，右 ⇔ A=$03 ∧ x_hi=$FE ∧ $76=0"
    );
    println!(
        "P288b ⑧ 整命 hit 普查：{hit_total} 枚飞行器被击 add（绑八家族 pin）；x_vel 直方图 {hit_vel:?} 全 ∈ {{$FD,$03}}（C=vel×8 → {{0xE8,0x18}} 与 13 链 C 互证）；y_vel 直方图 {hit_yvel:?}；每槽 {hit_slots:?}"
    );

    // —— ⑨ 判定 ——
    println!(
        "★P288b 判定：flier x_vel 值域闭合——ROM 静态：$434D 写点整支程序仅 $6238($FD、向左飞)/$6247($03、向右飞) 两处（generated.rs 编译段字面量＋DISASSEMBLY.md 全盘 5 引用 2 写；$76 写点 8 处是波次设置方向标志、只选左右）；动态：整命 {spawn_total} 枚 spawn 全部 A/after/方向标志/x_hi/站点五重对账绿、{hit_total} 枚飞行器被击读全部 x_vel∈{{$FD,$03}}（绑八家族 pin「飞行器被击」{flier_hits_pinned}）、C=vel×8∈{{0xE8,0x18}} 与 13 链 C 世界级证明互证——「C 仅两值」从世界级证明升级为 ROM 值域闭合；y_vel 直方图 {hit_yvel:?}（写点穷举扫描仅 $6259=$00 一处）；世界 pin（P287g ①-⑥＋P288a ⑦ 全律 {law_total} 枚）逐字复验"
    );
}

/// 【P288b】排队②兑现——add 槽分配机制闭合（ROM 静态三路解码＋整命三分类普查＋中止路直证）：P288b 证了
/// flier x_vel 值域闭合，但「N spray 落 P 破片槽」仍停在观察级（P287e「spray 只写空槽」
/// 「非逐笔证明」）。本批两侧闭合：静态——$5186 扫描循环（14 槽、$52E5 前槽＋1 起卷）三路：
/// $518D LDA status/$5190 CMP #$03/$5192 BCC 空槽路（不耗预算）；status≥3 耗预算
/// （$5184 STA $74 初值 $0F=15、$5194 DEC/$5196 BNE）；预算耗尽（15 次硬占 visit＝全硬占＋回卷）
/// $5198 CPY #$03/$519A BCS frag≥3 强覆当前槽、$519C JMP $525A frag 1/2 中止（无写）；
/// $51A0 把 frag_type 写进 status ⇒ frag 1/2 是「软槽」（不阻后续分配）——「N spray 落 P 破片槽」
/// 与 P287g「同 add 3 遍重访」的共同根源；$52E5 仅 $5262 Done 更新。动态——整命（defused，死帧 pin 10,231）：
/// add 侧 $51A0 逐笔 before 三分类（==0 真空／∈{1,2} 软覆／≥3 硬覆）＋前住客归因
/// （同 add 重访／跨 add 交接）＋$519C 中止直证。L1：硬覆⇒新 frag≥3；L2：abort⇒y∈{1,2}。红＝发现。
/// 世界 pin（P287g ①-⑥＋P288a ⑦ 全律 60＋P288b ⑧ spawn 253／hit 151）逐字复验作守卫。
#[test]
#[ignore = "P288c 探针：① 世界 add 槽分配机制闭合（defused 整命骑＋逐指令步进，约 3~10 min）"]
fn p288c_the_add_slot_allocation_mechanism_closure_three_way_write_path_census_and_the_abort_path_witness(
) {
    use crate::domain_shrapnel_write_log_tests::{site_table, ShrapnelWrite, SITES};

    const CAP: u32 = 20_000;
    const WATCH_W2: u16 = 12_388;
    const W2_DEATH: u32 = 10_231;
    const W2_WATCH_TOTAL: usize = 116;
    const SLOT_BOMB_ERASE: usize = 1;
    const SLOT_BOMB_DRAW: usize = 2;
    const SLOT_SHRAPNEL: usize = 3;
    const SLOT_SHELL_PIXEL: usize = 11;
    const N_BOMB_DRAW: usize = 2;
    const N_SHELL_PIXEL: usize = 28;
    const N_BOMB_ERASE: usize = 2;
    const N_SHRAPNEL: usize = 84;
    const P_SHELL_KILL: u16 = 0x6010;
    const P_SHELL_FX: u16 = 0x6013;
    const P_FX_ENTRY: u16 = 0x6B1D;
    const P_DETONATE_KILL: u16 = 0x6A6F;
    const P_BOMB_SHRAPNEL: u16 = 0x6B2F;
    const P_SHRAPNEL_ALLOC: u16 = 0x510E;
    const P_CALL_EXPLODE_PARA: u16 = 0x4D46;
    const P_CALL_SHRP_HIT_PARA_A: u16 = 0x553B;
    const P_CALL_SHRP_HIT_PARA_B: u16 = 0x5628;
    const P_CALL_PARA_SHOT: u16 = 0x6089;
    const P_CALL_FLIER_HIT: u16 = 0x690F;
    const P_CALL_EXPLODE_GUN: u16 = 0x6C2D;
    const P285F_SEQ_FNV: u64 = 0xa268c41a855406aa;
    const P285F_DUMP_FNV: u64 = 0x41bfd8e768021ea4;
    const P286A_EVENT_TOTAL: usize = 1_214;
    const P286A_ACTIVATE: usize = 1_149;
    const P286A_PASS_AFTER: usize = 0;
    const P286A_PASS_BEFORE: usize = 65;
    const P286A_FP_TOTAL: usize = 2_874;
    const P286A_BOTH: usize = 1_201;
    const P286A_EV_ONLY: usize = 13;
    const P286A_FP_ONLY: usize = 1_673;
    const F_DOUBLE_ADD: u32 = 10_132;
    const GUN_RESIDUE_X: u8 = 168;
    const XVEL_PCS: [u16; 4] = [0x51AA, 0x51C8, 0x51EB, 0x5230];
    const STATUS_PC: u16 = 0x51A0;
    /// 【P287d】⑤ 13 条的 add 侧停点笔数（跨仪器一致性 pin：停点仪器＝逐笔仪器）。
    const P287D_TOUCHES: [usize; 13] = [11, 12, 12, 34, 11, 11, 11, 11, 12, 10, 12, 12, 12];
    /// 【P287d】⑤ 13 条的 xvel 停点笔数。
    const P287D_XVEL_COUNTS: [usize; 13] = [2, 2, 3, 7, 2, 3, 3, 2, 3, 3, 2, 2, 2];
    /// 【P287d】⑥ f10,132 两 spray：各 206 笔、共槽 11。
    const P287D_SPRAY_TOUCHES: usize = 206;
    const P287D_SPRAY_SLOTS: usize = 11;
    /// $51AA＝抽 W 点（xvel←RNG&mask）；$5230＝继承加（xvel←$52EB+xvel）。
    const W_DRAW_PC: u16 = 0x51AA;
    const C_ADD_PC: u16 = 0x5230;
    const P_SPAWN_WRITE_LEFT: u16 = 0x6238;
    const P_SPAWN_WRITE_RIGHT: u16 = 0x6247;
    const FIER_X_VEL: usize = 0x434D;
    const FIER_Y_VEL: usize = 0x434E;
    const FIER_X_HI: usize = 0x434B;
    const DIR_FLAG: usize = 0x76;
    /// $519C＝预算耗尽＋frag<3 → JMP $525A 中止点（pre-step hook）。
    const P_ABORT_JUMP: u16 = 0x519C;

    /// FNV-1a 64——跨批校验和的尺（与算【P285f】原始读数的那把同尺）。
    fn fnv1a64(bytes: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in bytes {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    /// 前一停点名成来源名（【P285f】／【P286b】／【P287d】同映射，历史名照登）。
    fn caller_name(pc: u16) -> &'static str {
        match pc {
            p if p == P_BOMB_SHRAPNEL => "炸弹",
            p if p == P_CALL_EXPLODE_PARA => "伞兵爆炸",
            p if p == P_CALL_SHRP_HIT_PARA_A => "破片打伞兵A",
            p if p == P_CALL_SHRP_HIT_PARA_B => "破片打伞兵B",
            p if p == P_CALL_PARA_SHOT => "伞兵被击",
            p if p == P_CALL_FLIER_HIT => "飞行器被击",
            p if p == P_CALL_EXPLODE_GUN => "枪炸",
            _ => "其他",
        }
    }

    // —— 骑乘：seed 0x0015、同律、defused；帧循环镜像 bot_ride_frame 的驱动契约 ——
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(0x0015);
    state.law = Some(aim_at_the_lowest_bomb_and_fire_only_when_aimed);
    let boundary_pcs: [u16; 12] = [
        P_SHELL_KILL,
        P_SHELL_FX,
        P_FX_ENTRY,
        P_DETONATE_KILL,
        P_BOMB_SHRAPNEL,
        P_SHRAPNEL_ALLOC,
        P_CALL_EXPLODE_PARA,
        P_CALL_SHRP_HIT_PARA_A,
        P_CALL_SHRP_HIT_PARA_B,
        P_CALL_PARA_SHOT,
        P_CALL_FLIER_HIT,
        P_CALL_EXPLODE_GUN,
    ];
    let table = site_table();
    m.defuse_routines(true);
    game.arm_page_change_log();
    let mut writes: Vec<ShrapnelWrite> = Vec::new();
    let mut rng_snaps: Vec<(u32, u64, usize, u8, u8, u8, u8)> = Vec::new();
    type SpawnSnap = (u32, u64, u16, u8, u8, u8, u8, u8);
    let mut spawn_snaps: Vec<SpawnSnap> = Vec::new();
    let mut hit_snaps: Vec<(u32, u64, u8, u8, u8)> = Vec::new();
    let mut abort_snaps: Vec<(u32, u64, u8, u8, u8)> = Vec::new();
    let mut hits: Vec<(u32, u16, u8, u64)> = Vec::new();
    let mut watch_writes: Vec<(u32, u8, u8, usize)> = Vec::new();
    let mut frames: Vec<([Shrapnel; SHRAPNEL_SLOTS], [Shrapnel; SHRAPNEL_SLOTS])> = Vec::new();
    let mut frame = 0u32;
    let death = loop {
        let pre_shrapnel = game.snapshot().shrapnel;
        // —— bot_ride_frame 契约（AtRest、律驱动）：两个读者在策略动手前 ——
        let domain_view = BotView::from_snapshot(game.snapshot());
        let machine_view = BotView::from_snapshot(&m.domain_snapshot());
        assert_eq!(
            domain_view, machine_view,
            "frame {frame}: the two readers disagree about what the policy is allowed to see"
        );
        let key = match state.law {
            Some(law) => law(&domain_view, &mut history, latch.frame),
            None => unreachable!("P287e 骑乘是律驱动的"),
        };
        if let Some(key) = key {
            m.key_down(key);
            latch.issue(key);
            game.press_key(key);
        }
        let reading = m.device_readings();
        assert_eq!(
            reading,
            latch.input(),
            "frame {frame}: the device ports did not hand over the byte the latch predicts"
        );
        let board_num = m.domain_snapshot().paddle_num;
        let session_num = game.snapshot().paddle_num;
        assert_eq!(
            session_num, board_num,
            "frame {frame}: the session is about to read port {session_num} while the board's `$42DE` names port {board_num}"
        );
        let ran = game.tick(reading.paddle_count, reading.paddle_buttons);
        assert_eq!(
            ran.paddle_count, reading.paddle_count,
            "frame {frame}: the session derived a different count for its own port"
        );
        assert_eq!(
            ran.keyboard, reading.keyboard,
            "frame {frame}: the session's own latch answered a different keyboard byte"
        );
        assert_eq!(
            game.reseat_report(),
            None,
            "frame {frame}: the reseat cycle declined the frame (city edge or stop-row debt)"
        );
        assert_eq!(
            game.para_landing_debt(),
            None,
            "frame {frame}: the para pass declined the frame — a $4B04 landing read left the ground or the stop-row tables"
        );
        latch.advance();
        let spkr_before = m.bus.spkr;
        // —— 帧体步进：与 ride_frame_body_watched 同一指令序列、同边界；
        //    另记 26 枚具名 store 的逐笔 before/after 与 12 枚边界停点（含步号）——
        //    与【P287c】step_logged 同款结构（stop 条件 steps>0 ∧ 边界）。——
        let mut steps = 0u64;
        let pc = loop {
            let pc = m.cpu.pc;
            if steps > 0 && (pc == MAIN || pc == KEYLOOP) {
                break pc;
            }
            if boundary_pcs.contains(&pc) {
                hits.push((frame, pc, m.cpu.x, steps));
            }
            if pc == P_CALL_FLIER_HIT {
                let x = m.cpu.x as usize;
                hit_snaps.push((
                    frame,
                    steps,
                    m.cpu.x,
                    m.ram()[FIER_X_VEL + x],
                    m.ram()[FIER_Y_VEL + x],
                ));
            }
            if pc == P_ABORT_JUMP {
                abort_snaps.push((frame, steps, m.cpu.x, m.cpu.y, m.cpu.a));
            }
            let idx = table[pc as usize];
            if idx >= 0 {
                let s = &SITES[idx as usize];
                let slot = m.cpu.x as usize;
                let target = s.abs.wrapping_add(m.cpu.x as u16);
                let before = m.ram()[target as usize];
                m.step();
                let after = m.ram()[target as usize];
                writes.push(ShrapnelWrite {
                    frame,
                    step: steps,
                    pc,
                    field: s.field,
                    routine: s.routine,
                    slot,
                    target,
                    before,
                    after,
                });
                if pc == W_DRAW_PC {
                    rng_snaps.push((
                        frame,
                        steps,
                        slot,
                        m.ram()[0x42E4],
                        m.ram()[0x42E5],
                        m.ram()[0x52E2],
                        m.cpu.y,
                    ));
                }
            } else {
                m.step();
            }
            if pc == P_SPAWN_WRITE_LEFT || pc == P_SPAWN_WRITE_RIGHT {
                let x = m.cpu.x as usize;
                spawn_snaps.push((
                    frame,
                    steps,
                    pc,
                    m.cpu.x,
                    m.cpu.a,
                    m.ram()[DIR_FLAG],
                    m.ram()[FIER_X_HI + x],
                    m.ram()[FIER_X_VEL + x],
                ));
            }
            steps += 1;
            assert!(
                steps < 4_000_000,
                "frame {frame}: no frame boundary in 4M steps"
            );
        };
        m.key_up();
        let spkr_delta = m.bus.spkr - spkr_before;
        let predicted = game
            .frame_sound()
            .expect("Game::tick ran a frame body, so the frame has a speaker axis")
            .spkr_reads();
        assert_eq!(
            spkr_delta, predicted,
            "frame {frame}: the board strobed the speaker {spkr_delta} times inside `MAIN` while the frame body predicted {predicted}"
        );
        for change in game.page().page_changes() {
            if change.addr == WATCH_W2 {
                watch_writes.push((frame, change.before, change.after, p252_slot(change.writer)));
            }
        }
        let post_shrapnel = game.snapshot().shrapnel;
        frames.push((pre_shrapnel, post_shrapnel));
        if pc != MAIN {
            assert_eq!(
                pc, KEYLOOP,
                "★defused 骑：f{frame} 离开 MAIN 去了 {pc:#06X}，不是键盘环"
            );
            break frame;
        }
        frame += 1;
        assert!(frame < CAP, "★defused 骑：这条命在 {CAP} 帧内没死");
    };

    // —— ① 世界 pin（【P287d】① 逐字同款）——
    assert_eq!(
        death, W2_DEATH,
        "★defused 骑死在 f{death} 不是 {W2_DEATH}——漏斗漂了，本批逐笔读数失去参照"
    );
    assert_eq!(
        frames.len(),
        (death + 1) as usize,
        "★帧账必须是 death+1（0..={death} 帧）——实际 {}",
        frames.len()
    );
    assert_eq!(
        watch_writes.len(),
        W2_WATCH_TOTAL,
        "★W2 对照骑 $3064 写流必须仍是 {W2_WATCH_TOTAL} 笔——漏斗漂了"
    );
    let n_bomb_draw = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_DRAW)
        .count();
    let n_shell_pixel = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHELL_PIXEL)
        .count();
    let n_bomb_erase = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_BOMB_ERASE)
        .count();
    let shrap_writes: Vec<(u32, u8, u8)> = watch_writes
        .iter()
        .filter(|w| w.3 == SLOT_SHRAPNEL)
        .map(|w| (w.0, w.1, w.2))
        .collect();
    let n_shrapnel = shrap_writes.len();
    assert_eq!(
        n_bomb_draw, N_BOMB_DRAW,
        "★BombDraw 必须仍是 {N_BOMB_DRAW} 笔"
    );
    assert_eq!(
        n_shell_pixel, N_SHELL_PIXEL,
        "★ShellPixel 必须仍是 {N_SHELL_PIXEL} 笔"
    );
    assert_eq!(
        n_bomb_erase, N_BOMB_ERASE,
        "★BombErase 必须仍是 {N_BOMB_ERASE} 笔"
    );
    assert_eq!(n_shrapnel, N_SHRAPNEL, "★Shrapnel 必须仍是 {N_SHRAPNEL} 笔");
    println!(
        "P287g ① 世界 pin：死 {death}／帧 {}／写流 {W2_WATCH_TOTAL} 笔＝BombDraw {n_bomb_draw}＋ShellPixel {n_shell_pixel}＋BombErase {n_bomb_erase}＋Shrapnel {n_shrapnel}；逐笔日志 {} 笔 store（26 枚具名点）",
        frames.len(),
        writes.len()
    );

    // —— ② add 全账＋八家族计数＋窗划分双 FNV（【P287d】② 逐字同款；hits 换成本批边界停点流）——
    let mut bomb_sources: Vec<(u32, u8, &'static str)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_BOMB_SHRAPNEL {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let kind: &'static str = if caller_pc == P_FX_ENTRY {
            "壳杀"
        } else if caller_pc == P_DETONATE_KILL {
            "引爆"
        } else {
            "其他"
        };
        bomb_sources.push((hit.0, hit.2, kind));
    }
    assert_eq!(
        bomb_sources.iter().filter(|s| s.2 == "其他").count(),
        0,
        "★每笔 $6B2F 都必须有观察集内的 caller（前一停 $6B1D 或 $6A6F）"
    );
    assert_eq!(
        bomb_sources.len(),
        7,
        "★炸弹 add 事件应恰 7 笔（壳杀 6＋引爆 1）"
    );
    let mut alloc_sources: Vec<(u32, String, u8)> = Vec::new();
    for (i, hit) in hits.iter().enumerate() {
        if hit.1 != P_SHRAPNEL_ALLOC {
            continue;
        }
        let caller_pc = if i == 0 { 0 } else { hits[i - 1].1 };
        let name = caller_name(caller_pc);
        if name == "炸弹" {
            let kind = bomb_sources
                .iter()
                .find(|s| s.0 == hit.0)
                .map(|s| s.2)
                .unwrap_or("其他");
            alloc_sources.push((hit.0, format!("炸弹·{kind}"), hit.2));
        } else {
            alloc_sources.push((hit.0, name.to_string(), hit.2));
        }
    }
    let n_alloc = alloc_sources.len();
    assert_eq!(
        alloc_sources.iter().filter(|s| s.1 == "其他").count(),
        0,
        "★每笔 $510E 都必须有 ROM 名册内的 caller"
    );
    assert_eq!(
        n_alloc, 330,
        "★add 全账必须仍是 330 笔（【P285f】）——实际 {n_alloc}"
    );
    let mut family_counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, label, _) in &alloc_sources {
        *family_counts.entry(label.as_str()).or_insert(0) += 1;
    }
    let expected_family: BTreeMap<&str, usize> = BTreeMap::from([
        ("伞兵爆炸", 1),
        ("伞兵被击", 150),
        ("枪炸", 1),
        ("炸弹·壳杀", 6),
        ("炸弹·引爆", 1),
        ("破片打伞兵A", 11),
        ("破片打伞兵B", 9),
        ("飞行器被击", 151),
    ]);
    assert_eq!(
        family_counts, expected_family,
        "★家族计数漂了（实际 {family_counts:?}）"
    );
    let mut per_source: Vec<Vec<u32>> = vec![Vec::new(); n_alloc];
    let mut orphan_frames: Vec<u32> = Vec::new();
    for w in &shrap_writes {
        let mut owner: Option<usize> = None;
        for (si, src) in alloc_sources.iter().enumerate() {
            if src.0 <= w.0 {
                owner = Some(si);
            } else {
                break;
            }
        }
        match owner {
            Some(si) => per_source[si].push(w.0),
            None => orphan_frames.push(w.0),
        }
    }
    assert_eq!(
        orphan_frames.len(),
        0,
        "★每笔破片墨都必须落在某个 add 事件的窗内——孤笔 {orphan_frames:?}"
    );
    let mut seq: Vec<u8> = Vec::new();
    for ((src_frame, label, _), strokes) in alloc_sources.iter().zip(per_source.iter()) {
        seq.extend_from_slice(&src_frame.to_le_bytes());
        seq.extend_from_slice(label.as_bytes());
        seq.extend_from_slice(&(strokes.len() as u16).to_le_bytes());
    }
    let seq_fnv = fnv1a64(&seq);
    assert_eq!(
        seq_fnv, P285F_SEQ_FNV,
        "★add 账校验和与【P285f】原始读数不同（0x{seq_fnv:016x}）——本批不是同一个世界"
    );
    let dump: Vec<String> = shrap_writes
        .iter()
        .map(|(f, b, a)| format!("f{f}:{b:#04x}->{a:#04x}"))
        .collect();
    let dump_fnv = fnv1a64(dump.join(" ").as_bytes());
    assert_eq!(
        dump_fnv, P285F_DUMP_FNV,
        "★84 笔全清单校验和与【P285f】原始读数不同（0x{dump_fnv:016x}）"
    );
    println!(
        "P287g ② add 全账：{n_alloc} 笔＝炸弹 7（壳杀 6＋引爆 1）＋非炸弹 323；八家族逐数同；校验和 seq 0x{seq_fnv:016x}／dump 0x{dump_fnv:016x} 与【P285f】逐字同"
    );

    // —— ③ 写事件×写足迹复算（【P287d】③ 逐字同款）＋仅事件 13 条 ——
    let mut write_events: Vec<(u32, usize, u8)> = Vec::new();
    for (f, (pre_shrapnel, post_shrapnel)) in frames.iter().enumerate() {
        for i in 0..SHRAPNEL_SLOTS {
            let pre = &pre_shrapnel[i];
            let post = &post_shrapnel[i];
            if pre.status < 3 && post.status >= 3 {
                write_events.push((f as u32, i, b'a'));
            } else if pre.status >= 3 && post.status >= 3 {
                let mirror_synced = (post.old_x_column, post.old_y) == (pre.x_column, pre.y);
                let mirror_frozen =
                    (post.old_x_column, post.old_y) == (pre.old_x_column, pre.old_y);
                let new_moved = (post.x_column, post.y) != (pre.x_column, pre.y);
                if !mirror_synced && mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'b'));
                } else if !mirror_synced && !mirror_frozen && new_moved {
                    write_events.push((f as u32, i, b'c'));
                }
            }
        }
    }
    let n_activate = write_events.iter().filter(|e| e.2 == b'a').count();
    let n_pass_after = write_events.iter().filter(|e| e.2 == b'b').count();
    let n_pass_before = write_events.iter().filter(|e| e.2 == b'c').count();
    let mut fp: Vec<Vec<usize>> = vec![Vec::new(); frames.len()];
    for (f, (pre_shrapnel, post_shrapnel)) in frames.iter().enumerate() {
        for (i, (pre, post)) in pre_shrapnel.iter().zip(post_shrapnel.iter()).enumerate() {
            if pre.x_velocity != post.x_velocity {
                fp[f].push(i);
            }
        }
    }
    let n_fp: usize = fp.iter().map(|row| row.len()).sum();
    let ev_set: BTreeSet<(u32, usize)> = write_events.iter().map(|&(f, s, _)| (f, s)).collect();
    let fp_set: BTreeSet<(u32, usize)> = fp
        .iter()
        .enumerate()
        .flat_map(|(f, row)| row.iter().map(move |&slot| (f as u32, slot)))
        .collect();
    let ev_with_fp = ev_set.iter().filter(|k| fp_set.contains(k)).count();
    let ev_without_fp = ev_set.len() - ev_with_fp;
    let fp_without_ev = fp_set.len() - ev_with_fp;
    assert_eq!(
        write_events.len(),
        P286A_EVENT_TOTAL,
        "★⑦ 事件总数必须复现 {P286A_EVENT_TOTAL}——实际 {}",
        write_events.len()
    );
    assert_eq!(
        (n_activate, n_pass_after, n_pass_before),
        (P286A_ACTIVATE, P286A_PASS_AFTER, P286A_PASS_BEFORE),
        "★a/b/c 构成必须复现——实际 {n_activate}/{n_pass_after}/{n_pass_before}"
    );
    assert_eq!(
        n_fp, P286A_FP_TOTAL,
        "★写足迹必须复现 {P286A_FP_TOTAL}——实际 {n_fp}"
    );
    assert_eq!(ev_with_fp, P286A_BOTH, "★「两者」必须复现 {P286A_BOTH}");
    assert_eq!(
        ev_without_fp, P286A_EV_ONLY,
        "★「仅事件」必须复现 {P286A_EV_ONLY}——实际 {ev_without_fp}"
    );
    assert_eq!(
        fp_without_ev, P286A_FP_ONLY,
        "★「仅足迹」必须复现 {P286A_FP_ONLY}——实际 {fp_without_ev}"
    );
    let ev_only: Vec<(u32, usize)> = ev_set
        .iter()
        .filter(|k| !fp_set.contains(k))
        .copied()
        .collect();
    assert_eq!(
        ev_only.len(),
        P286A_EV_ONLY,
        "★仅事件样本必须 {P286A_EV_ONLY} 条——实际 {}",
        ev_only.len()
    );
    println!(
        "P287g ③ 交叉复算：事件 {}（a {n_activate}／b {n_pass_after}／c {n_pass_before}）× 足迹 {n_fp}；两者 {ev_with_fp}、仅事件 {ev_without_fp}、仅足迹 {fp_without_ev}——逐数同",
        write_events.len(),
    );

    // —— ④ 13 条逐笔：每笔 add 侧 store 的 before/after（跨仪器 pin＝【P287d】⑤ 笔数）——
    // $510E 入口按帧分组（步号升序）；一笔 add 侧 store 的 owner＝同帧内步号 ≤ 它的
    // 最大入口（add 只能经 $510E 进入，同帧两入口之间无嵌套）。
    let mut entries_by_frame: BTreeMap<u32, Vec<(u64, u8)>> = BTreeMap::new();
    for &(f, pc, x, step) in &hits {
        if pc == P_SHRAPNEL_ALLOC {
            entries_by_frame.entry(f).or_default().push((step, x));
        }
    }
    let mut total_xvel = 0usize;
    let mut total_xvel_same = 0usize;
    let mut all_same_cases = 0usize;
    for (case_no, &(f, slot)) in ev_only.iter().enumerate() {
        let case_writes: Vec<&ShrapnelWrite> = writes
            .iter()
            .filter(|w| w.frame == f && w.slot == slot && w.routine == "add")
            .collect();
        assert_eq!(
            case_writes.len(),
            P287D_TOUCHES[case_no],
            "★第 {} 条 f{f} 槽 {slot}：逐笔仪器数出 {} 笔 add 侧 store，【P287d】⑤ 停点仪器是 {} 笔——两仪器在同一世界上不一致，这是发现",
            case_no + 1,
            case_writes.len(),
            P287D_TOUCHES[case_no]
        );
        let entries = entries_by_frame
            .get(&f)
            .unwrap_or_else(|| panic!("★第 {} 条 f{f}：帧内没有 $510E 入口——归因塌", case_no + 1));
        let owners: BTreeSet<usize> = case_writes
            .iter()
            .map(|w| {
                let mut owner = None;
                for (i, &(s0, _)) in entries.iter().enumerate() {
                    if s0 <= w.step {
                        owner = Some(i);
                    } else {
                        break;
                    }
                }
                owner.unwrap_or_else(|| {
                    panic!(
                        "★第 {} 条 f{f} 槽 {slot} step {}：没有任何 $510E 入口在它之前——归因塌",
                        case_no + 1,
                        w.step
                    )
                })
            })
            .collect();
        assert_eq!(
            owners.len(),
            1,
            "★第 {} 条 f{f} 槽 {slot}：add 侧 store 跨 {} 个 $510E 入口 {owners:?}——【P287d】「单笔 add」在逐笔仪器下塌了，这是发现",
            case_no + 1,
            owners.len()
        );
        let owner = *owners.iter().next().unwrap();
        let (entry_step, entry_x) = entries[owner];
        let xvel_ws: Vec<&&ShrapnelWrite> = case_writes
            .iter()
            .filter(|w| XVEL_PCS.contains(&w.pc))
            .collect();
        assert_eq!(
            xvel_ws.len(),
            P287D_XVEL_COUNTS[case_no],
            "★第 {} 条 f{f} 槽 {slot}：xvel 笔数 {}≠【P287d】⑤ 的 {}——仪器不一致",
            case_no + 1,
            xvel_ws.len(),
            P287D_XVEL_COUNTS[case_no]
        );
        let n_same = xvel_ws.iter().filter(|w| w.before == w.after).count();
        let n_status = case_writes.iter().filter(|w| w.pc == STATUS_PC).count();
        let kinds: Vec<u8> = write_events
            .iter()
            .filter(|e| e.0 == f && e.1 == slot)
            .map(|e| e.2)
            .collect();
        if kinds.contains(&b'a') {
            assert!(
                n_status >= 1,
                "★第 {} 条 f{f} 槽 {slot}：kind 'a' 没有具名的 {STATUS_PC:#06X} status store——机械前提塌",
                case_no + 1
            );
        }
        total_xvel += xvel_ws.len();
        total_xvel_same += n_same;
        if n_same == xvel_ws.len() {
            all_same_cases += 1;
        }
        println!(
            "  - 第 {} 条 f{f} 槽 {slot} kind {}：add#{owner}（$510E 入口 step {entry_step}、入口 X={entry_x}）add 侧 {} 笔＝xvel {}（同值 {n_same}／改动 {}）＋status {n_status}——{}",
            case_no + 1,
            String::from_utf8(kinds).unwrap_or_else(|_| "?".to_string()),
            case_writes.len(),
            xvel_ws.len(),
            xvel_ws.len() - n_same,
            if n_same == xvel_ws.len() {
                "逐笔全同值——「同速重写」逐笔成立"
            } else {
                "有改动笔——逐笔画像见下"
            },
        );
        for w in xvel_ws {
            println!(
                "      xvel @{:#06X} step {}：{:#04x} -> {:#04x}（{}）",
                w.pc,
                w.step,
                w.before,
                w.after,
                if w.before == w.after {
                    "同值"
                } else {
                    "改动"
                }
            );
        }
    }
    println!(
        "P287g ④ 13 条逐笔完成：xvel 共 {total_xvel} 笔＝同值 {total_xvel_same}／改动 {}；逐笔全同值 {} 条；add 侧笔数与【P287d】⑤ 逐条一致（跨仪器一致）",
        total_xvel - total_xvel_same,
        all_same_cases
    );

    // —— ⑤ f10,132 双 add：两 spray 的逐笔画像（跨仪器 pin＝【P287d】⑥ 的 206 笔／11 槽）——
    let double_entries = entries_by_frame
        .get(&F_DOUBLE_ADD)
        .unwrap_or_else(|| panic!("★f{F_DOUBLE_ADD} 帧内没有 $510E 入口"));
    assert_eq!(
        double_entries.len(),
        2,
        "★f{F_DOUBLE_ADD} 必须恰两停 $510E（【P285f】同帧双 add）——实际 {}",
        double_entries.len()
    );
    let mut spray_slots: Vec<BTreeSet<usize>> = Vec::new();
    let mut spray_same: Vec<usize> = Vec::new();
    let mut spray_total: Vec<usize> = Vec::new();
    for (k, &(s0, _)) in double_entries.iter().enumerate() {
        let s1 = if k + 1 < double_entries.len() {
            double_entries[k + 1].0
        } else {
            u64::MAX
        };
        let call_writes: Vec<&ShrapnelWrite> = writes
            .iter()
            .filter(|w| {
                w.frame == F_DOUBLE_ADD && w.routine == "add" && w.step >= s0 && w.step < s1
            })
            .collect();
        let slots: BTreeSet<usize> = call_writes.iter().map(|w| w.slot).collect();
        let n_same = call_writes.iter().filter(|w| w.before == w.after).count();
        let mut pc_hist: BTreeMap<u16, usize> = BTreeMap::new();
        for w in &call_writes {
            *pc_hist.entry(w.pc).or_insert(0) += 1;
        }
        let mut field_hist: BTreeMap<(&'static str, bool), usize> = BTreeMap::new();
        for w in &call_writes {
            *field_hist
                .entry((w.field, w.before == w.after))
                .or_insert(0) += 1;
        }
        let family = alloc_sources
            .iter()
            .filter(|(af, _, _)| *af == F_DOUBLE_ADD)
            .nth(k)
            .map(|(_, label, _)| label.as_str())
            .unwrap_or("未知");
        spray_slots.push(slots.clone());
        spray_same.push(n_same);
        spray_total.push(call_writes.len());
        println!(
            "  - spray #{}（{family}、$510E 入口 step {s0}）：add 侧 {} 笔＝同值 {n_same}／改动 {}；落 {} 槽 {slots:?}；pc 直方图 {:?}",
            k + 1,
            call_writes.len(),
            call_writes.len() - n_same,
            slots.len(),
            pc_hist
        );
        println!("      字段×同值构成：{field_hist:?}");
        assert_eq!(
            call_writes.len(),
            P287D_SPRAY_TOUCHES,
            "★spray #{} 笔数 {}≠【P287d】⑥ 的 {}——仪器不一致，这是发现",
            k + 1,
            call_writes.len(),
            P287D_SPRAY_TOUCHES
        );
        assert_eq!(
            slots.len(),
            P287D_SPRAY_SLOTS,
            "★spray #{} 槽数 {}≠【P287d】⑥ 的 {}——仪器不一致",
            k + 1,
            slots.len(),
            P287D_SPRAY_SLOTS
        );
    }
    assert_eq!(
        spray_slots[0], spray_slots[1],
        "★两 spray 的槽集必须相同（【P287d】⑥ 共槽 11）"
    );
    let shared: Vec<usize> = spray_slots[0].iter().copied().collect();
    let skipped: Vec<usize> = (0..SHRAPNEL_SLOTS)
        .filter(|s| !shared.contains(s))
        .collect();
    let pre = &frames[F_DOUBLE_ADD as usize].0;
    for &s in &skipped {
        let p = &pre[s];
        println!(
            "  - 跳过槽 {s}：pre status={} xvel={} yvel={} x={} y={} old_status={}",
            p.status, p.x_velocity, p.y_velocity, p.x_column, p.y, p.old_status
        );
    }
    let gun_entry_x = {
        let gun_hit = hits
            .iter()
            .find(|h| h.0 == F_DOUBLE_ADD && h.1 == P_SHRAPNEL_ALLOC && h.2 == GUN_RESIDUE_X)
            .expect("★枪炸 add 的 $510E 停 X 必须是残值 168（【P286b】互证）");
        gun_hit.2
    };
    println!(
        "P287g ⑤ f{F_DOUBLE_ADD} 双 spray：各 {} 笔（同值 {}／{}）同落 {} 槽 {shared:?}；跳过槽 {skipped:?}；枪炸入口 X={gun_entry_x} 残值互证",
        spray_total[0],
        spray_same[0],
        spray_total[0] - spray_same[0],
        shared.len()
    );

    // —— ⑥ 前 writer 闭合（P287f 排队①）：13 条链每条找出「把旧值留在槽里的那笔 add」（P），
    //    对比继承常数 C、带号随机速度、以及两枚抽 W 点的 $42E5 快照同余；
    //    顺带数 add 内重访（每枚 51AA＝一遍；预算尽回卷＋status<3 可复用——P287f「同帧 3 add」
    //    的误读在此被 owner 单入口事实＋逐笔重访计数纠正）。——
    let mut xvel_by_slot: BTreeMap<usize, Vec<&ShrapnelWrite>> = BTreeMap::new();
    for w in writes
        .iter()
        .filter(|w| w.routine == "add" && XVEL_PCS.contains(&w.pc))
    {
        xvel_by_slot.entry(w.slot).or_default().push(w);
    }
    for v in xvel_by_slot.values_mut() {
        v.sort_by_key(|w| (w.frame, w.step));
    }
    type RngKey = (u32, u64, usize);
    type RngSnap = (u8, u8, u8, u8);
    let mut rng_by_draw: BTreeMap<RngKey, RngSnap> = BTreeMap::new();
    for &(f, s, slot, hi, lo, ctype_snap, frag_snap) in &rng_snaps {
        rng_by_draw.insert((f, s, slot), (hi, lo, ctype_snap, frag_snap));
    }
    let mut same_c = 0usize;
    let mut same_signed = 0usize;
    let mut congruent16 = 0usize;
    let mut p_flier = 0usize;
    let mut visits_hist: BTreeMap<usize, usize> = BTreeMap::new();
    for (case_no, &(f, slot)) in ev_only.iter().enumerate() {
        let hist = xvel_by_slot.get(&slot).unwrap_or_else(|| {
            panic!(
                "★第 {} 条 槽 {slot} 没有任何 add 侧 xvel store——归因塌",
                case_no + 1
            )
        });
        let first_n = hist.iter().position(|w| w.frame == f).unwrap_or_else(|| {
            panic!(
                "★第 {} 条 f{f} 槽 {slot} 没有 add 侧 xvel store",
                case_no + 1
            )
        });
        let mut last_n = first_n;
        while last_n + 1 < hist.len() && hist[last_n + 1].frame == f {
            last_n += 1;
        }
        let n_stores = &hist[first_n..=last_n];
        let visits = n_stores.iter().filter(|w| w.pc == W_DRAW_PC).count();
        *visits_hist.entry(visits).or_insert(0) += 1;
        let c_stores: Vec<&ShrapnelWrite> = n_stores
            .iter()
            .filter(|w| w.pc == C_ADD_PC)
            .copied()
            .collect();
        assert!(
            !c_stores.is_empty(),
            "★第 {} 条没有 $5230——visit 划分假设塌",
            case_no + 1
        );
        let c_n = c_stores[0].after.wrapping_sub(c_stores[0].before);
        assert!(
            c_stores
                .iter()
                .all(|w| w.after.wrapping_sub(w.before) == c_n),
            "★第 {} 条各 visit 的 C 不一致——「同一 add」假设塌了，这是发现",
            case_no + 1
        );
        let pre_val = frames[f as usize].0[slot].x_velocity;
        let post_val = frames[f as usize].1[slot].x_velocity;
        assert_eq!(
            (pre_val, post_val),
            (n_stores[0].before, c_stores[c_stores.len() - 1].after),
            "★第 {} 条帧界 pre/post ≠ 链首 before／链尾 after——「仅事件」条件或速度律塌了",
            case_no + 1
        );
        assert!(
            first_n > 0,
            "★第 {} 条没有前 writer——该槽 xvel 从未被 add 写过",
            case_no + 1
        );
        let mut p_start = first_n - 1;
        while p_start > 0 && hist[p_start].pc != W_DRAW_PC {
            p_start -= 1;
        }
        assert_eq!(
            hist[p_start].pc,
            W_DRAW_PC,
            "★第 {} 条 P 末 visit 无 $51AA 起点——visit 划分假设塌",
            case_no + 1
        );
        let p_group = &hist[p_start..first_n];
        let p_c_stores: Vec<&ShrapnelWrite> = p_group
            .iter()
            .filter(|w| w.pc == C_ADD_PC)
            .copied()
            .collect();
        assert!(
            !p_c_stores.is_empty(),
            "★第 {} 条 P 末 visit 没有 $5230",
            case_no + 1
        );
        let p_last = *p_c_stores.last().unwrap();
        assert_eq!(
            p_last.after,
            n_stores[0].before,
            "★第 {} 条 P 末 $5230 的 after ≠ N 链首旧值——速度律塌了，这是发现",
            case_no + 1
        );
        let c_p = p_last.after.wrapping_sub(p_last.before);
        let signed_p = p_last.before;
        let n_last = *c_stores.last().unwrap();
        let signed_n = n_last.before;
        let w_n = n_stores.iter().rfind(|w| w.pc == W_DRAW_PC).unwrap().after;
        let w_p = hist[p_start].after;
        let n_draw_step = n_stores.iter().rfind(|w| w.pc == W_DRAW_PC).unwrap().step;
        let rng_n = *rng_by_draw
            .get(&(f, n_draw_step, slot))
            .unwrap_or_else(|| panic!("★第 {} 条 N 抽 W 点没有 RNG 快照", case_no + 1));
        let rng_p = *rng_by_draw
            .get(&(p_group[0].frame, p_group[0].step, slot))
            .unwrap_or_else(|| panic!("★第 {} 条 P 抽 W 点没有 RNG 快照", case_no + 1));
        let p_frame = p_group[0].frame;
        let p_step = p_group[0].step;
        let mut p_caller = "其他";
        let mut found_entry = false;
        for (i, h) in hits.iter().enumerate() {
            if h.1 == P_SHRAPNEL_ALLOC && h.0 == p_frame && h.3 <= p_step {
                p_caller = caller_name(if i == 0 { 0 } else { hits[i - 1].1 });
                found_entry = true;
            }
        }
        assert!(
            found_entry,
            "★第 {} 条 P 的 add 找不到 $510E 入口——归因塌",
            case_no + 1
        );
        let sc = c_p == c_n;
        let ss = signed_p == signed_n;
        let cg = rng_n.1 % 16 == rng_p.1 % 16;
        if sc {
            same_c += 1;
        }
        if ss {
            same_signed += 1;
        }
        if cg {
            congruent16 += 1;
        }
        if p_caller == "飞行器被击" {
            p_flier += 1;
        }
        let vx = |c: u8| ((c as i8) as i16) / 8;
        println!(
            "  - 第 {} 条 f{f} 槽 {slot}：N {visits} 遍 C={c_n:#04x}（vx={:>3}）｜P f{p_frame} {p_caller} C={c_p:#04x}（vx={:>3}）｜W {w_p:#04x}->{w_n:#04x} 带号 {signed_p:#04x}->{signed_n:#04x}｜$42E5 {:#04x}->{:#04x} Δ%16={}",
            case_no + 1,
            vx(c_n),
            vx(c_p),
            rng_p.1,
            rng_n.1,
            (rng_n.1.wrapping_sub(rng_p.1)) % 16,
        );
        println!(
            "    对比：同C={sc} 同带号={ss} mod16同余={cg}（$42E4 N={:#04x} P={:#04x}）",
            rng_n.0, rng_p.0
        );
    }
    println!(
        "P287g ⑥ 前 writer 闭合：同 C {same_c}/13、同带号速度 {same_signed}/13、$42E5 mod 16 同余 {congruent16}/13、P 为飞行器被击 {p_flier}/13；N 的 add 内重访分布 {visits_hist:?}——3 遍那条＝同 add 重访（P287f「同帧 3 add」勘正于此）"
    );
    // spray 重访分解：16 枚 status store 落 11 槽——每槽计数，重访槽＝机理直证
    let double_entries = entries_by_frame
        .get(&F_DOUBLE_ADD)
        .unwrap_or_else(|| panic!("★f{F_DOUBLE_ADD} 帧内没有 $510E 入口"));
    for (k, &(s0, _)) in double_entries.iter().enumerate() {
        let s1 = if k + 1 < double_entries.len() {
            double_entries[k + 1].0
        } else {
            u64::MAX
        };
        let mut per_slot: BTreeMap<usize, usize> = BTreeMap::new();
        for w in writes.iter().filter(|w| {
            w.frame == F_DOUBLE_ADD
                && w.routine == "add"
                && w.step >= s0
                && w.step < s1
                && w.pc == STATUS_PC
        }) {
            *per_slot.entry(w.slot).or_insert(0) += 1;
        }
        let doubled: Vec<(usize, usize)> = per_slot
            .iter()
            .filter(|(_, c)| **c > 1)
            .map(|(s, c)| (*s, *c))
            .collect();
        println!(
            "  - spray #{} status 每槽计数：{per_slot:?}；重访槽（次数）{doubled:?}",
            k + 1
        );
    }

    // —— ⑦ mask-aware W 闭合（P287g 排队①兑现）：提取式的世界验证 ——
    //    P287f 的算术恒等式（旧值＝±W＋C）里 W 的来路在此逐 draw 验证：
    //    W_raw＝$42E5 & vel_mask[frag_type]；frag_type＝$526C[($42E4&$0F)＋ctype×16]
    //    （type=2 行在 $528C：offset 0-2→frag 1、3-5→frag 2、6-8→frag 3、9-11→frag 4、
    //    12-13→frag 5、14-15→frag 6）；vel_mask（$52D5）按 frag_type 索引：frag 1/2→$0F、
    //    frag 3-6→$07——bit3 被掩掉。flip＝(($42E4^$42E5) & xpos_mask[ctype]) < xpos_half[ctype]
    //    ——xpos 表按 caller type 索引（与 vel 表是两个 Y）；ctype≥3 时 xvel 先经 $51C8 内存
    //    ASL（×2）再进 flip 判定；signed＝flip ? −xvel : xvel；xvel_final＝signed＋C
    //    （$52EB＝caller vel_x×8）。机器 RAM 的表字节先与 DISASSEMBLY.md 逐字节对账——
    //    数据以原盘字节为准，文档漂移在此红。
    /// $526C frag_type 表：行＝caller type（×16），列＝$42E4&$0F（DISASSEMBLY.md，下方机器对账）。
    const FRAG_TAB: [u8; 80] = [
        0x01, 0x01, 0x01, 0x01, 0x02, 0x02, 0x02, 0x02, 0x01, 0x01, 0x01, 0x01, 0x02, 0x02, 0x02,
        0x02, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01, 0x01,
        0x01, 0x01, 0x01, 0x01, 0x01, 0x02, 0x02, 0x02, 0x03, 0x03, 0x03, 0x04, 0x04, 0x04, 0x05,
        0x05, 0x06, 0x06, 0x01, 0x01, 0x01, 0x01, 0x02, 0x02, 0x02, 0x02, 0x01, 0x01, 0x01, 0x01,
        0x02, 0x02, 0x02, 0x02, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x01, 0x02, 0x03, 0x04, 0x05,
        0x06, 0x01, 0x02, 0x03, 0x04,
    ];
    /// $52D5 vel_mask：frag_type 索引（frag 0→$00 不出现；frag 1/2→$0F；frag 3-6→$07）。
    const VEL_MASK: [u8; 7] = [0x00, 0x0F, 0x0F, 0x07, 0x07, 0x07, 0x07];
    /// $52C6 xpos_mask／$52CB xpos_half：caller type 索引（flip 测试用这两张表，不是 vel 表）。
    const XPOS_MASK: [u8; 5] = [0x07, 0x07, 0x0F, 0x03, 0x07];
    const XPOS_HALF: [u8; 5] = [0x04, 0x04, 0x08, 0x02, 0x04];
    /// $52D0 count_tab：caller type 索引（碎片数＝count_tab[ctype]＋$42E4&$03）。
    const COUNT_TAB: [u8; 5] = [0x06, 0x03, 0x0B, 0x0E, 0x0E];

    let machine_frag_tab: Vec<u8> = (0x526C..0x52BC)
        .map(|addr| m.ram()[addr as usize])
        .collect();
    assert_eq!(
        machine_frag_tab, FRAG_TAB,
        "★机器 RAM $526C frag_type 表 ≠ DISASSEMBLY.md——反汇编文档与原盘字节漂移，这是发现"
    );
    let machine_vel_mask: Vec<u8> = (0x52D5..0x52DC)
        .map(|addr| m.ram()[addr as usize])
        .collect();
    assert_eq!(
        machine_vel_mask, VEL_MASK,
        "★机器 RAM $52D5 vel_mask 表 ≠ DISASSEMBLY.md——这是发现"
    );
    let machine_xpos_mask: Vec<u8> = (0x52C6..0x52CB)
        .map(|addr| m.ram()[addr as usize])
        .collect();
    assert_eq!(
        machine_xpos_mask, XPOS_MASK,
        "★机器 RAM $52C6 xpos_mask 表 ≠ DISASSEMBLY.md——这是发现"
    );
    let machine_xpos_half: Vec<u8> = (0x52CB..0x52D0)
        .map(|addr| m.ram()[addr as usize])
        .collect();
    assert_eq!(
        machine_xpos_half, XPOS_HALF,
        "★机器 RAM $52CB xpos_half 表 ≠ DISASSEMBLY.md——这是发现"
    );
    let machine_count_tab: Vec<u8> = (0x52D0..0x52D5)
        .map(|addr| m.ram()[addr as usize])
        .collect();
    assert_eq!(
        machine_count_tab, COUNT_TAB,
        "★机器 RAM $52D0 count_tab 表 ≠ DISASSEMBLY.md——这是发现"
    );
    println!(
        "P288a ⑦ 表对账：$526C 80 字节／$52C6 5／$52CB 5／$52D0 5／$52D5 7——机器 RAM 与 DISASSEMBLY.md 逐字节一致"
    );

    // $51A0 status store 索引：slot → 按 (frame, step) 升序的列表（抽 W 点的 frag 交叉证据用）。
    let mut status_by_slot: BTreeMap<usize, Vec<&ShrapnelWrite>> = BTreeMap::new();
    for w in writes.iter().filter(|w| w.pc == STATUS_PC) {
        status_by_slot.entry(w.slot).or_default().push(w);
    }

    // 一枚抽 W 点（$51AA）的全律验证：RNG/ctype/Y 快照→frag 双证→W 提取式→flip→signed→
    // 配对同 visit 的 $5230。返回 (frag_type, vel_mask, W_raw, flip, signed)。红＝发现。
    let check_draw = |hist: &[&ShrapnelWrite],
                      draw_pos: usize,
                      draw: &ShrapnelWrite,
                      label: &str|
     -> (u8, u8, u8, bool, u8) {
        let (hi, lo, ctype, yfrag) = *rng_by_draw
            .get(&(draw.frame, draw.step, draw.slot))
            .unwrap_or_else(|| panic!("★{label} step {} 抽 W 点没有 RNG 快照——仪器塌", draw.step));
        assert!(
            ctype <= 4,
            "★{label} step {}：caller type {ctype} 超出 xpos/count 表 5 项——约定塌",
            draw.step
        );
        assert!(
            (1..=6).contains(&yfrag),
            "★{label} step {}：frag_type {yfrag} 超出 1..=6——表行塌",
            draw.step
        );
        let list = status_by_slot
            .get(&draw.slot)
            .unwrap_or_else(|| panic!("★{label} 槽 {} 没有任何 $51A0 status store", draw.slot));
        let pos = list.partition_point(|w| (w.frame, w.step) < (draw.frame, draw.step));
        assert!(
            pos > 0,
            "★{label} step {}：没有时序紧邻在前的 $51A0 status store——归因塌",
            draw.step
        );
        let frag_status = list[pos - 1].after;
        assert_eq!(
            frag_status, yfrag,
            "★{label} step {}：$51A0 status {frag_status:#04x} ≠ Y 寄存器 frag {yfrag:#04x}——status 语义塌",
            draw.step
        );
        let mask = VEL_MASK[yfrag as usize];
        let wraw = lo & mask;
        assert_eq!(
            wraw, draw.after,
            "★{label} step {}：W 提取式塌——$42E5 {lo:#04x} & vel_mask[{yfrag}]={mask:#04x} = {wraw:#04x} ≠ $51AA.after {:#04x}",
            draw.step, draw.after
        );
        let flip = ((hi ^ lo) & XPOS_MASK[ctype as usize]) < XPOS_HALF[ctype as usize];
        let mut sgn = wraw;
        if ctype >= 3 {
            sgn <<= 1;
        }
        if flip {
            sgn = sgn.wrapping_neg();
        }
        let cadd = hist[draw_pos + 1..]
            .iter()
            .find(|w| w.pc == C_ADD_PC)
            .unwrap_or_else(|| {
                panic!(
                    "★{label} step {} 抽 W 点后没有 $5230——visit 划分塌",
                    draw.step
                )
            });
        assert_eq!(
            cadd.frame, draw.frame,
            "★{label} step {} 的配对 $5230 跨帧——visit 划分塌",
            draw.step
        );
        assert_eq!(
            sgn, cadd.before,
            "★{label} step {}：signed 重算 {sgn:#04x} ≠ 配对 $5230.before {:#04x}——flip/ASL 律塌",
            draw.step, cadd.before
        );
        (yfrag, mask, wraw, flip, sgn)
    };

    // 13 链：P 末 visit＋N 各遍的全律验证＋mask-aware 闭合报告（第 4 条 N＝3 遍 3 draw）。
    let mut law_chain_draws = 0usize;
    let mut mask07_points = 0usize;
    let mut zero_flip_points = 0usize;
    let mut w_congruent = 0usize;
    let mut congruent8 = 0usize;
    let mut congruent16 = 0usize;
    let mut delta8_cases: Vec<usize> = Vec::new();
    for (case_no, &(f, slot)) in ev_only.iter().enumerate() {
        let label_base = case_no + 1;
        let hist = xvel_by_slot.get(&slot).unwrap_or_else(|| {
            panic!("★第 {label_base} 条槽 {slot} 没有任何 add 侧 xvel store——归因塌")
        });
        let first_n = hist
            .iter()
            .position(|w| w.frame == f)
            .unwrap_or_else(|| panic!("★第 {label_base} 条 f{f} 槽 {slot} 没有 add 侧 xvel store"));
        let mut last_n = first_n;
        while last_n + 1 < hist.len() && hist[last_n + 1].frame == f {
            last_n += 1;
        }
        let n_draws: Vec<usize> = (first_n..=last_n)
            .filter(|&idx| hist[idx].pc == W_DRAW_PC)
            .collect();
        assert!(
            !n_draws.is_empty(),
            "★第 {label_base} 条 N 组没有 $51AA——visit 划分塌"
        );
        let mut p_start = first_n - 1;
        while p_start > 0 && hist[p_start].pc != W_DRAW_PC {
            p_start -= 1;
        }
        assert_eq!(
            hist[p_start].pc, W_DRAW_PC,
            "★第 {label_base} 条 P 末 visit 无 $51AA 起点——visit 划分塌"
        );
        // N 的 caller 归因（与⑥的 P 归因同款：帧内步号 ≤ N 末抽 W 点的最大 $510E 入口的前一停点）
        let n_draw_step = hist[*n_draws.last().unwrap()].step;
        let mut n_caller = "其他";
        let mut n_found = false;
        for (i, h) in hits.iter().enumerate() {
            if h.1 == P_SHRAPNEL_ALLOC && h.0 == f && h.3 <= n_draw_step {
                n_caller = caller_name(if i == 0 { 0 } else { hits[i - 1].1 });
                n_found = true;
            }
        }
        assert!(
            n_found,
            "★第 {label_base} 条 N 的 add 找不到 $510E 入口——归因塌"
        );
        // P 末 visit 全律
        let (frag_p, mask_p, wraw_p, flip_p, sgn_p) = check_draw(
            hist,
            p_start,
            hist[p_start],
            &format!("第 {label_base} 条 P"),
        );
        law_chain_draws += 1;
        // N 各遍全律
        let mut frag_n = 0u8;
        let mut mask_n = 0u8;
        let mut wraw_n = 0u8;
        let mut flip_n = false;
        let mut sgn_n = 0u8;
        for &draw_pos in &n_draws {
            (frag_n, mask_n, wraw_n, flip_n, sgn_n) = check_draw(
                hist,
                draw_pos,
                hist[draw_pos],
                &format!("第 {label_base} 条 N"),
            );
            law_chain_draws += 1;
        }
        // 抽取点（P 末＋N 末）mask 统计与 W=0 flip 不可观测计数
        for mask in [mask_p, mask_n] {
            if mask == 0x07 {
                mask07_points += 1;
            }
        }
        if wraw_p == 0 {
            zero_flip_points += 1;
        }
        if wraw_n == 0 {
            zero_flip_points += 1;
        }
        // mask-aware W 一致（真不变量：$42E5_P & mask_P == $42E5_N & mask_N）
        if wraw_p == wraw_n {
            w_congruent += 1;
        }
        // RNG 快照：offset/Δ 报告用
        let p_snap = *rng_by_draw
            .get(&(hist[p_start].frame, hist[p_start].step, slot))
            .unwrap_or_else(|| panic!("★第 {label_base} 条 P 抽 W 点没有 RNG 快照"));
        let n_snap = *rng_by_draw
            .get(&(hist[*n_draws.last().unwrap()].frame, n_draw_step, slot))
            .unwrap_or_else(|| panic!("★第 {label_base} 条 N 抽 W 点没有 RNG 快照"));
        let (hi_p, lo_p, ctype_p) = (p_snap.0, p_snap.1, p_snap.2);
        let (hi_n, lo_n, ctype_n) = (n_snap.0, n_snap.1, n_snap.2);
        let delta16 = lo_n.wrapping_sub(lo_p) % 16;
        let delta8 = lo_n.wrapping_sub(lo_p) % 8;
        let delta_hi = hi_n.wrapping_sub(hi_p);
        if lo_p % 8 == lo_n % 8 {
            congruent8 += 1;
        }
        if lo_p % 16 == lo_n % 16 {
            congruent16 += 1;
        }
        if delta16 == 8 {
            delta8_cases.push(label_base);
        }
        println!(
            "  - 第 {label_base} 条 f{f} 槽 {slot} N caller {n_caller}：P ctype={ctype_p} off={:#04x} frag={frag_p} mask={mask_p:#04x} W_raw={wraw_p:#04x} flip={flip_p} sgn={sgn_p:#04x}｜N ctype={ctype_n} off={:#04x} frag={frag_n} mask={mask_n:#04x} W_raw={wraw_n:#04x} flip={flip_n} sgn={sgn_n:#04x}｜$42E5 {lo_p:#04x}->{lo_n:#04x} Δ%16={delta16} Δ%8={delta8} Δ$42E4={delta_hi:#04x}",
            hi_p & 0x0F,
            hi_n & 0x0F,
        );
    }
    assert_eq!(
        w_congruent, 13,
        "★mask-aware W 一致必须 13/13（$42E5_P & mask_P == $42E5_N & mask_N）——实际 {w_congruent}——真不变量塌了，这是发现"
    );
    assert_eq!(
        congruent8, 13,
        "★$42E5 mod 8 同余必须 13/13——实际 {congruent8}——mod 8 不变量塌了，这是发现"
    );

    // f10,132 双 spray：32 枚抽 W 点的 frag/mask 普查＋同款全律（ctype 3/4 的 ASL 路在此实证）
    let spray_draws: Vec<(usize, &ShrapnelWrite)> = writes
        .iter()
        .enumerate()
        .filter(|(_, w)| w.frame == F_DOUBLE_ADD && w.routine == "add" && w.pc == W_DRAW_PC)
        .collect();
    assert_eq!(
        spray_draws.len(),
        32,
        "★f{F_DOUBLE_ADD} 的 $51AA 抽 W 点必须是 32 枚（两 spray×16）——实际 {}——仪器漂了",
        spray_draws.len()
    );
    let mut spray_ctypes: BTreeMap<usize, BTreeMap<u8, usize>> = BTreeMap::new();
    let mut spray_frags: BTreeMap<usize, BTreeMap<u8, usize>> = BTreeMap::new();
    let mut spray_masks: BTreeMap<usize, BTreeMap<u8, usize>> = BTreeMap::new();
    let mut spray_offsets: BTreeMap<usize, BTreeMap<u8, usize>> = BTreeMap::new();
    let mut spray_flips: BTreeMap<usize, usize> = BTreeMap::new();
    let mut law_spray_draws = 0usize;
    for (.., draw) in &spray_draws {
        let spray_no = double_entries
            .iter()
            .take_while(|&&(entry_step, _)| entry_step <= draw.step)
            .count();
        assert!(
            (1..=2).contains(&spray_no),
            "★spray 编号 {spray_no} 越界——入口账塌"
        );
        let hist = xvel_by_slot
            .get(&draw.slot)
            .unwrap_or_else(|| panic!("★spray #{spray_no} 抽 W 点槽 {} 没有 xvel 历史", draw.slot));
        let draw_pos = hist
            .iter()
            .position(|w| w.frame == draw.frame && w.step == draw.step && w.pc == W_DRAW_PC)
            .unwrap_or_else(|| {
                panic!(
                    "★spray #{spray_no} step {} 的抽 W 点不在槽 {} 的 xvel 历史里",
                    draw.step, draw.slot
                )
            });
        let (frag, mask, _wraw, flip, _sgn) =
            check_draw(hist, draw_pos, draw, &format!("spray #{spray_no}"));
        law_spray_draws += 1;
        let snap = *rng_by_draw
            .get(&(draw.frame, draw.step, draw.slot))
            .unwrap_or_else(|| panic!("★spray #{spray_no} step {} 没有 RNG 快照", draw.step));
        *spray_ctypes
            .entry(spray_no)
            .or_default()
            .entry(snap.2)
            .or_insert(0) += 1;
        *spray_frags
            .entry(spray_no)
            .or_default()
            .entry(frag)
            .or_insert(0) += 1;
        *spray_masks
            .entry(spray_no)
            .or_default()
            .entry(mask)
            .or_insert(0) += 1;
        *spray_offsets
            .entry(spray_no)
            .or_default()
            .entry(snap.0 & 0x0F)
            .or_insert(0) += 1;
        if flip {
            *spray_flips.entry(spray_no).or_insert(0) += 1;
        }
    }
    for spray_no in 1..=2 {
        let census_total: usize = spray_ctypes
            .get(&spray_no)
            .map(|hist| hist.values().sum())
            .unwrap_or(0);
        assert_eq!(
            census_total, 16,
            "★spray #{spray_no} 抽 W 点必须 16 枚——实际 {census_total}——普查塌"
        );
        println!(
            "  - spray #{spray_no}：16 枚抽 W 点全律绿；ctype 直方图 {:?}；frag 直方图 {:?}；mask 直方图 {:?}；offset 直方图 {:?}；flip {} 枚",
            spray_ctypes[&spray_no],
            spray_frags[&spray_no],
            spray_masks[&spray_no],
            spray_offsets[&spray_no],
            spray_flips.get(&spray_no).copied().unwrap_or(0),
        );
    }
    let law_total = law_chain_draws + law_spray_draws;
    println!(
        "P288a ⑦ mask-aware W 闭合：全律 {law_total} 枚 draw 绿（13 链 {law_chain_draws}＋spray {law_spray_draws}）——W_raw=$42E5&vel_mask[frag]≡$51AA.after、frag=$51A0 status≡Y 寄存器、signed≡配对 $5230.before 逐枚验证；抽取点 mask $07 {mask07_points}/26、W=0 flip 不可观测 {zero_flip_points} 枚；mask-aware W 一致 {w_congruent}/13；$42E5 mod 8 同余 {congruent8}/13（mod 16 仅 {congruent16}/13）；Δ≡8 链 {delta8_cases:?}"
    );
    // —— ⑧ flier x_vel 值域闭合（P287g 排队②兑现）：spawn 点普查＋整命 hit 普查 ——
    //    ROM 静态：$434D 写点整支程序只有 $6238（A=$FD、向左飞、x_hi=$26）／$6247（A=$03、向右飞、
    //    x_hi=$FE）两处（generated.rs 编译段字面量＋DISASSEMBLY.md 全盘 5 引用 2 写）；方向标志 $76
    //    只选左右、不改幅度。动态：整命双普查——全部 spawn 写与全部 hit 读必须 ∈ {$FD,$03}，
    //    命中数绑八家族 pin「飞行器被击」。红＝发现。
    let mut spawn_left = 0usize;
    let mut spawn_right = 0usize;
    let mut spawn_slots: BTreeMap<u8, usize> = BTreeMap::new();
    for &(f, s, pc, x, a, dir, xhi, written) in &spawn_snaps {
        assert!(
            matches!(x, 0 | 10 | 20 | 30),
            "★spawn f{f} step {s}：槽 X={x} 不在 {{0,10,20,30}}——记录步长 $0A 漂了"
        );
        if pc == P_SPAWN_WRITE_LEFT {
            spawn_left += 1;
            assert_eq!(a, 0xFD, "★spawn f{f} step {s}：左写点 A={a:#04x}≠$FD");
            assert_eq!(
                written, 0xFD,
                "★spawn f{f} step {s}：$434D+X after={written:#04x}≠$FD"
            );
            assert_eq!(
                xhi, 0x26,
                "★spawn f{f} step {s}：向左飞 x_hi={xhi:#04x}≠$26"
            );
            assert_ne!(
                dir, 0,
                "★spawn f{f} step {s}：左写点但 $76={dir} 为 0——方向标志与站点不符"
            );
        } else {
            spawn_right += 1;
            assert_eq!(a, 0x03, "★spawn f{f} step {s}：右写点 A={a:#04x}≠$03");
            assert_eq!(
                written, 0x03,
                "★spawn f{f} step {s}：$434D+X after={written:#04x}≠$03"
            );
            assert_eq!(
                xhi, 0xFE,
                "★spawn f{f} step {s}：向右飞 x_hi={xhi:#04x}≠$FE"
            );
            assert_eq!(
                dir, 0,
                "★spawn f{f} step {s}：右写点但 $76={dir}≠0——方向标志与站点不符"
            );
        }
        *spawn_slots.entry(x).or_insert(0) += 1;
    }
    assert!(
        !spawn_snaps.is_empty(),
        "★整命没有 spawn 记录——hook 点漂了或世界漂了"
    );
    let mut hit_vel: BTreeMap<u8, usize> = BTreeMap::new();
    let mut hit_yvel: BTreeMap<u8, usize> = BTreeMap::new();
    let mut hit_slots: BTreeMap<u8, usize> = BTreeMap::new();
    for &(f, s, x, vel, yvel) in &hit_snaps {
        assert!(
            matches!(x, 0 | 10 | 20 | 30),
            "★hit f{f} step {s}：槽 X={x} 不在 {{0,10,20,30}}"
        );
        assert!(
            matches!(vel, 0xFD | 0x03),
            "★hit f{f} step {s}：x_vel={vel:#04x} 不在值域 {{$FD,$03}}——值域闭合塌了，这是发现"
        );
        *hit_vel.entry(vel).or_insert(0) += 1;
        *hit_yvel.entry(yvel).or_insert(0) += 1;
        *hit_slots.entry(x).or_insert(0) += 1;
    }
    let hit_total = hit_snaps.len();
    let flier_hits_pinned = *family_counts
        .get("飞行器被击")
        .expect("八家族 pin 必须含「飞行器被击」");
    assert_eq!(
        hit_total, flier_hits_pinned,
        "★hit 普查 {hit_total} 枚与八家族 pin「飞行器被击」{flier_hits_pinned} 不绑——$690F hook 与 add 账不是同批"
    );
    let spawn_total = spawn_snaps.len();
    println!(
        "P288b ⑧ spawn 普查：{spawn_total} 枚（左写 $6238 {spawn_left}／右写 $6247 {spawn_right}）；每槽 {spawn_slots:?}；逐枚 A/after/方向标志/x_hi/站点五重对账全绿——左 ⇔ A=$FD ∧ x_hi=$26 ∧ $76≠0，右 ⇔ A=$03 ∧ x_hi=$FE ∧ $76=0"
    );
    println!(
        "P288b ⑧ 整命 hit 普查：{hit_total} 枚飞行器被击 add（绑八家族 pin）；x_vel 直方图 {hit_vel:?} 全 ∈ {{$FD,$03}}（C=vel×8 → {{0xE8,0x18}} 与 13 链 C 互证）；y_vel 直方图 {hit_yvel:?}；每槽 {hit_slots:?}"
    );

    // —— ⑨ add 槽分配机制闭合（【P288b】排队②兑现）：整命三分类普查＋中止路直证 ——
    //    ROM 静态（$5161-$5262 字节级）：$5161 LDX $52E5（前一笔 add 的末槽）→ $5186 INX/$5187 CPX #$0E 扫描
    //    （14 槽回卷）；$518D LDA status/$5190 CMP #$03/$5192 BCC UseSlot（空槽路、不耗预算）；
    //    status≥3 耗预算（$5184 STA $74 初值 $0F=15、$5194 DEC/$5196 BNE）；预算耗尽（15 次硬占 visit
    //    ＝全硬占＋回卷）$5198 CPY #$03/$519A BCS UseSlot（frag≥3 强覆当前槽）、
    //    $519C JMP $525A（frag 1/2 中止、无写）；$51A0 把 frag_type 写进 status ⇒ frag 1/2 是「软槽」
    //    （不阻后续分配）——「N spray 落 P 破片槽」与 P287g「同 add 3 遍重访」的共同根源；
    //    $52E5 仅 $5262 Done 更新、add 内扫描自上一用槽＋1 续进。
    //    动态：整命 add 侧 $51A0 逐笔 before 三分类（==0 真空／∈{1,2} 软覆／≥3 硬覆）
    //    ＋前住客归因（同 add 重访／跨 add 交接）＋$519C 中止直证（y 必 ∈{1,2}）。红＝发现。
    let mut family_by_entry: BTreeMap<(u32, u64), &'static str> = BTreeMap::new();
    for (i, h) in hits.iter().enumerate() {
        if h.1 != P_SHRAPNEL_ALLOC {
            continue;
        }
        family_by_entry.insert(
            (h.0, h.3),
            caller_name(if i == 0 { 0 } else { hits[i - 1].1 }),
        );
    }
    let owner_of = |w: &ShrapnelWrite| -> Option<(u32, u64, u8)> {
        let entries = entries_by_frame.get(&w.frame)?;
        let mut best: Option<(u64, u8)> = None;
        for &(step, x) in entries {
            if step <= w.step {
                best = Some((step, x));
            }
        }
        best.map(|(step, x)| (w.frame, step, x))
    };
    let mut path_empty = 0usize;
    let mut path_soft = 0usize;
    let mut path_forced = 0usize;
    let mut empty_frags: BTreeMap<u8, usize> = BTreeMap::new();
    let mut soft_frags: BTreeMap<u8, usize> = BTreeMap::new();
    let mut forced_frags: BTreeMap<u8, usize> = BTreeMap::new();
    let mut soft_same_add = 0usize;
    let mut soft_cross_add = 0usize;
    let mut forced_same_add = 0usize;
    let mut forced_cross_add = 0usize;
    let mut overwrite_by_family: BTreeMap<&str, usize> = BTreeMap::new();
    let mut status_total = 0usize;
    for w in writes.iter().filter(|w| w.pc == STATUS_PC) {
        status_total += 1;
        assert!(
            (1..=6).contains(&w.after),
            "★$51A0 f{} step {} 槽 {} after={:#04x} 不在 1..=6——status 语义塌，这是发现",
            w.frame,
            w.step,
            w.slot,
            w.after
        );
        if w.before == 0 {
            path_empty += 1;
            *empty_frags.entry(w.after).or_insert(0) += 1;
            continue;
        }
        let list = status_by_slot
            .get(&w.slot)
            .unwrap_or_else(|| panic!("★槽 {} 没有任何 $51A0 历史——归因塌", w.slot));
        let pos = list.partition_point(|o| (o.frame, o.step) < (w.frame, w.step));
        assert!(
            pos > 0,
            "★f{} step {} 槽 {} before={:#04x} 但无前笔 $51A0——status 有日志外写手，这是发现",
            w.frame,
            w.step,
            w.slot,
            w.before
        );
        let prev = list[pos - 1];
        let owner = owner_of(w).unwrap_or_else(|| {
            panic!(
                "★f{} step {} add 侧写没有 $510E 入口——归因塌",
                w.frame, w.step
            )
        });
        let prev_owner = owner_of(prev).unwrap_or_else(|| {
            panic!(
                "★f{} step {} 前住客写没有 $510E 入口——归因塌",
                prev.frame, prev.step
            )
        });
        let family = *family_by_entry
            .get(&(owner.0, owner.1))
            .unwrap_or_else(|| panic!("★f{} step {} owner 入口无家族——归因塌", w.frame, w.step));
        *overwrite_by_family.entry(family).or_insert(0) += 1;
        if w.before < 3 {
            path_soft += 1;
            *soft_frags.entry(w.after).or_insert(0) += 1;
            if w.frame == prev.frame && owner == prev_owner {
                soft_same_add += 1;
            } else {
                soft_cross_add += 1;
            }
        } else {
            assert!(
                w.after >= 3,
                "★L1 塌：$51A0 f{} step {} 槽 {} before={:#04x}≥3 硬覆但 after={:#04x}<3——CPY #$03/BCS 律伪，这是发现",
                w.frame,
                w.step,
                w.slot,
                w.before,
                w.after
            );
            path_forced += 1;
            *forced_frags.entry(w.after).or_insert(0) += 1;
            if w.frame == prev.frame && owner == prev_owner {
                forced_same_add += 1;
            } else {
                forced_cross_add += 1;
            }
        }
    }
    // 中止路直证（$519C：预算耗尽＋frag<3 → JMP $525A、无写）
    let mut abort_y: BTreeMap<u8, usize> = BTreeMap::new();
    let mut abort_frames: BTreeMap<u32, usize> = BTreeMap::new();
    for &(f, s, x, y, a) in &abort_snaps {
        assert!(
            x < 14,
            "★abort f{f} step {s}：x={x}≥14——SHRAPNEL_SLOTS=14 扫描语义塌"
        );
        assert!(
            a >= 3,
            "★abort f{f} step {s}：a={a:#04x}<3——中止时槽应硬占，扫描语义塌"
        );
        assert!(
            (1..=2).contains(&y),
            "★L2 塌：$519C abort f{f} step {s} y={y} 不在 {{1,2}}——CPY #$03 中止律伪，这是发现"
        );
        *abort_y.entry(y).or_insert(0) += 1;
        *abort_frames.entry(f).or_insert(0) += 1;
    }
    let abort_total = abort_snaps.len();
    let abort_frame_count = abort_frames.len();
    let exhaust_events = path_forced + abort_total;
    println!(
        "P288c ⑨ 三分类普查：$51A0 整命 {status_total} 笔＝真空 {path_empty}（before==0）＋软覆 {path_soft}（before∈{{1,2}}）＋硬覆 {path_forced}（before≥3）；各路 frag 直方图：空 {empty_frags:?} 软 {soft_frags:?} 硬 {forced_frags:?}"
    );
    println!(
        "P288c ⑨ 覆写归因：软同 add 重访 {soft_same_add}／跨 add 交接 {soft_cross_add}；硬同 add {forced_same_add}／跨 add {forced_cross_add}；覆写写按 owner 家族 {overwrite_by_family:?}"
    );
    println!(
        "P288c ⑨ 中止直证：$519C 命中 {abort_total} 笔（预算耗尽＋frag<3 → JMP $525A 无写）；y 直方图 {abort_y:?}；涉及帧 {abort_frame_count} 个；预算耗尽事件＝硬覆 {path_forced}＋中止 {abort_total}＝{exhaust_events} 笔"
    );

    // —— ⑩ 判定 ——
    println!(
        "★P288c 判定：add 槽分配机制闭合——ROM 静态：$5186 扫描循环（14 槽、$52E5 前槽＋1 起卷）三路：status<3 空槽（不耗预算）／status≥3 耗预算（$74=15）／预算耗尽 frag≥3 强覆（CPY #$03/BCS）或 frag 1/2 中止（$519C JMP $525A）；$51A0 把 frag_type 写进 status ⇒ frag 1/2 软槽不阻后续分配——「N spray 落 P 破片槽」与「同 add 3 遍重访」的共同根源；动态：整命 {status_total} 笔 $51A0 三分类真空 {path_empty}／软覆 {path_soft}（同 add {soft_same_add}／跨 add {soft_cross_add}）／硬覆 {path_forced}（同 add {forced_same_add}／跨 add {forced_cross_add}），L1 硬覆⇒新 frag≥3 全绿、L2 abort y∈{{1,2}} 全绿、abort {abort_total} 笔 y 直方图 {abort_y:?}——预算耗尽机制动态见证；覆写写按 owner 家族 {overwrite_by_family:?}——世界结构读数见逐行；世界 pin（P287g ①-⑥＋P288a ⑦ {law_total} 枚＋P288b ⑧ spawn {spawn_total}／hit {hit_total}）逐字复验"
    );
}
