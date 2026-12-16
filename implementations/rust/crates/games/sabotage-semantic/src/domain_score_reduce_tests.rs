//! P75a: the scoreboard's **other** caller — `reduce_score` (`$5BE6-$5C11`) —
//! called the way the game calls it, plus the fire leg that now carries a page.
//!
//! P74g pinned the drawer (`do_draw_score`, `$5C12`) by calling it straight and
//! sweeping its input space. That left the two callers P74e could not put on a
//! page: `reduce_score` (a shot costs one BCD unit — `$5E7B`'s `JSR`) and
//! `init_game` (the opening digits). This module takes the first of them.
//!
//! `reduce_score` is not `increase_score` without the sign. It has a branch the
//! add never reaches: `$5C04 BCS` keeps the subtraction's result, and on a borrow
//! `$5C06-$5C0D` stores `$00/$00` **before** `$5C0E` draws. So the clamp is a page
//! event — a score below the subtrahend draws a zero scoreboard, not the negative
//! intermediate — and it is the part of this routine that a domain unit test read
//! off the disassembly could easily get wrong (draw the intermediate, then clamp,
//! and the bytes differ from what the machine leaves).
//!
//! One `step()` runs the whole routine because `$5BE6` is a routine-level arm of
//! [`crate::semantic_routines`], whose equivalence with the instruction stream of
//! `generated.rs` is pinned in [`crate::routine_equiv_tests`] (`entry: 0x5BE6`).
//! The equivalence is pinned **there**; what is pinned here is the domain's
//! [`reduce_score_with_screen`] against that routine over the input space.

use crate::SemanticMachine;
use sabotage_domain::{
    fire_shell_step, reduce_score_with_screen, x_pixel_mask, Bcd16, FireWorld, Screen, Shell,
    SCORE_FIRST_COLUMN, SCORE_ROW_BASES, SHELL_MUZZLE_ANGLE_TABLE, SHELL_MUZZLE_X_TABLE,
    SHELL_MUZZLE_Y_TABLE, SHELL_SLOTS,
};

/// The routine's entry. A `step()` runs it whole (see the module header).
const REDUCE_ENTRY: u16 = 0x5be6;
/// Where its `rts` lands. `Cpu::pull` increments `sp` **before** reading, so with
/// `sp = $FD` the caller's frame sits at `$01FE`/`$01FF`.
const RETURN_STUB: u16 = 0x0300;
const PULLED_RETURN: u16 = RETURN_STUB - 1;
/// The packed-BCD score pair: `$42EB` holds the two rightmost digits.
const SCORE_LO: u16 = 0x42eb;
/// `$42EC` holds the two leftmost.
const SCORE_HI: u16 = 0x42ec;
/// The rightmost drawn column (`$11` is the leftmost of the four). A function
/// rather than a `const`: `u16::from` is not const-callable here.
fn units_column() -> u16 {
    u16::from(SCORE_FIRST_COLUMN) + 3
}

/// The drawer's entry — used to seed a page the way a live frame leaves it.
const DRAW_ENTRY: u16 = 0x5c12;

/// Set the score and the subtrahend (A = low byte, X = high byte, per `$5BE6`/
/// `$5BE9`), build the caller's return frame, park `pc` on `entry`. **Leaves the
/// page alone**, so the caller decides what the erase starts from.
fn arm(m: &mut SemanticMachine, entry: u16, score: Bcd16, delta: Bcd16) {
    m.poke(SCORE_LO, score.lo);
    m.poke(SCORE_HI, score.hi);
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    m.cpu.d = false;
    m.cpu.a = delta.lo;
    m.cpu.x = delta.hi;
    m.cpu.sp = 0xfd;
    m.poke(0x01fe, PULLED_RETURN as u8);
    m.poke(0x01ff, (PULLED_RETURN >> 8) as u8);
    m.cpu.pc = entry;
}

/// Run the machine's own drawer over whatever page it holds. The seed is the
/// machine's, not the domain's — [`crate::routine_equiv_tests`] plus
/// [`crate::domain_score_draw_tests`] are what pin that drawer, so seeding with it
/// puts the **erase** under test without borrowing the answer from the domain.
fn draw_first(m: &mut SemanticMachine, score: Bcd16) {
    arm(m, DRAW_ENTRY, score, Bcd16::ZERO);
    run(m);
}

