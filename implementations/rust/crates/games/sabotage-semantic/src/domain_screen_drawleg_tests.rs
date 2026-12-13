//! P74a: the bomb drawer's merge leg `$6A87-$6B1C`, pinned against the domain's
//! own [`Screen`].
//!
//! P72a put the page in the domain and P72b/P73a proved the **read** side — the
//! shell probe's address law over every natural call. What was never asked is the
//! other half of "the page is domain state": **who writes the bytes**. P73a made
//! it urgent — it proved rows 160-191 are real table rows that 43 natural gate
//! openings sit on, and a reader has to know who may put a byte down there.
//!
//! The answer this module pins is the bomb's two-pass draw (`$69D6` calls
//! `jsr $6A87` twice per slot), whose shared body is `$6A87-$6B1C`:
//!
//! - one call merges a **2 columns x 4 rows** sprite: `$6A89 sta $79` with `#$04`,
//!   each iteration takes the line address from the same `$4D5E/$4E1E` pair the
//!   probe reads, XORs `$6BCE,X` at `Y` and `$6BCF,X` at `Y+1`, and `$6A9C inc $77`
//!   — 8 bytes over 4 **consecutive** rows, `$77` leaving one row past the last;
//! - contact is `$6AA7 cmp $6BCE,X` on the **stored** byte, whole and unmasked:
//!   contact means `page[addr] != 0`, colour bit included, so it is *not* the
//!   `$5460` gate's `& $7F` test and the two must not be merged;
//! - `$6AC9`/`$6ACF` + `$6AD2 sta $7C` leave the contacting **sprite** byte in
//!   `$7C`, which is how a right-column contact is distinguishable from a
//!   left-column one;
//! - `$6AD4 lda $7F / beq $6B1C` is the arm, and the caller keeps `$7F` as a
//!   **pass** indicator (`$69DB` zeroes it for the erase pass, `$6A01 inc $7F`
//!   before the draw pass, `$6A15 dec $7F` after), so `$81` can only be raised by
//!   the draw pass — the same zero page the shell routine at `$5F2B` uses for a
//!   row;
//! - armed, the leg scans a **5-byte-stride, 8-slot** window at `$42F5`
//!   (`$6B11 adc #$05`, `$6B14 cpx #$28`) for a record whose `$42F8` row equals
//!   `$77` — which `$6A9C` has already incremented, so the scan compares against
//!   **the row after the one it drew** — whose `$4EDE[$42F6]` column equals the
//!   contacted column `$7B`, and whose `$4FF6[$42F6]` pixel **mask overlaps the
//!   sprite byte** (`$6AF8 lda $4FF6,Y / $6AFB and $7C / beq`): a third gate, and
//!   the reason a right-column sprite byte of `$80` can never kill anything. On a
//!   hit it zeroes `$431D,X` and `$6B51,$76`, calls `$6B1D` (the bomb's own
//!   shrapnel-plus-score tail, so the `6/0` pair and the `+$19` have a caller
//!   outside `$5EAC`), and then **keeps drawing** the rest of the sprite through
//!   `$6B18/$6B1A`'s `rts` back into the loop.
//!
//! # How this is run, and the trap that cost a session
//!
//! `generated.rs` has an arm for every instruction of the leg, but the backend
//! owns `$6A87` at the *routine* layer: `semantic_routines::dispatch` maps it to
//! the fused `draw_bomb` (and `$6AC9`/`$6ACF`, `$6B1D` with it), so **one**
//! [`SemanticMachine::step`] runs the whole leg including its `rts`. Entering at
//! `$6A87` and stepping while watching for `$6AC8`/`$6B1C` therefore never sees
//! either: the `rts` pops whatever the caller's frame held and pc wanders into
//! `$0000`. So the whole-call cases below push a return stub the way a `jsr`
//! would — `mos6502-core::Cpu::pull` increments `sp` **before** reading, so with
//! `sp = $FD` the address lives at `$01FE`/`$01FF`, not `$01FD`/`$01FE` — and
//! stop at that stub. The instruction-level cases (row-offset, loop shape, the
//! contact `rts`) enter at the **loop head `$6A90`** with `$78`/`$79` as the
//! prologue leaves them, where no fused arm matches and `generated::dispatch`
//! steps the leg one instruction at a time.
//!
//! What stays out: this is the machine's leg, not a domain entry point — nothing
//! here wires `clock::tick`; no claim is made about who owns the `$42F5` window's
//! 5-byte stride (the shell records are 9 bytes wide, so the scan's table is an
//! open attribution); the shrapnel body the tail pushes is P70b's, not this
//! batch's; and no claim is made that a bomb is ever drawn at a row the probe
//! could not reach for real.

use crate::SemanticMachine;
use sabotage_domain::{hires_line, rules, Screen};

