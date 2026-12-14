//! P81a: the text page (`$0400-$07FF`) enters the domain, swept against the machine.
//!
//! Every page the domain owned until now was the 8 KiB HIRES [`Screen`]. The game
//! also draws on the Apple II's **text** page — the title screen, the attract
//! screen, every printed label — and the domain had no object for it, so those
//! bytes had no author. This module opens that axis the way the HIRES axis was
//! built (P74e's score sweep is the template): call the machine's own routine over
//! its input space and compare the **whole 1 KiB** plus the zero-page bytes it
//! keeps, case after case, with no page seeded from the other side.
//!
//! Five witnesses:
//!
//! 1. [`the_row_table_the_domain_computes_is_the_table_the_machine_reads`] — the
//!    formula for `text_line_addr` against the ROM's row table at `$71A3/$71A4`.
//! 2. [`set_text_ptr_latches_the_same_pointer_and_column`] — all 24 rows × four
//!    columns; `$76/$77/$78` land identically and **no byte of the page moves**.
//! 3. [`output_char_prints_the_same_byte_where_the_same_cursor_points`] — characters
//!    × rows × columns, including the two columns that walk past the 40 the game
//!    draws: the machine stores wherever `$76`+`$78` points, and row 0 column 40 is
//!    row 8's first byte, so the sweep pins the gap geometry too.
//! 4. [`print_dec16_prints_the_same_digits_for_the_same_value`] — 100 BCD pairs,
//!    decimal and not, so the leading-zero rule and the unconditional last digit are
//!    pinned over the pair space rather than inferred from one kill frame.
//! 5. [`print_string_prints_the_bytes_the_caller_inlined`] — including an empty
//!    string, a byte that already carries bit 7, and a run long enough to spill into
//!    the next band.
//!
//! What this module does **not** prove: nothing here puts a text write inside
//! `Game::tick`, so no frame of gameplay draws text; `$7A/$7B`, the string cursor
//! the machine keeps in the **caller's instruction stream**, is deliberately not
//! modelled (the domain is handed bytes instead), so those two zero-page bytes are
//! excluded from the comparisons below; and the page's **author census** is still
//! open — the four routines above are proved equal to the machine, and P82a proved
//! one caller of them, not that nothing else writes `$0400-$07FF`.
//!
//! 【P82a】this list used to lead with "`$6D8C print_title` is still unmodelled". It
//! is now: `sabotage-domain`'s `title.rs` carries the routine's script, its 24
//! inline strings having entered the domain as data, and
//! `domain_title_screen_tests` checks the whole screen the machine prints with the
//! fused layer on and off. The reason it needed its own witness is the one named
//! here — `print_title` calls these routines *internally* (Rust calls inside one
//! dispatch arm), so a dispatch-level witness never sees those visits.
//!
//! 【P83a】the **author census is closed**: `domain_text_author_tests` wraps the
//! machine's own bus and records every store. Boot has exactly two authors —
//! the title script's fill pass at `$6D9C` and `output_char` at `$719E` — and
//! play has none: no store lands in `$0400-$07FF` while a game is running. The
//! writer a *net* witness could not see turned out to be real: the game-over
//! frame warm-reboots through `$400E` and reprints the same page byte for byte
//! (1650 stores, 1096 of them moving a byte mid-frame, net zero at the
//! boundary).

use crate::SemanticMachine;
use sabotage_domain::{text_line_addr, TextPage, TEXT_PAGE_BASE, TEXT_PAGE_SIZE, TEXT_ROWS};

/// `$718A`: latch row/column.
const SET_TEXT_PTR: u16 = 0x718a;
/// `$719A`: write one character at the cursor.
const OUTPUT_CHAR: u16 = 0x719a;
/// `$7131`: print `$7C`/`$7D` as four BCD digits.
const PRINT_DEC16: u16 = 0x7131;
/// `$7166`: print the string inlined after the `JSR`.
const PRINT_STRING: u16 = 0x7166;
/// The row-address table `set_text_ptr` indexes.
const ROW_TABLE: u16 = 0x71a3;
/// Where a hand-built return frame sends the routine's `RTS`.
const STUB: u16 = 0x0300;
/// The value the routine's `RTS` pulls; it returns to `PULLED_RETURN + 1 == STUB`.
const PULLED_RETURN: u16 = STUB - 1;

