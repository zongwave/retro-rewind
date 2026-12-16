//! 【P167a】the page-change recorder's own unit witnesses.
//!
//! The claim this recorder exists to make is not "the page ended up right" — the rides have
//! asserted byte equality with the board at every boundary since 【P147a】 — it is "**in what
//! order** did the page get painted". A recorder for a sequence is only worth anything if the
//! sequence it hands out really is the sequence the drawers issued, so the properties that make it
//! usable for that question are pinned here, cheaply, without a board:
//!
//! * order is the drawers' order, across both store primitives;
//! * a byte painted and then painted back is **two** entries, not zero (coalescing would hide the
//!   erase/draw pairs this whole line is about);
//! * a merge that lands on the value already there records nothing;
//! * the window is one frame ([`Screen::begin_frame`] closes it) while the recorder stays armed;
//! * and none of it happens at all until [`Screen::arm_page_change_log`] is called.
//!
//! What is **not** checked here: that this order matches the machine's. That is the cross-check in
//! `sabotage-semantic`'s `domain_page_inframe_stream_tests`, which needs the board to answer.

use crate::game::Game;
use crate::screen::{PageWriter, Screen, HIRES_PAGE_BASE};
use crate::state::DomainSnapshot;

/// A byte offset inside the page, spelled once so the tests below read as positions.
const fn page_addr(column: u16) -> u16 {
    HIRES_PAGE_BASE + column
}

#[test]
fn the_stream_records_changes_in_the_order_the_drawers_asked() {
    let mut page = Screen::new();
    page.arm_page_change_log();

    page.set_writer(PageWriter::BombErase);
    page.store_byte(page_addr(4), 0x81);
    page.set_writer(PageWriter::BombDraw);
    page.xor_draw(page_addr(8), &[0x10, 0x20]);

    let seen = page.page_changes();
    assert_eq!(
        seen.len(),
        3,
        "one store plus a two-byte merge, oldest first"
    );
    assert_eq!(
        seen[0],
        crate::PageChange {
            addr: page_addr(4),
            before: 0x00,
            after: 0x81,
            writer: PageWriter::BombErase,
        }
    );
    assert_eq!(
        (seen[1].addr, seen[1].after, seen[1].writer),
        (page_addr(8), 0x10, PageWriter::BombDraw),
        "the merge's first byte should come next, under the drawer that asked for the merge"
    );
    assert_eq!(
        (seen[2].addr, seen[2].after, seen[2].writer),
        (page_addr(9), 0x20, PageWriter::BombDraw)
    );
}

#[test]
fn a_painted_byte_and_its_erase_are_two_entries_not_zero() {
    // The whole point of keeping `before`: the bomb's erase pass and draw pass are the *same* xor,
    // so a stream that only carried final values would say "nothing happened" on every frame where
    // a sprite went out and came back.
    let mut page = Screen::new();
    page.arm_page_change_log();
    page.set_writer(PageWriter::BombErase);
    page.xor_draw(page_addr(2), &[0x80]);
    page.set_writer(PageWriter::BombDraw);
    page.xor_draw(page_addr(2), &[0x80]);

    let seen = page.page_changes();
    assert_eq!(seen.len(), 2, "erase then draw is two changes, not a no-op");
    assert_eq!(
        (seen[0].before, seen[0].after),
        (0x00, 0x80),
        "the erase pass should be first"
    );
    assert_eq!(
        (seen[1].before, seen[1].after),
        (0x80, 0x00),
        "and the draw pass should show the byte going back"
    );
    assert_eq!(page.page_changes()[0].writer, PageWriter::BombErase);
    assert_eq!(page.page_changes()[1].writer, PageWriter::BombDraw);
}

#[test]
fn a_merge_that_lands_on_the_value_already_there_records_nothing() {
    // `before == after` is not a change; recording it would make "how many bytes really moved this
    // frame" unreadable, which is the residual the in-frame comparison counts.
    let mut page = Screen::new();
    page.arm_page_change_log();
    page.store_byte(page_addr(6), 0x55);
    let before = page.page_changes().len();
    page.store_byte(page_addr(6), 0x55);
    page.xor_draw(page_addr(6), &[0x00]);
    assert_eq!(
        page.page_changes().len(),
        before,
        "a plain store of the same byte and an xor of zero must not enter the stream"
    );
}

#[test]
fn the_window_is_one_frame_and_the_recorder_stays_armed() {
    let mut page = Screen::new();
    page.arm_page_change_log();
    page.store_byte(page_addr(1), 0x01);
    assert_eq!(page.page_changes().len(), 1);
    page.begin_frame();
    assert!(
        page.page_changes().is_empty(),
        "begin_frame should close the window, so a stream is a statement about one frame"
    );
    page.store_byte(page_addr(1), 0x02);
    assert_eq!(
        page.page_changes().len(),
        1,
        "arming should survive the frame boundary — only the window resets"
    );
    assert_eq!(
        page.take_page_changes().len(),
        1,
        "taking drains the window"
    );
    assert!(page.page_changes().is_empty());
}

