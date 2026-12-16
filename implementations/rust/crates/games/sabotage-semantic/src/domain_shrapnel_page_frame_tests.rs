//! P77g: the `$52EE` shrapnel frame **with the page in it**.
//!
//! P77f proved the two legs (`$52F2` erase through the `old_*` mirrors, `$5362`
//! draw of the live record) and P77e proved the machine stacks them mid-frame
//! under the gun's own redraw. This module hangs them in the routine's order
//! inside [`update_shrapnel_with_page_and_tails`] and asks the machine the whole
//! question: same records, same page, one fused `$52EE` on one side, one domain
//! frame on the other, then **whole-page** plus **whole-board** equality — the
//! page, the fourteen fragment records, the two target boards, the RNG, the
//! score pair and the `$52E5` scan cursor.
//!
//! Three claims, in order of strength:
//!
//! 1. [`the_page_frame_reproduces_the_fused_frame_page_and_boards`] — a dark
//!    page, so no gate opens and no tail runs: the frame is the drawer alone,
//!    and the page pins the order (erase-all → per-slot draw → mirror → motion).
//!    The boards ride along to prove hanging the legs in cost nothing the P70b
//!    motion tests already owned.
//! 2. [`a_lit_page_frame_runs_the_tails_and_paints_the_score`] — the machine's
//!    own body-row recipe: the gate opens, `$5514` kills the para, `$5BB8`
//!    scores 2 and **redraws the scoreboard digits into the same page** the
//!    burst is merged into; the burst lands in slots the loop has not reached,
//!    and those slots draw it in this same frame.
//! 3. [`an_earlier_erase_closes_a_gate_the_frame_start_snapshot_would_open`] —
//!    the freshness claim, and this batch's reason to exist. One mirror's erase
//!    clears the only lit byte under a later slot's gate block, so the machine
//!    never opens that gate, while the P77f-era posture (a probe resolved from a
//!    **pre-run snapshot**) opens it and kills a para the machine leaves alone.
//!
//! Harness shape is shared with the two provenance modules: the record tables
//! and the para/flier boards come from `domain_shrapnel_chain_tests`, the
//! fragment fixture and the record poke from `domain_shrapnel_draw_tests`.

use crate::domain_rng_arrival_tests::{
    Ridden, BURST_RNG_HI_SITE, BURST_RNG_LO_SITE, SCORE_XOR_SITE,
};
use crate::domain_shrapnel_chain_tests::{
    frag, para, read_fliers, read_paras, read_rng, read_slots, run_routine, slots_with,
    write_fliers, write_paras, GUN_TIMER, HIRES_ROW_HI, HIRES_ROW_LO, PREV_SLOT, RNG_HI, RNG_LO,
    SCORE_HI, SCORE_LO, SCREEN_BASE,
};
use crate::domain_shrapnel_draw_tests::{
    dark_page, fixture, page_bytes, poke_record, FRAME_ENTRY, RECORD_SPAN, RETURN_STUB,
};
use crate::SemanticMachine;
use sabotage_domain::rules::{shrapnel_bitmap, FLIER_BMP_WINDOW, SHRAPNEL_COLOR_MASKS};
use sabotage_domain::screen::hires_line;
use sabotage_domain::{
    update_shrapnel_with_page_and_tails, update_shrapnel_with_tails, Bcd16, Flier, Para,
    RngArrivals, RngWriter, Screen, Shrapnel, ShrapnelCollisionWorld, ShrapnelPageWorld,
    ShrapnelTailReport, ShrapnelTails, FLIER_SLOTS, PARA_SLOTS, SHRAPNEL_SLOTS,
};

/// The `$5552` windows for a sky with no flier. Every scenario here seeds an
/// empty flier board, so the parity leg never reads one — the precondition
/// [`PageFrame::no_fliers`](sabotage_domain::PageFrame::no_fliers) spells out
/// rather than a default.
const NO_FLIER_WINDOWS: [[u8; FLIER_BMP_WINDOW]; FLIER_SLOTS] =
    [[0; FLIER_BMP_WINDOW]; FLIER_SLOTS];

/// Everything one frame boundary can be asked about, on both sides.
struct FrameOutcome {
    page: Screen,
    slots: [Shrapnel; SHRAPNEL_SLOTS],
    paras: [Para; PARA_SLOTS],
    fliers: [Flier; FLIER_SLOTS],
    rng: u16,
    score: Bcd16,
    cursor: u8,
    report: ShrapnelTailReport,
}

