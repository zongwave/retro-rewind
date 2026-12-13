//! P74g: the scoreboard drawer **called the way the game calls it**.
//!
//! P74e put [`sabotage_domain::Screen::score_pass`] beside the machine's `do_draw_score`
//! (`$5C12-$5C9B`) and proved it inside a kill frame: the kill pays `+$19`, the score
//! pair moves, and the two digits that changed are the 13 page bytes that changed. That
//! is one frame, one score, one delta. This module drops the frame and calls the routine
//! itself — dark page, poked score, a return stub where a `jsr` would have left one — and
//! compares the **whole 8 KiB** for a sweep of scores instead of one, so the drawer's own
//! contract (nibble order, the leading-zero rule, the seven rows, the stride-8 table) is
//! pinned directly rather than inferred from a kill.
//!
//! What backs treating one `step()` as the routine: `$5C12` is one of the backend's
//! routine-level arms ([`crate::semantic_routines`]), and [`crate::routine_equiv_tests`]
//! pins that arm against the instruction stream of `generated.rs` for scores `0`, `1`,
//! `$99/$00`, `$99/$99`, `$FF/$FF` and three random seeds. The equivalence is pinned
//! **there**, not here; what is pinned here is the domain against that routine over the
//! input space.
//!
//! What stays out: every *caller* of the drawer. `increase_score`/`$5BB8` is modelled and
//! wired into the bomb frame (P74e), `reduce_score`/`$5BE6` (a shot costs one BCD unit)
//! and `init_game`/`$5CEC` (the opening digits) still have no page-carrying path, so their
//! page consequences are unmodelled even though the drawer they call is now pinned.

use crate::SemanticMachine;
use sabotage_domain::{
    Bcd16, Screen, SCORE_FIRST_COLUMN, SCORE_GLYPHS, SCORE_GLYPH_ROWS, SCORE_ROW_BASES,
};

/// The drawer's entry. One `step()` runs the whole routine (see the module header).
const DRAW_ENTRY: u16 = 0x5c12;
/// Where its `rts` lands. `Cpu::pull` increments `sp` **before** reading, so with
/// `sp = $FD` the caller's frame sits at `$01FE`/`$01FF`.
const RETURN_STUB: u16 = 0x0300;
const PULLED_RETURN: u16 = RETURN_STUB - 1;
/// The packed-BCD score pair: `$42EB` holds the two rightmost digits, `$42EC` the two
/// leftmost, and the routine copies them into its own `$5BE0`/`$5BE1`.
const SCORE_LO: u16 = 0x42eb;
const SCORE_HI: u16 = 0x42ec;
/// `number_glyphs`: ten digits at a **stride of eight**, seven bytes each.
const GLYPH_TABLE: u16 = 0x5c9d;
/// The stride the routine indexes with `X = digit * 8`.
const GLYPH_STRIDE: u16 = 8;
/// `$5CEC`: where the table stops being the table — `init_game`, the first byte after the
/// tenth digit's padding slot.
const ERASE_SEGMENT: u16 = 0x5cec;

/// Set the score, build the caller's return frame, park `pc` on the entry. **Leaves the
/// page alone**, which is what lets a test call the drawer a second time over the page
/// the first call left.
fn enter(m: &mut SemanticMachine, score: Bcd16) {
    m.poke(SCORE_LO, score.lo);
    m.poke(SCORE_HI, score.hi);
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    m.cpu.sp = 0xfd;
    m.poke(0x01fe, PULLED_RETURN as u8);
    m.poke(0x01ff, (PULLED_RETURN >> 8) as u8);
    m.cpu.pc = DRAW_ENTRY;
}

/// Dark the page, then call the drawer.
fn draw_once(m: &mut SemanticMachine, score: Bcd16) {
    for addr in 0x2000..0x4000u16 {
        m.poke(addr, 0);
    }
    enter(m, score);
    run(m);
}

/// Call the drawer again over whatever page the machine holds.
fn draw_again(m: &mut SemanticMachine, score: Bcd16) {
    enter(m, score);
    run(m);
}

/// Run the routine until its `rts` returns to the stub.
fn run(m: &mut SemanticMachine) {
    for _ in 0..8000 {
        if m.cpu.pc == RETURN_STUB {
            return;
        }
        m.step();
    }
    panic!("the drawer never returned: pc is ${:04X}", m.cpu.pc);
}

/// The page the machine holds.
fn machine_page(m: &SemanticMachine) -> Vec<u8> {
    (0x2000..0x4000u16).map(|addr| m.peek(addr)).collect()
}

/// The page the domain would hold after the same call.
fn domain_page(score: Bcd16) -> Screen {
    let mut screen = Screen::new();
    screen.score_pass(score);
    screen
}

/// Whole-page, byte-for-byte, nothing excused.
fn assert_pages_match(m: &SemanticMachine, domain: &Screen, context: &str) {
    let mismatched: Vec<String> = (0x2000..0x4000u16)
        .filter(|addr| m.peek(*addr) != domain.byte_at(*addr))
        .take(8)
        .map(|addr| {
            format!(
                "${addr:04X}: machine ${:02X}, domain ${:02X}",
                m.peek(addr),
                domain.byte_at(addr)
            )
        })
        .collect();
    assert!(
        mismatched.is_empty(),
        "{context}: page mismatch — {}",
        mismatched.join("; ")
    );
}

/// The lit page bytes, as addresses.
fn lit(m: &SemanticMachine) -> Vec<u16> {
    (0x2000..0x4000u16)
        .filter(|addr| m.peek(*addr) != 0)
        .collect()
}