/// `$76/$77`, `$78`, `$7E` — the cursor bytes the text routines *write*. `$7C/$7D`
/// (the value being printed) and `$7A/$7B` (a cursor into the caller's instruction
/// stream) are deliberately absent: the domain holds neither, so watching them would
/// compare the machine with itself and still look like a witness.
const ZP_WATCH: [u16; 4] = [0x76, 0x77, 0x78, 0x7e];

/// A deterministic, deliberately uneven page: a witness that compares two empty
/// pages proves nothing.
fn pattern_page() -> Vec<u8> {
    let mut page = vec![0u8; TEXT_PAGE_SIZE];
    let mut acc = 0xA5u8;
    for (index, byte) in page.iter_mut().enumerate() {
        acc ^= acc.rotate_left(3);
        acc = acc.wrapping_add(index as u8).wrapping_mul(31);
        // Every 17th byte stays dark so an off-by-one write is visible.
        *byte = if index % 17 == 0 { 0 } else { acc };
    }
    page
}

/// Build a caller's return frame, park `pc` on the routine's entry, and hand it the
/// registers that routine reads.
fn enter(m: &mut SemanticMachine, entry: u16, x: u8, y: u8, a: u8) {
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    m.cpu.sp = 0xfd;
    m.poke(0x01fe, PULLED_RETURN as u8);
    m.poke(0x01ff, (PULLED_RETURN >> 8) as u8);
    m.cpu.x = x;
    m.cpu.y = y;
    m.cpu.a = a;
    m.cpu.pc = entry;
}

/// Step until the routine returns, then insist it is back at the caller.
fn run_until(m: &mut SemanticMachine, target: u16, what: &str) {
    for _ in 0..8000 {
        if m.cpu.pc == target {
            return;
        }
        m.step();
    }
    panic!(
        "{what} never returned: pc is ${:04X} after 8,000 steps",
        m.cpu.pc
    );
}

/// The machine's text page, `$0400-$07FF`.
fn machine_page(m: &SemanticMachine) -> Vec<u8> {
    (TEXT_PAGE_BASE..TEXT_PAGE_BASE + TEXT_PAGE_SIZE as u16)
        .map(|addr| m.peek(addr))
        .collect()
}

/// The watched zero-page bytes, as the machine holds them.
fn machine_zp(m: &SemanticMachine) -> Vec<u8> {
    ZP_WATCH.iter().map(|addr| m.peek(*addr)).collect()
}

/// The cursor the domain holds, in the same order as [`machine_zp`].
fn domain_zp(page: &TextPage) -> Vec<u8> {
    vec![
        (page.line_ptr() & 0xFF) as u8,
        (page.line_ptr() >> 8) as u8,
        page.column(),
        page.suppress(),
    ]
}

/// Whole page, then the cursor. Nothing excused, and the message carries the first
/// few differences instead of only the count.
fn assert_page_matches(m: &SemanticMachine, domain: &TextPage, context: &str) {
    let machine = machine_page(m);
    let mismatched: Vec<String> = machine
        .iter()
        .zip(domain.page().iter())
        .enumerate()
        .filter(|(_, (was, now))| was != now)
        .take(6)
        .map(|(index, (was, now))| {
            format!(
                "${:04X}: machine ${:02X}, domain ${:02X}",
                TEXT_PAGE_BASE + index as u16,
                was,
                now
            )
        })
        .collect();
    assert!(
        mismatched.is_empty(),
        "{context}: text page mismatch — {}",
        mismatched.join("; ")
    );
    assert_eq!(
        machine_zp(m),
        domain_zp(domain),
        "{context}: the text cursor left the machine's ($76/$77/$78/$7E)"
    );
}

