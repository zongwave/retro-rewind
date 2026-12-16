//! D4 differential: the `$5EAC` shell motion slice against `update_shells`.
//!
//! The slice covers the eight shell records (`$42F5 + 9*i`): the velocity
//! latch (stored vector vs the `$60B8` gun-angle table), the 12/8-step
//! budget, the wrapping `x += dx` / `y -= dy` integration, the two
//! retirement boundaries (`x_hi == 0`, `y_hi >= $BE`) and the rule that a
//! retired record keeps its pre-motion position.
//!
//! Machine facts the cases pin down: an inactive slot only burns the
//! per-slot delay loop (`$5EB5-$5EC7`) and never moves; the velocity and
//! budget latch once per shell before the move loop; the machine
//! integrates through the zero-page latches (`$7D-$80`) and writes the
//! record back only when the shell survives (`$5FA2`), so retirement
//! (`$5FBB`) leaves the old position in place. The per-step screen probe
//! (`$5F5D-$5F95`) reads HIRES — the fixtures run on the zeroed boot RAM,
//! so the probe always misses and the diff isolates the motion.
//!
//! The `$60B8` table itself is pinned by `the_delta_table_matches_boot_ram`;
//! the collision retirement (the `test_para_shot`/`test_bomb_shot`/
//! `test_flier_shot` parity tests) belongs to the collision slices, not
//! this motion diff.

use crate::SemanticMachine;
use sabotage_domain::{
    update_shells, Fixed8x8, Shell, ShellField, SHELL_DELTA_TABLE, SHELL_RECORD_STRIDE,
    SHELL_SLOTS, SHELL_TABLE_BASE,
};

const SENTINEL: u16 = 0x02ff;
const SHELL_BASE: u16 = 0x42f5;
const SHELL_STRIDE: u16 = 9;
const IS_STEERABLE: u16 = 0x60ad;
const GUN_ANGLE: u16 = 0x42ea;
const DELTA_TABLE: u16 = 0x60b8;

fn run_routine(m: &mut SemanticMachine) {
    m.cpu.sp = 0xfd;
    m.bus.ram[0x01fe] = (SENTINEL & 0xff) as u8;
    m.bus.ram[0x01ff] = (SENTINEL >> 8) as u8;
    m.cpu.pc = 0x5eac;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    let mut steps = 0u64;
    while m.cpu.pc != SENTINEL + 1 {
        m.step();
        steps += 1;
        assert!(steps < 2_000_000, "routine stuck at ${:04X}", m.cpu.pc);
    }
}

/// Seeds the machine, runs the routine, then applies the pure function to
/// `expected` and compares the full record board.
fn diff_case(
    name: &str,
    slots: &[Shell; SHELL_SLOTS],
    steerable: u8,
    gun_angle: u8,
) -> [Shell; SHELL_SLOTS] {
    let mut expected = *slots;

    let mut m = SemanticMachine::new();
    seed_shells(&mut m, slots);
    m.poke(IS_STEERABLE, steerable);
    m.poke(GUN_ANGLE, gun_angle);
    run_routine(&mut m);

    update_shells(&mut expected, steerable, gun_angle);

    assert_eq!(read_shells(&m), expected, "{name}: shell records");
    expected
}

fn shell(active: u8, x: (u8, u8), y: (u8, u8), dx: (u8, u8), dy: (u8, u8)) -> Shell {
    Shell {
        active,
        x: Fixed8x8::new(x.0, x.1),
        y: Fixed8x8::new(y.0, y.1),
        dx: Fixed8x8::new(dx.0, dx.1),
        dy: Fixed8x8::new(dy.0, dy.1),
    }
}

fn inactive_slots() -> [Shell; SHELL_SLOTS] {
    [Shell::default(); SHELL_SLOTS]
}

