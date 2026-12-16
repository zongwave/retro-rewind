//! D4 differential: the pure `add_shrapnel` spawn allocator in
//! `sabotage-domain` against the verified `$510E` compatibility routine.
//!
//! Each case seeds the twelve parallel shrapnel arrays (`$5850`, fourteen
//! slots at stride 1), the RNG pair (`$42E4`/`$42E5`) and the slot-scan
//! cursor (`$52E5`), parks the six spawn bytes plus the sentinel return
//! address on the stack, and runs the routine to its return. The entity
//! state, the final RNG and the cursor must equal the pure function's.
//!
//! Stack frame: the six parameters were pushed in the order type, col_hi,
//! col_lo, row, x-bias, y-bias, then the `JSR` return address. The eight
//! entry `PLA`s consume them (the first two into X/Y as garbage), and the
//! two `PHA`s before the `RTS` re-push the return address, so the parked
//! sentinel must sit at `sp+1` (low) / `sp+2` (high) for the entry `sp`.

use crate::SemanticMachine;
use sabotage_domain::{
    add_shrapnel, Shrapnel, ShrapnelSpawn, ShrapnelSpawnResult, COLOR_SETS, COUNT_TAB,
    FRAG_TYPE_TABLE, SHRAPNEL_SLOTS, VEL_MASK, XPOS_HALF, XPOS_MASK, YPOS_HALF, YPOS_MASK,
};

const SENTINEL: u16 = 0x02ff;
/// Entry stack pointer for the parked parameter frame.
const SPAWN_SP: u8 = 0xf5;
/// Entry X/Y sentinels; the routine saves and restores them.
const ENTRY_X: u8 = 0x33;
const ENTRY_Y: u8 = 0x44;

/// Parallel-array bases: seven spawn fields then the five old mirrors,
/// fourteen slots each at stride 1 (`$5850..$58F7`).
const SHR_XPIX8: u16 = 0x5850;
const SHR_XCOL: u16 = 0x585e;
const SHR_XVEL: u16 = 0x586c;
const SHR_Y: u16 = 0x587a;
const SHR_YVEL: u16 = 0x5888;
const SHR_STATUS: u16 = 0x5896;
const SHR_COLOR: u16 = 0x58a4;
const SHR_OLD_XPIX8: u16 = 0x58b2;
const SHR_OLD_XCOL: u16 = 0x58c0;
const SHR_OLD_Y: u16 = 0x58ce;
const SHR_OLD_STATUS: u16 = 0x58dc;
const SHR_OLD_COLOR: u16 = 0x58ea;
const SHR_FOOTPRINT: u16 = 14 * 12;

const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
const PREV_SLOT: u16 = 0x52e5;
const COLOR_MODE: u16 = 0x52e0;
const COLOR_TMP: u16 = 0x52e1;

fn run_spawn(m: &mut SemanticMachine, spawn: &ShrapnelSpawn) {
    // Parameter frame, low to high: parked return address (low byte at
    // sp+1), then y-bias, x-bias, row, col_lo, col_hi, type — the exact
    // reverse of the caller's push order.
    m.bus.ram[0x01f6] = (SENTINEL & 0xff) as u8;
    m.bus.ram[0x01f7] = (SENTINEL >> 8) as u8;
    m.bus.ram[0x01f8] = spawn.y_velocity_bias_raw;
    m.bus.ram[0x01f9] = spawn.x_velocity_bias_raw;
    m.bus.ram[0x01fa] = spawn.row;
    m.bus.ram[0x01fb] = spawn.col_lo;
    m.bus.ram[0x01fc] = spawn.col_hi;
    m.bus.ram[0x01fd] = spawn.kind;
    m.cpu.sp = SPAWN_SP;
    m.cpu.x = ENTRY_X;
    m.cpu.y = ENTRY_Y;
    m.cpu.pc = 0x510e;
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
    assert_eq!(m.cpu.x, ENTRY_X, "entry X restored");
    assert_eq!(m.cpu.y, ENTRY_Y, "entry Y restored");
}