/// Subtract, from a page that does **not** hold the digits: both draws then show
/// on the page, which is the harsher comparison for the arithmetic.
fn reduce_from_dark(m: &mut SemanticMachine, score: Bcd16, delta: Bcd16) {
    for addr in 0x2000..0x4000u16 {
        m.poke(addr, 0);
    }
    arm(m, REDUCE_ENTRY, score, delta);
    run(m);
}

/// Subtract, from a page that already holds the digits — the state a live frame is
/// in, and the only one where `$5BEC` is really an erase.
fn reduce_from_live(m: &mut SemanticMachine, score: Bcd16, delta: Bcd16) {
    for addr in 0x2000..0x4000u16 {
        m.poke(addr, 0);
    }
    draw_first(m, score);
    arm(m, REDUCE_ENTRY, score, delta);
    run(m);
}

/// The domain page that matches [`reduce_from_live`]: the digits go on first, then
/// the routine's own two passes run.
fn domain_live(score: Bcd16, delta: Bcd16) -> (Screen, Bcd16) {
    let mut screen = Screen::new();
    screen.score_pass(score);
    let mut pair = score;
    reduce_score_with_screen(&mut screen, &mut pair, delta);
    (screen, pair)
}

/// Run the routine until its `rts` returns to the stub.
fn run(m: &mut SemanticMachine) {
    for _ in 0..12_000 {
        if m.cpu.pc == RETURN_STUB {
            return;
        }
        m.step();
    }
    panic!("reduce_score never returned: pc is ${:04X}", m.cpu.pc);
}