fn seed_shells(m: &mut SemanticMachine, slots: &[Shell; SHELL_SLOTS]) {
    for (slot, s) in slots.iter().enumerate() {
        let base = SHELL_BASE + slot as u16 * SHELL_STRIDE;
        for field in 0..SHELL_STRIDE {
            m.poke(base + field, 0);
        }
        let bytes = [
            s.active, s.x.hi, s.x.lo, s.y.hi, s.y.lo, s.dx.hi, s.dx.lo, s.dy.hi, s.dy.lo,
        ];
        for (field, &value) in bytes.iter().enumerate() {
            m.poke(base + field as u16, value);
        }
    }
}

fn read_shells(m: &SemanticMachine) -> [Shell; SHELL_SLOTS] {
    std::array::from_fn(|slot| {
        let base = SHELL_BASE + slot as u16 * SHELL_STRIDE;
        Shell {
            active: m.peek(base),
            x: Fixed8x8::new(m.peek(base + 1), m.peek(base + 2)),
            y: Fixed8x8::new(m.peek(base + 3), m.peek(base + 4)),
            dx: Fixed8x8::new(m.peek(base + 5), m.peek(base + 6)),
            dy: Fixed8x8::new(m.peek(base + 7), m.peek(base + 8)),
        }
    })
}

#[test]
fn the_delta_table_matches_boot_ram() {
    let m = SemanticMachine::new();
    let table = (0..SHELL_DELTA_TABLE.len())
        .map(|i| m.peek(DELTA_TABLE + i as u16))
        .collect::<Vec<u8>>();
    assert_eq!(SHELL_DELTA_TABLE.as_slice(), table.as_slice());
}

#[test]
fn every_inactive_slot_only_burns_the_delay_loop() {
    // Eight zeroed records: the machine runs the per-slot delay loops and
    // the board must come back untouched.
    let slots = inactive_slots();
    diff_case("all inactive", &slots, 0, 28);
    diff_case("all inactive steered", &slots, 1, 28);
}

#[test]
fn a_stored_vector_runs_the_twelve_step_budget() {
    // dx=2/step, dy=1/step from (0x1000, 0x3000): twelve steps end at
    // (0x1018, 0x2FF4) — the y_lo subtraction borrows out of y_hi once.
    let mut slots = inactive_slots();
    slots[0] = shell(1, (0x10, 0x00), (0x30, 0x00), (0x00, 0x02), (0x00, 0x01));
    let after = diff_case("stored vector", &slots, 0, 4);
    assert_eq!(after[0].active, 1);
    assert_eq!(after[0].x, Fixed8x8::new(0x10, 0x18));
    assert_eq!(after[0].y, Fixed8x8::new(0x2f, 0xf4));
    // The stored vector itself is never rewritten by the routine.
    assert_eq!(after[0].dx, slots[0].dx);
    assert_eq!(after[0].dy, slots[0].dy);
}

#[test]
fn the_lo_carry_crosses_into_the_high_byte() {
    // Twelve steps of dx=255 from (0x1080, 0x3000): 0x1080 + 0xBF4.
    let mut slots = inactive_slots();
    slots[0] = shell(1, (0x10, 0x80), (0x30, 0x00), (0x00, 0xff), (0x00, 0x00));
    let after = diff_case("lo carry", &slots, 0, 4);
    assert_eq!(after[0].x, Fixed8x8::new(0x1c, 0x74));
    assert_eq!(after[0].y, Fixed8x8::new(0x30, 0x00));
}

#[test]
fn wrapping_x_retires_the_shell_and_keeps_the_record() {
    // x = 0xFF40 + 0x0100 wraps to 0x0040: the new x_hi is zero, so the
    // machine retires the shell and skips the write-back — the record
    // keeps its pre-motion position.
    let mut slots = inactive_slots();
    slots[0] = shell(1, (0xff, 0x40), (0x30, 0x00), (0x01, 0x00), (0x00, 0x00));
    let after = diff_case("x wrap", &slots, 0, 4);
    assert_eq!(after[0].active, 0);
    assert_eq!(after[0].x, Fixed8x8::new(0xff, 0x40));
    assert_eq!(after[0].y, Fixed8x8::new(0x30, 0x00));
}

