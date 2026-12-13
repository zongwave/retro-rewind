//! P72a: the domain HIRES page (`sabotage_domain::screen`) is pinned to the
//! machine's tables and to the machine's own probe and merge instructions.
//!
//! P72a put a page inside the domain — geometry, the XOR merge, the two contact
//! tests — and deliberately left the wiring out. A surface only *shaped* like
//! the machine's screen is worth nothing, so this module answers one question
//! with the machine: **is the page the domain addresses the page the machine
//! addresses?**
//!
//! Four witnesses, cheapest first:
//!
//! 1. **the tables are RAM** — all 384 bytes of the row pair `$4D5E`/`$4E1E`,
//!    and both x tables (`$4EDE` column, `$4FF6` mask) across the full 280-entry
//!    range, which is wider than the record's own byte range;
//! 2. **the machine's probe reads these tables and nothing else** — each of its
//!    five inputs (`$4D5E,X`, `$4E1E,X`, `$4EDE,X`, `$4FF6,X`, `$7D`) is
//!    rewritten and the machine is shown to follow the rewrite. The semantic
//!    backend erases the code ranges (`data::CODE_RANGES` is filled with `$FF`),
//!    so operand bytes are unreadable here; the rewrite witness is the same fact
//!    with fewer assumptions than reading an opcode out of a ROM the crate
//!    refuses to load.
//! 3. **the probe answers what the page holds** — the test lights a pixel
//!    through the domain's own `xor_draw` at the domain's own address, hands the
//!    machine that single byte, and runs the real `tax / lda $4D5E,X / sta $77 /
//!    lda $4E1E,X / sta $76 / ldx $7D / ldy $4EDE,X / lda $4FF6,X / and ($76),Y`
//!    and compares `$77:$76`, `Y`, `A` and the branch it takes.
//! 4. **the merge is the XOR and its contact question is the drawer's** — one
//!    byte through `$6AA0-$6AAA`, over every combination of a colour-bit-only
//!    page and a colour-bit-only sprite, because that is the pair that tells the
//!    drawer's `cmp` apart from a `$7F`-masked gate.
//!
//! The negative controls are what make the pins mean something: the row table is
//! **not** the standard Apple // hi-res generator — the machine's table carries
//! the generator's two upper fields with their weights permuted (`$80` on
//! `(row >> 3) & 7`, `$28` on `row >> 6`), so rows 0..63 agree and every row from
//! 64 on lands in that layout's padding gaps — and the x law is **not** 8 pixels
//! to the byte. Both naive formulas are asserted wrong against machine bytes, so
//! a future "simplification" back to either one cannot pass.
//!
//! P73a correction: P72a wrote "160 rows"/"all 320 bytes" and "rows 64..160".
//! Both tables run to `$4EDE`, so they are 192 entries and 384 bytes, and the
//! disagreement span is rows 64..192 (128 rows). The 160 was wrong, not stale.
//!
//! What stays out, unchanged from P72a: nothing is wired. The tick still runs
//! motion-only shells; the drawers and the `$7F` latch stay outside the domain.
//! So this pins the geometry, the mask law, the merge and the two contact
//! questions — not who draws what.

use crate::SemanticMachine;
use sabotage_domain::{
    hires_line, rules, Screen, HIRES_PAGE_BASE, HIRES_PAGE_SIZE, HIRES_ROWS, HIRES_ROW_HI,
    HIRES_ROW_LO, SCORE_GLYPHS, SCORE_GLYPH_ROWS, SCORE_ROW_BASES,
};

const ROW_HI: u16 = 0x4d5e;
const ROW_LO: u16 = 0x4e1e;
const XC_TO_BYTE: u16 = 0x4ede;
const XC_TO_PIXEL: u16 = 0x4ff6;
/// The bomb drawer's sprite bytes, read by `$6AA0 lda $6BCE,X` (init-written
/// RAM, so the sprite byte is a parameter here).
const SPRITE_BYTES: u16 = 0x6bce;

