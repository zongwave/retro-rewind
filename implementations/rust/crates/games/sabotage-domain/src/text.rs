//! P81a: the 40-column **text page** (`$0400-$07FF`) as a domain object.
//!
//! Until now the domain owned one page: the 8 KiB HIRES [`Screen`](crate::Screen).
//! The game draws on a second one — the Apple II's text page — and the domain had
//! no object for it at all, so the title screen, the attract screen and every
//! printed label had **no author** on the domain side (P77y/P77w both had to write
//! "文本页仍域外" in their own "does not prove" lists).
//!
//! This module starts that axis the way the HIRES axis was built: model the
//! routines, pin each one against the machine over its input space, and wire them
//! into the frame only once they hold. Four routines are modelled here, each named
//! by the address the machine enters it at:
//!
//! | routine | entry | what it does |
//! |---|---|---|
//! | `set_text_ptr` | `$718A` | latch the column: `$78 ← X`; load the row's base address out of the table at `$71A3/$71A4` into `$76/$77` |
//! | `output_char` | `$719A` | `Y ← $78`; `($76),Y ← A | $80`; `INC $78` |
//! | `print_dec16_char` | `$7160` | `CLC / ADC #$30`, then fall into `output_char` |
//! | `print_dec16_maybe` | `$7155` | suppress leading zeroes using `$7E`, else print one digit |
//! | `print_dec16` | `$7131` | print `$7C`/`$7D` as four BCD digits; the last digit prints unconditionally |
//! | `print_string` | `$7166` | `set_text_ptr`, then `output_char` over the bytes that follow the `JSR` until a `$00` |
//!
//! **The one thing no caller gets to choose**: `output_char` reads its column from
//! `$78` *itself* (`LDY $78` is the routine's first instruction), so a caller that
//! prints a run of characters advances the column automatically — and a run longer
//! than the row **keeps writing into the next row's bytes**, because `$76/$77` plus
//! a column is a plain 16-bit address. [`TextPage::output_char`] reports that
//! spilling instead of hiding it, and the witness in
//! `sabotage-semantic::domain_text_page_tests` pins both the in-row and the
//! spilling cases.
//!
//! Not modelled here, on purpose: the `$7A/$7B` cursor, which is a **code-stream**
//! address — the domain takes the string as bytes instead, so those two zero-page
//! bytes are deliberately absent from this object.
//!
//! P82a added the caller this module was missing: [`crate::title`] holds
//! `$6D8C`'s script as data and [`TextPage::print_title`] replays it, so the title
//! and attract screen is now authored here rather than being something only the
//! machine could produce.

/// `$0400`: the first byte of the text page.
pub const TEXT_PAGE_BASE: u16 = 0x0400;
/// The page is 40 columns × 24 rows = 1,024 bytes, `$0400-$07FF`.
pub const TEXT_PAGE_SIZE: usize = 0x0400;
/// Columns per row — a fact about how wide the game draws, **not** about the memory
/// layout: row bases are `$80` apart while a row is `$28` long, so the routines let a
/// run past 40 columns land in the next *band* (row 0 column 40 is row 8's first
/// byte). Nothing in the machine enforces this number; see
/// [`TextPage::output_char`].
pub const TEXT_COLS: u8 = 40;
/// Text rows the row table at `$71A3` covers.
pub const TEXT_ROWS: u8 = 24;
/// `$7160`'s offset: a BCD digit becomes the Apple II's inverse digit glyph.
pub const DIGIT_GLYPH_OFFSET: u8 = 0x30;

/// `$71A3/$71A4`: the row-address table `set_text_ptr` indexes with `Y * 2`.
///
/// The table is ROM **data**, laid out the way the Apple II's text memory is: eight
/// rows of `$80` stride per group, groups `$28` apart. Rows at or past
/// [`TEXT_ROWS`] read whatever bytes follow the table, which this module does not
/// model — [`TextPage::set_text_ptr`] reports them instead of inventing an address.
pub const fn text_line_addr(row: u8) -> u16 {
    TEXT_PAGE_BASE + (row as u16 % 8) * 0x80 + (row as u16 / 8) * 0x28
}