#[test]
fn a_sweep_of_scores_draws_the_same_page_as_the_domain() {
    // Ten values per byte, chosen to cover the suppression boundary (0x00, a lone low
    // nibble, a lone high nibble), every digit pair the kill can produce, and the BCD
    // extremes. Nothing non-decimal: that case is its own test below.
    const VALUES: [u8; 10] = [0x00, 0x01, 0x09, 0x10, 0x19, 0x20, 0x42, 0x61, 0x90, 0x99];
    let mut m = SemanticMachine::new();
    let mut cases = 0;
    for &lo in &VALUES {
        for &hi in &VALUES {
            let score = Bcd16::new(lo, hi);
            draw_once(&mut m, score);
            assert_pages_match(
                &m,
                &domain_page(score),
                &format!("score ${hi:02X}${lo:02X}"),
            );
            cases += 1;
        }
    }
    assert_eq!(cases, 100, "the sweep is a product, not a fixed list");
    // The last case drew something, or the sweep compared two empty pages each time.
    assert!(!lit(&m).is_empty(), "the sweep left a dark page");
}

#[test]
fn the_leading_zero_rule_ladders_one_column_at_a_time() {
    // Each step of the ladder adds one drawn digit, and a score of zero is the one case
    // where the units digit is drawn anyway (`$5C49 CPY #$14` lets it through).
    let ladder: [(Bcd16, usize); 5] = [
        (Bcd16::new(0x00, 0x00), SCORE_GLYPH_ROWS),
        (Bcd16::new(0x01, 0x00), SCORE_GLYPH_ROWS),
        (Bcd16::new(0x10, 0x00), 2 * SCORE_GLYPH_ROWS),
        (Bcd16::new(0x00, 0x01), 3 * SCORE_GLYPH_ROWS),
        (Bcd16::new(0x00, 0x10), 4 * SCORE_GLYPH_ROWS),
    ];
    let mut m = SemanticMachine::new();
    for (score, expected) in ladder {
        draw_once(&mut m, score);
        assert_eq!(
            lit(&m).len(),
            expected,
            "score ${:02X}${:02X}: drawn bytes",
            score.hi,
            score.lo
        );
        assert_pages_match(
            &m,
            &domain_page(score),
            &format!("score ${:02X}${:02X}", score.hi, score.lo),
        );
    }
    // The bottom rung is one digit at the rightmost column, at every one of seven rows.
    draw_once(&mut m, Bcd16::ZERO);
    let units: u16 = u16::from(SCORE_FIRST_COLUMN) + 3;
    let mut expected: Vec<u16> = SCORE_ROW_BASES.iter().map(|base| base + units).collect();
    expected.sort_unstable();
    assert_eq!(lit(&m), expected, "a score of zero draws only its units");
    for (row, base) in SCORE_ROW_BASES.iter().enumerate() {
        assert_eq!(
            m.peek(base + units),
            SCORE_GLYPHS[row],
            "row {row} of the units digit"
        );
    }
}

#[test]
fn drawing_the_same_score_twice_leaves_a_dark_page() {
    // The claim P74e's erase story rests on, measured instead of asserted: no cross-call
    // state (`$5BE2` is cleared at every entry) and an XOR merge, so erasing is the same
    // entry with the same score rather than a second routine.
    let scores = [Bcd16::new(0x42, 0x09), Bcd16::new(0x99, 0x99), Bcd16::ZERO];
    let mut m = SemanticMachine::new();
    for score in scores {
        draw_once(&mut m, score);
        assert!(!lit(&m).is_empty(), "the first call drew nothing");
        draw_again(&mut m, score);
        let left = machine_page(&m)
            .into_iter()
            .filter(|byte| *byte != 0)
            .count();
        assert_eq!(
            left, 0,
            "the second call of ${:02X}${:02X} left {left} bytes on the page",
            score.hi, score.lo
        );
        let mut domain = domain_page(score);
        domain.score_pass(score);
        assert!(
            domain.page().iter().all(|byte| *byte == 0),
            "the domain's second call kept ${:02X}${:02X} on the page",
            score.hi,
            score.lo
        );
    }
}

#[test]
fn a_non_decimal_nibble_draws_whatever_ram_holds_at_the_stride() {
    // `X = digit * 8` with no bound, so a nibble past 9 reads past the ten digits — into
    // the code the game keeps right after the table (`$5CEC`, see `ERASE_SEGMENT`). The
    // machine has no contract here; the domain's `score_pass` panics instead (pinned in
    // the domain crate). What this pins is **how** the machine misbehaves, because the
    // domain's panic has to be justified by something other than a guess.
    let mut m = SemanticMachine::new();
    let score = Bcd16::new(0xa5, 0x00);
    draw_once(&mut m, score);
    let tens: u16 = u16::from(SCORE_FIRST_COLUMN) + 2;
    let units: u16 = u16::from(SCORE_FIRST_COLUMN) + 3;
    let index = 15 * GLYPH_STRIDE;
    assert!(
        GLYPH_TABLE + index + u16::try_from(SCORE_GLYPH_ROWS - 1).expect("seven rows")
            >= ERASE_SEGMENT,
        "the stride-15 read has to leave the table for this case to mean anything"
    );
    for (row, base) in SCORE_ROW_BASES.iter().enumerate() {
        let read = m.peek(GLYPH_TABLE + index + u16::try_from(row).expect("seven rows"));
        assert_eq!(
            m.peek(base + tens),
            read,
            "row {row} of the non-decimal digit"
        );
        assert_eq!(
            m.peek(base + units),
            SCORE_GLYPHS[5 * usize::from(GLYPH_STRIDE) + row],
            "row {row} of the units digit, which is a real digit and draws normally"
        );
    }
    assert_eq!(
        lit(&m).len(),
        2 * SCORE_GLYPH_ROWS,
        "one bogus digit and one real one, nothing else"
    );
}
