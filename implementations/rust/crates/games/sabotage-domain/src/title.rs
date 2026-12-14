//! P82a: the title/**attract** screen — `$6D8C`'s script, as domain data.
//!
//! P81a put the 40-column text page (`$0400-$07FF`) into the domain and proved the
//! four printing routines against the machine. What was missing was a **caller**:
//! with nothing in the domain asking for those routines, the attract screen still
//! had no author, and both `domain_opening_tests` and `domain_text_page_tests`
//! carried "文本页仍域外" in their "does not prove" lists. This module is that
//! caller.
//!
//! `$6D8C` (`print_title`, reached by the single `JSR $6D8C` at `$402C` in warm
//! init) has two parts: a fill loop (`$6D8C-$6DA4`) that lays `$A0` over the 40
//! bytes of each of the 24 rows, and then **27 printing calls in a fixed order**.
//! Those calls and their strings are ROM data — the strings are inline, sitting in
//! the byte gaps right after each `JSR $7166`, which is why the disassembly shows
//! gaps of 29/41/17 bytes between the calls rather than instructions — so this
//! module's job is to hold that data and replay it through [`TextPage`]'s
//! primitives. The replay is checked byte for byte against the machine in
//! `sabotage-semantic`'s `domain_title_screen_tests`.
//!
//! Two machine facts the script shape carries, and that the domain therefore has
//! to reproduce rather than tidy away:
//!
//! 1. **The score digits are placed by the label, not by a coordinate.** Neither
//!    `JSR $7131` is preceded by a `JSR $718A`; the pair latches `$7C/$7D` and
//!    calls the printer, which reads its own column from `$78` (`LDY $78` is
//!    `output_char`'s first instruction — P81a). So `0` lands at column 11
//!    because `SCORE:` is 6 characters wide starting at column 5, and moving the
//!    label moves the number. Reordering the two `Number` ops, or setting the
//!    cursor before them, changes the page.
//! 2. **One glyph is printed bare.** `$6FBA` is `LDA #$2C` / `JSR $719A`: a comma
//!    written at the cursor left by `KEYBOARD` at `$6FAC`, and the string after it
//!    starts at column 9. The row reads `KEYBOARD,  PRESSING …` only because the
//!    comma arrived between the two strings.
//!
//! What is deliberately **not** here: the 64 bytes of `$0400-$07FF` that no row of
//! `$71A3` covers (8 bytes at the end of each 128-byte band). The fill loop cannot
//! reach them, `set_text_ptr` cannot reach them, and the display never shows them —
//! `apple2-machine`'s `render_text` reads exactly the 24 rows × 40 columns
//! (`crates/machine/apple2-machine/src/video.rs:103`). The machine leaves
//! post-boot RAM residue there; the domain leaves them dark and says so.

use crate::score::Bcd16;
use crate::text::{TextPage, TEXT_COLS, TEXT_ROWS};

/// The cells the Apple II's 40×24 text display reads out of the 1,024-byte page:
/// [`TEXT_ROWS`] × [`TEXT_COLS`], i.e. the union of the row table's ranges.
pub const DISPLAYED_CELLS: usize = (TEXT_ROWS as usize) * (TEXT_COLS as usize);
/// The bytes of the page the display never reads and no row base can reach: the
/// 1,024 − 960 = 64 bytes left over, 8 at the end of each 128-byte band. See
/// [`crate::text::TextPage::off_screen`].
pub const OFF_SCREEN_BYTES: usize = crate::text::TEXT_PAGE_SIZE - DISPLAYED_CELLS;

/// `$6D98`: the byte the fill loop lays down — `$A0`, inverse video **space**.
///
/// It is stored directly (`STA ($76),Y`) with no `ORA #$80`, because the value
/// already carries bit 7: the fill is not "blank the page" but "fill it with
/// blank glyphs", which is why the title screen's empty cells read as `$A0` and
/// not as the `$00` a fresh [`TextPage`] starts from.
pub const TITLE_CLEAR_GLYPH: u8 = 0xA0;