/// The standard Apple // hi-res line address for `row` — the formula a reader
/// would reach for. Negative control only.
fn naive_line(row: u8) -> u16 {
    HIRES_PAGE_BASE + u16::from(row % 8) * 0x400 + u16::from(row / 8) * 0x80
}

#[test]
fn the_row_tables_are_machine_ram_byte_for_byte() {
    let m = SemanticMachine::new();
    for row in 0..HIRES_ROWS {
        let r = u16::try_from(row).expect("a row index fits a u16");
        assert_eq!(
            HIRES_ROW_HI[row],
            m.peek(ROW_HI + r),
            "hires_addr_hi[{row}] at ${:04X}",
            ROW_HI + r
        );
        assert_eq!(
            HIRES_ROW_LO[row],
            m.peek(ROW_LO + r),
            "hires_addr_lo[{row}] at ${:04X}",
            ROW_LO + r
        );
        let machine = u16::from(m.peek(ROW_HI + r)) << 8 | u16::from(m.peek(ROW_LO + r));
        assert_eq!(hires_line(row as u8), machine, "line address for row {row}");
    }
}

#[test]
fn the_x_laws_are_machine_ram_over_the_whole_pixel_range() {
    let m = SemanticMachine::new();
    // 280 entries: `$4EDE..=$4FF5` and `$4FF6..=$500D`. The rules tests sweep the
    // record's byte range (0..256), which would miss the last 24 pixels.
    for x in 0..280u16 {
        assert_eq!(
            rules::x_pixel_to_column(x),
            m.peek(XC_TO_BYTE + x),
            "xc_to_byte[{x}]"
        );
        assert_eq!(
            rules::x_pixel_mask(x),
            m.peek(XC_TO_PIXEL + x),
            "xc_to_pixel[{x}]"
        );
    }
}

#[test]
fn the_row_table_is_not_the_naive_hires_generator() {
    // The naive generator here is the *unweighted* one: `$2000 + (row % 8) * $400
    // + (row / 8) * $80`, i.e. the famous law with the third field's $1000 weight
    // dropped, so it walks off into the next bank from row 64 on. Rows 0..64 are
    // the generator's; the rest are not — the game packs its extra rows into the
    // 40-byte padding of that layout (line[64] = $2028 = line[0] + 40). A domain
    // that *derived* the table instead of copying it would address the right page
    // and the wrong rows.
    for row in 0..64u8 {
        assert_eq!(hires_line(row), naive_line(row), "row {row} agrees");
    }
    let disagreements = (64..HIRES_ROWS)
        .filter(|&row| hires_line(row as u8) != naive_line(row as u8))
        .count();
    assert_eq!(
        disagreements, 128,
        "rows 64..192 all disagree with the generator"
    );
    assert_eq!(
        hires_line(64),
        hires_line(0) + 40,
        "row 64 is row 0's padding gap"
    );
    assert_eq!(
        hires_line(128),
        hires_line(0) + 80,
        "row 128 is the next gap"
    );
    for row in 0..64u16 {
        assert_eq!(
            hires_line((row + 64) as u8) - hires_line(row as u8),
            40,
            "the +64 row offset is one 40-byte line"
        );
    }
}

#[test]
fn the_192_rows_pack_into_the_page_without_touching() {
    // 192 rows of 40 bytes must fit the 8 KiB window and must not touch, or a
    // probe could read a sprite the domain put on another row. The addressable
    // columns of a row are 1..=40 (`xc_to_byte` runs 1..=40), so the bytes are
    // `line+1..=line+40`. The count is a reading, not an assumption: 192*40 leaves
    // exactly 512 page bytes that no row can reach.
    let mut spans: Vec<(u16, u16, usize)> = (0..HIRES_ROWS)
        .map(|row| {
            let line = hires_line(row as u8);
            (line + 1, line + 40, row)
        })
        .collect();
    let page = HIRES_PAGE_BASE..HIRES_PAGE_BASE + HIRES_PAGE_SIZE as u16;
    for &(lo, hi, row) in &spans {
        assert!(
            page.contains(&lo),
            "row {row} starts off the page at ${lo:04X}"
        );
        assert!(
            page.contains(&hi),
            "row {row} ends off the page at ${hi:04X}"
        );
    }
    spans.sort_unstable();
    for pair in spans.windows(2) {
        assert!(
            pair[0].1 < pair[1].0,
            "rows {} and {} share page bytes",
            pair[0].2,
            pair[1].2
        );
    }
    let mut addressed = vec![false; HIRES_PAGE_SIZE];
    for &(lo, _, _) in &spans {
        for at in lo..=lo + 39 {
            addressed[usize::from(at - HIRES_PAGE_BASE)] = true;
        }
    }
    assert_eq!(
        addressed.iter().filter(|&&a| a).count(),
        HIRES_ROWS * 40,
        "192 x 40 addressed bytes"
    );
    assert_eq!(
        HIRES_PAGE_SIZE - HIRES_ROWS * 40,
        512,
        "page bytes no row reaches"
    );
}