#[test]
fn leaving_the_top_retires_the_shell() {
    // y = 0 minus dy 1 wraps to 0xFFFF: the new y_hi ($FF) is >= $BE, so
    // the shell retires on the first step with its record untouched.
    let mut slots = inactive_slots();
    slots[0] = shell(1, (0x10, 0x00), (0x00, 0x00), (0x00, 0x00), (0x00, 0x01));
    let after = diff_case("y top", &slots, 0, 4);
    assert_eq!(after[0].active, 0);
    assert_eq!(after[0].x, Fixed8x8::new(0x10, 0x00));
    assert_eq!(after[0].y, Fixed8x8::new(0x00, 0x00));
}

#[test]
fn the_y_boundary_is_exclusive_at_be() {
    // y_hi $BD survives the full budget; y_hi $BE retires on step one.
    let mut slots = inactive_slots();
    slots[0] = shell(1, (0x10, 0x00), (0xbd, 0x00), (0x00, 0x00), (0x00, 0x00));
    slots[1] = shell(1, (0x10, 0x00), (0xbe, 0x00), (0x00, 0x00), (0x00, 0x00));
    let after = diff_case("y boundary", &slots, 0, 4);
    assert_eq!(after[0].active, 1);
    assert_eq!(after[0].y, Fixed8x8::new(0xbd, 0x00));
    assert_eq!(after[1].active, 0);
    assert_eq!(after[1].y, Fixed8x8::new(0xbe, 0x00));
}

#[test]
fn the_steered_velocity_follows_the_table() {
    // Angle 28 is straight up (dy=256, dx=0): the 8-step budget takes y
    // from 0x3000 to 0x2800 and leaves x alone, even though the record
    // stores a rightward vector.
    let mut slots = inactive_slots();
    slots[0] = shell(1, (0x10, 0x00), (0x30, 0x00), (0x01, 0x00), (0x00, 0x00));
    let after = diff_case("steered angle 28", &slots, 1, 28);
    assert_eq!(after[0].active, 1);
    assert_eq!(after[0].x, Fixed8x8::new(0x10, 0x00));
    assert_eq!(after[0].y, Fixed8x8::new(0x28, 0x00));
    assert_eq!(after[0].dx, Fixed8x8::new(0x01, 0x00));
}

#[test]
fn the_steered_fan_moves_diagonally() {
    // Angle 4: dy=44, dx=252 per step; eight steps add 0x7E0 to x and
    // subtract 0x160 from y.
    let mut slots = inactive_slots();
    slots[0] = shell(1, (0x10, 0x00), (0x30, 0x00), (0x00, 0x00), (0x00, 0x00));
    let after = diff_case("steered angle 4", &slots, 1, 4);
    assert_eq!(after[0].x, Fixed8x8::new(0x17, 0xe0));
    assert_eq!(after[0].y, Fixed8x8::new(0x2e, 0xa0));
}

#[test]
fn two_shells_advance_independently() {
    // Slot 0 on the stored-vector budget, slot 7 on its own vector: both
    // move, the six empty slots stay zeroed.
    let mut slots = inactive_slots();
    slots[0] = shell(1, (0x10, 0x00), (0x30, 0x00), (0x00, 0x02), (0x00, 0x01));
    slots[SHELL_SLOTS - 1] = shell(1, (0x20, 0x00), (0x40, 0x00), (0x00, 0x01), (0x00, 0x00));
    let after = diff_case("two shells", &slots, 0, 4);
    assert_eq!(after[0].x, Fixed8x8::new(0x10, 0x18));
    assert_eq!(after[0].y, Fixed8x8::new(0x2f, 0xf4));
    assert_eq!(after[SHELL_SLOTS - 1].x, Fixed8x8::new(0x20, 0x0c));
    assert_eq!(after[SHELL_SLOTS - 1].y, Fixed8x8::new(0x40, 0x00));
    for (slot, shell) in after.iter().enumerate().skip(1).take(SHELL_SLOTS - 2) {
        assert_eq!(*shell, Shell::default(), "slot {slot} untouched");
    }
}

