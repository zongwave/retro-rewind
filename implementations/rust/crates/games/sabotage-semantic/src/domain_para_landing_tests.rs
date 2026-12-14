//! D4 differential: the `$4ABE` landing branch against `update_paras`.
//!
//! The motion half lives in `domain_para_tests.rs`; this file covers the
//! shared state a landing touches beyond the para records: the ground table
//! (`$43E5`, SafeLanding +1 / collateral −1), the BCD score (`$42EB`/`$42EC`,
//! +2 per `increase_score(2,0)`), the RNG (`$42E4`/`$42E5`, stepped per
//! fragment and XOR-ed with the score delta's low byte), the shrapnel pool
//! (type-0 bursts at the para's own position) and the spawn cursor (`$52E5`,
//! carried across the bursts).
//!
//! Machine facts the cases pin down: landing needs the stop row **strictly
//! below** the post-motion `y` (`$4B0D` CMP + BCS); the branch follows the
//! latched pre-motion status; the collateral branch (nonzero ground, columns
//! 16/21 exempt) falls through into NoCollateral, so a free-falling para
//! spawns two bursts and adds 4 points on a damaged column, one burst and 2
//! points elsewhere. The `check_fall_hit` draw-leg scan (wired in P57) stays
//! quiet in these fixtures because the records sit in distinct columns; the
//! mark chain itself is pinned frame-by-frame in `domain_tick_frame_tests.rs`.

use crate::SemanticMachine;
use sabotage_domain::{
    hires_line, update_paras, update_paras_with_page, Bcd16, Para, ParaWorld, Screen, Shrapnel,
    GROUND_COLUMNS, HIRES_PAGE_BASE, HIRES_PAGE_SIZE, PARA_BODY_ROW_OFFSET, PARA_SLOTS,
    SHRAPNEL_SLOTS,
};

const SENTINEL: u16 = 0x02ff;
const PARA_BASE: u16 = 0x436d;
const PARA_STRIDE: u16 = 5;
const GROUND_BASE: u16 = 0x43e5;
const CUR_SCORE_LO: u16 = 0x42eb;
const CUR_SCORE_HI: u16 = 0x42ec;
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
const SHRP_CURSOR: u16 = 0x52e5;
const SOUND_NUM: u16 = 0x6cd5;
const SOUND_CTR: u16 = 0x6cd6;
/// A pair value no writer in the game produces: a landing overwrites it with
/// its own leg byte, a frame without one does not.
const SOUND_SEED: [u8; 2] = [0x5a, 0x5a];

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