/// The domain side of one page-carrying frame.
#[allow(clippy::too_many_arguments)]
fn domain_frame(
    before: &[u8],
    slots: &[Shrapnel; SHRAPNEL_SLOTS],
    paras: &[Para; PARA_SLOTS],
    fliers: &[Flier; FLIER_SLOTS],
    rng: u16,
    gun_timer: u8,
    cursor: u8,
) -> FrameOutcome {
    let mut page = Screen::from_page(before).expect("a whole page");
    let mut slots = *slots;
    let mut paras = *paras;
    let mut fliers = *fliers;
    let mut rng = rng;
    let mut score = Bcd16::ZERO;
    let mut cursor = cursor;
    let mut world = ShrapnelPageWorld {
        paras: &mut paras,
        fliers: &mut fliers,
    };
    let mut tails = ShrapnelTails {
        score: &mut score,
        shrapnel_cursor: &mut cursor,
        report: ShrapnelTailReport::default(),
    };
    update_shrapnel_with_page_and_tails(
        &mut slots, &mut rng, gun_timer, &mut world, &mut tails, &mut page,
    );
    FrameOutcome {
        score: *tails.score,
        cursor: *tails.shrapnel_cursor,
        report: tails.report,
        page,
        slots,
        paras,
        fliers,
        rng,
    }
}

/// The machine's `$4D5E`/`$4E1E` row bases, read back rather than assumed: the
/// gate reads *this* table, and P73's closed form is the domain's business.
fn row_bases(m: &SemanticMachine) -> [u16; 192] {
    std::array::from_fn(|row| {
        (u16::from(m.peek(HIRES_ROW_HI + row as u16)) << 8)
            | u16::from(m.peek(HIRES_ROW_LO + row as u16))
    })
}

/// Seed everything the frame reads: dark page, cleared record span, the two
/// target boards, zeroed RNG / score / cursor / gun timer.
fn seed(
    m: &mut SemanticMachine,
    slots: &[Shrapnel; SHRAPNEL_SLOTS],
    paras: &[Para; PARA_SLOTS],
    fliers: &[Flier; FLIER_SLOTS],
    rng: u16,
    gun_timer: u8,
) {
    dark_page(m);
    for addr in RECORD_SPAN.clone() {
        m.poke(addr, 0);
    }
    for (index, slot) in slots.iter().enumerate() {
        poke_record(m, index, slot);
    }
    write_paras(m, paras);
    write_fliers(m, fliers);
    m.poke(RNG_LO, rng as u8);
    m.poke(RNG_HI, (rng >> 8) as u8);
    m.poke(GUN_TIMER, gun_timer);
    m.poke(SCORE_LO, 0);
    m.poke(SCORE_HI, 0);
    m.poke(PREV_SLOT, 0);
}

/// The whole 8 KiB page plus every record byte the frame can write.
fn assert_frame_matches(m: &SemanticMachine, out: &FrameOutcome, name: &str) {
    assert_eq!(
        out.page.page(),
        &page_bytes(m)[..],
        "{name}: whole 8 KiB page"
    );
    assert_eq!(out.slots, read_slots(m), "{name}: fragment records");
    assert_eq!(out.paras, read_paras(m), "{name}: para records");
    assert_eq!(out.fliers, read_fliers(m), "{name}: flier records");
    assert_eq!(out.rng, read_rng(m), "{name}: RNG");
    assert_eq!(
        (out.score.lo, out.score.hi),
        (m.peek(SCORE_LO), m.peek(SCORE_HI)),
        "{name}: score pair"
    );
    assert_eq!(out.cursor, m.peek(PREV_SLOT), "{name}: $52E5 scan cursor");
}

/// The drawer alone, on a page with nothing to hit: erase-all then per-slot draw
/// reproduces the machine **byte for byte over 8 KiB**, and the boards match too.
#[test]
fn the_page_frame_reproduces_the_fused_frame_page_and_boards() {
    let mut m = SemanticMachine::new();
    let slots = fixture();
    seed(
        &mut m,
        &slots,
        &[Para::default(); PARA_SLOTS],
        &[Flier::default(); FLIER_SLOTS],
        0x1234,
        0,
    );
    m.poke(RNG_LO, 0x34);
    m.poke(RNG_HI, 0x12);
    let before = page_bytes(&m);

    run_routine(&mut m, 0x52ee);

    let out = domain_frame(
        &before,
        &slots,
        &[Para::default(); PARA_SLOTS],
        &[Flier::default(); FLIER_SLOTS],
        0x1234,
        0,
        0,
    );
    assert_ne!(out.page.page(), &before[..], "the fixture frame must paint");
    assert_frame_matches(&m, &out, "dark-page frame");
}