/// The leg's entry, as `$69F4`/`$6A0F` call it: `A` unused, `X` = an index into
/// the cursor table at `$6BC7`, `Y` = the left column, `$77` = the top row. The
/// backend runs this address as one fused routine.
const MERGE_ENTRY: u16 = 0x6a87;
/// The merge loop's head — the entry for instruction-level cases, past the fused
/// arm's reach.
const LOOP_HEAD: u16 = 0x6a90;
/// `cpy $77`: the row compare, where `$77` can be read directly against the row
/// whose byte was just merged.
const ROW_COMPARE: u16 = 0x6aea;
/// `rts` of the merge loop: reached from the loop head when the sprite is done.
const LOOP_RTS: u16 = 0x6ac8;
/// `rts` of the contact leg after `$6AD2`: reaching it from the loop head means
/// this iteration found contact.
const CONTACT_RTS: u16 = 0x6b1c;
/// Where the leg's `rts` is sent: a stub `jsr` would have produced. `$0300` is
/// plain RAM, outside every code range, and the harness never executes it.
const RETURN_STUB: u16 = 0x0300;
/// Value pulled by `rts` before its `pc + 1`.
const PULLED_RETURN: u16 = RETURN_STUB - 1;
/// A value the boot sprite tables never contain, written to `$7C` at entry so a
/// call that never contacted is distinguishable from one that did.
const CONTACT_CANARY: u8 = 0xee;
const CURSOR_TABLE: u16 = 0x6bc7;
const SPRITE_BYTES: u16 = 0x6bce;
const RECORD_BASE: u16 = 0x42f5;
const RECORD_STRIDE: u16 = 5;
const RECORD_SLOTS: u16 = 8;
/// The parallel table the kill zeroes (`$6B01 sta $431D,X`).
const RECORD_KILL: u16 = 0x431d;
/// `$6B51,X` — the bomb slot's pending image, cleared by the same kill.
const BOMB_PENDING: u16 = 0x6b51;
/// `$6CD5:$6CD6`, the sound pair the tail writes at `$6B22`/`$6B29`.
const SOUND_PAIR: u16 = 0x6cd5;
/// `$6CD7`, the caller's active-bomb count: the leg must not touch it.
const BOMB_COUNT: u16 = 0x6cd7;
const SCORE_LO: u16 = 0x42eb;
const SCORE_HI: u16 = 0x42ec;
/// `$6A89 sta $79` with `#$04`: the merge is four rows tall.
const SPRITE_ROWS: u16 = 4;

/// One call of the leg, in the shape the bomb routine issues it.
#[derive(Clone, Copy, Debug)]
struct Draw {
    /// `$77` at entry — the sprite's top row.
    row: u8,
    /// `Y` at entry — the sprite's left column (a page byte offset, 1..=40).
    col: u8,
    /// `X` at entry — an index into `$6BC7`, whose entry becomes the `$78` cursor.
    seed: u8,
    /// `$7F` at entry: 0 = erase pass, non-zero = draw pass (`$6A01 inc $7F`).
    arm: u8,
}

impl Draw {
    /// A draw pass (`$7F = 1`) at `(row, col)` with the first sprite.
    const fn draw_pass(row: u8, col: u8) -> Self {
        Self {
            row,
            col,
            seed: 0,
            arm: 1,
        }
    }

    /// The same call on the erase pass (`$7F = 0`, as `$69DB` leaves it).
    const fn erase(row: u8, col: u8) -> Self {
        Self {
            arm: 0,
            ..Self::draw_pass(row, col)
        }
    }
}

fn boot() -> SemanticMachine {
    let mut m = SemanticMachine::new();
    // The page boots dark, like the game's own init leaves it.
    for addr in 0x2000..0x4000u16 {
        m.poke(addr, 0);
    }
    m
}

/// The `$78` cursor the prologue loads for `seed`: `$6BC7,X`.
fn cursor(m: &SemanticMachine, seed: u8) -> u16 {
    u16::from(m.peek(CURSOR_TABLE + u16::from(seed)))
}

/// Zero page and registers as the caller leaves them, plus the canary.
fn set_up(m: &mut SemanticMachine, d: &Draw) {
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    m.poke(0x77, d.row);
    m.poke(0x76, 0);
    m.poke(0x7f, d.arm);
    // $69E1 clears the flag per slot before each pass; a stale 1 would let a
    // no-contact call look like a contact.
    m.poke(0x81, 0);
    m.poke(0x7c, CONTACT_CANARY);
    let base = cursor(m, d.seed);
    for off in 0..SPRITE_ROWS * 2 {
        assert_ne!(
            m.peek(SPRITE_BYTES + base + off),
            CONTACT_CANARY,
            "the canary must not collide with sprite byte {off} of cursor {base}"
        );
    }
    m.cpu.x = d.seed;
    m.cpu.y = d.col;
    // The leg's rts lands on the stub. Cpu::pull increments sp first, so with
    // sp = $FD the frame it reads is $01FE (lo) and $01FF (hi).
    m.cpu.sp = 0xfd;
    m.poke(0x01fe, PULLED_RETURN as u8);
    m.poke(0x01ff, (PULLED_RETURN >> 8) as u8);
}