/// The text page plus the four zero-page bytes the text routines keep in it.
///
/// The bytes are named by their machine addresses, because the witness compares
/// them by those names: `$76/$77` are the row pointer, `$78` the column, `$7E` the
/// leading-zero flag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextPage {
    /// The page itself, indexed from [`TEXT_PAGE_BASE`].
    bytes: [u8; TEXT_PAGE_SIZE],
    /// `$76/$77`: the row base the next `($76),Y` will use.
    line_ptr: u16,
    /// `$78`: the column `output_char` reads for itself.
    column: u8,
    /// `$7E`: the leading-zero suppression flag.
    suppress: u8,
}

impl Default for TextPage {
    fn default() -> Self {
        Self::new()
    }
}

impl TextPage {
    /// A dark page (`$00` everywhere, which is "no glyph" rather than space) with
    /// the cursor at row 0 column 0 and suppression armed.
    pub fn new() -> Self {
        Self {
            bytes: [0; TEXT_PAGE_SIZE],
            line_ptr: text_line_addr(0),
            column: 0,
            suppress: 0,
        }
    }

    /// Wrap an existing page, e.g. the bytes read out of `$0400-$07FF`.
    pub fn from_page(page: &[u8]) -> Option<Self> {
        if page.len() != TEXT_PAGE_SIZE {
            return None;
        }
        let mut bytes = [0u8; TEXT_PAGE_SIZE];
        bytes.copy_from_slice(page);
        Some(Self {
            bytes,
            ..Self::new()
        })
    }

    /// The page, for byte-for-byte comparison against the machine.
    pub fn page(&self) -> &[u8] {
        &self.bytes
    }

    /// The byte at an absolute CPU address, or `None` outside the page.
    pub fn byte(&self, addr: u16) -> Option<u8> {
        let offset = addr.checked_sub(TEXT_PAGE_BASE)?;
        usize::from(offset)
            .checked_sub(TEXT_PAGE_SIZE)
            .is_none()
            .then(|| self.bytes[usize::from(offset)])
    }

    /// `$76/$77`.
    pub fn line_ptr(&self) -> u16 {
        self.line_ptr
    }

    /// `$78`.
    pub fn column(&self) -> u8 {
        self.column
    }

    /// `$7E`.
    pub fn suppress(&self) -> u8 {
        self.suppress
    }

    /// `$718A`: latch a row and column. Returns `false` for a row the table does not
    /// cover, leaving the cursor untouched — see [`text_line_addr`].
    pub fn set_text_ptr(&mut self, row: u8, column: u8) -> bool {
        if row >= TEXT_ROWS {
            return false;
        }
        self.line_ptr = text_line_addr(row);
        self.column = column;
        true
    }

    /// `$719A`: write `A | $80` at `($76) + $78`, then advance the column.
    ///
    /// Returns the address the byte landed at, or `None` when the write left the
    /// text page (a column at or past [`TEXT_COLS`] on the last row, or a pointer
    /// the caller moved out of the window). The machine has no such notion — it
    /// stores to wherever the address points — so this is where the model reports
    /// that it can no longer see the effect.
    pub fn output_char(&mut self, a: u8) -> Option<u16> {
        let glyph = a | 0x80;
        let addr = self.line_ptr.wrapping_add(u16::from(self.column));
        let landed =
            if addr >= TEXT_PAGE_BASE && usize::from(addr - TEXT_PAGE_BASE) < TEXT_PAGE_SIZE {
                self.bytes[usize::from(addr - TEXT_PAGE_BASE)] = glyph;
                None
            } else {
                Some(addr)
            };
        self.column = self.column.wrapping_add(1);
        landed
    }

    /// `$7160`: print one BCD digit. `CLC` precedes the add, so this is exactly
    /// `digit + $30`, never `digit + $31` with a stray carry.
    pub fn print_digit(&mut self, digit: u8) -> Option<u16> {
        self.output_char(digit.wrapping_add(DIGIT_GLYPH_OFFSET))
    }

