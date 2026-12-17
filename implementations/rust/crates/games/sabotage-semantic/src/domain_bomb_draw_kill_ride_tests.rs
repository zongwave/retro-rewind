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

use crate::domain_export;
use crate::domain_ground_band_tests::page_of;
use crate::domain_opening_tests::booted_machine_seeded;
use crate::domain_paddle_band_tests::{
    p156_bombs_first_hand, p156_dense_trigger, p156_ride_to_boundary, p156_trace_from,
    p159_watched_bytes, ride_life_frame_fused, steer_zigzag_port, HandView, P156Write, TriggerView,
    LATE_ENTRY, STEER_KEY,
};
use crate::domain_survival_bot_tests::{decide, BotHistory, BotView, Latch};
use crate::domain_tick_frame_tests::{boot_quiet_game, diff_fields, quiet_input};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::{
    add_score, read_paddle_count_in_window, Bcd16, DomainSnapshot, Fixed8x8, Game, GunInput,
    Screen, Shell, Sighting, BOMB_CONTACT_FLOOR, GUN_ANGLE_MIN, SHELL_DELTA_TABLE,
};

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

// ── 【P250a】行闸门的整局普查：把「从没观察到」换成「逐帧量过它差在哪」──────────

/// The eight views the machine's mid-draw scan walks (`$6AE0 ldx #$00` … `cpx #$28`, five bytes
/// apart) read off the shell table at [`SHELL_RECORD_0`].
const P250_SCAN_VIEWS: usize = 8;
/// The stride the scan pays for the record-width mismatch: records are nine bytes, the scan
/// steps five ([`sabotage_domain::shell_record_bytes`] order — active, x.hi, x.lo, y.hi, y.lo).
const P250_SCAN_STRIDE: usize = 5;

/// One whole life's worth of the row-gate census. `views_*` count **scan views** (a frame can
/// light several merge bytes, each against all eight views); `frames_*` count frames.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct P250Census {
    /// frames the ride completed before the death
    frames: u32,
    /// frames that began with at least one live bomb above the contact floor
    live_bomb_frames: u32,
    /// frames where a live bomb **gained a byte column** (`x_hi == old_x_hi + 1`) — the only
    /// shape where the draw scan can see a contact the shell pass could not already have eaten
    gained_frames: u32,
    /// merge bytes the gained-column leg was about to paint at all (sprite non-zero)
    merge_bytes: u32,
    /// of those, the bytes the page had already inked — 【P210a】's supply gate, kept separate
    /// because the machine's scan at `$6AE2` never reads the page
    lit_bytes: u32,
    /// (lit merge byte, scan view) pairs actually compared
    views: u32,
    /// views that passed the row gate (`y.hi == row_after`) but not the pixel gate
    row_only: u32,
    /// views that passed the pixel gate but not the row gate — 【P210a】's off-by-one lives here
    pixel_only: u32,
    /// views that passed **both**: the machine would have run `$6B01` and then `$6B06`
    both: u32,
    /// over **every** live view of every painted byte: the smallest |shell row − `row_after`|
    /// (`$6AE7`'s distance) ...
    closest_row_dy: Option<u16>,
    /// ... and the smallest |shell pixel − the compared pixel| (`$6AF1`'s distance, on 【P210a】's
    /// pixel口径, which is *stricter* than the machine's byte-lo compare). Together these two
    /// are the census' answer to "how close did the world come": a draw kill needs **both** at 0.
    closest_pixel_dy: Option<u16>,
    /// frames with a both-matching view, in order — a natural draw kill would appear here
    candidates: Vec<u32>,
}

/// Read the eight scan views the way `$6AE2`/`$6AE7`/`$6AEB` read them: status at +0, the
/// **pixel** at +1 (x.hi, not x.lo), the **row** at +3 (y.hi).
fn p250_scan_views(m: &SemanticMachine) -> [(u8, u8, u8); P250_SCAN_VIEWS] {
    let mut views = [(0u8, 0u8, 0u8); P250_SCAN_VIEWS];
    for (index, view) in views.iter_mut().enumerate() {
        let base = SHELL_RECORD_0 + (index * P250_SCAN_STRIDE) as u16;
        *view = (m.peek(base), m.peek(base + 1), m.peek(base + 3));
    }
    views
}