/// Enter the leg the way `$69F4`/`$6A0F` call it: one fused step, then `rts`.
fn enter_call(m: &mut SemanticMachine, d: &Draw) {
    set_up(m, d);
    m.cpu.pc = MERGE_ENTRY;
}

/// Enter the merge loop itself, replaying the prologue's two stores so the
/// instruction stream (`generated::dispatch`) can be walked one arm at a time.
fn enter_loop(m: &mut SemanticMachine, d: &Draw) {
    set_up(m, d);
    m.poke(0x79, SPRITE_ROWS as u8);
    m.poke(0x78, cursor(m, d.seed) as u8);
    m.cpu.pc = LOOP_HEAD;
}

/// Step until the leg's `rts` returns to the stub. Returns the step count, which
/// is 1 through [`MERGE_ENTRY`] (the fused routine) and tens through
/// [`LOOP_HEAD`].
fn run(m: &mut SemanticMachine) -> u32 {
    step_until(m, RETURN_STUB, 8000)
}

fn step_until(m: &mut SemanticMachine, target: u16, cap: u32) -> u32 {
    let mut steps = 0u32;
    while m.cpu.pc != target {
        m.step();
        steps += 1;
        assert!(
            steps < cap,
            "never reached ${target:04X} within {cap} steps; pc is ${:04X}",
            m.cpu.pc
        );
    }
    steps
}

/// Whether this call went through `$6AC9`/`$6ACF` at all: `$6AD2 sta $7C` runs
/// before the `$7F` arm, so this reads contact alone, on either pass.
fn contacted(m: &SemanticMachine) -> bool {
    m.peek(0x7c) != CONTACT_CANARY
}

/// `(row offset, column offset) -> page address`: the same line table the probe
/// reads, plus the contacted column.
fn byte_addr(row: u8, row_off: u16, col: u16) -> u16 {
    hires_line(u8::try_from(u16::from(row) + row_off).expect("the fixture stays inside the table"))
        + col
}

/// The sprite bytes the boot ROM ships for `cursor`, as `(even, odd)` per row.
fn sprite(m: &SemanticMachine, cursor: u16, row_off: u16) -> (u8, u8) {
    let at = SPRITE_BYTES + cursor + row_off * 2;
    (m.peek(at), m.peek(at + 1))
}

/// Light the page byte the sprite's `row_off`/`side` byte is about to be XORed
/// onto, so that byte is a contact. `0` would leave the page dark there.
fn light(m: &mut SemanticMachine, d: &Draw, row_off: u16, side: u16, value: u8) {
    let col = u16::from(d.col) + side;
    m.poke(byte_addr(d.row, row_off, col), value);
}

/// The page byte the leg must leave at `row_off`/`side`, from what was there.
fn merged(m: &SemanticMachine, d: &Draw, initial: u8, row_off: u16, side: u16) -> u8 {
    let (even, odd) = sprite(m, cursor(m, d.seed), row_off);
    [even, odd][usize::from(side != 0)] ^ initial
}

/// The record window's `slot` as an offset from [`RECORD_BASE`].
fn record_at(slot: u16, field: u16) -> u16 {
    RECORD_BASE + slot * RECORD_STRIDE + field
}

/// The `$431D` twin of `slot`.
fn kill_at(slot: u16) -> u16 {
    RECORD_KILL + slot * RECORD_STRIDE
}

/// The pixel at bit `bit` of `column`: `$4EDE` resolves it back to `column` and
/// `$4FF6` gives `1 << bit`, which is what `$6AFB and $7C` then tests.
fn pixel_in_column(column: u8, bit: u16) -> u8 {
    let pixel = (u16::from(column) - 1) * 7 + bit;
    assert!(pixel < 256, "the record's pixel field is a byte");
    assert_eq!(rules::x_pixel_to_column(pixel), column);
    assert_eq!(rules::x_pixel_mask(pixel), 1 << bit);
    u8::try_from(pixel).expect("checked above")
}

/// An active record on `row` with pixel `pixel`, and its `$431D` byte set so a
/// kill is observable.
fn arm_record(m: &mut SemanticMachine, slot: u16, row: u8, pixel: u8) {
    m.poke(record_at(slot, 0), 0xff);
    m.poke(record_at(slot, 1), pixel);
    m.poke(record_at(slot, 3), row);
    m.poke(kill_at(slot), 0xff);
}

/// A pixel in `column` whose `$4FF6` mask overlaps `sprite_byte`, so the third
/// gate can pass. `None` when no bit of the sprite byte is a pixel bit at all.
fn overlapping_pixel(column: u8, sprite_byte: u8) -> Option<u8> {
    (0..7u16)
        .find(|bit| sprite_byte & (1 << bit) != 0)
        .map(|bit| pixel_in_column(column, bit))
}