    /// `$7155`: print one digit unless leading zeroes are still being suppressed
    /// and this digit is zero.
    ///
    /// The flag is written *before* the zero test, which is why the first non-zero
    /// digit both opens the gate and prints: while `$7E` is zero this stores the
    /// digit into `$7E`, then prints it only if it was not zero.
    pub fn print_digit_maybe(&mut self, digit: u8) -> Option<u16> {
        if self.suppress != 0 {
            return self.print_digit(digit);
        }
        self.suppress = digit;
        if digit == 0 {
            None
        } else {
            self.print_digit(digit)
        }
    }

    /// `$7131`: print `$7C`/`$7D` as four BCD digits, `hi >> 4`, `hi & $F`,
    /// `lo >> 4`, then `lo & $F` — and that last digit goes through `$7160`
    /// directly (a `JMP`, not a `JSR`), so a value of zero still prints one `0`.
    ///
    /// Returns every store that left the text page; empty in the ordinary case.
    pub fn print_dec16(&mut self, lo: u8, hi: u8) -> Vec<u16> {
        self.suppress = 0;
        let mut spilled = Vec::new();
        for digit in [hi >> 4, hi & 0x0F, lo >> 4] {
            spilled.extend(self.print_digit_maybe(digit));
        }
        spilled.extend(self.print_digit(lo & 0x0F));
        spilled
    }

    /// Fill one text row's own [`TEXT_COLS`] bytes with `glyph`, walking columns from
    /// 39 down to 0 - the shape of `$6D9C`'s `DEY`/`BPL` loop, which is `$6D8C`'s
    /// screen clear (see [`crate::title`]).
    ///
    /// Deliberately not `output_char` in a loop: the fill stores `($76),Y` with the
    /// row address loaded straight out of `$71A3/$71A4`, so it neither reads nor
    /// moves `$78`, and 40 bytes from a table row base cannot leave the page.
    /// Returns `false` for a row the table does not cover, writing nothing.
    pub fn fill_row(&mut self, row: u8, glyph: u8) -> bool {
        if row >= TEXT_ROWS {
            return false;
        }
        let base = usize::from(text_line_addr(row) - TEXT_PAGE_BASE);
        self.bytes[base..base + usize::from(TEXT_COLS)].fill(glyph);
        true
    }

    /// The page as the display shows it: the 24 rows × [`TEXT_COLS`] columns of the
    /// row table, in display order (row 0 first).
    ///
    /// That is 960 of the page's 1,024 bytes. `apple2-machine`'s `render_text`
    /// (`crates/machine/apple2-machine/src/video.rs:103`) reads exactly these and
    /// no others, which is why [`TextPage::off_screen`] exists: a front end that
    /// wants to draw what an Apple II drew asks for this, not for the raw page.
    pub fn displayed(&self) -> [u8; crate::title::DISPLAYED_CELLS] {
        let mut out = [0u8; crate::title::DISPLAYED_CELLS];
        for row in 0..TEXT_ROWS {
            let base = usize::from(text_line_addr(row) - TEXT_PAGE_BASE);
            let start = usize::from(row) * usize::from(TEXT_COLS);
            out[start..start + usize::from(TEXT_COLS)]
                .copy_from_slice(&self.bytes[base..base + usize::from(TEXT_COLS)]);
        }
        out
    }