/// The score pair the machine holds.
fn machine_score(m: &SemanticMachine) -> Bcd16 {
    Bcd16::new(m.peek(SCORE_LO), m.peek(SCORE_HI))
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

/// Decimal BCD bytes for the sweeps: `$00` (the clamp's neighbour), a lone low
/// nibble, a lone high nibble, the fire leg's usual values and the BCD extremes.
const VALUES: [u8; 10] = [0x00, 0x01, 0x09, 0x10, 0x19, 0x20, 0x34, 0x42, 0x90, 0x99];

#[test]
fn a_sweep_of_subtractions_redraws_the_same_page_as_the_domain() {
    // One hundred scores minus one BCD unit, each compared over the whole 8 KiB.
    // The pair is part of the comparison: a routine that clamped the pair but drew
    // something else (or drew before clamping) would fail on the page even if the
    // clamped pair alone looked right.
    let mut m = SemanticMachine::new();
    let mut cases = 0;
    for &lo in &VALUES {
        for &hi in &VALUES {
            let score = Bcd16::new(lo, hi);
            let delta = Bcd16::new(1, 0);
            reduce_from_live(&mut m, score, delta);
            let (screen, pair) = domain_live(score, delta);
            assert_pages_match(&m, &screen, &format!("${hi:02X}${lo:02X} minus $00$01"));
            assert_eq!(
                machine_score(&m),
                pair,
                "${hi:02X}${lo:02X} minus $00$01: score pair"
            );
            cases += 1;
        }
    }
    assert_eq!(cases, 100, "the sweep is a product, not a fixed list");
    assert!(!lit(&m).is_empty(), "the sweep left a dark page");
}

#[test]
fn a_sweep_of_subtrahends_redraws_the_same_page_as_the_domain() {
    // The other axis: one score, every subtrahend. Most of these borrow, so the
    // clamp branch is the one under test, and a borrowed pair that still drew its
    // intermediate would show up here as a lit page against the domain's zeros.
    let mut m = SemanticMachine::new();
    let score = Bcd16::new(0x34, 0x12);
    let mut cases = 0;
    for &lo in &VALUES {
        for &hi in &VALUES {
            let delta = Bcd16::new(lo, hi);
            reduce_from_live(&mut m, score, delta);
            let (screen, pair) = domain_live(score, delta);
            assert_pages_match(&m, &screen, &format!("$12$34 minus ${hi:02X}${lo:02X}"));
            assert_eq!(
                machine_score(&m),
                pair,
                "$12$34 minus ${hi:02X}${lo:02X}: score pair"
            );
            cases += 1;
        }
    }
    assert_eq!(cases, 100, "the sweep is a product, not a fixed list");
}

#[test]
fn a_borrow_draws_a_zero_scoreboard_not_the_intermediate() {
    // `$5C04 BCS` / `$5C06-$5C0D`: when the subtraction borrows the pair becomes
    // $00/$00 and `$5C0E` draws *that*. The zero score is the one case the drawer's
    // leading-zero rule lets through its units digit, so the page a borrowed reduce
    // leaves is exactly seven bytes — one per scoreboard row — in the units column.
    // A machine that drew the intermediate (`$99$99 - $00$01` before the clamp
    // branch, say) or that clamped after the draw leaves something else.
    let cases: [(Bcd16, Bcd16); 4] = [
        (Bcd16::ZERO, Bcd16::new(1, 0)),
        (Bcd16::new(1, 0), Bcd16::new(2, 0)),
        (Bcd16::new(0x10, 0x00), Bcd16::new(0x11, 0x00)),
        (Bcd16::new(0x34, 0x12), Bcd16::new(0x99, 0x99)),
    ];
    let mut m = SemanticMachine::new();
    for (score, delta) in cases {
        reduce_from_live(&mut m, score, delta);
        assert_eq!(
            machine_score(&m),
            Bcd16::ZERO,
            "${:02X}${:02X} minus ${:02X}${:02X}: the pair clamps",
            score.hi,
            score.lo,
            delta.hi,
            delta.lo
        );
        let mut expected: Vec<u16> = SCORE_ROW_BASES
            .iter()
            .map(|base| base + units_column())
            .collect();
        expected.sort_unstable();
        assert_eq!(
            lit(&m),
            expected,
            "${:02X}${:02X} minus ${:02X}${:02X}: a clamped score draws only its units",
            score.hi,
            score.lo,
            delta.hi,
            delta.lo
        );
        assert_pages_match(
            &m,
            &domain_live(score, delta).0,
            &format!(
                "${:02X}${:02X} minus ${:02X}${:02X}",
                score.hi, score.lo, delta.hi, delta.lo
            ),
        );
    }
}

#[test]
fn a_zero_subtrahend_still_draws_twice_so_the_page_nets_out() {
    // Two draws of the same value over an XOR merge is nothing: the routine always
    // pays `$5BEC` and `$5C0E`, so subtracting zero leaves the page as it found it.
    // Starting from a dark page that means a dark page; the point is it is dark
    // *because* the digits went on and came back off, not because nothing ran.
    let mut m = SemanticMachine::new();
    for score in [Bcd16::new(0x34, 0x12), Bcd16::ZERO, Bcd16::new(0x99, 0x99)] {
        reduce_from_dark(&mut m, score, Bcd16::ZERO);
        assert_eq!(
            lit(&m),
            Vec::<u16>::new(),
            "${:02X}${:02X} minus nothing: the two draws cancel",
            score.hi,
            score.lo
        );
        assert_eq!(machine_score(&m), score, "subtracting zero keeps the pair");
    }
}

#[test]
fn the_fire_leg_pays_its_scoreboard_through_a_page_it_is_given() {
    // The wiring, not just the arithmetic: `fire_shell_step` with `screen:
    // Some(..)` runs `$5E7B`'s `JSR $5BE6`, whose two draws have to land on the
    // caller's page. Seed the page with the **old** digits, so the erase is doing
    // real work, and check what a shot leaves.
    //
    // P75b changed the expected answer here, and the change is the point: the same
    // routine also XORs its one-pixel muzzle flash at `$5E5B-$5E67`, so a shot's
    // page is the new digits **plus** that pixel. The flash is predicted from the
    // muzzle tables, the row table and the mask law — not by calling
    // `muzzle_flash_pass`, which would make the test predict itself.
    // Then fire again: two shots in a row is the chain the scoreboard actually
    // lives through, and at an unchanged angle the second flash erases the first.
    let mut screen = Screen::new();
    let mut score = Bcd16::new(0x34, 0x12);
    let mut rng = 0xabcdu16;
    let mut sound = [0xffu8, 0x00];
    let mut shells = [Shell::default(); SHELL_SLOTS];
    let mut fire = |screen: &mut Screen, score: &mut Bcd16| {
        assert!(
            fire_shell_step(&mut FireWorld {
                shells: &mut shells,
                gun_angle: 0x20,
                exploding_gun_counter: 0,
                rng: &mut rng,
                score,
                screen: Some(screen),
                sound: &mut sound,
            }),
            "a frame with a free slot and a live gun fires"
        );
    };

    screen.score_pass(score);
    let mut before = Screen::new();
    before.score_pass(score);
    assert_eq!(
        lit_screen(&screen),
        lit_screen(&before),
        "the seed drew the old digits"
    );

    fire(&mut screen, &mut score);
    assert_eq!(score, Bcd16::new(0x33, 0x12), "a shot costs one BCD unit");
    let entry = usize::from(SHELL_MUZZLE_ANGLE_TABLE[0x20]);
    let flash_x = u16::from(SHELL_MUZZLE_X_TABLE[entry]);
    let flash_y = SHELL_MUZZLE_Y_TABLE[entry];
    let flash_addr = Screen::pixel_addr(flash_y, flash_x);
    let mut expected = Screen::new();
    expected.score_pass(score);
    expected.xor_draw(flash_addr, &[x_pixel_mask(flash_x)]);
    assert_eq!(
        screen.page(),
        expected.page(),
        "one shot leaves the new digits and the muzzle pixel, and nothing else"
    );

    fire(&mut screen, &mut score);
    assert_eq!(
        score,
        Bcd16::new(0x32, 0x12),
        "the second shot costs one again"
    );
    let mut expected = Screen::new();
    expected.score_pass(score);
    assert_eq!(
        screen.page(),
        expected.page(),
        "two shots in a row leave the second frame's digits, not their XOR, and the second flash at the same muzzle erases the first"
    );
}

#[test]
fn a_shot_that_launches_nothing_draws_nothing() {
    // Both early returns sit **ahead** of `$5E7B`, so a frame that allocates no
    // shell pays no scoreboard: the gun-destroy timer (`$42E8` nonzero) and a full
    // board each leave the page and the pair untouched. The draws are inside the
    // routine, not in its caller — which is what makes the pair "the shot costs
    // one" rather than "every frame costs one".
    let score = Bcd16::new(0x34, 0x12);
    let mut expected = Screen::new();
    expected.score_pass(score);

    // Gate 1: `$5DEA-$5DED` — the gun is exploding.
    let mut gated = Screen::new();
    gated.score_pass(score);
    let mut pair = score;
    let mut shells = [Shell::default(); SHELL_SLOTS];
    assert!(
        !fire_shell_step(&mut FireWorld {
            shells: &mut shells,
            gun_angle: 0x20,
            exploding_gun_counter: 1,
            rng: &mut 0xabcd,
            score: &mut pair,
            screen: Some(&mut gated),
            sound: &mut [0xff, 0x00],
        }),
        "the gun-destroy timer gates the routine off"
    );
    assert_eq!(gated.page(), expected.page(), "a gated frame draws nothing");
    assert_eq!(pair, score, "and pays nothing");

    // Gate 2: `$5DEF-$5DFD` — every slot is live, so the find loop finds nothing.
    let mut live = [Shell::default(); SHELL_SLOTS];
    for shell in live.iter_mut() {
        shell.active = 1;
    }
    let mut full = Screen::new();
    full.score_pass(score);
    let mut pair = score;
    assert!(
        !fire_shell_step(&mut FireWorld {
            shells: &mut live,
            gun_angle: 0x20,
            exploding_gun_counter: 0,
            rng: &mut 0xabcd,
            score: &mut pair,
            screen: Some(&mut full),
            sound: &mut [0xff, 0x00],
        }),
        "a full board allocates nothing"
    );
    assert_eq!(full.page(), expected.page(), "a full board draws nothing");
    assert_eq!(pair, score, "and pays nothing");
}

/// The lit addresses of a domain page.
fn lit_screen(screen: &Screen) -> Vec<usize> {
    screen
        .page()
        .iter()
        .enumerate()
        .filter(|(_, byte)| **byte != 0)
        .map(|(index, _)| index)
        .collect()
}

/// 【P219a】witness for the score scratch span `$5BE0..$5BE5` the fused layer just
/// adopted. Three lenses, none of them covered by the sweeps above:
/// 1. **Law** — each constant equals the literal the listing spells, the pairs are
///    adjacent, and `$5BE3` is a real gap (zero references in the listing, three
///    bytes past the shift pair's head — asserted here as the distance law).
/// 2. **Band** — the span sits in the code-free gap [`crate::data::CODE_RANGES`]
///    leaves between `increase_score` and the drawer's tail (half-open ranges, so
///    `hi == SCORE_SHIFT_LO` and `lo == SCORE_DELTA_HI + 1` are *allowed* touching).
/// 3. **Machine content** — the delta pair really parks the callers' `A`/`X`
///    (increase parks `$19/$01` and adds it in decimal), the drawer really drains
///    the shift pair to zero, and the latch really latches: a score of `0x0000`
///    leaves `$5BE2 == 0`, a score of `0x0020` leaves `$5BE2 == 1`.
#[test]
fn the_score_scratch_span_is_the_five_cells_and_one_gap_the_routines_share() {
    // Lens 1: literals and adjacency.
    assert_eq!(crate::ram_map::SCORE_SHIFT_LO, 0x5be0, "shift pair head");
    assert_eq!(
        crate::ram_map::SCORE_SHIFT_HI,
        0x5be1,
        "shift pair is adjacent"
    );
    assert_eq!(
        crate::ram_map::SCORE_SIGNIFICANT,
        0x5be2,
        "latch after the pair"
    );
    assert_eq!(
        crate::ram_map::SCORE_DELTA_LO,
        0x5be4,
        "delta pair past the gap"
    );
    assert_eq!(
        crate::ram_map::SCORE_DELTA_HI,
        0x5be5,
        "delta pair is adjacent"
    );
    assert_eq!(
        crate::ram_map::SCORE_DELTA_LO,
        crate::ram_map::SCORE_SHIFT_LO + 4,
        "$5BE3 between the pairs is the byte the listing never mentions"
    );
    // Lens 2: no code range claims any byte of $5BE0..=$5BE5.
    for &(lo, hi) in crate::data::CODE_RANGES {
        assert!(
            u32::from(hi) <= u32::from(crate::ram_map::SCORE_SHIFT_LO)
                || u32::from(lo) > u32::from(crate::ram_map::SCORE_DELTA_HI),
            "code range ${lo:04X}..${hi:04X} overlaps the score scratch span"
        );
    }
    // Lens 3a: the delta pair parks A/X — run `increase_score` ($5BB8) with the
    // machine's own entry and read the scratch back.
    let mut m = SemanticMachine::new();
    let score = Bcd16::new(0x00, 0x00);
    let delta = Bcd16::new(0x19, 0x01);
    arm(&mut m, 0x5bb8, score, delta);
    run(&mut m);
    assert_eq!(m.peek(crate::ram_map::SCORE_DELTA_LO), 0x19, "A parked");
    assert_eq!(m.peek(crate::ram_map::SCORE_DELTA_HI), 0x01, "X parked");
    assert_eq!(machine_score(&m), Bcd16::new(0x19, 0x01), "decimal add");
    // Lens 3b: the drawer drains the shift pair and the latch separates
    // "all zeros" from "first significant digit".
    let mut m = SemanticMachine::new();
    draw_first(&mut m, Bcd16::new(0x00, 0x00));
    assert_eq!(
        m.peek(crate::ram_map::SCORE_SHIFT_LO),
        0x00,
        "pair drained (lo)"
    );
    assert_eq!(
        m.peek(crate::ram_map::SCORE_SHIFT_HI),
        0x00,
        "pair drained (hi)"
    );
    assert_eq!(
        m.peek(crate::ram_map::SCORE_SIGNIFICANT),
        0x00,
        "zero score never latches"
    );
    draw_first(&mut m, Bcd16::new(0x20, 0x00));
    assert_eq!(
        m.peek(crate::ram_map::SCORE_SHIFT_LO),
        0x00,
        "pair drained again"
    );
    assert_eq!(
        m.peek(crate::ram_map::SCORE_SIGNIFICANT),
        0x01,
        "a '2' is significant"
    );
}