fn seed_machine(
    m: &mut SemanticMachine,
    slots: &[Shrapnel; SHRAPNEL_SLOTS],
    rng: u16,
    prev_slot: u8,
) {
    for addr in SHR_XPIX8..SHR_XPIX8 + SHR_FOOTPRINT {
        m.poke(addr, 0);
    }
    for (slot, s) in slots.iter().enumerate() {
        let i = slot as u16;
        m.poke(SHR_XPIX8 + i, s.x_pixel_x8);
        m.poke(SHR_XCOL + i, s.x_column);
        m.poke(SHR_XVEL + i, s.x_velocity);
        m.poke(SHR_Y + i, s.y);
        m.poke(SHR_YVEL + i, s.y_velocity);
        m.poke(SHR_STATUS + i, s.status);
        m.poke(SHR_COLOR + i, s.color);
        m.poke(SHR_OLD_XPIX8 + i, s.old_x_pixel_x8);
        m.poke(SHR_OLD_XCOL + i, s.old_x_column);
        m.poke(SHR_OLD_Y + i, s.old_y);
        m.poke(SHR_OLD_STATUS + i, s.old_status);
        m.poke(SHR_OLD_COLOR + i, s.old_color);
    }
    m.poke(RNG_LO, rng as u8);
    m.poke(RNG_HI, (rng >> 8) as u8);
    m.poke(PREV_SLOT, prev_slot);
    // Scratch the routine overwrites before reading; a stale sentinel here
    // would expose an ordering mistake.
    m.poke(COLOR_MODE, 0x5a);
    m.poke(COLOR_TMP, 0x5a);
}

fn read_slots(m: &SemanticMachine) -> [Shrapnel; SHRAPNEL_SLOTS] {
    std::array::from_fn(|slot| {
        let i = slot as u16;
        Shrapnel {
            x_pixel_x8: m.peek(SHR_XPIX8 + i),
            x_column: m.peek(SHR_XCOL + i),
            x_velocity: m.peek(SHR_XVEL + i),
            y: m.peek(SHR_Y + i),
            y_velocity: m.peek(SHR_YVEL + i),
            status: m.peek(SHR_STATUS + i),
            color: m.peek(SHR_COLOR + i),
            old_x_pixel_x8: m.peek(SHR_OLD_XPIX8 + i),
            old_x_column: m.peek(SHR_OLD_XCOL + i),
            old_y: m.peek(SHR_OLD_Y + i),
            old_status: m.peek(SHR_OLD_STATUS + i),
            old_color: m.peek(SHR_OLD_COLOR + i),
        }
    })
}

fn rng_and_cursor(m: &SemanticMachine) -> (u16, u8) {
    (
        u16::from(m.peek(RNG_HI)) << 8 | u16::from(m.peek(RNG_LO)),
        m.peek(PREV_SLOT),
    )
}

/// Run both sides from the same seed and compare everything observable.
fn diff_case(
    name: &str,
    seed: &[Shrapnel; SHRAPNEL_SLOTS],
    rng: u16,
    prev_slot: u8,
    spawn: &ShrapnelSpawn,
) -> ShrapnelSpawnResult {
    let mut expected = *seed;
    let expected_result = add_shrapnel(&mut expected, rng, prev_slot, spawn);

    let mut m = SemanticMachine::new();
    seed_machine(&mut m, seed, rng, prev_slot);
    run_spawn(&mut m, spawn);

    assert_eq!(read_slots(&m), expected, "{name}: shrapnel arrays");
    assert_eq!(
        (expected_result.rng, expected_result.last_slot),
        rng_and_cursor(&m),
        "{name}: rng/cursor"
    );
    // 【P198a】the per-store chain the routine hands its caller ends on the very word
    // this machine adjudication pins: two stores per fragment (`$5169` then `$5171`),
    // and the last of them leaves exactly this state. A dropped or reordered store in
    // the chain reddens here even though the boundary word alone still agreed.
    assert_eq!(
        expected_result.steps.overflow(),
        0,
        "{name}: the burst chain outgrew its ceiling"
    );
    if let Some(last) = expected_result.steps.steps().last() {
        assert_eq!(
            last.rng_after, expected_result.rng,
            "{name}: the burst chain does not end on the machine's word"
        );
    }
    expected_result
}

fn spawn(kind: u8) -> ShrapnelSpawn {
    ShrapnelSpawn {
        kind,
        ..ShrapnelSpawn::default()
    }
}

/// A free slot carrying a distinctive pattern in every field: any field the
/// routine misses keeps the pattern instead of the computed value, and the
/// `old_*` mirrors must survive untouched in every case.
fn patterned_free() -> Shrapnel {
    Shrapnel {
        x_pixel_x8: 0xa5,
        x_column: 0x5a,
        x_velocity: 0xa5,
        y: 0x5a,
        y_velocity: 0xa5,
        status: 0,
        color: 0x5a,
        old_x_pixel_x8: 0xa5,
        old_x_column: 0x5a,
        old_y: 0xa5,
        old_status: 0x5a,
        old_color: 0xa5,
    }
}