#[test]
fn one_call_draws_two_columns_on_four_consecutive_rows() {
    let mut m = boot();
    enter_call(&mut m, &Draw::draw_pass(30, 10));
    let steps = run(&mut m);
    assert_eq!(
        steps, 1,
        "the backend owns $6A87 as a fused routine (semantic_routines::draw_bomb), \
         so the whole leg is one step"
    );
    let base = cursor(&m, 0);
    assert_eq!(m.peek(0x79), 0, "$79 counted the four rows down to zero");
    assert_eq!(m.peek(0x77), 34, "$77 left one row past the last row drawn");
    assert_eq!(
        u16::from(m.peek(0x78)),
        base + SPRITE_ROWS * 2,
        "$78 advanced two sprite bytes per row and left past the sprite"
    );
    assert!(!contacted(&m), "a dark page holds no contact");
    for row_off in 0..SPRITE_ROWS {
        for side in 0..2u16 {
            let col = 10 + side;
            assert_eq!(
                m.peek(byte_addr(30, row_off, col)),
                merged(&m, &Draw::draw_pass(30, 10), 0, row_off, side),
                "row +{row_off} column {col}"
            );
        }
    }
    // Nothing outside the 8 bytes moved: the sprite is 2 wide, not a full line.
    for row_off in 0..SPRITE_ROWS {
        for col in 1u16..=40 {
            let lit = m.peek(byte_addr(30, row_off, col)) != 0;
            assert_eq!(lit, (10..=11).contains(&col), "row +{row_off} col {col}");
        }
    }
}

#[test]
fn the_machines_page_is_the_domains_xor_draw_byte_for_byte() {
    // Same sprite, same addresses, both sides: the domain reaches the page
    // through hires_line + the column it is handed, the machine through
    // $4D5E/$4E1E + Y.
    let mut m = boot();
    let d = Draw::draw_pass(70, 5);
    enter_call(&mut m, &d);
    run(&mut m);
    let base = cursor(&m, d.seed);
    let mut screen = Screen::new();
    for row_off in 0..SPRITE_ROWS {
        for side in 0..2u16 {
            let (even, odd) = sprite(&m, base, row_off);
            let byte = [even, odd][usize::from(side != 0)];
            let addr = byte_addr(d.row, row_off, u16::from(d.col) + side);
            // Dark page, so neither byte is a contact: xor_draw must say false.
            assert!(
                !screen.xor_draw(addr, &[byte]),
                "row +{row_off} side {side} lit a contact the dark page cannot"
            );
        }
    }
    for addr in 0x2000..0x4000u16 {
        assert_eq!(
            m.peek(addr),
            screen.byte_at(addr),
            "page byte ${addr:04X}: machine and domain disagree"
        );
    }
}

#[test]
fn erase_and_draw_write_the_same_bytes_only_the_flag_differs() {
    // The two passes the bomb routine issues ($69F4 with $7F = 0, $6A0F with
    // $7F = 1) run the same XOR: a second call over its own output erases it.
    let mut m = boot();
    enter_call(&mut m, &Draw::erase(30, 10));
    run(&mut m);
    assert!(!contacted(&m), "a dark page is not a contact");
    let after_erase: Vec<u8> = (0x2000..0x4000u16).map(|a| m.peek(a)).collect();

    let mut m2 = boot();
    enter_call(&mut m2, &Draw::draw_pass(30, 10));
    run(&mut m2);
    let after_draw: Vec<u8> = (0x2000..0x4000u16).map(|a| m2.peek(a)).collect();
    assert_eq!(after_erase, after_draw, "the two passes are the same XOR");
    assert_eq!(m2.peek(0x81), 0, "a clean draw raises no flag");

    // Drawing the same sprite onto its own output: every byte was lit, so every
    // byte is a contact, the page goes dark, and the flag goes up.
    enter_call(&mut m2, &Draw::draw_pass(30, 10));
    run(&mut m2);
    assert!(contacted(&m2), "drawing onto a lit byte is a contact");
    assert_eq!(m2.peek(0x81), 1, "on the draw pass that contact raises $81");
    assert!(
        (0x2000..0x4000u16).all(|a| m2.peek(a) == 0),
        "the leg is its own eraser"
    );
}