    /// The bytes of `$0400-$07FF` that **no** row of `$71A3` covers: 8 bytes at the
    /// end of each of the page's eight 128-byte bands, 64 in all.
    ///
    /// The hardware never shows them and no address the printing routines can form
    /// reaches them — a row base plus a column of at most 40 stops short of the
    /// next band, so even [`TextPage::output_char`]'s worst spill walks into
    /// another row, not here. They are the only part of the page this model can
    /// hold but not author, so they are readable separately rather than folded into
    /// [`TextPage::displayed`].
    ///
    /// The board's side of that split is measured, not assumed:
    /// `sabotage-semantic`'s `the_text_page_tail_is_residue_that_never_moves`
    /// (P106a) samples the machine's 64 bytes at every asserted boundary of a
    /// ride - the attract key loop, 600 live frames, and the parked and restart
    /// frames of the longer ledgers - and they never move. So the domain holding
    /// them dark costs a replay no per-run information.
    pub fn off_screen(&self) -> [u8; crate::title::OFF_SCREEN_BYTES] {
        let mut out = [0u8; crate::title::OFF_SCREEN_BYTES];
        for (band, group) in out.chunks_mut(8).enumerate() {
            for (tail, cell) in group.iter_mut().enumerate() {
                *cell = self.bytes[usize::from(0x78 + band as u16 * 0x80 + tail as u16)];
            }
        }
        out
    }