fn patterned_busy(status: u8) -> Shrapnel {
    Shrapnel {
        status,
        ..patterned_free()
    }
}

fn empty_board() -> [Shrapnel; SHRAPNEL_SLOTS] {
    std::array::from_fn(|_| patterned_free())
}

fn full_board() -> [Shrapnel; SHRAPNEL_SLOTS] {
    std::array::from_fn(|_| patterned_busy(3))
}

#[test]
fn the_tables_match_boot_ram() {
    let m = SemanticMachine::new();
    let table =
        |base: u16, len: usize| -> Vec<u8> { (0..len).map(|i| m.peek(base + i as u16)).collect() };
    assert_eq!(FRAG_TYPE_TABLE.as_slice(), table(0x526c, 80).as_slice());
    assert_eq!(YPOS_MASK.as_slice(), table(0x52bc, 5).as_slice());
    assert_eq!(YPOS_HALF.as_slice(), table(0x52c1, 5).as_slice());
    assert_eq!(XPOS_MASK.as_slice(), table(0x52c6, 5).as_slice());
    assert_eq!(XPOS_HALF.as_slice(), table(0x52cb, 5).as_slice());
    assert_eq!(COUNT_TAB.as_slice(), table(0x52d0, 5).as_slice());
    assert_eq!(VEL_MASK.as_slice(), table(0x52d5, 7).as_slice());
    assert_eq!(COLOR_SETS.as_slice(), table(0x52dc, 4).as_slice());
}

#[test]
fn an_empty_board_spawn_matches_the_routine() {
    // Type 0, rng 0, cursor 0: six fragments claim slots 1..=6; the
    // patterned seeds prove every written field, and the old mirrors
    // survive.
    diff_case("empty type 0", &empty_board(), 0x0000, 0, &spawn(0));
}

#[test]
fn the_type_four_quirk_matches_the_routine() {
    // The machine adjudication of the `$520D` CPY #$04 carry: type-4
    // y-velocity negates with +2, and fourteen fragments claim every slot
    // exactly once from cursor 0.
    diff_case("type 4 golden", &empty_board(), 0x0000, 0, &spawn(4));
}

#[test]
fn a_nonzero_rng_and_type_match_the_routine() {
    // Type 3 doubles both velocities (the `$51C5` ASL pair); the nonzero
    // rng walks a different fragment chain than the golden zero.
    diff_case("type 3 rng 0x1234", &empty_board(), 0x1234, 0, &spawn(3));
}

#[test]
fn a_full_board_skips_small_fragments() {
    // Type-0 fragments are always frag_type 1/2 (< 3): every probe budget
    // exhausts and nothing is overwritten.
    diff_case("full board type 0", &full_board(), 0x0000, 0, &spawn(0));
}

#[test]
fn a_full_board_overwrites_with_large_fragments() {
    // Type 4 reaches frag_type >= 3 for most nibbles, so the exhausted
    // scans overwrite the last probed slot instead of skipping.
    diff_case("full board type 4", &full_board(), 0x0000, 0, &spawn(4));
}

#[test]
fn the_cursor_wraps_at_fourteen() {
    // Cursor 13: the first probe wraps to slot 0, then claims forward.
    diff_case("wrap cursor 13", &empty_board(), 0x0000, 13, &spawn(0));
}

#[test]
fn mixed_use_and_skip_matches_the_routine() {
    // Slots 1..=8 busy: five fragments claim 9..=13, the sixth exhausts
    // its budget on the busy ring and is skipped (cursor ends at 0).
    let mut seed = empty_board();
    for slot in seed.iter_mut().take(9).skip(1) {
        *slot = patterned_busy(3);
    }
    diff_case("mixed use/skip", &seed, 0x0000, 0, &spawn(0));
}

#[test]
fn the_biases_shift_the_rng_chain() {
    // y-bias 31 stores $F8; fragment 1 of rng 0 ends with $F9, so the
    // bias ADC carries into fragment 2's RNG step. x-bias exercises the
    // other bias slot on a doubled-velocity type.
    let carried = ShrapnelSpawn {
        kind: 0,
        y_velocity_bias_raw: 31,
        ..ShrapnelSpawn::default()
    };
    diff_case("y-bias carry", &empty_board(), 0x0000, 0, &carried);

    let x_biased = ShrapnelSpawn {
        kind: 4,
        x_velocity_bias_raw: 5,
        y_velocity_bias_raw: 200,
        ..ShrapnelSpawn::default()
    };
    diff_case("x/y bias type 4", &empty_board(), 0x0100, 3, &x_biased);
}