#[test]
fn contact_is_the_page_byte_being_nonzero_including_bit_seven() {
    // $6AA7 cmp $6BCE,X compares the stored byte whole: stored = page ^ sprite,
    // so contact <=> page != 0, and a colour-only page byte counts.
    for page_byte in [0x00u8, 0x01, 0x02, 0x40, 0x80, 0x81, 0x3c, 0xff] {
        let mut m = boot();
        let d = Draw::draw_pass(20, 10);
        light(&mut m, &d, 0, 0, page_byte);
        let expected = merged(&m, &d, page_byte, 0, 0);
        enter_call(&mut m, &d);
        run(&mut m);
        let contact = page_byte != 0;
        assert_eq!(
            contacted(&m),
            contact,
            "page byte {page_byte:#04X} against sprite byte {:#04X} left {:#04X}",
            m.peek(SPRITE_BYTES + cursor(&m, 0)),
            expected
        );
        assert_eq!(
            m.peek(0x81),
            u8::from(contact),
            "page byte {page_byte:#04X}"
        );
        if contact {
            assert_eq!(
                m.peek(0x7c),
                m.peek(SPRITE_BYTES + cursor(&m, 0)),
                "$7C must hold the sprite byte that contacted, not the page byte \
                 {page_byte:#04X}"
            );
        }
    }
}

#[test]
fn a_colour_only_page_byte_contacts_though_no_pixel_mask_would_see_it() {
    // The contrast with the $5460 gate, asserted rather than narrated: the mask
    // the probe and the $5460 family use says "dark", the drawer's cmp says
    // "contact".
    let mut m = boot();
    let d = Draw::draw_pass(20, 10);
    let addr = byte_addr(d.row, 0, u16::from(d.col));
    m.poke(addr, 0x80);
    assert!(
        !Screen::from_page(&(0x2000..0x4000u16).map(|a| m.peek(a)).collect::<Vec<u8>>())
            .expect("a page-sized slice")
            .strip_hits(addr, &[0x80], 0x7f),
        "the $5460-style masked gate must call this byte dark"
    );
    enter_call(&mut m, &d);
    run(&mut m);
    assert!(
        contacted(&m),
        "the drawer's unmasked cmp must call the same byte a contact"
    );
    assert_eq!(m.peek(0x81), 1, "and must arm the flag for it");
}

#[test]
fn the_flag_needs_contact_and_the_draw_pass() {
    let flag_after = |arm: u8| -> u8 {
        let mut m = boot();
        let d = Draw {
            row: 20,
            col: 10,
            seed: 0,
            arm,
        };
        light(&mut m, &d, 0, 0, 0x01);
        enter_call(&mut m, &d);
        run(&mut m);
        m.peek(0x81)
    };
    assert_eq!(flag_after(1), 1, "contact on the draw pass raises $81");
    assert_eq!(
        flag_after(0),
        0,
        "the erase pass ($7F = 0, as $69DB leaves it) cannot raise $81"
    );

    // And the arm alone is not enough: contact is the other half.
    let mut m = boot();
    let d = Draw::draw_pass(20, 10);
    enter_call(&mut m, &d);
    run(&mut m);
    assert_eq!(
        m.peek(0x81),
        0,
        "a dark page with the arm set raises nothing"
    );
}

#[test]
fn the_two_contact_subroutines_leave_their_own_sprite_byte_in_7c() {
    // $6AC9 loads $6BCE,X and $6ACF loads $6BCF,X before sharing `$6AD2 sta $7C`:
    // the two columns carry different sprite bytes, so $7C says which one touched.
    for side in 0..2u16 {
        let mut m = boot();
        let d = Draw::draw_pass(20, 10);
        let base = cursor(&m, d.seed);
        let (even, odd) = sprite(&m, base, 0);
        assert_ne!(even, odd, "the fixture needs the two columns to differ");
        light(&mut m, &d, 0, side, if side == 0 { even } else { odd });
        enter_call(&mut m, &d);
        run(&mut m);
        assert!(contacted(&m), "side {side}");
        assert_eq!(
            m.peek(0x7c),
            m.peek(SPRITE_BYTES + base + side),
            "contact on the {} column",
            if side == 0 { "left" } else { "right" }
        );
    }
}

#[test]
fn the_kill_scan_matches_the_row_after_the_one_it_drew() {
    // $6AE5/6AEA skip records whose $42F8 is not $77, and $6A9C inc's $77 once per
    // row before the compare: the row a contact compares against is not the row
    // whose byte it merged. Read the offset off the machine rather than assume it.
    let mut hits = Vec::new();
    for extra in 0..6u8 {
        let mut m = boot();
        let d = Draw::draw_pass(20, 10);
        light(&mut m, &d, 0, 0, 0x01);
        let base = cursor(&m, d.seed);
        let (even, _) = sprite(&m, base, 0);
        let pixel = overlapping_pixel(d.col, even).expect("the left column bytes have pixel bits");
        arm_record(&mut m, 0, 20 + extra, pixel);
        enter_call(&mut m, &d);
        run(&mut m);
        if m.peek(kill_at(0)) == 0 {
            hits.push(extra);
        }
    }
    assert_eq!(
        hits,
        vec![1],
        "exactly one row offset zeroes the record: $77 was inc'd once, so the scan \
         compares against the row after the one drawn"
    );
}