/// A fresh machine plus a page both sides hold, so every case starts from the same
/// bytes and neither side is seeded from the other.
fn armed() -> (SemanticMachine, TextPage) {
    let mut m = SemanticMachine::new();
    let page = pattern_page();
    for (offset, byte) in page.iter().enumerate() {
        m.poke(TEXT_PAGE_BASE + offset as u16, *byte);
    }
    let domain = TextPage::from_page(&page).expect("a page-sized buffer");
    (m, domain)
}

/// Point both sides at `row`/`column` by **calling the machine's** `$718A`, so the
/// cursor comes from the ROM's own table rather than from a hand-poked address.
fn aim(m: &mut SemanticMachine, domain: &mut TextPage, row: u8, column: u8, context: &str) {
    enter(m, SET_TEXT_PTR, column, row, 0);
    run_until(m, STUB, "set_text_ptr");
    assert!(
        domain.set_text_ptr(row, column),
        "{context}: the domain refused a row the machine just latched"
    );
    assert_page_matches(m, domain, &format!("{context} after aiming"));
}

#[test]
fn the_row_table_the_domain_computes_is_the_table_the_machine_reads() {
    let m = SemanticMachine::new();
    let mut checked = 0;
    for row in 0..TEXT_ROWS {
        let lo = u16::from(m.peek(ROW_TABLE + u16::from(row) * 2));
        let hi = u16::from(m.peek(ROW_TABLE + u16::from(row) * 2 + 1));
        assert_eq!(
            text_line_addr(row),
            lo | (hi << 8),
            "row {row}: the domain's formula left the ROM's table"
        );
        checked += 1;
    }
    assert_eq!(checked, 24, "the sweep is the table's full width");
    // The stride inside a band is $80 while a row is $28 long: pin the geometry the
    // sweep below leans on, straight off the ROM's bytes.
    assert_eq!(text_line_addr(0) + 0x28, text_line_addr(8));
    assert_eq!(text_line_addr(1) + 0x28, text_line_addr(9));
}

#[test]
fn set_text_ptr_latches_the_same_pointer_and_column() {
    let (mut m, mut domain) = armed();
    let before = machine_page(&m);
    let mut cases = 0;
    for row in 0..TEXT_ROWS {
        for &column in &[0u8, 1, 39, 40] {
            aim(
                &mut m,
                &mut domain,
                row,
                column,
                &format!("row {row} column {column}"),
            );
            assert_eq!(
                domain.line_ptr(),
                text_line_addr(row),
                "row {row}: the latched pointer is the table's own entry"
            );
            cases += 1;
        }
    }
    assert_eq!(cases, 96, "24 rows x 4 columns, not a sampled handful");
    assert_eq!(
        machine_page(&m),
        before,
        "$718A latches a pointer; it must not draw anything"
    );
}