fn run_routine(m: &mut SemanticMachine) {
    m.cpu.sp = 0xfd;
    m.bus.ram[0x01fe] = (SENTINEL & 0xff) as u8;
    m.bus.ram[0x01ff] = (SENTINEL >> 8) as u8;
    m.cpu.pc = 0x4abe;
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

/// The shared landing state, seeded with distinct values on both sides.
struct LandingWorld {
    ground: [u8; GROUND_COLUMNS],
    shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
    score: Bcd16,
    rng: u16,
    cursor: u8,
    /// `$6CD5`/`$6CD6` — the sound pair the two landing legs write. It starts
    /// at [`SOUND_SEED`], so after a landing it names the leg (`0` safe,
    /// `7` free fall) and after a non-landing it is still the seed.
    sound: [u8; 2],
}

impl LandingWorld {
    fn new() -> Self {
        Self {
            ground: [0; GROUND_COLUMNS],
            shrapnel: std::array::from_fn(|_| patterned_free()),
            score: Bcd16::new(0x34, 0x12),
            rng: 0x1234,
            cursor: 0,
            sound: SOUND_SEED,
        }
    }

    fn para_world(&mut self) -> ParaWorld<'_> {
        ParaWorld {
            ground: &mut self.ground,
            shrapnel: &mut self.shrapnel,
            score: &mut self.score,
            rng: &mut self.rng,
            shrapnel_cursor: &mut self.cursor,
            sound: &mut self.sound,
        }
    }

    fn seed_machine(&self, m: &mut SemanticMachine) {
        m.poke(SOUND_NUM, SOUND_SEED[0]);
        m.poke(SOUND_CTR, SOUND_SEED[1]);
        for (column, &height) in self.ground.iter().enumerate() {
            m.poke(GROUND_BASE + column as u16, height);
        }
        m.poke(CUR_SCORE_LO, self.score.lo);
        m.poke(CUR_SCORE_HI, self.score.hi);
        m.poke(RNG_LO, self.rng as u8);
        m.poke(RNG_HI, (self.rng >> 8) as u8);
        m.poke(SHRP_CURSOR, self.cursor);
        for addr in SHR_XPIX8..SHR_XPIX8 + SHR_FOOTPRINT {
            m.poke(addr, 0);
        }
        for (slot, s) in self.shrapnel.iter().enumerate() {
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
    }

    fn assert_matches(&self, m: &SemanticMachine, name: &str) {
        let rng = m.peek(RNG_LO) as u16 | (m.peek(RNG_HI) as u16) << 8;
        assert_eq!(rng, self.rng, "{name}: rng");
        assert_eq!(
            (m.peek(CUR_SCORE_LO), m.peek(CUR_SCORE_HI)),
            (self.score.lo, self.score.hi),
            "{name}: score"
        );
        assert_eq!(m.peek(SHRP_CURSOR), self.cursor, "{name}: cursor");
        // The pair is the leg's signature: the safe leg stores `0`, the
        // free-fall leg stores `7`, both with the step byte at `0`.
        assert_eq!(
            [m.peek(SOUND_NUM), m.peek(SOUND_CTR)],
            self.sound,
            "{name}: sound pair"
        );
        for (column, &height) in self.ground.iter().enumerate() {
            assert_eq!(
                m.peek(GROUND_BASE + column as u16),
                height,
                "{name}: ground column {column}"
            );
        }
        let shrapnel: [Shrapnel; SHRAPNEL_SLOTS] = std::array::from_fn(|slot| {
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
        });
        assert_eq!(shrapnel, self.shrapnel, "{name}: shrapnel");
    }
}

/// Seeds the machine from the pristine world, runs the routine, then applies
/// the pure function to `world` itself — the tests inspect the post-landing
/// state through that same reference — and returns the expected para records.
fn diff_case(
    name: &str,
    slots: &[Para; PARA_SLOTS],
    world: &mut LandingWorld,
) -> [Para; PARA_SLOTS] {
    let mut expected = *slots;

    let mut m = SemanticMachine::new();
    seed_paras(&mut m, slots);
    world.seed_machine(&mut m);
    run_routine(&mut m);

    update_paras(&mut expected, &mut world.para_world());

    assert_eq!(read_paras(&m), expected, "{name}: para records");
    world.assert_matches(&m, name);
    expected
}

fn para(status: u8, column: u8, y: u8) -> Para {
    Para {
        status,
        old_status: 0,
        x: column,
        y,
        old_y: 0xa5,
    }
}

fn inactive_slots() -> [Para; PARA_SLOTS] {
    [Para::default(); PARA_SLOTS]
}

fn seed_paras(m: &mut SemanticMachine, slots: &[Para; PARA_SLOTS]) {
    for (slot, p) in slots.iter().enumerate() {
        let base = PARA_BASE + slot as u16 * PARA_STRIDE;
        for field in 0..PARA_STRIDE {
            m.poke(base + field, 0);
        }
        let bytes = [p.status, p.old_status, p.x, p.y, p.old_y];
        for (field, &value) in bytes.iter().enumerate() {
            m.poke(base + field as u16, value);
        }
    }
}

fn read_paras(m: &SemanticMachine) -> [Para; PARA_SLOTS] {
    std::array::from_fn(|slot| {
        let base = PARA_BASE + slot as u16 * PARA_STRIDE;
        Para {
            status: m.peek(base),
            old_status: m.peek(base + 1),
            x: m.peek(base + 2),
            y: m.peek(base + 3),
            old_y: m.peek(base + 4),
        }
    })
}

/// A free shrapnel slot with a distinctive pattern in every field: the
/// `old_*` mirrors must survive the bursts and every written field must show
/// up in the pool.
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

#[test]
fn a_chute_safe_lands_and_raises_the_ground() {
    // Chute at y=180 descends to 181 > stop row $B4 (ground 0): the landing
    // branch fires, the record clears at 181 (the stop row only reaches the
    // draw latch), ground column 5 rises to 1, no shrapnel, no score.
    let mut slots = inactive_slots();
    slots[0] = para(3, 5, 180);
    let mut world = LandingWorld::new();
    diff_case("chute safe landing", &slots, &mut world);
    assert_eq!(world.ground[5], 1);
    assert_eq!(world.score, Bcd16::new(0x34, 0x12));
    assert!(world.shrapnel.iter().all(|s| s.status == 0));
}

#[test]
fn the_stop_row_equality_does_not_land() {
    // Off-by-one: the chute reaches exactly the stop row (180 == $B4); the
    // CMP + BCS skips, so the record stays active one frame longer.
    let mut slots = inactive_slots();
    slots[0] = para(3, 5, 179);
    let mut world = LandingWorld::new();
    let after = diff_case("stop row equality", &slots, &mut world);
    assert_eq!(after[0].y, 180);
    assert_eq!(after[0].status, 3);
    assert_eq!(world.ground[5], 0);
}

#[test]
fn a_free_fall_on_undamaged_ground_bursts_once() {
    // Free fall at y=178 drops to 181 > 180: land, ground stays 0
    // (NoCollateral), one type-0 burst at the para's own position, +2 score.
    let mut slots = inactive_slots();
    slots[0] = para(0xff, 7, 178);
    let mut world = LandingWorld::new();
    diff_case("free fall no collateral", &slots, &mut world);
    assert_eq!(world.ground[7], 0);
    assert_eq!(world.score.value(), 1236);
    assert!(world.shrapnel.iter().any(|s| s.status != 0));
}

#[test]
fn a_free_fall_on_damaged_ground_bursts_twice() {
    // Ground 3 at column 9 (stop row $A5 = 165): the countdown para's
    // post-motion y is 166 > 165, so the record clears at 166, the ground
    // falls to 2, and the collateral fall-through spawns two type-0 bursts
    // and adds 4 points. The cursor must carry across the two bursts.
    let mut slots = inactive_slots();
    slots[0] = para(0xfe, 9, 163);
    let mut world = LandingWorld::new();
    world.ground[9] = 3;
    diff_case("free fall collateral", &slots, &mut world);
    assert_eq!(world.ground[9], 2);
    assert_eq!(world.score.value(), 1238);
    let spawned = world.shrapnel.iter().filter(|s| s.status != 0).count();
    // Each type-0 burst places >= 6 fragments; later placements may
    // overwrite earlier ones (frag_type 1/2 stay "free" under the status < 3
    // rule), so the board must hold at least one burst's worth.
    assert!(spawned >= 6, "both bursts must claim slots, got {spawned}");
}

#[test]
fn the_protected_columns_never_take_collateral() {
    // Columns 16 and 21 keep their ground even for a free fall: one burst,
    // +2 score each.
    for column in [16u8, 21] {
        let mut slots = inactive_slots();
        slots[0] = para(0xff, column, 178);
        let mut world = LandingWorld::new();
        world.ground[column as usize] = 2;
        diff_case("protected column", &slots, &mut world);
        assert_eq!(world.ground[column as usize], 2);
        assert_eq!(world.score.value(), 1236);
    }
}

#[test]
fn a_countdown_crossing_the_floor_lands_as_free_fall() {
    // Status $80 decays to $7F but the latch is the pre-motion $80: the
    // landing branch reads it as negative, so ground 0 takes the NoCollateral
    // path (one burst, +2).
    let mut slots = inactive_slots();
    slots[0] = para(0x80, 11, 179);
    let mut world = LandingWorld::new();
    diff_case("countdown floor landing", &slots, &mut world);
    assert_eq!(world.ground[11], 0);
    assert_eq!(world.score.value(), 1236);
}

#[test]
fn two_landings_share_the_cursor_in_record_order() {
    // Slot 0 (ground 0, NoCollateral) then slot 1 (ground 2, collateral):
    // three bursts run back to back, so the cursor threads through all of
    // them and the score adds 2 + 4.
    let mut slots = inactive_slots();
    slots[0] = para(0xff, 5, 178);
    slots[1] = para(0xff, 6, 178);
    let mut world = LandingWorld::new();
    world.ground[6] = 2;
    diff_case("two landings", &slots, &mut world);
    assert_eq!(world.ground[5], 0);
    assert_eq!(world.ground[6], 1);
    assert_eq!(world.score.value(), 1240);
}

#[test]
fn a_far_para_leaves_the_world_alone() {
    // Motion without landing: every shared value must come back untouched.
    let mut slots = inactive_slots();
    slots[0] = para(3, 10, 100);
    let mut world = LandingWorld::new();
    let before_ground = world.ground;
    let before_shrapnel = world.shrapnel;
    let before_score = world.score;
    let before_rng = world.rng;
    let before_cursor = world.cursor;
    diff_case("no landing", &slots, &mut world);
    assert_eq!(world.ground, before_ground, "ground untouched");
    assert_eq!(world.shrapnel, before_shrapnel, "shrapnel untouched");
    assert_eq!(world.score, before_score, "score untouched");
    assert_eq!(world.rng, before_rng, "rng untouched");
    assert_eq!(world.cursor, before_cursor, "cursor untouched");
}

/// P94c: the collateral body at `$4B3D` merges at the row `$4B38` left in `X`,
/// which is `PARA_STOP_ROW[height_found - 1]` — the height the record **found**
/// at `$4B22`, not the dug height it stores back. `DEC $43E5,X` at `$4B2F` is a
/// read-modify-write on RAM: it lowers the column and leaves `A` alone, so
/// `TAY`/`DEY` step from the value the branch arrived with.
///
/// Three heights are run because the index is what is at stake: `height - 1`
/// must be `0`, `1` and `5`, not `height - 2`. The `$291B` ride only ever
/// reached `height = 2`, where a `height - 2` reading drops the body one table
/// entry — five pixel rows — and that offset is what broke that ride's page at
/// frame 4371 (column 34, rows 179-189). The `height = 1` case is what retires
/// the same misreading's other consequence: with `A` believed to hold the dug
/// height, `Y` becomes `$00 - 1`, so `$4B38` was thought to read `$4D4A + $FF`
/// = `$4DE9`, a byte of the `$4D5E` hires row-hi table; the machine never gets
/// there, because `$4B25` turns a zero-height column away **before** the dig and
/// `$4B2F` does not change `A`, so the index cannot leave `0..=14`.
///
/// Each case is a routine-scope page differential: the record's own erase leg
/// runs at `old_y = $A5`, so it owns rows 169-174 and no spray band here
/// overlaps it, and the whole 8 KiB page must come back equal on both sides.
#[test]
fn the_collateral_spray_row_uses_the_pre_dig_height() {
    /// `(height found at $4B22, first spray row)` — the second is
    /// `PARA_STOP_ROW[height - 1] + 4`, the four `INX` of `$4BCB`.
    const CASES: [(u8, u8); 3] = [(1, 184), (2, 179), (6, 159)];
    for (height, first_spray_row) in CASES {
        let mut slots = inactive_slots();
        slots[0] = Para {
            status: 0xff,
            old_status: 0xff,
            x: 34,
            // Post-motion y is $B0 + 3 = $B3 (free fall adds three): every
            // height in `CASES` puts this column's stop row strictly below it
            // (`$4B0D` compares against the *post*-motion record), so the
            // record lands and the collateral branch runs.
            y: 0xb0,
            old_y: 0xa5,
        };
        let mut world = LandingWorld::new();
        world.ground[34] = height;

        let mut m = SemanticMachine::new();
        seed_paras(&mut m, &slots);
        world.seed_machine(&mut m);
        for addr in HIRES_PAGE_BASE..HIRES_PAGE_BASE + HIRES_PAGE_SIZE as u16 {
            m.poke(addr, 0);
        }

        run_routine(&mut m);
        let machine_page: Vec<u8> = (HIRES_PAGE_BASE..HIRES_PAGE_BASE + HIRES_PAGE_SIZE as u16)
            .map(|addr| m.peek(addr))
            .collect();
        // The two `increase_score` calls redraw the scoreboard digits, so the
        // census stays inside the band the two sprite legs can reach.
        let merged_rows: Vec<u8> = (150u8..192)
            .filter(|&row| {
                let addr = usize::from(hires_line(row) + 34 - HIRES_PAGE_BASE);
                machine_page[addr] != 0
            })
            .collect();
        let mut expected_rows: Vec<u8> = (169u8..=174)
            .chain(first_spray_row..first_spray_row + 6)
            .collect();
        expected_rows.sort_unstable();
        assert_eq!(
            merged_rows, expected_rows,
            "height {height}: column 34 rows the pass merged (169-174 is the erase leg)"
        );

        let mut expected = slots;
        let mut screen = Screen::new();
        update_paras_with_page(&mut expected, &mut world.para_world(), &mut screen);
        assert_eq!(read_paras(&m), expected, "height {height}: para records");
        world.assert_matches(&m, &format!("height {height}"));
        assert_eq!(
            machine_page.as_slice(),
            screen.page(),
            "height {height}: the whole 8 KiB page"
        );
    }
}

/// P95b: the SafeLanding latch at `$4B76`-`$4B78` decides what the **last** paint
/// of a landing pass looks like.
///
/// A chute record that reaches its column's stop row takes the `$4B6B` leg: the
/// pair `$6CD5/$6CD6` is silenced (`$4B6D`/`$4B70`), the ground column is raised
/// (`$4B73`), and `$4B76-$4B78` stores `$FF` into the draw latch. So the frame's
/// own draw leg (`$4B97`) paints the **no-chute body** at the stop row — six rows
/// starting `PARA_BODY_ROW_OFFSET` below it — and not the ten-row canopy the
/// record fell with. Both legs share the erase: the `$4B7A` erase runs first, at
/// `old_y`, and clears the canopy drawn one row above.
///
/// The three heights put the landed body at different depths, so a reading that
/// mixed up the latch (`pre_status` instead of `$FF` — a ten-row canopy at the
/// stop row) or dropped the paint entirely (the `$4BB1` delay branch, which is
/// what the **free-fall** leg takes via its `$00` store) both show up red here,
/// not just as a row offset.
#[test]
fn a_safe_landing_erases_its_chute_and_paints_the_landed_body() {
    /// `(the height the record found, its column's stop row)`.
    const CASES: [(u8, u8); 3] = [(0, 0xb4), (2, 0xaa), (4, 0xa0)];
    const COLUMN: u8 = 30;
    /// How many chute frames the descent needs: the record starts four rows
    /// above its stop row and the chute descends one row per pass (`$4AF9`).
    const DESCENT_FRAMES: u32 = 6;

    for (height, stop_row) in CASES {
        let mut slots = inactive_slots();
        slots[0] = Para {
            // A countdown-free chute status: stays `6`, so every frame of the
            // descent draws the canopy and the landing branch takes the
            // `(pre_status as i8) >= 0` SafeLanding side.
            status: 6,
            old_status: 6,
            x: COLUMN,
            y: stop_row - 4,
            old_y: stop_row - 5,
        };
        let mut world = LandingWorld::new();
        world.ground[usize::from(COLUMN)] = height;

        let mut m = SemanticMachine::new();
        seed_paras(&mut m, &slots);
        world.seed_machine(&mut m);
        for addr in HIRES_PAGE_BASE..HIRES_PAGE_BASE + HIRES_PAGE_SIZE as u16 {
            m.poke(addr, 0);
        }

        let mut expected = slots;
        let mut screen = Screen::new();
        let mut landing: Option<(u32, Vec<u8>)> = None;
        for frame in 0..DESCENT_FRAMES {
            run_routine(&mut m);
            let page: Vec<u8> = (HIRES_PAGE_BASE..HIRES_PAGE_BASE + HIRES_PAGE_SIZE as u16)
                .map(|addr| m.peek(addr))
                .collect();
            update_paras_with_page(&mut expected, &mut world.para_world(), &mut screen);
            assert_eq!(
                read_paras(&m),
                expected,
                "height {height} frame {frame}: para records"
            );
            world.assert_matches(&m, &format!("height {height} frame {frame}"));
            assert_eq!(
                page.as_slice(),
                screen.page(),
                "height {height} frame {frame}: the whole 8 KiB page"
            );
            if expected[0].status == 0 {
                assert_eq!(
                    expected[0].y,
                    stop_row + 1,
                    "height {height}: post-motion y"
                );
                landing = Some((frame, page));
                break;
            }
        }
        let (frame, page) = landing.unwrap_or_else(|| panic!("height {height}: never landed"));

        // The leg's own signature, read off the machine, not off the domain.
        assert_eq!(
            [m.peek(SOUND_NUM), m.peek(SOUND_CTR)],
            [0, 0],
            "height {height}: the SafeLanding pair ($4B6D/$4B70)"
        );
        assert_eq!(
            m.peek(GROUND_BASE + u16::from(COLUMN)),
            height + 1,
            "height {height}: the ground the leg raised ($4B73)"
        );
        assert_eq!(
            world.ground[usize::from(COLUMN)],
            height + 1,
            "height {height}: domain ground after the leg"
        );

        // The shape of the last paint, taken over the **whole** page: a
        // SafeLanding moves no score and spawns no fragment, so the only bytes
        // that may be lit are the six body cells, four rows below the stop row.
        // A `$4B76` latch read as the record's own status would light ten canopy
        // rows from the stop row instead; read as the free fall's `$00`, the
        // page would come back empty.
        let lit: Vec<(u8, u8)> = (0u8..192)
            .flat_map(|row| (0u8..40).map(move |column| (row, column)))
            .filter(|&(row, column)| {
                let addr = usize::from(hires_line(row) + u16::from(column) - HIRES_PAGE_BASE);
                page[addr] != 0
            })
            .collect();
        assert_eq!(
            lit,
            (stop_row - 5..stop_row + PARA_BODY_ROW_OFFSET + 6)
                .map(|row| (row, COLUMN))
                .collect::<Vec<(u8, u8)>>(),
            "height {height} frame {frame}: the lit cells of the whole page after the landing"
        );

        // The landed body is terrain: the next pass finds an inactive record,
        // whose erase leg has no drawer (`$4BB1`'s status-0 branch), so the page
        // must not move.
        run_routine(&mut m);
        let after: Vec<u8> = (HIRES_PAGE_BASE..HIRES_PAGE_BASE + HIRES_PAGE_SIZE as u16)
            .map(|addr| m.peek(addr))
            .collect();
        update_paras_with_page(&mut expected, &mut world.para_world(), &mut screen);
        assert_eq!(
            screen.page(),
            after.as_slice(),
            "height {height}: the domain's page after the frame following the landing"
        );
        assert_eq!(
            after, page,
            "height {height}: the frame after a SafeLanding redrew the landed body"
        );
    }
}