#[test]
fn the_row_compare_reads_the_incremented_row_against_the_row_it_merged() {
    // The instruction-level witness for the same reading: walk the loop from
    // $6A90 to `cpy $77` and look at both numbers at once. ($7D)/($7E) still
    // points at the row whose byte was just XORed, because the table was indexed
    // before $6A9C inc'd $77.
    let mut m = boot();
    let d = Draw::draw_pass(20, 10);
    light(&mut m, &d, 0, 0, 0x01);
    // An active record that will not match, so $6AEA is reached at all.
    arm_record(&mut m, 0, 0, pixel_in_column(d.col, 0));
    enter_loop(&mut m, &d);
    step_until(&mut m, ROW_COMPARE, 8000);
    let pointer = u16::from(m.peek(0x7d)) | (u16::from(m.peek(0x7e)) << 8);
    assert_eq!(pointer, hires_line(20), "the merge used row 20's line");
    assert_eq!(m.peek(0x77), 21, "the compare tests row 21");
    assert_eq!(m.peek(0x7b), d.col, "$7B kept the contacted column");
    // And the leg then runs out through its own rts, flag raised, no kill.
    step_until(&mut m, CONTACT_RTS, 8000);
    run(&mut m);
    assert_eq!(m.peek(0x81), 1);
    assert_eq!(m.peek(kill_at(0)), 0xff, "a row miss spares the record");
}

#[test]
fn the_kill_also_needs_the_sprite_byte_to_hit_the_pixels_mask() {
    // $6AF8 lda $4FF6,Y / $6AFB and $7C / $6AFD beq: row and column matching is
    // two of three gates. Same fixture, two pixels of the same column: the one
    // whose bit the sprite byte does not carry cannot kill.
    for (bit, dies) in [(0u16, false), (1, false), (2, false), (3, true)] {
        let mut m = boot();
        let d = Draw::draw_pass(20, 10);
        light(&mut m, &d, 0, 0, 0x01);
        let (even, _) = sprite(&m, cursor(&m, d.seed), 0);
        assert_eq!(
            even & (1 << bit) != 0,
            dies,
            "fixture: sprite byte {even:#04X} versus bit {bit}"
        );
        arm_record(&mut m, 0, 21, pixel_in_column(d.col, bit));
        m.poke(BOMB_PENDING, 0xff);
        enter_call(&mut m, &d);
        run(&mut m);
        assert_eq!(
            m.peek(kill_at(0)) == 0,
            dies,
            "bit {bit} of column {} against sprite byte {even:#04X}",
            d.col
        );
        assert_eq!(
            m.peek(BOMB_PENDING) == 0,
            dies,
            "the bomb slot's pending byte follows the same gate"
        );
    }
}

#[test]
fn a_right_column_contact_cannot_kill_because_no_mask_reaches_bit_seven() {
    // The right column's sprite bytes are $80, and $4FF6 only ever carries bits
    // 0-6 (280 pixels in 40 columns), so `and $7C` is zero for every pixel of the
    // column: a right-column contact raises $81 but never kills a record.
    for bit in 0..7u16 {
        let mut m = boot();
        let d = Draw::draw_pass(20, 10);
        let (_, odd) = sprite(&m, cursor(&m, d.seed), 0);
        assert_eq!(odd, 0x80, "fixture: the right column is a colour-only byte");
        light(&mut m, &d, 0, 1, odd);
        arm_record(&mut m, 0, 21, pixel_in_column(d.col, bit));
        m.poke(BOMB_PENDING, 0xff);
        enter_call(&mut m, &d);
        run(&mut m);
        assert_eq!(
            m.peek(0x7c),
            odd,
            "bit {bit}: $7C holds the colour-only byte"
        );
        assert_eq!(m.peek(0x81), 1, "bit {bit}: the contact still raises $81");
        assert_eq!(
            m.peek(kill_at(0)),
            0xff,
            "bit {bit}: yet the mask cannot overlap, so no kill"
        );
    }
}

#[test]
fn the_column_has_to_match_as_well_as_the_row() {
    let run_column = |column: u8| -> (u8, u8) {
        let mut m = boot();
        let d = Draw::draw_pass(20, 10);
        light(&mut m, &d, 0, 0, 0x01);
        let (even, _) = sprite(&m, cursor(&m, d.seed), 0);
        let pixel = overlapping_pixel(column, even).expect("a pixel bit to match with");
        arm_record(&mut m, 0, 21, pixel);
        m.poke(BOMB_PENDING, 0xff);
        enter_call(&mut m, &d);
        run(&mut m);
        (m.peek(kill_at(0)), m.peek(BOMB_PENDING))
    };
    // Right row, right mask, wrong column (10 contacted, the record says 12).
    assert_eq!(
        run_column(12),
        (0xff, 0xff),
        "a column miss must spare both the record and the bomb slot"
    );
    assert_eq!(
        run_column(10),
        (0x00, 0x00),
        "row, column and mask together kill the record and clear $6B51,$76"
    );
}