/// The machine's body-row recipe (`domain_shrapnel_chain_tests`'s proven
/// geometry, and the same one its resolver-fed test uses): `$5460` opens on one
/// lit byte, `$5514` kills the para, `$5BB8` scores 2 — and with the page in the
/// frame that score **redraws its digits**, on the same page the fragment burst
/// is being merged into.
#[test]
fn a_lit_page_frame_runs_the_tails_and_paints_the_score() {
    let mut m = SemanticMachine::new();
    let slots = slots_with(0, frag(3, 0x0a, 0x40));
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(1, 0x0a, 0x3b);
    let fliers = [Flier::default(); FLIER_SLOTS];
    seed(&mut m, &slots, &paras, &fliers, 0, 0);
    let bases = row_bases(&m);
    m.poke(bases[0x41] + 0x0a, 0x7f);
    let before = page_bytes(&m);

    run_routine(&mut m, 0x52ee);

    let out = domain_frame(&before, &slots, &paras, &fliers, 0, 0, 0);
    assert_frame_matches(&m, &out, "lit-page body-row frame");
    assert_eq!(out.paras[0].status, 0, "$5514 killed the record");
    assert_eq!(out.score.lo, 0x02, "the tail scored 2");
    assert_eq!(out.report.hit_tails, 1, "one hit tail ran");
    assert!(
        out.report.frags > 0,
        "its burst placed fragments: {:?}",
        out.report
    );
    // The scoreboard rows are the page evidence that the score tail ran **inside**
    // the frame: rows 180-186 are nowhere near the fragment at row $40, so
    // nothing else in this fixture can account for those bytes.
    let row_changed = |row: usize| -> bool {
        let start = (bases[row] - SCREEN_BASE) as usize;
        out.page.page()[start..start + 40] != before[start..start + 40]
    };
    assert!(
        (180..187).any(row_changed),
        "the scoreboard rows must change on the same page"
    );
    assert_ne!(m.peek(SCORE_LO), 0, "the machine scored too");
}