/// Ride one seed on 【P213a】's hand (the `decide` bot — the densest firing life the board has)
/// and compare, **every frame**, the merge bytes the bomb leg is about to paint against the
/// eight views the mid-draw scan will walk.
///
/// Nothing here writes: no poked shell, no armed fixture, no second world. The only borrowed
/// machinery is 【P210a】's neutral dry run, which exists to learn what the leg merges and had
/// already been justified there. The shell table is read at the frame boundary — the shells move
/// inside the frame too, and `closest_pixel_dy` is what the census reports *because* of that,
/// not despite it.
fn p250_census_seeded(rng_seed: u32) -> P250Census {
    let mut m = boot_quiet_game(rng_seed);
    let snapshot = domain_export::snapshot(&m.bus);
    let page = Screen::from_page(&page_of(&m)).expect("the board's page is a page");
    let mut game = Game::new(snapshot, page);
    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    let mut found = P250Census::default();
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

        let frame = found.frames;
        let live: Vec<usize> = (0..before.bombs.len())
            .filter(|&s| before.bombs[s].status != 0 && before.bombs[s].y < BOMB_CONTACT_FLOOR)
            .collect();
        if !live.is_empty() {
            found.live_bomb_frames += 1;
        }
        let views = p250_scan_views(&m);
        for slot in &live {
            let bomb = before.bombs[*slot];
            // The gained-column shape only. Any other frame the shell pass had the same
            // geometry one pass earlier, so the draw scan has nothing the shell pass missed.
            if u16::from(bomb.x_hi) != u16::from(bomb.old_x_hi) + 1 {
                continue;
            }
            found.gained_frames += 1;
            for merge in p210_merge_time_bytes(&m, &before, *slot) {
                if merge.sprite & 0x7f == 0 {
                    continue;
                }
                found.merge_bytes += 1;
                if merge.lit_before != 0 {
                    found.lit_bytes += 1;
                }
                let bit = (merge.sprite & 0x7f).trailing_zeros() as u16;
                let gained = u16::from(bomb.x_hi) + u16::from(merge.side);
                let scan_pixel = gained * 7 - 7 + bit;
                let row_after = u16::from(bomb.y) + u16::from(merge.row_off) + 1;
                if scan_pixel > 255 {
                    continue;
                }
                for (status, pixel, row) in views {
                    if status == 0 {
                        continue;
                    }
                    found.views += 1;
                    let rows_match = u16::from(row) == row_after;
                    let pixels_match = u16::from(pixel) == scan_pixel;
                    let row_dy = i32::from(row) - i32::from(row_after);
                    let pixel_dy = i32::from(pixel) - i32::from(scan_pixel);
                    let row_gap = row_dy.unsigned_abs() as u16;
                    let pixel_gap = pixel_dy.unsigned_abs() as u16;
                    if found.closest_row_dy.is_none_or(|best| row_gap < best) {
                        found.closest_row_dy = Some(row_gap);
                    }
                    if found.closest_pixel_dy.is_none_or(|best| pixel_gap < best) {
                        found.closest_pixel_dy = Some(pixel_gap);
                    }
                    if rows_match && pixels_match {
                        found.both += 1;
                        if !found.candidates.contains(&frame) {
                            found.candidates.push(frame);
                        }
                    } else if rows_match {
                        found.row_only += 1;
                    } else if pixels_match {
                        found.pixel_only += 1;
                    }
                }
            }
        }

        let _ = game.tick(0, buttons);
        latch.advance();
        let pc = m.run_frame(400_000);
        m.key_up();
        if pc != MAIN {
            assert_eq!(
                pc, KEYLOOP,
                "frame {}: left MAIN to {pc:#06X}",
                found.frames
            );
            break;
        }
        assert_eq!(
            game.page().page().as_slice(),
            page_of(&m).as_slice(),
            "frame {}: the page drifted — the census below would no longer be the board's",
            found.frames
        );
        found.frames += 1;
    }
    found
}