/// 【P218a】address-law witness for the shell-record block the fused layer just
/// adopted. The three lenses here are ones no existing shell test provides:
/// 1. **Law** — every production constant must equal the literal the listing spells
///    (`STA $42F4,X` @ `$5CF0`, `LDA/STA $42F5,X` @ `$5DF1`/`$5E02`, … through
///    `STA $42F9,X` @ `$5FB5`), and the field names must be the domain's own
///    [`ShellField`] offsets, not a parallel spelling.
/// 2. **Span** — the `$5CEC` clear loop's `X = #$48..0` run is `1 + 8 * 9` stores:
///    the pre-byte plus exactly eight records, `$42F4..=$433C`, with the next
///    byte (`$433D`, twin-window tail past the loop) untouched by it.
/// 3. **No drift** — the base is the domain's `SHELL_TABLE_BASE` itself, so the
///    replay layer and the fused layer cannot each keep their own table address.
#[test]
fn the_shell_record_block_is_the_listing_the_fused_layer_spells() {
    // Lens 1: constants vs listing literals ($42F4..$42FD), by role.
    assert_eq!(crate::ram_map::SHELL_PRE_BYTE, 0x42f4, "clear-loop head");
    let fields = [
        ("status", crate::ram_map::SHELL_ACTIVE, ShellField::Active),
        ("x.hi", crate::ram_map::SHELL_X_HI, ShellField::XHi),
        ("x.lo", crate::ram_map::SHELL_X_LO, ShellField::XLo),
        ("y.hi", crate::ram_map::SHELL_Y_HI, ShellField::YHi),
        ("y.lo", crate::ram_map::SHELL_Y_LO, ShellField::YLo),
        ("dx.hi", crate::ram_map::SHELL_DX_HI, ShellField::DxHi),
        ("dx.lo", crate::ram_map::SHELL_DX_LO, ShellField::DxLo),
        ("dy.hi", crate::ram_map::SHELL_DY_HI, ShellField::DyHi),
        ("dy.lo", crate::ram_map::SHELL_DY_LO, ShellField::DyLo),
    ];
    assert_eq!(fields.len(), SHELL_RECORD_STRIDE, "a record is its fields");
    for (offset, (name, got, field)) in fields.iter().enumerate() {
        assert_eq!(field.offset(), offset, "{name}: domain field order");
        assert_eq!(
            *got,
            SHELL_TABLE_BASE + offset as u16,
            "{name}: base + offset law"
        );
        assert_eq!(
            *got,
            SHELL_BASE + offset as u16,
            "{name}: vs this file's literal"
        );
    }
    assert_eq!(SHELL_TABLE_BASE, 0x42f5, "record base vs listing literal");
    // Lens 2: the clear span is pre-byte + 8 records, ending on $433C.
    let clear_span: u16 = 0x48 + 1;
    assert_eq!(
        usize::from(clear_span),
        1 + SHELL_SLOTS * SHELL_RECORD_STRIDE,
        "the $5CEC loop count is one pre-byte plus every record"
    );
    assert_eq!(
        crate::ram_map::SHELL_PRE_BYTE + clear_span,
        SHELL_BASE + u16::try_from(SHELL_SLOTS * SHELL_RECORD_STRIDE).unwrap(),
        "last zeroed byte $433C is one before the first byte past the table"
    );
    // Lens 3: one base, owned by the domain.
    assert_eq!(crate::ram_map::SHELL_TABLE_BASE, SHELL_TABLE_BASE);
}