/// One dead record (`status 0`) whose `old_*` mirror still holds a picture sits
/// just above and one column left of a live fragment, so the frame-start erase
/// pass clears the **single** lit byte inside the live slot's `$5460` block
/// before that slot is ever gated. The machine therefore walks past a para
/// standing right there; a probe resolved from the pre-run page — the P77f-era
/// posture — reads the byte while it was still lit and kills it.
#[test]
fn an_earlier_erase_closes_a_gate_the_frame_start_snapshot_would_open() {
    // The byte both blocks share: the mirror's last row, right byte; the
    // fragment's first row, left byte (k = 2 in the gate's 2\u00d75 walk). Two
    // two-column blocks offset by one column overlap in exactly one byte, which
    // is what keeps the fixture honest \u2014 nothing else the erase writes can
    // reach this gate.
    let (shared_col, shared_row) = (0x0au8, 0x41u8);
    let frag = frag(3, 0x0a, 0x40);
    let frag_bits = shrapnel_bitmap(frag.status, frag.x_pixel_x8 >> 3);
    // Find a mirror whose **erase byte** at that address is itself gate-bearing:
    // non-zero, and overlapping the fragment's window below bit 7. Mask index =
    // (column & 1) + colour set, and the right byte of a row takes index + 1;
    // the mirror sits one column left, so parity 1.
    let mut pick = None;
    'sets: for set in 1..=6u8 {
        for color in 0..=8u8 {
            for fine in 0..=6u8 {
                let bits = shrapnel_bitmap(set, fine);
                let mask = SHRAPNEL_COLOR_MASKS[1 + usize::from(color) + 1];
                let erased = bits[9] & mask;
                if erased != 0 && erased & 0x7f & frag_bits[2] != 0 {
                    pick = Some((set, color, fine, erased));
                    break 'sets;
                }
            }
        }
    }
    let (mirror_set, mirror_color, mirror_fine, cleared) =
        pick.expect("a mirror byte that both clears and would have opened the gate");
    let mirror = Shrapnel {
        old_status: mirror_set,
        old_color: mirror_color,
        old_x_column: shared_col - 1,
        old_x_pixel_x8: mirror_fine * 8,
        old_y: shared_row - 4,
        ..Shrapnel::default()
    };

    let mut slots = slots_with(0, mirror);
    slots[3] = frag;
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(1, 0x0a, 0x3b);
    let fliers = [Flier::default(); FLIER_SLOTS];

    let mut m = SemanticMachine::new();
    seed(&mut m, &slots, &paras, &fliers, 0, 0);
    let bases = row_bases(&m);
    let shared = bases[usize::from(shared_row)] + u16::from(shared_col);
    m.poke(shared, cleared);
    let before = page_bytes(&m);

    run_routine(&mut m, 0x52ee);

    assert_eq!(
        m.peek(SCORE_LO),
        0,
        "the machine never opened the gate, because the erase pass ran first"
    );
    let out = domain_frame(&before, &slots, &paras, &fliers, 0, 0, 0);
    assert_eq!(
        out.paras[0].status, 1,
        "the page-carrying frame leaves the para alone"
    );
    assert_eq!(out.report.hit_tails, 0, "and runs no tail at all");
    assert_frame_matches(&m, &out, "erase-closes-the-gate frame");

    // The same fixture through the P77f-era posture: one probe over a snapshot
    // taken **before** the frame, which still sees the byte lit. The domain's
    // own [`hires_line`] stands in for the machine's row table here \u2014 this
    // leg\'s point is the snapshot\'s staleness, not the address law.
    let snapshot = Screen::from_page(&before).expect("a whole page");
    assert_ne!(
        snapshot.byte_at(shared) & 0x7f & frag_bits[2],
        0,
        "the snapshot still holds the byte the frame erased, gate-bearing"
    );
    let board: [[u8; 10]; SHRAPNEL_SLOTS] =
        std::array::from_fn(|i| shrapnel_bitmap(slots[i].status, slots[i].x_pixel_x8 >> 3));
    let mut stale_slots = slots;
    let mut stale_paras = paras;
    let mut stale_fliers = fliers;
    let mut stale_rng = 0u16;
    let mut stale_score = Bcd16::ZERO;
    let mut stale_cursor = 0u8;
    let mut stale_world = ShrapnelCollisionWorld {
        paras: &mut stale_paras,
        fliers: &mut stale_fliers,
        frag_bitmaps: &board,
        flier_bitmaps: &NO_FLIER_WINDOWS,
    };
    let mut stale_tails = ShrapnelTails {
        score: &mut stale_score,
        shrapnel_cursor: &mut stale_cursor,
        report: ShrapnelTailReport::default(),
    };
    update_shrapnel_with_tails(
        &mut stale_slots,
        &mut stale_rng,
        0,
        &mut stale_world,
        &mut stale_tails,
        |bitmap: &[u8; 10], y: u8, col: u8| -> bool {
            (0..10).any(|k| {
                let row = y + (k / 2) as u8;
                let byte = snapshot.byte_at(hires_line(row) + u16::from(col) + (k % 2) as u16);
                byte & 0x7f & bitmap[k] != 0
            })
        },
    );
    assert_eq!(
        stale_score.lo, 0x02,
        "the stale posture scores a kill the machine never made"
    );
    assert_eq!(
        stale_paras[0].status, 0,
        "...and clears the para from the board"
    );
}

/// P77g's off-the-table law, asked of the machine.
///
/// The `$52EE` frame is five rows tall and the bottom retirement (`$53E0` retires
/// at `y >= $BE` = 190, after the draw leg has already run) lets a fragment reach
/// the last rows of the line table with a row or two already past it. `$5439` and
/// `$543E` index `$4D5E`/`$4E1E` with that row byte and never check it, so the
/// machine does not fault and does not stop: the high byte keeps walking into the
/// **low** table (`$4D5E + 192 == $4E1E`) and the low byte into the `$4EDE`
/// pixel-to-column table (`$4E1E + 192 == $4EDE`). The address it lands on is
/// real — and off the page, which is the only thing [`Screen`] carries.
///
/// Both legs are put at the edge here: a live record draws at `(y, x_column)` and
/// a dead record's `old_*` mirror is erased at `(old_y, old_x_column)`, so the
/// frame straddles the table from both directions. Nothing is excused — the whole
/// 8 KiB page, all fourteen records and the RNG come out of
/// [`assert_frame_matches`] — so a drawer that invented a "bottom clip" instead of
/// following the machine's own addressing would show up as page bytes that differ.
#[test]
fn a_fragment_at_the_bottom_of_the_line_table_paints_where_the_machine_does() {
    for row in [187u8, 188, 190, 191, 200] {
        let mut m = SemanticMachine::new();
        let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
        slots[0] = Shrapnel {
            status: 3,
            y: row,
            x_column: 20,
            color: 4,
            y_velocity: 0x02,
            ..Shrapnel::default()
        };
        slots[3] = Shrapnel {
            old_status: 3,
            old_y: row,
            old_x_column: 21,
            old_color: 4,
            ..Shrapnel::default()
        };
        let paras = [Para::default(); PARA_SLOTS];
        let fliers = [Flier::default(); FLIER_SLOTS];
        seed(&mut m, &slots, &paras, &fliers, 0x4711, 0);
        let before = page_bytes(&m);

        run_routine(&mut m, 0x52ee);

        let out = domain_frame(&before, &slots, &paras, &fliers, 0x4711, 0, 0);
        assert_frame_matches(&m, &out, &format!("bottom-edge frame at row {row}"));
    }
}