#[test]
fn the_x_law_is_seven_pixels_to_the_byte_not_eight() {
    let m = SemanticMachine::new();
    for x in 0..(280 - 7) {
        assert_eq!(
            m.peek(XC_TO_BYTE + x + 7),
            m.peek(XC_TO_BYTE + x) + 1,
            "the column advances every 7 pixels, x = {x}"
        );
        assert_eq!(
            m.peek(XC_TO_PIXEL + x + 7),
            m.peek(XC_TO_PIXEL + x),
            "the mask repeats every 7 pixels, x = {x}"
        );
    }
    assert_eq!(m.peek(XC_TO_BYTE), 1, "the page starts at column 1");
    assert_eq!(m.peek(XC_TO_BYTE + 279), 40, "280 pixels span 40 bytes");
    assert_eq!(m.peek(XC_TO_PIXEL), 1, "pixel 0 is bit 0");
    // Hi-res bytes spend bit 7 on colour, so a pixel mask never reaches it.
    for x in 0..280 {
        assert_eq!(
            m.peek(XC_TO_PIXEL + x) & 0x80,
            0,
            "bit 7 is never a pixel, x = {x}"
        );
    }
    // The naive 8-pixels-to-the-byte law, asserted wrong on the machine's bytes.
    assert_eq!(
        m.peek(XC_TO_PIXEL + 7),
        1,
        "eight per byte would put x=7 on bit 7"
    );
    assert_eq!(
        m.peek(XC_TO_PIXEL + 8),
        0x02,
        "eight per byte would put x=8 on bit 0"
    );
    assert_eq!(
        m.peek(XC_TO_BYTE + 14),
        3,
        "eight per byte would still say column 2"
    );
}

/// Runs the machine's probe prologue for `(row, x)`: enter `$5F5D` with `A` =
/// row and `$7D` = x, step to the `beq`, report the row base it built, the
/// column, the AND result, and whether the gate opened (`$5F74`) or not
/// (`$5F97`).
fn machine_probe_in(m: &mut SemanticMachine, row: u8, x: u8) -> (u16, u8, u8, bool) {
    m.cpu.sp = 0xfd;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    m.cpu.a = row;
    m.poke(0x7d, x);
    m.cpu.pc = 0x5f5d;
    let mut steps = 0u64;
    while m.cpu.pc != 0x5f74 && m.cpu.pc != 0x5f97 {
        m.step();
        steps += 1;
        assert!(steps < 64, "the probe prologue is ten instructions");
    }
    let base = u16::from(m.peek(0x77)) << 8 | u16::from(m.peek(0x76));
    (base, m.cpu.y, m.cpu.a, m.cpu.pc == 0x5f74)
}

fn machine_probe(row: u8, x: u8) -> (u16, u8, u8, bool) {
    let mut m = SemanticMachine::new();
    machine_probe_in(&mut m, row, x)
}