/// Which BCD pair a [`TitleOp::Number`] prints.
///
/// Named for what the script's own `LDA` operands read, not for a display idea:
/// `$42EB/$42EC` is the current score, `$42E6/$42E7` the restored high score.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScoreSlot {
    /// `$42EB/$42EC`.
    Current,
    /// `$42E6/$42E7`.
    High,
}

/// One step of `$6D8C`, in the order the routine performs it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitleOp {
    /// `$7166` with the cursor set first: print `glyphs` at `row`/`column`.
    String {
        /// The text row (the `Y` the call site loads).
        row: u8,
        /// The starting column (the `X` the call site loads).
        col: u8,
        /// The bytes, with the `$00` terminator dropped.
        glyphs: &'static [u8],
    },
    /// `$7131` with no cursor set: print the slot's pair as four BCD digits at
    /// whatever column the previous op left (`0` still prints one digit — the
    /// last digit goes through `$7160` by `JMP`, see [`TextPage::print_dec16`]).
    Number(ScoreSlot),
    /// `$719A` with no cursor set: one glyph at the running cursor.
    Glyph(u8),
}

/// The 27 printing calls of `$6D8C`, in machine order.
///
/// The fill loop (`$6D8C-$6DA4`) that precedes them is not an entry here: it is not
/// a call, and it is not data-driven — see [`TextPage::print_title`], which runs it
/// first.
///
/// Every entry names the address the machine reaches it at. The strings are the
/// bytes that sit in ROM right after each `JSR $7166`, recovered from the
/// post-boot RAM image (`sabotage-semantic`'s `data.rs`); the witnesses in
/// `domain_title_screen_tests` re-derive the whole page from the machine, so a
/// typo in this table fails on the byte.
#[rustfmt::skip]
pub const TITLE_OPS: &[TitleOp] = &[
    // `$6DA9` — row 0, column 6: `LDX #$06` / `LDY #$00` / `JSR $7166`.
    TitleOp::String { row: 0, col: 6, glyphs: b"**********SABOTAGE**********" },
    // `$6DCD` — row 1, column 6: `LDX #$06` / `LDY #$01` / `JSR $7166`.
    TitleOp::String { row: 1, col: 6, glyphs: b"*******BY**MARK*ALLEN*******" },
    // `$6DF1` — row 3, column 5: `LDX #$05` / `LDY #$03` / `JSR $7166`.
    TitleOp::String { row: 3, col: 5, glyphs: b"SCORE:" },
    // `$6E05` — `LDA $42EC`/`STA $7D`/`LDA $42EB`/`STA $7C`, `JSR $7131`:
    // the current score, printed at the cursor `SCORE:` left.
    TitleOp::Number(ScoreSlot::Current),
    // `$6E0C` — row 3, column 21: `LDX #$15` / `LDY #$03` / `JSR $7166`.
    TitleOp::String { row: 3, col: 21, glyphs: b"HIGH SCORE:" },
    // `$6E25` — `LDA $42E7`/`STA $7D`/`LDA $42E6`/`STA $7C`, `JSR $7131`:
    // the high score, printed at the cursor the label above left.
    TitleOp::Number(ScoreSlot::High),
    // `$6E2C` — row 5, column 0: `LDX #$00` / `LDY #$05` / `JSR $7166`.
    TitleOp::String { row: 5, col: 0, glyphs: b"THE OBJECT OF  SABOTAGE  IS  TO SCORE AS" },
    // `$6E5C` — row 6, column 0: `LDX #$00` / `LDY #$06` / `JSR $7166`.
    TitleOp::String { row: 6, col: 0, glyphs: b"MANY POINTS AS POSSIBLE BEFORE THE ENEMY" },
    // `$6E8C` — row 7, column 0: `LDX #$00` / `LDY #$07` / `JSR $7166`.
    TitleOp::String { row: 7, col: 0, glyphs: b"DESTROYS YOUR GUN  EMPLACEMENT. YOUR GUN" },
    // `$6EBC` — row 8, column 0: `LDX #$00` / `LDY #$08` / `JSR $7166`.
    TitleOp::String { row: 8, col: 0, glyphs: b"MAY BE DESTOYED EITHER  BY A HIT FROM AN" },
    // `$6EEC` — row 9, column 0: `LDX #$00` / `LDY #$09` / `JSR $7166`.
    TitleOp::String { row: 9, col: 0, glyphs: b"ENEMY BOMB  OR  BY  SABOTAGE WHEN ENOUGH" },
    // `$6F1C` — row 10, column 0: `LDX #$00` / `LDY #$0A` / `JSR $7166`.
    TitleOp::String { row: 10, col: 0, glyphs: b"PARATROOPERS  HAVE  REACHED THE  GROUND." },
    // `$6F4C` — row 11, column 0: `LDX #$00` / `LDY #$0B` / `JSR $7166`.
    TitleOp::String { row: 11, col: 0, glyphs: b"THE GUN MAY BE CONTROLLED WITH A  PADDLE" },
    // `$6F7C` — row 12, column 0: `LDX #$00` / `LDY #$0C` / `JSR $7166`.
    TitleOp::String { row: 12, col: 0, glyphs: b"OR THE  KEYBOARD.  IF YOU ARE  USING THE" },
    // `$6FAC` — row 13, column 0: `LDX #$00` / `LDY #$0D` / `JSR $7166`.
    TitleOp::String { row: 13, col: 0, glyphs: b"KEYBOARD" },
    // `$6FBA` — `LDA #$2C` / `JSR $719A`: one glyph at the running cursor.
    TitleOp::Glyph(0x2C),
    // `$6FC1` — row 13, column 9: `LDX #$09` / `LDY #$0D` / `JSR $7166`.
    TitleOp::String { row: 13, col: 9, glyphs: b"  PRESSING  'D'  WILL MOVE  THE" },
    // `$6FE8` — row 14, column 0: `LDX #$00` / `LDY #$0E` / `JSR $7166`.
    TitleOp::String { row: 14, col: 0, glyphs: b"GUN COUNTER-CLOCKWISE AND  'F' WILL MOVE" },
    // `$7018` — row 15, column 0: `LDX #$00` / `LDY #$0F` / `JSR $7166`.
    TitleOp::String { row: 15, col: 0, glyphs: b"IT CLOCKWISE.  ANY OTHER KEY WILL FIRE A" },
    // `$7048` — row 16, column 0: `LDX #$00` / `LDY #$10` / `JSR $7166`.
    TitleOp::String { row: 16, col: 0, glyphs: b"SHELL.  FIRING A SHELL  COSTS ONE POINT." },
    // `$7078` — row 17, column 12: `LDX #$0C` / `LDY #$11` / `JSR $7166`.
    TitleOp::String { row: 17, col: 12, glyphs: b"TARGET    POINTS" },
    // `$7090` — row 18, column 12: `LDX #$0C` / `LDY #$12` / `JSR $7166`.
    TitleOp::String { row: 18, col: 12, glyphs: b"======    ======" },
    // `$70A8` — row 19, column 12: `LDX #$0C` / `LDY #$13` / `JSR $7166`.
    TitleOp::String { row: 19, col: 12, glyphs: b"BOMB          25" },
    // `$70C0` — row 20, column 12: `LDX #$0C` / `LDY #$14` / `JSR $7166`.
    TitleOp::String { row: 20, col: 12, glyphs: b"HELICOPTER     5" },
    // `$70D8` — row 21, column 12: `LDX #$0C` / `LDY #$15` / `JSR $7166`.
    TitleOp::String { row: 21, col: 12, glyphs: b"JET            5" },
    // `$70F0` — row 22, column 12: `LDX #$0C` / `LDY #$16` / `JSR $7166`.
    TitleOp::String { row: 22, col: 12, glyphs: b"PARATROOPER    2" },
    // `$7108` — row 23, column 2: `LDX #$02` / `LDY #$17` / `JSR $7166`.
    TitleOp::String { row: 23, col: 2, glyphs: b"DO YOU WANT  STEERABLE SHELLS (Y/N)?" },
];