#[test]
fn a_kill_runs_the_bombs_own_tail_from_the_leg() {
    // $6B09 jsr $6B1D: the leg reaches the bomb-death tail itself, so the 6/0
    // pair and the +$19 score have a caller that is not the $5EAC probe.
    let mut m = boot();
    let d = Draw::draw_pass(20, 10);
    light(&mut m, &d, 0, 0, 0x01);
    let (even, _) = sprite(&m, cursor(&m, d.seed), 0);
    let pixel = overlapping_pixel(d.col, even).expect("a pixel bit to match with");
    arm_record(&mut m, 0, 21, pixel);
    m.poke(BOMB_PENDING, 0xff);
    let score = (m.peek(SCORE_LO), m.peek(SCORE_HI));
    assert_eq!(
        [m.peek(SOUND_PAIR), m.peek(SOUND_PAIR + 1)],
        [0xff, 0x00],
        "boot value, so a later 6/0 is a reading"
    );
    enter_call(&mut m, &d);
    run(&mut m);
    assert_eq!(
        [m.peek(SOUND_PAIR), m.peek(SOUND_PAIR + 1)],
        [6, 0],
        "$6B22/$6B29: the draw leg writes the bomb's sound pair itself"
    );
    assert_eq!(
        (m.peek(SCORE_LO), m.peek(SCORE_HI)),
        (score.0.wrapping_add(0x19), score.1),
        "$6B25 lda #$19 through $5BB8: the same +$19 the probe's tail pays"
    );
    assert_eq!(
        m.peek(BOMB_COUNT),
        0,
        "the leg never touches $6CD7 (the caller's active-bomb count)"
    );
}

#[test]
fn a_kill_does_not_abort_the_sprite() {
    // $6B0C jmp $6B18 restores Y and X and $6B1C rts's back into the loop, not out
    // of it: after killing a record the leg still merges the rows it has left.
    let mut m = boot();
    let d = Draw::draw_pass(20, 10);
    light(&mut m, &d, 0, 0, 0x01);
    let (even, _) = sprite(&m, cursor(&m, d.seed), 0);
    let pixel = overlapping_pixel(d.col, even).expect("a pixel bit to match with");
    arm_record(&mut m, 0, 21, pixel);
    enter_call(&mut m, &d);
    run(&mut m);
    assert_eq!(m.peek(kill_at(0)), 0, "the kill happened");
    assert_eq!(m.peek(0x77), 24, "and the loop still counted all four rows");
    assert_eq!(m.peek(0x79), 0, "with $79 spent");
    for row_off in 0..SPRITE_ROWS {
        for side in 0..2u16 {
            let initial = u8::from(row_off == 0 && side == 0);
            let col = u16::from(d.col) + side;
            assert_eq!(
                m.peek(byte_addr(d.row, row_off, col)),
                merged(&m, &d, initial, row_off, side),
                "row +{row_off} side {side} is still merged after the kill"
            );
        }
    }
}

#[test]
fn the_loop_head_runs_four_times_with_the_cursor_stepping_two_bytes() {
    // Instruction-level shape: $6A90 is entered once per row, $77 is the row it
    // merges, $78 walks the sprite by 2, $79 counts the rows down.
    let mut m = boot();
    let d = Draw::draw_pass(40, 12);
    let base = cursor(&m, d.seed);
    enter_loop(&mut m, &d);
    let mut visits = 0u8;
    let mut rows = Vec::new();
    let mut cursors = Vec::new();
    while m.cpu.pc != LOOP_RTS {
        if m.cpu.pc == LOOP_HEAD {
            rows.push(m.peek(0x77));
            cursors.push(m.peek(0x78));
            visits += 1;
            assert_eq!(
                m.peek(0x79),
                (SPRITE_ROWS + 1 - u16::from(visits)) as u8,
                "row {visits}: $6AC2 dec's $79 at the *end* of the iteration, so on                  the visit it still counts this row and the ones after it"
            );
        }
        m.step();
        assert!(m.cpu.pc != RETURN_STUB, "the loop rts was reached first");
    }
    assert_eq!(visits, SPRITE_ROWS as u8, "four row iterations");
    assert_eq!(rows, vec![40, 41, 42, 43], "$77 walks consecutive rows");
    assert_eq!(
        cursors,
        vec![
            base as u8,
            (base + 2) as u8,
            (base + 4) as u8,
            (base + 6) as u8
        ],
        "$78 walks the sprite two bytes at a time"
    );
    assert!(!contacted(&m), "the page was dark the whole way");
}