#[test]
fn the_machines_probe_reads_these_tables_and_nothing_else() {
    let (row, x) = (37u8, 120u8);
    let (base, column, _, _) = machine_probe(row, x);
    assert_eq!(base, hires_line(row), "the row base is $4D5E,X:$4E1E,X");
    assert_eq!(
        column,
        rules::x_pixel_to_column(u16::from(x)),
        "the column is $4EDE,X"
    );

    // Scramble the row's pair: the probe follows, and only that row.
    let mut m = SemanticMachine::new();
    m.poke(ROW_HI + u16::from(row), 0x31);
    m.poke(ROW_LO + u16::from(row), 0x77);
    let (base, _, _, _) = machine_probe_in(&mut m, row, x);
    assert_eq!(
        base, 0x3177,
        "the row base must come from the pair at $4D5E/$4E1E"
    );
    let neighbour = if row > 0 { row - 1 } else { row + 1 };
    let (base, _, _, _) = machine_probe_in(&mut m, neighbour, x);
    assert_eq!(
        base,
        hires_line(neighbour),
        "row {neighbour} must be untouched"
    );

    // The column offset comes from `$4EDE,X`.
    let mut m = SemanticMachine::new();
    m.poke(XC_TO_BYTE + u16::from(x), 0x09);
    let (_, column, _, _) = machine_probe_in(&mut m, row, x);
    assert_eq!(column, 0x09, "the column must come from $4EDE,X");

    // The mask comes from `$4FF6,X`, shown through the AND's result byte.
    let mut m = SemanticMachine::new();
    m.poke(XC_TO_PIXEL + u16::from(x), 0x20);
    let col = rules::x_pixel_to_column(u16::from(x));
    m.poke(hires_line(row) + u16::from(col), 0xff);
    let (_, _, and_result, lit) = machine_probe_in(&mut m, row, x);
    assert_eq!(and_result, 0x20, "the mask must come from $4FF6,X");
    assert!(lit, "a lit mask over a lit byte opens the gate");

    // `$7D` is the x the probe uses, not the X it was handed: the same row with
    // two different `$7D` values reads two different columns.
    let mut m = SemanticMachine::new();
    let other = x.wrapping_add(7);
    m.poke(XC_TO_BYTE + u16::from(x), 0x11);
    m.poke(XC_TO_BYTE + u16::from(other), 0x22);
    let (_, column, _, _) = machine_probe_in(&mut m, row, x);
    assert_eq!(column, 0x11, "x = {x} reads $4EDE,{x}");
    let (_, column, _, _) = machine_probe_in(&mut m, row, other);
    assert_eq!(
        column, 0x22,
        "x = {other} reads $4EDE,{other} at the same row"
    );
}

#[test]
fn the_machines_probe_computes_the_domains_address_on_a_dark_page() {
    for row in 0..HIRES_ROWS as u8 {
        let (base, column, and_result, lit) = machine_probe(row, 16);
        assert_eq!(base, hires_line(row), "row base for row {row}");
        assert_eq!(column, rules::x_pixel_to_column(16), "column for x 16");
        assert_eq!(and_result, 0, "a booted page is dark at row {row}");
        assert!(!lit, "a dark page must not open the gate (row {row})");
    }
}

#[test]
fn the_machines_probe_reads_what_the_domain_page_holds() {
    // Light one pixel through the domain's own merge at the domain's own
    // address, give the machine that single byte, and let the machine's
    // `and ($76),Y` answer. Rows 64/128 are in the sweep because those are the
    // rows a derived line table would get wrong; 160/163/189/191 because P72a's
    // "160 rows" claimed those rows did not exist, and they answer like any other.
    let rows = [0u8, 1, 7, 8, 63, 64, 65, 127, 128, 159, 160, 163, 189, 191];
    // The probe's x travels in a byte register, so the sweep stays <= 255.
    let xs: Vec<u16> = (0..=255u16).step_by(3).collect();
    for &row in &rows {
        for &x in &xs {
            let mask = rules::x_pixel_mask(x);
            let mut screen = Screen::new();
            let addr = Screen::pixel_addr(row, x);
            assert!(
                !screen.xor_draw(addr, &[mask]),
                "lighting a pixel on a dark page is not a contact"
            );
            let mut m = SemanticMachine::new();
            m.poke(addr, mask);
            let (base, column, and_result, lit) =
                machine_probe_in(&mut m, row, u8::try_from(x).expect("the probe x is a byte"));
            assert_eq!(
                base,
                addr - u16::from(rules::x_pixel_to_column(x)),
                "row {row}"
            );
            assert_eq!(column, rules::x_pixel_to_column(x), "row {row} x {x}");
            assert_eq!(
                and_result, mask,
                "row {row} x {x}: the AND keeps the mask bit"
            );
            assert!(
                lit,
                "the machine must see the pixel the domain lit (row {row} x {x})"
            );
            assert_eq!(
                screen.probe_pixel(row, x),
                lit,
                "domain and machine disagree at row {row} x {x}"
            );
        }
    }
}