#[test]
fn output_char_prints_the_same_byte_where_the_same_cursor_points() {
    const ROWS: [u8; 4] = [0, 1, 8, 23];
    // 39 is the last column inside a row, 40 is the first one outside it, 0x30 is
    // past the row's own 40 bytes plus the gap — on row 23 that is off the page.
    const COLUMNS: [u8; 5] = [0, 1, 39, 40, 0x30];
    const CHARS: [u8; 6] = [0x00, b'0', b'A', 0x7F, 0x80, 0xFF];
    let mut cases = 0;
    let mut off_page = 0;
    for &row in &ROWS {
        for &column in &COLUMNS {
            for &ch in &CHARS {
                let (mut m, mut domain) = armed();
                aim(
                    &mut m,
                    &mut domain,
                    row,
                    column,
                    &format!("row {row} column {column} char {ch:02X}"),
                );
                enter(&mut m, OUTPUT_CHAR, 0, 0, ch);
                run_until(&mut m, STUB, "output_char");
                let landed_off_page = domain.output_char(ch).is_some();
                assert_page_matches(
                    &m,
                    &domain,
                    &format!("row {row} column {column} char {ch:02X}"),
                );
                off_page += usize::from(landed_off_page);
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 120, "4 rows x 5 columns x 6 characters");
    assert!(
        off_page > 0,
        "no case reached row 23 past its own bytes, so the off-page report was never \\
         exercised"
    );
}

#[test]
fn print_dec16_prints_the_same_digits_for_the_same_value() {
    // The suppression boundary ($00, a lone low nibble, a lone high nibble), the
    // digits a kill can produce, and non-decimal nibbles: the routine adds $30 to
    // whatever a nibble holds, so $F becomes '?' and that behaviour is pinned, not
    // dodged.
    const VALUES: [u8; 10] = [0x00, 0x01, 0x09, 0x10, 0x19, 0x42, 0x99, 0x0F, 0xA5, 0xFF];
    let mut cases = 0;
    let mut digit_counts = std::collections::BTreeSet::new();
    for &lo in &VALUES {
        for &hi in &VALUES {
            let (mut m, mut domain) = armed();
            m.poke(0x7c, lo);
            m.poke(0x7d, hi);
            aim(&mut m, &mut domain, 0, 0, &format!("${hi:02X}${lo:02X}"));
            enter(&mut m, PRINT_DEC16, 0, 0, 0);
            run_until(&mut m, STUB, "print_dec16");
            let spilled = domain.print_dec16(lo, hi);
            assert!(spilled.is_empty(), "${hi:02X}${lo:02X} left row 0");
            assert_page_matches(&m, &domain, &format!("value ${hi:02X}${lo:02X}"));
            // How many digits it drew, counted on the machine's page: row 0's own
            // 40 bytes, dark in the pattern wherever `index % 17 == 0`.
            digit_counts.insert(glyphs_on_row0(&machine_page(&m)));
            cases += 1;
        }
    }
    assert_eq!(cases, 100, "the sweep is a product, not a fixed list");
    assert!(
        digit_counts.len() > 1,
        "every value drew the same number of digits, so suppression was never exercised: {digit_counts:?}"
    );
}

#[test]
fn print_string_prints_the_bytes_the_caller_inlined() {
    // (row, column, bytes) — an empty string, a byte that already carries bit 7, a
    // string that fills the row, and one long enough to reach the next band.
    const CASES: [(&str, u8, u8, &[u8]); 5] = [
        ("empty", 2, 5, b"\0"),
        ("title", 3, 6, b"SABOTAGE\0"),
        ("already inverse", 4, 0, b"\xD1\xC2\x00"),
        (
            "full row",
            6,
            0,
            b"0123456789012345678901234567890123456789\0",
        ),
        ("spill into the next band", 0, 36, b"TAIL-\0"),
    ];
    for (name, row, column, bytes) in CASES {
        let (mut m, mut domain) = armed();
        // The machine reads its string out of the caller's own instruction stream.
        // Its `PLA` pair parks the JSR's return address in `$7A/$7B`, one byte
        // **before** the first character (in real code the `JSR`'s last operand byte;
        // here one byte before STUB), and `INC $7A` precedes every read — so the walk
        // starts exactly at STUB. A tail byte just past the terminator proves the walk
        // stopped where the domain's did.
        m.poke(STUB + bytes.len() as u16, b'Z');
        for (offset, byte) in bytes.iter().enumerate() {
            m.poke(STUB + offset as u16, *byte);
        }
        enter(&mut m, PRINT_STRING, column, row, 0);
        // The cursor ends **on** the terminator, and the routine's own `RTS` returns
        // to the byte after it.
        let resume = STUB + bytes.len() as u16;
        run_until(&mut m, resume, "print_string");
        let (drawn, spilled) = domain.print_string(row, column, bytes);
        assert!(
            drawn,
            "{name}: the domain refused a row the machine drew on"
        );
        assert!(
            spilled.is_empty(),
            "{name}: the domain reported an off-page store the machine made in the page"
        );
        assert_page_matches(&m, &domain, &format!("print_string {name}"));
    }
}

/// How many glyphs a value drew on row 0: bytes inside the row's own 40 that differ
/// from the pattern page and carry a digit's low half (`$30-$3F` under the inverse
/// flag). Only used to prove the sweep varied the digit count.
fn glyphs_on_row0(page: &[u8]) -> usize {
    let pattern = pattern_page();
    (0..40)
        .filter(|index| {
            let byte = page[*index];
            byte != pattern[*index] && (0x30..=0x3F).contains(&(byte & 0x7F))
        })
        .count()
}