#[test]
fn the_recorder_is_inert_until_armed() {
    let mut page = Screen::new();
    page.store_byte(page_addr(3), 0x40);
    page.xor_draw(page_addr(16), &[0x08, 0x04]);
    assert!(
        page.page_changes().is_empty(),
        "an unarmed Screen must allocate nothing and record nothing"
    );
    assert_eq!(page.page_changes().len(), 0);
}

// 【P193a】the frame-**net** counter: the byte-count counterpart of the stream
// above, and the one page-side quantity the board can answer on its own (two page
// images, no write stream). These witnesses pin the recorder's own laws; the
// cross-check against a board's difference count lives in `sabotage-semantic`'s
// `domain_survival_bot_tests`.

/// The door a real frame runs at its top. 【P193a】[`crate::game::Game::tick_on`] and
/// both restart doors close the previous frame's window and lay a fresh anchor *before*
/// the body calls [`Screen::begin_frame`] — `begin_frame` deliberately does not re-anchor,
/// because the restart frame's window has to cover the opening picture **and** the body.
/// So the net counter's claims belong to this pair, and these witnesses run it.
fn run_frame_door(page: &mut Screen) {
    page.close_net_window();
    page.anchor_net();
    page.begin_frame();
}

#[test]
fn the_net_counter_ignores_bytes_a_frame_never_stored() {
    let mut page = Screen::new();
    run_frame_door(&mut page);
    assert_eq!(page.net_page_changed(), 0, "a clean frame's honest zero");
    page.store_byte(page_addr(3), 0x11);
    assert_eq!(page.net_page_changed(), 1);
    run_frame_door(&mut page);
    assert_eq!(
        page.net_page_changed(),
        0,
        "the byte the last frame lit is not this frame's change"
    );
    run_frame_door(&mut page);
    assert_eq!(page.net_page_changed(), 0, "an empty window stays empty");
}

#[test]
fn a_byte_flipped_back_inside_one_frame_is_not_a_net_change() {
    // The stream counts the pair (erase, redraw) as two entries — this counter has to
    // be the one that calls the byte *unchanged*, or it is not the quantity a board's
    // two page images measure.
    let mut page = Screen::new();
    run_frame_door(&mut page);
    page.xor_draw(page_addr(7), &[0x80]);
    page.xor_draw(page_addr(7), &[0x80]);
    assert_eq!(page.net_page_changed(), 0);
    page.xor_draw(page_addr(7), &[0x81]);
    assert_eq!(page.net_page_changed(), 1);
}

#[test]
fn a_store_that_lands_on_the_frame_start_value_is_not_a_net_change() {
    let mut page = Screen::new();
    page.store_byte(page_addr(5), 0x22);
    run_frame_door(&mut page);
    page.store_byte(page_addr(5), 0x33);
    assert_eq!(page.net_page_changed(), 1);
    page.store_byte(page_addr(5), 0x22);
    assert_eq!(
        page.net_page_changed(),
        0,
        "stored this frame, back where the frame started: the board would not see it"
    );
}

#[test]
fn a_wipe_to_black_inside_a_frame_is_a_net_change() {
    // The wipe is a **store pass**: `init_game`'s tail (`$5D8B`) writes `$00` through all
    // 8 KiB, so it marks every byte it zeroes while the frame-start snapshot stays where
    // the door put it. A byte the death picture lit and nothing repainted therefore ends
    // the restart frame dark and counted. Drop this mark and the session reports "bytes
    // the opening picture lit" where the board's two images measure "bytes that differ"
    // — the 66-against-89 gap this batch closed on.
    let mut page = Screen::new();
    page.store_byte(page_addr(9), 0x55);
    run_frame_door(&mut page);
    page.clear(); // the whole-page store pass
    assert_eq!(
        page.net_page_changed(),
        1,
        "the erase is a write: a lit byte that ends dark changed this frame"
    );
    page.store_byte(page_addr(9), 0x55);
    assert_eq!(
        page.net_page_changed(),
        0,
        "repainted to the value the frame started with: the board's two images match again"
    );
}

#[test]
fn the_effects_view_carries_the_net_count_for_a_ticked_frame() {
    let mut game = Game::new(DomainSnapshot::default(), Screen::default());
    game.tick_positions([0.0, 0.0], false);
    let effects = game.frame_effects();
    assert_eq!(
        effects.page_changed_net,
        game.page().net_page_changed(),
        "the unified view reads the session's own net counter"
    );
    assert!(
        effects.page_changed_net <= effects.page_writes,
        "two writes can net one changed byte, never the other way around: {effects:?}"
    );
}