#[test]
fn a_pixel_lit_in_one_row_is_invisible_to_its_neighbours() {
    // The teeth of the row table: light row 64, the first row the naive
    // generator gets wrong, and check the machine's probe reads it there and
    // nowhere else.
    let (row, x) = (64u8, 100u16);
    let mask = rules::x_pixel_mask(x);
    let mut screen = Screen::new();
    screen.xor_draw(Screen::pixel_addr(row, x), &[mask]);
    let mut m = SemanticMachine::new();
    m.poke(Screen::pixel_addr(row, x), mask);
    for probe_row in [63u8, 64, 65, 0, 128] {
        let (_, _, and_result, lit) = machine_probe_in(&mut m, probe_row, 100);
        assert_eq!(
            lit,
            probe_row == row,
            "row {probe_row} vs the lit row {row}"
        );
        assert_eq!(lit, screen.probe_pixel(probe_row, x));
        assert_eq!(and_result != 0, lit);
    }
}

/// Runs the machine's merge on one byte: `$6AA0 lda $6BCE,X / $6AA3 eor
/// ($7D),Y / $6AA5 sta ($7D),Y / $6AA7 cmp $6BCE,X / $6AAA beq $6AAF`.
/// `($7D),Y` is pointed at the page through the domain's own address. Returns
/// the byte the machine left on the page and whether the compare fell through
/// to `jsr $6AC9` — which is the drawer's "the page was lit under the sprite".
fn machine_merge(m: &mut SemanticMachine, addr: u16, sprite_index: u8, sprite: u8) -> (u8, bool) {
    m.poke(0x7d, (addr & 0xff) as u8);
    m.poke(0x7e, (addr >> 8) as u8);
    m.cpu.y = 0;
    m.cpu.x = sprite_index;
    m.poke(SPRITE_BYTES + u16::from(sprite_index), sprite);
    m.cpu.pc = 0x6aa0;
    let mut steps = 0u64;
    while m.cpu.pc != 0x6aaf && m.cpu.pc != 0x6aac {
        m.step();
        steps += 1;
        assert!(steps < 16, "the merge leg is five instructions");
    }
    (m.peek(addr), m.cpu.pc == 0x6aac)
}

#[test]
fn the_machines_merge_is_the_domains_xor_draw_bit_for_bit_including_bit_seven() {
    // Two questions the merge answers: what lands on the page, and whether the
    // page was lit *under* the sprite. The second is `$6AA7 cmp $6BCE,X`, which
    // compares the stored byte against the sprite byte and so counts bit 7 —
    // unlike the `$5460` gate, which masks bit 7 away.
    let addr = Screen::pixel_addr(20, 0) + 6;
    for &sprite in &[0x01u8, 0x80, 0x81, 0x3c] {
        for &before in &[0x00u8, 0x01, 0x80, 0x81] {
            let mut m = SemanticMachine::new();
            m.poke(addr, before);
            let (page_after, machine_contact) = machine_merge(&mut m, addr, 4, sprite);

            let mut page = vec![0u8; HIRES_PAGE_SIZE];
            page[usize::from(addr - HIRES_PAGE_BASE)] = before;
            let mut screen = Screen::from_page(&page).expect("a page adopts a page");
            let domain_contact = screen.xor_draw(addr, &[sprite]);

            assert_eq!(
                page_after,
                screen.byte_at(addr),
                "sprite {sprite:02X} over page {before:02X}: the merge must be the XOR"
            );
            assert_eq!(
                machine_contact, domain_contact,
                "sprite {sprite:02X} over page {before:02X}: the contact question must agree"
            );
            assert_eq!(
                domain_contact,
                before != 0,
                "the compare asks whether the page was dark under the sprite"
            );
        }
    }
    // The one case that separates the drawer's compare from a `$7F`-masked gate:
    // bit 7 alone. Asserted on both sides so neither can drift into the other.
    let mut screen = Screen::new();
    screen.xor_draw(addr, &[0x80]);
    assert!(
        screen.strip_hits(addr, &[0x80], 0xff),
        "an unmasked gate sees bit 7"
    );
    assert!(
        !screen.strip_hits(addr, &[0x80], 0x7f),
        "the $5460 gate masks it"
    );
    let mut m = SemanticMachine::new();
    m.poke(addr, 0x80);
    let (_, contact) = machine_merge(&mut m, addr, 4, 0x80);
    assert!(contact, "the machine's cmp does not mask bit 7");
}