/// The same depth, with a target standing where the collision **gate** reaches.
///
/// `$5460` asks the same 5x2 question as the merge, so at the bottom edge its
/// last rows read RAM that is not the page — bytes this domain has no copy of,
/// which [`Screen::shrapnel_gate`] therefore answers as dark. That is the one
/// modelling choice in this batch that the page alone cannot prove, so it is put
/// in front of the machine with a para parked exactly under the fragment: if the
/// off-table read ever opened a gate the domain answers closed, `$5514` would
/// strip or kill this para and the record comparison would say so.
#[test]
fn the_bottom_edge_gate_answers_as_the_machine_does_with_a_para_under_it() {
    for row in [187u8, 188, 190, 191] {
        let mut m = SemanticMachine::new();
        let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
        slots[0] = Shrapnel {
            status: 3,
            y: row,
            x_column: 20,
            color: 4,
            y_velocity: 0x02,
            ..Shrapnel::default()
        };
        let mut paras = [Para::default(); PARA_SLOTS];
        paras[0] = para(1, 0x14, row.saturating_sub(2));
        let fliers = [Flier::default(); FLIER_SLOTS];
        seed(&mut m, &slots, &paras, &fliers, 0x2b, 0);
        let bases = row_bases(&m);
        // A lit byte on each of the five rows the gate walks, at the fragment's
        // own two columns: the in-table rows can open it, the rest read elsewhere.
        for row_off in 0..5u8 {
            let deep = usize::from(row) + usize::from(row_off);
            if deep < 192 {
                m.poke(bases[deep] + 20, 0x7f);
            }
        }
        let before = page_bytes(&m);

        run_routine(&mut m, 0x52ee);

        let out = domain_frame(&before, &slots, &paras, &fliers, 0x2b, 0, 0);
        assert_frame_matches(&m, &out, &format!("bottom-edge gate at row {row}"));
    }
}

/// The merge's column is a **byte register** that `iny` steps, and the store
/// recomputes `line + column` from the wrapped byte — so a leg whose left
/// column is 255 paints its right byte at **column 0 of the same line**, not
/// one line lower. P93b found this at the exact frame where a flier retires
/// off the right edge and its burst spawns fragments at the flier's own
/// column 255 (board ride frame 3112): the machine wrapped into the legs' own
/// lines, the domain's 16-bit `line + 255 + side` stepped into other rows.
/// The witness seeds the burst's own shapes — a dead record whose `old_*`
/// mirror still holds set 3/1/6 at column 255 (what frame 3113's unconditional
/// erase pass walks), a live fragment at 255 and one at 254 — and asks the
/// fused `$52EE` the whole question three times over, three depths:
/// [`assert_frame_matches`] excuses nothing (page, all fourteen records, RNG,
/// score, cursor). That the wrap reaches the page at all is the same law the
/// flier family proved at P77 for [`Screen::flier_swing_pass`]
/// (`a_column_byte_wraps_into_the_window_rather_than_clamping`); what was
/// unproven here was whether the shrapnel merge shares it, and it does.
#[test]
fn a_leg_at_column_255_wraps_into_its_own_line() {
    for row in [46u8, 48, 100] {
        // (a) a retired burst fragment: only the `old_*` mirror paints.
        {
            let mut m = SemanticMachine::new();
            let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
            slots[0] = Shrapnel {
                old_status: 3,
                old_y: row,
                old_x_column: 255,
                old_color: 8,
                ..Shrapnel::default()
            };
            let paras = [Para::default(); PARA_SLOTS];
            let fliers = [Flier::default(); FLIER_SLOTS];
            seed(&mut m, &slots, &paras, &fliers, 0x4711, 0);
            let before = page_bytes(&m);
            run_routine(&mut m, 0x52ee);
            let out = domain_frame(&before, &slots, &paras, &fliers, 0x4711, 0, 0);
            assert_frame_matches(&m, &out, &format!("mirrored leg at row {row}"));
        }
        // (b) the live leg at 255, and its neighbour at 254: both draw, and
        // only the wrap keeps the right byte inside the leg's own line.
        for column in [255u8, 254] {
            let mut m = SemanticMachine::new();
            let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
            slots[0] = Shrapnel {
                status: 3,
                y: row,
                x_column: column,
                color: 8,
                ..Shrapnel::default()
            };
            let paras = [Para::default(); PARA_SLOTS];
            let fliers = [Flier::default(); FLIER_SLOTS];
            seed(&mut m, &slots, &paras, &fliers, 0x4711, 0);
            let before = page_bytes(&m);
            run_routine(&mut m, 0x52ee);
            let out = domain_frame(&before, &slots, &paras, &fliers, 0x4711, 0, 0);
            assert_frame_matches(&m, &out, &format!("live leg row {row} column {column}"));
        }
    }
}

