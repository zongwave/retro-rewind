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

use crate::screen::{PageWriter, Screen, HIRES_PAGE_BASE};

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