#[test]
fn the_color_modes_match_the_routine() {
    // (rng_hi >> 1) & 3 != 0 keeps one color for the burst; == 0 picks a
    // per-fragment color from the post-step RNG mix.
    diff_case("single color", &empty_board(), 0x0200, 0, &spawn(0));
    diff_case("per-fragment color", &empty_board(), 0x0000, 0, &spawn(0));
}

#[test]
fn a_scattered_position_matches_the_routine() {
    // Nonzero row/column exercise the `$51F0` column add, the div-7 carry
    // into `$52E9`, and the y = y_off + row wrap at 255.
    let scattered = ShrapnelSpawn {
        kind: 1,
        row: 177,
        col_lo: 6,
        col_hi: 200,
        ..ShrapnelSpawn::default()
    };
    diff_case("scattered position", &empty_board(), 0x1234, 2, &scattered);
}

/// ★【P215a】the block's **layout law**, pinned against the twelve bases this file spells
/// from the listing.
///
/// Every case above already moves bytes through these twelve arrays against the fused
/// `$510E`/`$52EE` routines, so the *behaviour* of the layout is vouched for elsewhere.
/// What nothing pinned until now is that the **registry's names** sit on the same twelve
/// bases: 【P215a】derived eight of the twelve field addresses from
/// `SHRAPNEL_BASE + field * SHRAPNEL_SLOTS` instead of spelling them, and a derived
/// address is a claim about the machine rather than a constant somebody typed. This
/// closes the gap in both directions — the law has to reproduce every listed base, and
/// the listing has to fix where the law starts and where it stops.
///
/// The end of the block is the sharpest edge: `$58F8` is not free space, it is
/// `check_sabotage`'s entry (`JSR $58F8` at `$412F`), so a stride off by one byte would
/// lay the last fragment array over the code that decides whether the saboteur arrived.
#[test]
fn the_fragment_block_is_twelve_arrays_of_fourteen() {
    use crate::ram_map::{
        SHRAPNEL_BASE, SHRAPNEL_COLOR, SHRAPNEL_FIELD_STRIDE, SHRAPNEL_OLD_COLOR,
        SHRAPNEL_OLD_STATUS, SHRAPNEL_OLD_X_COLUMN, SHRAPNEL_OLD_X_PIXEL_X8, SHRAPNEL_OLD_Y,
        SHRAPNEL_STATUS, SHRAPNEL_X_COLUMN, SHRAPNEL_X_PIXEL_X8, SHRAPNEL_X_VELOCITY, SHRAPNEL_Y,
        SHRAPNEL_Y_VELOCITY,
    };
    // The twelve names in field order, as the fused layer uses them.
    let fields: [(&str, u16); 12] = [
        ("x_pixel_x8", SHRAPNEL_X_PIXEL_X8),
        ("x_column", SHRAPNEL_X_COLUMN),
        ("x_velocity", SHRAPNEL_X_VELOCITY),
        ("y", SHRAPNEL_Y),
        ("y_velocity", SHRAPNEL_Y_VELOCITY),
        ("status", SHRAPNEL_STATUS),
        ("color", SHRAPNEL_COLOR),
        ("old_x_pixel_x8", SHRAPNEL_OLD_X_PIXEL_X8),
        ("old_x_column", SHRAPNEL_OLD_X_COLUMN),
        ("old_y", SHRAPNEL_OLD_Y),
        ("old_status", SHRAPNEL_OLD_STATUS),
        ("old_color", SHRAPNEL_OLD_COLOR),
    ];
    // The same twelve spelled from the listing — the bases the cases above seed and read
    // back through the routine.
    let listing: [u16; 12] = [
        SHR_XPIX8,
        SHR_XCOL,
        SHR_XVEL,
        SHR_Y,
        SHR_YVEL,
        SHR_STATUS,
        SHR_COLOR,
        SHR_OLD_XPIX8,
        SHR_OLD_XCOL,
        SHR_OLD_Y,
        SHR_OLD_STATUS,
        SHR_OLD_COLOR,
    ];
    for field in 0..fields.len() {
        let (name, address) = fields[field];
        assert_eq!(
            address,
            SHRAPNEL_BASE + field as u16 * SHRAPNEL_FIELD_STRIDE,
            "field {field} ({name}) is not one stride further than the field before it: the \
             field-major law in ram_map does not describe the block the routine walks"
        );
        assert_eq!(
            address, listing[field],
            "field {field} ({name}) sits at {address:#06x} while the listing spells \
             {:#06x}",
            listing[field]
        );
    }
    // The stride is the fragment count, and the fragment count is the domain's own.
    assert_eq!(
        usize::from(SHRAPNEL_FIELD_STRIDE),
        SHRAPNEL_SLOTS,
        "the registry's field stride and the domain's fragment count disagree"
    );
    assert_eq!(
        usize::from(SHRAPNEL_FIELD_STRIDE) * fields.len(),
        usize::from(SHR_FOOTPRINT),
        "twelve arrays do not cover the footprint this file seeds"
    );
    // And the block stops exactly where the code resumes.
    assert_eq!(
        SHRAPNEL_BASE + SHRAPNEL_FIELD_STRIDE * fields.len() as u16,
        0x58f8,
        "twelve arrays of fourteen no longer end at the byte before `check_sabotage`"
    );
    assert_eq!(
        SHR_OLD_COLOR + SHRAPNEL_FIELD_STRIDE - 1,
        0x58f7,
        "the last array no longer ends at $58F7"
    );
}