#[test]
fn an_erase_pass_contact_returns_through_the_legs_own_rts_without_the_flag() {
    // $6AD4 lda $7F / beq $6B1C is the whole difference between the two passes:
    // the contact is found and $7C is written either way, and the erase pass
    // leaves through the same rts with $81 untouched and the sprite complete.
    let mut m = boot();
    let d = Draw::erase(20, 10);
    light(&mut m, &d, 0, 0, 0x01);
    let base = cursor(&m, d.seed);
    enter_loop(&mut m, &d);
    step_until(&mut m, CONTACT_RTS, 8000);
    assert_eq!(m.peek(0x7c), m.peek(SPRITE_BYTES + base), "$7C was written");
    assert_eq!(m.peek(0x81), 0, "and the arm was not taken");
    run(&mut m);
    assert_eq!(m.peek(0x77), 24, "the loop still finished its four rows");
    for row_off in 0..SPRITE_ROWS {
        for side in 0..2u16 {
            let initial = u8::from(row_off == 0 && side == 0);
            assert_eq!(
                m.peek(byte_addr(d.row, row_off, u16::from(d.col) + side)),
                merged(&m, &d, initial, row_off, side),
                "row +{row_off} side {side}"
            );
        }
    }
}

#[test]
fn the_scan_walks_eight_slots_of_five_bytes_and_no_further() {
    let last = RECORD_SLOTS - 1;
    let fixture = || -> (SemanticMachine, Draw, u8) {
        let mut m = boot();
        let d = Draw::draw_pass(20, 10);
        light(&mut m, &d, 0, 0, 0x01);
        let (even, _) = sprite(&m, cursor(&m, d.seed), 0);
        let pixel = overlapping_pixel(d.col, even).expect("a pixel bit to match with");
        (m, d, pixel)
    };

    let (mut m, d, pixel) = fixture();
    arm_record(&mut m, last, 21, pixel);
    enter_call(&mut m, &d);
    run(&mut m);
    assert_eq!(
        m.peek(kill_at(last)),
        0,
        "the last slot in the window is still scanned"
    );

    // One slot past $28 ($6B14 cpx #$28 / $6B16 bcc) is out of the window. Two
    // killable records, one inside the window and one past it: the first kill
    // leaves through $6B18, so the ninth is untouched either way, and the eighth
    // proves the window's far edge.
    let (mut m, d, pixel) = fixture();
    arm_record(&mut m, last, 21, pixel);
    arm_record(&mut m, RECORD_SLOTS, 21, pixel);
    enter_call(&mut m, &d);
    run(&mut m);
    assert_eq!(m.peek(kill_at(last)), 0, "the window's last slot died");
    assert_eq!(
        m.peek(kill_at(RECORD_SLOTS)),
        0xff,
        "the scan stops before the ninth slot"
    );
}

#[test]
fn an_inactive_record_in_the_window_is_skipped_not_killed() {
    // $6AE2 ldy $42F5,X / $6AE5 beq $6B0F: the status byte gates the whole match,
    // so a dead record that sits on the row and column is left alone.
    let mut m = boot();
    let d = Draw::draw_pass(20, 10);
    light(&mut m, &d, 0, 0, 0x01);
    let (even, _) = sprite(&m, cursor(&m, d.seed), 0);
    let pixel = overlapping_pixel(d.col, even).expect("a pixel bit to match with");
    arm_record(&mut m, 0, 21, pixel);
    m.poke(record_at(0, 0), 0x00);
    m.poke(BOMB_PENDING, 0xff);
    enter_call(&mut m, &d);
    run(&mut m);
    assert_eq!(
        m.peek(kill_at(0)),
        0xff,
        "a record with a zero status byte is not a target"
    );
    assert_eq!(
        m.peek(BOMB_PENDING),
        0xff,
        "nor does it clear the bomb slot's pending byte"
    );
    assert_eq!(
        [m.peek(SOUND_PAIR), m.peek(SOUND_PAIR + 1)],
        [0xff, 0x00],
        "and it must not run the tail"
    );
}

#[test]
fn the_leg_has_no_row_guard_so_it_can_write_the_deep_rows() {
    // The probe retires at y_hi >= $BE ($5F59), the drawer guards nothing: $6A90
    // indexes $4D5E/$4E1E straight from $77. Rows 160..191 are therefore writable
    // lines, and $2250 (P73a's first deep base) is exactly hires_line(160).
    assert_eq!(hires_line(160), 0x2250, "P73a's first pinned deep base");
    for row in [160u8, 163, 187] {
        let mut m = boot();
        let d = Draw::draw_pass(row, 10);
        enter_call(&mut m, &d);
        run(&mut m);
        assert!(
            !contacted(&m),
            "row {row}: a dark page still gives no contact"
        );
        for row_off in 0..SPRITE_ROWS {
            for side in 0..2u16 {
                let base = hires_line(u8::try_from(u16::from(row) + row_off).expect("in table"));
                assert_eq!(
                    m.peek(base + u16::from(d.col) + side),
                    merged(&m, &d, 0, row_off, side),
                    "row {row} +{row_off} side {side}"
                );
            }
        }
    }
}