impl TextPage {
    /// `$6D8C`: draw the title/attract screen onto this page.
    ///
    /// Runs [`TITLE_OPS`] in order — fill, then the label/number/label/number run,
    /// then the instruction page and the steerables question — reading the two
    /// scores from the arguments exactly as the script's `LDA` operands do. The
    /// caller's cursor state going in is irrelevant (the script sets it before its
    /// first print), and what comes out is the cursor the routine's last `JSR`
    /// left, which the machine witness checks against `$78`.
    pub fn print_title(&mut self, current: Bcd16, high: Bcd16) {
        for row in (0..TEXT_ROWS).rev() {
            self.fill_row(row, TITLE_CLEAR_GLYPH);
        }
        for op in TITLE_OPS {
            match *op {
                TitleOp::String { row, col, glyphs } => {
                    self.print_string(row, col, glyphs);
                }
                TitleOp::Number(slot) => {
                    let pair = match slot {
                        ScoreSlot::Current => current,
                        ScoreSlot::High => high,
                    };
                    self.print_dec16(pair.lo, pair.hi);
                }
                TitleOp::Glyph(glyph) => {
                    self.output_char(glyph);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::text_line_addr;

    /// The script's shape, pinned so a reordered or dropped entry fails here and
    /// not only in the machine witness.
    #[test]
    fn the_script_has_the_shape_the_rom_has() {
        let strings = TITLE_OPS
            .iter()
            .filter(|op| matches!(op, TitleOp::String { .. }))
            .count();
        assert_eq!(strings, 24, "24 print_string calls in $6D8C");
        let numbers = TITLE_OPS
            .iter()
            .filter(|op| matches!(op, TitleOp::Number(_)))
            .count();
        assert_eq!(numbers, 2, "the current score, then the high score");
        assert_eq!(
            TITLE_OPS
                .iter()
                .filter(|op| matches!(op, TitleOp::Glyph(_)))
                .count(),
            1,
            "the bare comma at $6FBA"
        );
        assert_eq!(TITLE_OPS.len(), 27, "the 27 calls, in machine order");
        for op in TITLE_OPS {
            if let TitleOp::String { row, col, glyphs } = *op {
                assert!(
                    row < TEXT_ROWS && col < TEXT_COLS,
                    "cursor inside the table"
                );
                assert!(
                    u16::from(col) + glyphs.len() as u16 <= u16::from(TEXT_COLS),
                    "no string spills its row: a 41st character would land in the                      next band, and none of ROM's 24 asks for that"
                );
                assert!(!glyphs.is_empty() && glyphs.iter().all(|&b| b != 0 && b < 0x80));
            }
        }
    }

    /// The two things the script's order is load-bearing for.
    #[test]
    fn numbers_and_the_bare_comma_land_where_the_cursor_is() {
        let mut page = TextPage::new();
        page.print_title(Bcd16::ZERO, Bcd16::new(0x34, 0x12));
        let row = |n: u8| -> String {
            let base = text_line_addr(n);
            (0..TEXT_COLS)
                .map(|c| {
                    let v = page.byte(base + u16::from(c)).unwrap() & 0x7f;
                    char::from(v)
                })
                .collect()
        };
        assert_eq!(&row(3), "     SCORE:0         HIGH SCORE:1234    ");
        assert_eq!(&row(13), "KEYBOARD,  PRESSING  'D'  WILL MOVE  THE");
        // Filled rows read as inverse space; the fill is what makes them so.
        assert_eq!(row(2), " ".repeat(40).as_str());
        assert_eq!(
            page.byte(text_line_addr(2)),
            Some(TITLE_CLEAR_GLYPH),
            "a blank row is $A0, not $00"
        );
    }

    /// Nothing the script does can reach the 64 bytes no row covers.
    #[test]
    fn the_fill_and_the_script_stay_off_the_off_screen_bytes() {
        let mut page = TextPage::new();
        page.print_title(Bcd16::ZERO, Bcd16::ZERO);
        for band in 0..8u16 {
            for tail in 0..8u16 {
                let addr = 0x0478 + band * 0x80 + tail;
                assert_eq!(page.byte(addr), Some(0), "${addr:04X} is off-screen");
            }
        }
        assert!(page.print_dec16(0, 0).is_empty());
    }
}