/// 【P216a】The spawner's **parameter block**: thirteen consecutive cells at `$52E0`, each
/// named for the role the `$510E` entry gives it.
///
/// Two separate claims are pinned, because either one can drift alone:
/// 1. **layout** — the thirteen registry names spell the thirteen listing addresses, in
///    order, with no gap, and the block lies in the data island the crate's own code map
///    leaves between `add_shrapnel` (code up to `$526C`) and `update_shrapnel` (code from
///    `$52EE`). Nothing here is a table of records; one cell per role.
/// 2. **landing** — run once through the routine, each of the six pushed parameters really
///    sits in the cell its name claims (the two velocity biases after the entry's shift,
///    the kind also after its `ASL`×4 into the colour-table offset), the two saved
///    registers come back as the sentinels they were, and the four scratch cells end where
///    the routine's own exits leave them.
#[test]
fn the_spawner_parks_every_parameter_in_its_named_cell() {
    use crate::data::CODE_RANGES;
    use crate::ram_map::{
        SHRAPNEL_SPAWN_BASE, SHRAPNEL_SPAWN_COLOR, SHRAPNEL_SPAWN_COLOR_REROLLS,
        SHRAPNEL_SPAWN_COLOR_TABLE_OFFSET, SHRAPNEL_SPAWN_COL_HI, SHRAPNEL_SPAWN_COL_LO,
        SHRAPNEL_SPAWN_COUNT_TABLE, SHRAPNEL_SPAWN_ENTRY_X, SHRAPNEL_SPAWN_ENTRY_Y,
        SHRAPNEL_SPAWN_FRAGMENTS_LEFT, SHRAPNEL_SPAWN_KIND, SHRAPNEL_SPAWN_ROW,
        SHRAPNEL_SPAWN_SCAN_CURSOR, SHRAPNEL_SPAWN_X_VELOCITY_BIAS, SHRAPNEL_SPAWN_Y_VELOCITY_BIAS,
    };

    // (1) The thirteen, in address order, as this file's listing spellings.
    let listing: [(&str, u16); 13] = [
        ("color_rerolls", 0x52e0),
        ("color", 0x52e1),
        ("kind", 0x52e2),
        ("entry_x", 0x52e3),
        ("entry_y", 0x52e4),
        ("scan_cursor", 0x52e5),
        ("fragments_left", 0x52e6),
        ("color_table_offset", 0x52e7),
        ("col_lo", 0x52e8),
        ("col_hi", 0x52e9),
        ("row", 0x52ea),
        ("x_velocity_bias", 0x52eb),
        ("y_velocity_bias", 0x52ec),
    ];
    let named: [(u16, &str); 13] = [
        (SHRAPNEL_SPAWN_COLOR_REROLLS, "SHRAPNEL_SPAWN_COLOR_REROLLS"),
        (SHRAPNEL_SPAWN_COLOR, "SHRAPNEL_SPAWN_COLOR"),
        (SHRAPNEL_SPAWN_KIND, "SHRAPNEL_SPAWN_KIND"),
        (SHRAPNEL_SPAWN_ENTRY_X, "SHRAPNEL_SPAWN_ENTRY_X"),
        (SHRAPNEL_SPAWN_ENTRY_Y, "SHRAPNEL_SPAWN_ENTRY_Y"),
        (SHRAPNEL_SPAWN_SCAN_CURSOR, "SHRAPNEL_SPAWN_SCAN_CURSOR"),
        (
            SHRAPNEL_SPAWN_FRAGMENTS_LEFT,
            "SHRAPNEL_SPAWN_FRAGMENTS_LEFT",
        ),
        (
            SHRAPNEL_SPAWN_COLOR_TABLE_OFFSET,
            "SHRAPNEL_SPAWN_COLOR_TABLE_OFFSET",
        ),
        (SHRAPNEL_SPAWN_COL_LO, "SHRAPNEL_SPAWN_COL_LO"),
        (SHRAPNEL_SPAWN_COL_HI, "SHRAPNEL_SPAWN_COL_HI"),
        (SHRAPNEL_SPAWN_ROW, "SHRAPNEL_SPAWN_ROW"),
        (
            SHRAPNEL_SPAWN_X_VELOCITY_BIAS,
            "SHRAPNEL_SPAWN_X_VELOCITY_BIAS",
        ),
        (
            SHRAPNEL_SPAWN_Y_VELOCITY_BIAS,
            "SHRAPNEL_SPAWN_Y_VELOCITY_BIAS",
        ),
    ];
    for cell in 0..listing.len() {
        let (role, address) = listing[cell];
        assert_eq!(
            named[cell].0,
            SHRAPNEL_SPAWN_BASE + cell as u16,
            "cell {cell} ({}) is not one byte past the cell before it: the block is a span, \
             not a stride - either a cell was renamed into the wrong slot or the base moved",
            named[cell].1
        );
        assert_eq!(
            named[cell].0, address,
            "{} sits at {:#06x} while the listing spells {role} at {:#06x}",
            named[cell].1, named[cell].0, address
        );
    }
    // The block is thirteen bytes wide...
    assert_eq!(
        SHRAPNEL_SPAWN_BASE + listing.len() as u16,
        0x52ed,
        "thirteen cells no longer cover $52E0..$52EC"
    );
    // ...and it is data, not code, by the map the runtime itself refuses to load.
    for (lo, hi) in CODE_RANGES {
        assert!(
            *hi <= SHRAPNEL_SPAWN_BASE || *lo > SHRAPNEL_SPAWN_BASE + 12,
            "the spawn block $52E0..$52EC now overlaps the code range {lo:#06x}..{hi:#06x}"
        );
    }
    // The burst-count table the `fragments_left` cell reads is the one the domain owns.
    assert_eq!(SHRAPNEL_SPAWN_COUNT_TABLE, 0x52d0);
    assert_eq!(COUNT_TAB.len(), 5, "per-kind table: contract is 0..=4");

    // (2) Run the routine once with a parameter frame whose six bytes are all distinct, so
    // a cell holding the wrong parameter cannot pass by coincidence.
    let sp = ShrapnelSpawn {
        kind: 1,
        row: 0x49,
        col_lo: 0x21,
        col_hi: 0x37,
        x_velocity_bias_raw: 0x05,
        y_velocity_bias_raw: 0x03,
    };
    // RNG chosen so `($42E5 >> 1) & 3` is non-zero: the colour-reroll budget takes the
    // `#$01` path (the `#$FF` path would leave $FE behind after one fragment).
    let rng: u16 = 0x1236;
    let prev_slot = 0;
    let mut m = SemanticMachine::new();
    let slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
    seed_machine(&mut m, &slots, rng, prev_slot);
    run_spawn(&mut m, &sp);

    let cell = |m: &SemanticMachine, at: u16| m.peek(at);
    assert_eq!(
        cell(&m, SHRAPNEL_SPAWN_KIND),
        sp.kind,
        "the kind the caller pushed is not what the block holds"
    );
    assert_eq!(
        cell(&m, SHRAPNEL_SPAWN_COLOR_TABLE_OFFSET),
        sp.kind << 4,
        "$52E7 is the same pushed byte as the kind, shifted four times"
    );
    assert_eq!(cell(&m, SHRAPNEL_SPAWN_COL_LO), sp.col_lo);
    assert_eq!(cell(&m, SHRAPNEL_SPAWN_COL_HI), sp.col_hi);
    assert_eq!(cell(&m, SHRAPNEL_SPAWN_ROW), sp.row);
    assert_eq!(
        cell(&m, SHRAPNEL_SPAWN_X_VELOCITY_BIAS),
        sp.x_velocity_bias_raw << 3,
        "$52EB holds the x-bias the entry shifted by three, not the raw push"
    );
    assert_eq!(
        cell(&m, SHRAPNEL_SPAWN_Y_VELOCITY_BIAS),
        sp.y_velocity_bias_raw << 3,
        "$52EC holds the y-bias the entry shifted by three, not the raw push"
    );
    assert_eq!(cell(&m, SHRAPNEL_SPAWN_ENTRY_X), ENTRY_X);
    assert_eq!(cell(&m, SHRAPNEL_SPAWN_ENTRY_Y), ENTRY_Y);
    // Scratch cells end on their exit values.
    assert_eq!(
        cell(&m, SHRAPNEL_SPAWN_FRAGMENTS_LEFT),
        0,
        "the call only leaves through the `BEQ` on this counter"
    );
    assert_eq!(
        cell(&m, SHRAPNEL_SPAWN_COLOR_REROLLS),
        0,
        "one fragment spent the `#$01` budget; a non-zero here means the pick ran twice"
    );
    // The scan resumed at the cursor it was handed, and the burst is the table entry plus
    // the low RNG half-byte it read before stepping the generator.
    let armed: Vec<usize> = (0..SHRAPNEL_SLOTS)
        .filter(|slot| m.peek(SHR_STATUS + *slot as u16) != 0)
        .collect();
    let expected = usize::from(COUNT_TAB[usize::from(sp.kind)]) + usize::from((rng as u8) & 3);
    assert_eq!(
        armed.len(),
        expected,
        "$52E6 was filled from $52D0[{}]={} plus RNG_LO&3={}",
        sp.kind,
        COUNT_TAB[usize::from(sp.kind)],
        (rng as u8) & 3
    );
    assert_eq!(
        armed,
        (1..=expected).collect::<Vec<_>>(),
        "the scan did not walk forward from the cursor it was handed"
    );
    // One colour cell serves the whole burst: the budget spent itself on the first
    // fragment, so every fragment installed the same `$52E1`.
    let colors: Vec<u8> = armed
        .iter()
        .map(|slot| m.peek(SHR_COLOR + *slot as u16))
        .collect();
    assert!(
        colors.windows(2).all(|w| w[0] == w[1]),
        "one spawn wrote more than one colour: {colors:02x?}"
    );
    assert!(
        COLOR_SETS.contains(&colors[0]),
        "$52E1 holds {:#04x}, which is not a row of the colour table at $52DC",
        colors[0]
    );
    assert_eq!(
        cell(&m, SHRAPNEL_SPAWN_COLOR),
        colors[0],
        "the installed colour is no longer the value the cell still holds"
    );
}