/// P74e: the scoreboard's glyph bytes are machine ROM/RAM at `$5C9D`, and the seven
/// bases `do_draw_score` hard-codes are rows 180-186 of the row tables pinned above.
///
/// `domain_bomb_scan_tests` proves the *behaviour* end to end (a kill's `+$19`
/// redraws two digit columns and the whole 8 KiB page agrees byte for byte); this is
/// the cheap byte-level pin underneath it, so a table edit cannot ride in on a
/// behaviour test that happens not to look at those rows.
///
/// The stride is the machine's: `X = digit * 8` with only seven bytes read, so the
/// domain table is 79 entries (`$5C9D..$5CEB`) and the eighth byte of each entry is
/// compared too — for digits 0-8 it is the padding `$7F`, and for digit 9 the byte at
/// `$5CEC` is `LDX #$48`, the first opcode of `init_game`, which is why the table ends
/// where it does.
#[test]
fn the_score_digits_are_machine_ram_and_their_rows_are_table_rows() {
    const GLYPHS: u16 = 0x5c9d;
    let m = SemanticMachine::new();
    for (offset, &byte) in SCORE_GLYPHS.iter().enumerate() {
        let at = GLYPHS + u16::try_from(offset).expect("79 bytes");
        assert_eq!(byte, m.peek(at), "glyph byte at ${at:04X}");
    }
    // The stride claim, on the machine's own bytes: eight apart, and the eighth is
    // never read by the drawer.
    assert_eq!(m.peek(GLYPHS + 7), 0x7f, "digit 0's unused eighth byte");
    assert_eq!(m.peek(GLYPHS + 72), 0x1c, "digit 9's first glyph row");
    assert_eq!(
        m.peek(GLYPHS + 78),
        0x1c,
        "digit 9's last glyph row at $5CEB"
    );
    // The table ends there because the next byte is code: $5CEC opens `init_game`
    // (`LDX #$48`) and is an erased range in this crate's RAM image, which is the
    // only reason its byte cannot be compared above.
    assert!(
        crate::data::CODE_RANGES
            .iter()
            .any(|(from, _to)| *from == GLYPHS + 79),
        "$5CEC should be the start of an erased code range"
    );

    // And the seven absolute bases the routine encodes are the row table's rows
    // 180-186, read out of the same RAM this module pinned byte for byte.
    for (offset, &base) in SCORE_ROW_BASES.iter().enumerate() {
        let row = u16::try_from(180 + offset).expect("a row fits");
        let machine = u16::from(m.peek(ROW_HI + row)) << 8 | u16::from(m.peek(ROW_LO + row));
        assert_eq!(
            base,
            machine,
            "score row {offset} is not row {}",
            180 + offset
        );
        assert_eq!(base, hires_line((180 + offset) as u8));
    }
    // Scoreboard rows are real page rows, and they are the *deep* ones — the range
    // P73a had to argue for.
    assert_eq!(SCORE_GLYPH_ROWS, SCORE_ROW_BASES.len());
    for &base in &SCORE_ROW_BASES {
        assert!((HIRES_PAGE_BASE..HIRES_PAGE_BASE + HIRES_PAGE_SIZE as u16).contains(&base));
    }
}