    /// `$7166`: point at `row`/`column`, then print bytes until the first `$00`.
    ///
    /// The machine reads these bytes out of the caller's own instruction stream —
    /// it parks the `JSR` return address in `$7A/$7B` and walks forward — so the
    /// domain is handed the bytes instead. Bytes that already carry bit 7 print
    /// unchanged (`ORA #$80` is idempotent), which is how a string in ROM can ask
    /// for a normal (non-inverse) glyph by pre-setting the flag.
    ///
    /// Returns `false` when the row is not covered by the table (see
    /// [`TextPage::set_text_ptr`]), with nothing written, plus every store that
    /// landed outside the page.
    pub fn print_string(&mut self, row: u8, column: u8, bytes: &[u8]) -> (bool, Vec<u16>) {
        if !self.set_text_ptr(row, column) {
            return (false, Vec::new());
        }
        let mut spilled = Vec::new();
        for &byte in bytes {
            if byte == 0 {
                break;
            }
            spilled.extend(self.output_char(byte));
        }
        (true, spilled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table's shape, pinned by hand so a typo in the formula cannot hide.
    ///
    /// The stride *within* a group is `$80` even though the game writes only `$28`
    /// bytes per row: the 40 bytes a row uses are followed by 88 bytes of gap, and
    /// the next group starts `$28` after the first — so row 0's bytes are
    /// `$0400-$0427`, row 1's are `$0480-$04A7`, and the byte a 41st character of
    /// row 0 would land on (`$0428`) is **row 8's** first byte. That is why
    /// `TEXT_COLS` is a fact about the game's drawing width, not about the memory
    /// layout, and why [`TextPage::output_char`] happily walks past it.
    #[test]
    fn the_row_table_is_the_apple_ii_text_layout() {
        let first_eight = [
            0x0400, 0x0480, 0x0500, 0x0580, 0x0600, 0x0680, 0x0700, 0x0780,
        ];
        for (row, want) in first_eight.iter().enumerate() {
            assert_eq!(text_line_addr(row as u8), *want, "row {row}");
        }
        assert_eq!(text_line_addr(8), 0x0428);
        assert_eq!(text_line_addr(15), 0x07A8);
        assert_eq!(text_line_addr(16), 0x0450);
        assert_eq!(text_line_addr(23), 0x07D0);
        // The last row's 40 bytes still fit inside the page.
        assert_eq!(text_line_addr(23) + u16::from(TEXT_COLS), 0x07F8);
        assert!(0x07F8 <= TEXT_PAGE_BASE + TEXT_PAGE_SIZE as u16);
    }

    /// `output_char` sets bit 7 and advances `$78`, which is what lets a caller
    /// print a run without touching the column between characters.
    #[test]
    fn output_char_sets_bit_seven_and_walks_the_column() {
        let mut page = TextPage::new();
        assert!(page.set_text_ptr(0, 0));
        assert_eq!(page.output_char(b'A'), None);
        assert_eq!(page.output_char(b'B'), None);
        assert_eq!(page.byte(0x0400), Some(0xC1));
        assert_eq!(page.byte(0x0401), Some(0xC2));
        assert_eq!(page.byte(0x0402), Some(0), "the rest of the row stays dark");
        assert_eq!(page.column(), 2, "$78 advanced once per character");
    }

    /// Nothing stops the walk at 40 columns, and where the 41st byte lands is a
    /// memory-layout fact: row 0 column 40 is `$0428` = **row 8's** first byte, so a
    /// too-long string eats the third text band, not the row underneath. Only the
    /// last row's tail leaves the page, and there the model reports the address.
    #[test]
    fn a_run_longer_than_a_row_walks_into_the_next_band() {
        let mut page = TextPage::new();
        assert!(page.set_text_ptr(0, TEXT_COLS));
        assert_eq!(page.output_char(b'X'), None);
        assert_eq!(page.byte(text_line_addr(8)), Some(0x80 | b'X'));
        assert_eq!(page.byte(0x0428), page.byte(text_line_addr(8)));

        let mut page = TextPage::new();
        assert!(page.set_text_ptr(23, 0x30));
        assert_eq!(
            page.output_char(b'!'),
            Some(0x0800),
            "row 23 reaches $07F8 with its own 40 bytes, so its 49th byte is past \
             $07FF: the machine stores there anyway, and the model can only report it"
        );
    }

    /// The leading-zero rule, including the reason a lone zero still prints: the
    /// flag is written before the zero test, and the last digit skips the test.
    #[test]
    fn leading_zeroes_are_suppressed_except_for_the_last_digit() {
        let mut page = TextPage::new();
        assert!(page.set_text_ptr(0, 0));
        assert!(page.print_dec16(0x00, 0x00).is_empty());
        assert_eq!(
            page.page()[..4],
            [0x80 | b'0', 0, 0, 0],
            "one digit for a value of zero, printed by the tail JMP"
        );

        let mut page = TextPage::new();
        assert!(page.set_text_ptr(0, 0));
        assert!(page.print_dec16(0x05, 0x00).is_empty());
        assert_eq!(page.page()[..4], [0x80 | b'5', 0, 0, 0]);

        let mut page = TextPage::new();
        assert!(page.set_text_ptr(0, 0));
        assert!(page.print_dec16(0x42, 0x01).is_empty());
        assert_eq!(
            page.page()[..4],
            [0x80 | b'1', 0x80 | b'4', 0x80 | b'2', 0],
            "$7D prints before $7C, and a zero between non-zero digits is not suppressed"
        );
        assert_eq!(page.suppress(), 1, "$7E latched the first non-zero digit");
    }

    /// A nibble past `9` is not an error: the routine adds `$30` and prints, so
    /// `$F` becomes `$?` — a fact the witness sweeps, not a case the model dodges.
    #[test]
    fn non_decimal_nibbles_still_print() {
        let mut page = TextPage::new();
        assert!(page.set_text_ptr(0, 0));
        assert!(page.print_dec16(0xFF, 0xFF).is_empty());
        assert_eq!(
            page.page()[..4],
            [0x80 | 0x3F, 0x80 | 0x3F, 0x80 | 0x3F, 0x80 | 0x3F]
        );
    }

    /// `print_string` stops at the terminator and nothing else.
    #[test]
    fn print_string_stops_at_the_first_zero() {
        let mut page = TextPage::new();
        let (drawn, spilled) = page.print_string(1, 2, b"ab\0cd");
        assert!(drawn);
        assert!(spilled.is_empty());
        assert_eq!(page.byte(0x0482), Some(0x80 | b'a'));
        assert_eq!(page.byte(0x0483), Some(0x80 | b'b'));
        assert_eq!(page.byte(0x0484), Some(0));
        assert_eq!(page.column(), 4);

        let mut page = TextPage::new();
        assert!(
            !page.set_text_ptr(24, 0),
            "the table covers 24 rows; a row past it is reported, not guessed"
        );
        assert_eq!(page.line_ptr(), text_line_addr(0), "cursor untouched");
    }
}