/// 【P217a】The spawner's **data island** — the eight tables at `$526C..$52DF` it reads
/// instead of computing, and the parameter block that starts exactly where they stop.
///
/// Pinned three ways, because a table address can be right in the registry and wrong in the
/// runtime at the same time:
/// 1. **law** — the six per-kind heads are `TABLE_BASE + n * TABLE_STRIDE`, and
///    `TABLE_STRIDE` is the domain's own five-entry width; the velocity mask is the one
///    table wider than the law, and the colour set is placed by *that* width.
/// 2. **span** — the fragment-class table runs from `$526C` up to the first per-kind table,
///    and the last colour row ends on the byte before [`crate::ram_map::SHRAPNEL_SPAWN_BASE`]:
///    `$526C..=$52DF` is tables, `$52E0..` is scratch, with no gap and no overlap.
/// 3. **content** — the bytes the runtime actually loads (post-boot image, non-code, so not
///    erased by `CODE_RANGES`) equal the arrays the domain updates. This is the check that
///    would notice a table off by one, which no amount of spelling agreement can.
#[test]
fn the_data_island_under_52c_is_the_eight_tables_the_domain_owns() {
    use crate::ram_map::{
        SHRAPNEL_SPAWN_BASE, SHRAPNEL_SPAWN_COLOR_SET, SHRAPNEL_SPAWN_COUNT_TABLE,
        SHRAPNEL_SPAWN_FRAGMENT_TABLE, SHRAPNEL_SPAWN_TABLE_BASE, SHRAPNEL_SPAWN_TABLE_STRIDE,
        SHRAPNEL_SPAWN_VELOCITY_MASK, SHRAPNEL_SPAWN_XPOS_HALF, SHRAPNEL_SPAWN_XPOS_MASK,
        SHRAPNEL_SPAWN_YPOS_HALF, SHRAPNEL_SPAWN_YPOS_MASK,
    };

    // (1) The law, against the addresses this file spells from the listing.
    let rows: [(u16, u16, &str); 6] = [
        (SHRAPNEL_SPAWN_YPOS_MASK, 0x52bc, "y_mask"),
        (SHRAPNEL_SPAWN_YPOS_HALF, 0x52c1, "y_half"),
        (SHRAPNEL_SPAWN_XPOS_MASK, 0x52c6, "x_mask"),
        (SHRAPNEL_SPAWN_XPOS_HALF, 0x52cb, "x_half"),
        (SHRAPNEL_SPAWN_COUNT_TABLE, 0x52d0, "count"),
        (SHRAPNEL_SPAWN_VELOCITY_MASK, 0x52d5, "velocity_mask"),
    ];
    for (table, (head, listing, role)) in rows.iter().enumerate() {
        assert_eq!(
            *head,
            SHRAPNEL_SPAWN_TABLE_BASE + table as u16 * SHRAPNEL_SPAWN_TABLE_STRIDE,
            "{role} is not row {table} of the stride-{} layout the island is laid out in",
            SHRAPNEL_SPAWN_TABLE_STRIDE
        );
        assert_eq!(
            *head, *listing,
            "{role} sits at {:#06x} while the listing spells {:#06x}",
            head, listing
        );
    }
    assert_eq!(SHRAPNEL_SPAWN_TABLE_BASE, 0x52bc);
    // The stride is the kind contract: five kinds, five entries per row.
    assert_eq!(
        usize::from(SHRAPNEL_SPAWN_TABLE_STRIDE),
        COUNT_TAB.len(),
        "the layout stride and the domain's count table disagree"
    );
    for (kind_table, name) in [
        (YPOS_MASK.as_slice(), "YPOS_MASK"),
        (YPOS_HALF.as_slice(), "YPOS_HALF"),
        (XPOS_MASK.as_slice(), "XPOS_MASK"),
        (XPOS_HALF.as_slice(), "XPOS_HALF"),
    ] {
        assert_eq!(
            kind_table.len(),
            usize::from(SHRAPNEL_SPAWN_TABLE_STRIDE),
            "{name} is not a five-entry row, so the stride law skips a row past it"
        );
    }
    // The velocity mask is the honest exception, and the colour set follows *its* width.
    assert_ne!(
        VEL_MASK.len(),
        usize::from(SHRAPNEL_SPAWN_TABLE_STRIDE),
        "if the velocity mask were five wide again, the colour set below it would move"
    );
    assert_eq!(
        SHRAPNEL_SPAWN_COLOR_SET,
        SHRAPNEL_SPAWN_VELOCITY_MASK + VEL_MASK.len() as u16,
        "$52DC is placed by the velocity mask's own width, not by the stride"
    );

    // (2) One span, no gap: class table, then six rows, then the colour set, then scratch.
    assert_eq!(
        SHRAPNEL_SPAWN_TABLE_BASE,
        SHRAPNEL_SPAWN_FRAGMENT_TABLE + FRAG_TYPE_TABLE.len() as u16,
        "$526C's fragment-class table is {} bytes wide; the per-kind rows no longer start \
         where it ends",
        FRAG_TYPE_TABLE.len()
    );
    assert_eq!(SHRAPNEL_SPAWN_FRAGMENT_TABLE, 0x526c);
    assert_eq!(
        SHRAPNEL_SPAWN_COLOR_SET + COLOR_SETS.len() as u16,
        SHRAPNEL_SPAWN_BASE,
        "the eight tables do not end on the byte before the spawn parameter block at $52E0"
    );

    // (3) Content: what the runtime loaded equals what the domain updates.
    let m = SemanticMachine::new();
    let island: [(u16, &[u8], &str); 8] = [
        (
            SHRAPNEL_SPAWN_FRAGMENT_TABLE,
            &FRAG_TYPE_TABLE,
            "FRAG_TYPE_TABLE",
        ),
        (SHRAPNEL_SPAWN_YPOS_MASK, &YPOS_MASK, "YPOS_MASK"),
        (SHRAPNEL_SPAWN_YPOS_HALF, &YPOS_HALF, "YPOS_HALF"),
        (SHRAPNEL_SPAWN_XPOS_MASK, &XPOS_MASK, "XPOS_MASK"),
        (SHRAPNEL_SPAWN_XPOS_HALF, &XPOS_HALF, "XPOS_HALF"),
        (SHRAPNEL_SPAWN_COUNT_TABLE, &COUNT_TAB, "COUNT_TAB"),
        (SHRAPNEL_SPAWN_VELOCITY_MASK, &VEL_MASK, "VEL_MASK"),
        (SHRAPNEL_SPAWN_COLOR_SET, &COLOR_SETS, "COLOR_SETS"),
    ];
    for (head, table, name) in island {
        let loaded: Vec<u8> = (0..table.len() as u16).map(|i| m.peek(head + i)).collect();
        assert_eq!(
            loaded, table,
            "{name} read from the runtime at {head:#06x} is not the table the domain indexes"
        );
    }
}