/// 【P250a】the draw-kill funnel, in gate: 【P213a】 said the densest firing life hands the draw
/// pass **nothing**; this measures **where** it stops, every frame, on the world's own bytes.
///
/// The funnel it pins (seed `$8ACE`, the `decide` bot, one whole life to its 5,128th frame):
///
/// * **77** frames began with a live bomb above the contact floor;
/// * **10** of those had a bomb that gained a byte column (`x_hi == old_x_hi + 1`) — the only
///   shape where the mid-draw scan can see a contact the shell pass had not eaten first;
/// * those passes painted **48** sprite bytes, and the eight-view scan walked **298** live
///   views against them (a byte with fewer than eight live slots compares fewer times);
/// * **0** views passed `$6AE7 cpy $77`, **0** matched the compared column, so **0** reached
///   the mask AND and the kill store — and **0** merge byte had been inked beforehand either.
///
/// The two `closest_*_dy` readings are the part that is not a zero: over those 298 views the
/// world came within **one row** of the compared row and within **two pixel columns** of the
/// compared column. One row is exactly the size of 【P210a】's off-by-one (`$6A9C inc $77` steps
/// the row *before* the store, so a shell sitting on the sprite byte can never equal the row the
/// scan compares) — measured now rather than argued.
///
/// ★The reading that changed this batch's口径: **the scan never reads the page.** Its gates are
/// `shell.y.hi == $77`, `XC_TO_BYTE[shell.pixel] == $7B`, `XC_TO_PIXEL[shell.pixel] & $7C`;
/// 【P210a】's `lit_before` is the *domain* model's supply condition, not a machine gate — so the
/// census counts both (`merge_bytes` all painted bytes vs `lit_bytes` pre-inked ones) instead of
/// filtering on the ink. Filtering on it would have hidden 48 bytes and 298 views.
///
/// What it does **not** prove: that no legal stimulus anywhere reaches the kill — one bot law,
/// one seed, the shell table read at the frame boundary rather than at scan time, and the column
/// gate measured on 【P210a】's pixel口径, which is **stricter** than the machine's byte-lo
/// compare (that one repeats every page line, so a column match the census can miss exists only
/// 40 pixels away). It does not re-derive the merge geometry (【P210a】 owns it) and it does not
/// say whether the domain's own kill rule matches the machine's three gates — the zeros are the
/// same either way, which is exactly why the natural witness still has to be chased.
#[test]
fn p250a_the_row_gate_census_counts_a_whole_life() {
    let found = p250_census_seeded(0x8ACE);
    if std::env::var("P250A_TRACE").is_ok() {
        println!("census {found:?}");
    }
    assert_eq!(found.frames, 5_128, "the firing life changed shape");
    assert_eq!(
        (
            found.live_bomb_frames,
            found.gained_frames,
            found.merge_bytes,
            found.views
        ),
        (77, 10, 48, 298),
        "the funnel moved — live-bomb frames / gained-column frames / painted bytes / scan views: \
         {found:?}"
    );
    assert_eq!(
        found.lit_bytes, 0,
        "something inked a merge byte before the leg reached it: {found:?}"
    );
    assert_eq!(
        (found.row_only, found.pixel_only),
        (0, 0),
        "a view passed a gate the funnel said nobody reached: {found:?}"
    );
    assert_eq!(
        (found.closest_row_dy, found.closest_pixel_dy),
        (Some(1), Some(2)),
        "the closest approach moved off the one-row off-by-one: {found:?}"
    );
    assert_eq!(
        (found.both, found.candidates.len()),
        (0, 0),
        "the world handed the draw pass a kill-shaped view after all: {found:?} — 【P210a】's \
         construction is no longer the only witness; re-run it against this ride"
    );
}

/// 【P250a】probe: the same census over more lives, so the "never" is not one seed's.
#[test]
#[ignore = "P250a probe"]
fn p250a_probe_census_across_seeds() {
    for seed in [0x8ACEu32, 0x0000, 0x291B, 0x1234] {
        let started = std::time::Instant::now();
        let found = p250_census_seeded(seed);
        println!(
            "seed {seed:#06x}  frames {:5}  live {:5}  gained {:5}  lit {:5}  views {:6}  \
             row_only {:4}  pixel_only {:4}  both {}  closest_dy {:?}  candidates {:?}  {:.1}s",
            found.frames,
            found.live_bomb_frames,
            found.gained_frames,
            found.lit_bytes,
            found.views,
            found.row_only,
            found.pixel_only,
            found.both,
            found.closest_pixel_dy,
            found.candidates,
            started.elapsed().as_secs_f64(),
        );
    }
}