/// The two `sta` the fourteen-slot loop `$531D` opens each slot with — the machine's
/// own per-slot RNG step, the stations the chute-strip witness dates its burst
/// against. Named here because 【P200a】's claims are about these and the burst pair,
/// nothing else; `SHRAPNEL_RNG_STEP` in the domain is the law they compute.
const SLOT_STEP_LO_SITE: u16 = 0x5324;
const SLOT_STEP_HI_SITE: u16 = 0x532C;

/// The same shape as [`domain_frame`], with 【P199e】's one door opened before the
/// frame: arm, close the net window, anchor, begin. The four calls are one door on
/// purpose — armed-but-unanchored counts zero stores and every arrival comes back
/// dated `$0000`, the exact reading that would lie about the frame's order. Returns
/// the arrivals, the gross page store stream and its total alongside the outcome.
#[allow(clippy::too_many_arguments)]
fn armed_domain_frame(
    before: &[u8],
    slots: &[Shrapnel; SHRAPNEL_SLOTS],
    paras: &[Para; PARA_SLOTS],
    fliers: &[Flier; FLIER_SLOTS],
    rng: u16,
    gun_timer: u8,
    cursor: u8,
) -> (FrameOutcome, RngArrivals, Vec<u16>, u64) {
    let mut page = Screen::from_page(before).expect("a whole page");
    page.arm_page_change_log();
    page.close_net_window();
    page.anchor_net();
    page.begin_frame();
    let mut slots = *slots;
    let mut paras = *paras;
    let mut fliers = *fliers;
    let mut rng = rng;
    let mut score = Bcd16::ZERO;
    let mut cursor = cursor;
    let mut world = ShrapnelPageWorld {
        paras: &mut paras,
        fliers: &mut fliers,
    };
    let mut tails = ShrapnelTails {
        score: &mut score,
        shrapnel_cursor: &mut cursor,
        report: ShrapnelTailReport::default(),
    };
    update_shrapnel_with_page_and_tails(
        &mut slots, &mut rng, gun_timer, &mut world, &mut tails, &mut page,
    );
    let arrivals = page.rng_arrivals();
    let stream = page.frame_store_stream().to_vec();
    let stores = page.frame_store_count();
    (
        FrameOutcome {
            score: *tails.score,
            cursor: *tails.shrapnel_cursor,
            report: tails.report,
            page,
            slots,
            paras,
            fliers,
            rng,
        },
        arrivals,
        stream,
        stores,
    )
}

/// 【P200a】The last station 【P199c】's tooth sweep left without a board witness:
/// the chute-strip burst at `$5527`. The body-shot and flier siblings were bought by
/// rides and dated by 【P199e】, but no fragment ever popped a chute on the firing
/// ride — removing this placement left the sweep green — so the claim is bought here
/// at routine level, with the fixture [`a_lit_page_frame_runs_the_tails_and_paints_the_score`]
/// already proved: same fragment, same gate byte, and the para moved five rows up so
/// the `$54E7` walk clashes at Y 0 and `$5506 CPY #$04` falls through to the chute
/// arm — `$550C` writes $FF, `$5511` jumps over the score, `$553B` pays the burst.
///
/// The end state is not the claim (P77g's harness owns page and boards); the claim
/// is **where in the frame's own store stream** each burst store landed:
///
/// 1. the whole window spends the RNG word at four stations only — the fourteen slot
///    steps and the burst pair — and **not one store at `$5BC1`**: the strip is free,
///    the machine's half of the no-score claim on the write axis, not just in RAM;
/// 2. the burst block sits inside slot 0's own pass: after its step stores, before
///    slot 1's step store, sharing slot 0's `page_before` (nothing between the step
///    and the burst touches the page — the `$5460` gate reads, `$5402` reloads the
///    window, `add_shrapnel` writes records, not pixels);
/// 3. store for store, session against bus: writer, byte, position — and the gross
///    page store stream equal end to end, which additionally dates where every later
///    slot's legs merge the freshly allocated fragments.
#[test]
fn a_stripped_chute_burst_is_dated_inside_the_slot_pass_that_stripped_it() {
    let mut m = SemanticMachine::new();
    let slots = slots_with(0, frag(3, 0x0a, 0x40));
    let mut paras = [Para::default(); PARA_SLOTS];
    paras[0] = para(1, 0x0a, 0x40);
    let fliers = [Flier::default(); FLIER_SLOTS];
    seed(&mut m, &slots, &paras, &fliers, 0, 0);
    let bases = row_bases(&m);
    m.poke(bases[0x41] + 0x0a, 0x7f);
    let before = page_bytes(&m);

    // The session's side first: same inputs, write axis armed before the frame.
    let (out, arrivals, stream, stores) =
        armed_domain_frame(&before, &slots, &paras, &fliers, 0, 0, 0);
    assert_eq!(
        out.paras[0].status, 0xff,
        "chute arm: `$550C` writes $FF — free fall, the record survives"
    );
    assert_eq!(
        out.paras[0].old_status, 1,
        "the strip never touches the mirror"
    );
    assert_eq!(
        out.score,
        Bcd16::ZERO,
        "$5511 jumps over $5BB8: a strip pays no score"
    );
    assert_eq!(out.report.hit_tails, 1, "exactly one tail ran");
    assert!(
        out.report.frags > 0,
        "the burst placed fragments: {:?}",
        out.report
    );

    // The machine's side: the same fixture under the census, one routine.
    let mut r = Ridden::attach(m);
    let steps = r.census_routine(FRAME_ENTRY, RETURN_STUB, RETURN_STUB - 1, 400_000);
    assert!(
        steps > 1_000,
        "the routine came back in {steps} steps - too few to have gated, clashed and burst"
    );
    assert_eq!(
        r.peek_ram(0x436d),
        0xff,
        "the machine wrote $FF to para_status"
    );
    assert_eq!(r.peek_ram(0x436e), 1, "and left para_old_status alone");
    assert_eq!(
        r.peek_ram(SCORE_LO),
        0,
        "the strip paid no score in RAM either"
    );
    assert_eq!(
        r.page(),
        out.page.page(),
        "whole page, census machine against session"
    );
    assert_eq!(r.rng_word(), out.rng, "the RNG word left in the board");

    // Claim 1 — the window's four stations, and no fifth.
    let draws = r.logical_draws();
    for draw in &draws {
        assert!(
            matches!(
                draw.pc,
                SLOT_STEP_LO_SITE
                    | SLOT_STEP_HI_SITE
                    | BURST_RNG_LO_SITE
                    | BURST_RNG_HI_SITE
            ),
            "the frame spent the word at {:#06X}: this frame's stations are the fourteen              slot steps and the strip's burst, nothing else",
            draw.pc
        );
    }
    assert_eq!(
        draws.iter().filter(|d| d.pc == SCORE_XOR_SITE).count(),
        0,
        "the strip's burst ran without one IncreaseScore XOR"
    );
    let burst: Vec<_> = draws
        .iter()
        .filter(|d| d.pc == BURST_RNG_LO_SITE || d.pc == BURST_RNG_HI_SITE)
        .cloned()
        .collect();
    assert!(
        burst.len() >= 2 && burst.len() % 2 == 0,
        "a burst is one pair per fragment"
    );
    assert_eq!(
        burst.len() as u16,
        2 * out.report.frags,
        "the machine stored the burst {} times while the session placed {} fragments",
        burst.len(),
        out.report.frags
    );

    // Claims 2 and 3 — the zip. One session arrival per burst store, one per **pair**
    // of step stores (the machine's two `sta` are one stepped word).
    assert_eq!(
        arrivals.overflow(),
        0,
        "the frame outgrew the arrival window"
    );
    let stamps: Vec<_> = arrivals.arrivals().iter().collect();
    assert_eq!(
        stamps.len(),
        14 + burst.len(),
        "fourteen slot steps plus {} burst stores is the whole window",
        burst.len()
    );
    let mut mi = 0usize;
    let mut slot_seen = 0u8;
    let mut burst_run = 0usize;
    for (index, arrival) in stamps.iter().enumerate() {
        match arrival.writer {
            RngWriter::ShrapnelSlot => {
                assert_eq!(
                    arrival.detail, slot_seen,
                    "step {}: the session named slot {} where the loop was at {}",
                    index, arrival.detail, slot_seen
                );
                slot_seen += 1;
                burst_run = 0;
                let (lo, hi) = (&draws[mi], &draws[mi + 1]);
                mi += 2;
                assert_eq!(lo.pc, SLOT_STEP_LO_SITE, "step {index}: lo store");
                assert_eq!(hi.pc, SLOT_STEP_HI_SITE, "step {index}: hi store");
                assert_eq!(lo.val, arrival.rng_after as u8, "step {index}: low byte");
                assert_eq!(hi.val, (arrival.rng_after >> 8) as u8, "step {index}: high byte");
                assert_eq!(lo.page_before, hi.page_before, "step {index}: the pair split");
                assert_eq!(
                    lo.page_before, arrival.stores_before,
                    "step {index}: the session dated it after {} page stores where the                      machine had taken {}",
                    arrival.stores_before, lo.page_before
                );
            }
            RngWriter::ShrapnelBurst => {
                let low = arrival.detail as usize % 2 == 0;
                assert_eq!(
                    arrival.detail as usize, burst_run,
                    "burst store {index}: the chain ordinal reset inside one call"
                );
                burst_run += 1;
                let draw = &draws[mi];
                mi += 1;
                assert_eq!(
                    draw.pc,
                    if low { BURST_RNG_LO_SITE } else { BURST_RNG_HI_SITE },
                    "burst store {index}: the machine wrote {:#06X} where the session                      placed a {} byte",
                    draw.pc,
                    if low { "low" } else { "high" }
                );
                assert_eq!(
                    draw.val,
                    if low { arrival.rng_after as u8 } else { (arrival.rng_after >> 8) as u8 },
                    "burst store {index}: byte"
                );
                assert_eq!(
                    draw.page_before, arrival.stores_before,
                    "burst store {index}: the session dated it after {} page stores where                      the machine had taken {}",
                    arrival.stores_before, draw.page_before
                );
            }
            other => panic!(
                "burst store {index}: writer {other:?} has no business inside a chute strip                  — the arm jumps over $5BB8"
            ),
        }
    }
    assert_eq!(mi, draws.len(), "the zip left machine stores unread");

    // Claim 2, stated as shape: one step, the whole burst block, thirteen steps — and
    // the block sharing slot 0's page position, because the strip's pass has merged
    // nothing onto the page between its step and its word stores.
    assert_eq!(stamps[0].writer, RngWriter::ShrapnelSlot);
    for arrival in &stamps[1..1 + burst.len()] {
        assert_eq!(
            arrival.writer,
            RngWriter::ShrapnelBurst,
            "the burst block split"
        );
        assert_eq!(
            arrival.stores_before, stamps[0].stores_before,
            "a burst store moved behind page work the strip's own pass never did"
        );
    }
    for arrival in &stamps[1 + burst.len()..] {
        assert_eq!(
            arrival.writer,
            RngWriter::ShrapnelSlot,
            "the frame ran a second tail"
        );
    }
    assert!(
        stamps[1 + burst.len()].stores_before > stamps[0].stores_before,
        "slot 1 stepped on a page the strip's own draw leg never merged onto"
    );
    assert_eq!(
        burst[0].page_before, draws[0].page_before,
        "machine side: the burst block          did not share the hitting slot's step position"
    );
    assert_eq!(
        draws[2 + burst.len()].page_before,
        stamps[1 + burst.len()].stores_before,
        "machine and session disagree on where slot 1 landed"
    );

    // The gross page stream end to end — the erasures, every slot's draw leg, the
    // score-free strip, and the later slots merging the allocated fragments.
    assert_eq!(
        r.page_stream(),
        stream.as_slice(),
        "the frame's gross page store stream no longer matches store for store"
    );
    assert_eq!(
        r.page_stores(),
        stores,
        "and not on the far side of the chain either"
    );
}
