//! D4 differential: the gun-timer tail (`$41E8-$4204`) and its explode
//! edge against `gun_timer_step`.
//!
//! The board runs a whole machine frame from `MAIN` and diffs the bytes the
//! tail owns: `$42E8` (the timer), `$42EA` (the gun angle — the explode
//! edge zeroes it), the fourteen shrapnel records (`$5850`, twelve
//! parallel fields), `$52E5` (the slot-scan cursor), `$42E4/$42E5` (the
//! RNG word) and, for the restart cases, `$42E6/$42E7` (the high score —
//! the warm-init copy).
//!
//! The frame seed keeps the tail isolated (the fire fixture's inert body,
//! minus the fire path):
//! - `$4263` = 0 skips the `$412F` group — no update_shells, no saboteur
//!   walk, and exactly two `check_button` calls;
//! - `$42DF` = 0 makes both calls inert — the debounce counter and the
//!   fire path stay out of the board;
//! - the keyboard reads `$C000` = `$00` (no key) and both paddles read
//!   released (`$34`, equal to the seeded previous readings), so the input
//!   section runs its small case: the sel flag is clear, so the paddle
//!   number flips and nothing else moves — the desired angle stays at the
//!   seed, the turret step is a no-op and the angle the tail sees is the
//!   seeded one (the `$4159` redraw_gun is the `BEQ` no-op too: `$42E9`
//!   latches the seeded angle);
//! - `$42D7` = 2 keeps the flier-create gate above its fire, `$42BB` = 0
//!   keeps do_updates' copy-protection counter off its wrap, the flier
//!   footprint is zeroed (the boot image leaks ROM bytes into `$4345`) and
//!   the frame-head bytes stay zero (the head's simplest path).
//!
//! Between the two `check_button` calls the machine runs `update_shrapnel`
//! (`$52EE`), which spends the fourteen-step RNG chain even on an empty
//! board and moves any seeded fragment — the domain side replays it.
//!
//! The restart cases (`$42E8` = `$01`) are the ones where the machine does
//! not return to `MAIN`: the tail's DEC hits zero and the machine leaves
//! for `warm_init` (`$400E`). `run_frame` stops at the warm-init key loop
//! (`$4044`), after the prologue the tail diff does not observe — the high
//! score copy, `print_title` (text-page writes only), the pause loop and
//! `KBDSTRB` — so the board diff still lands; the key loop itself and the
//! `init_game` board reset stay out (a pending slice).
//!
//! The `redraw_gun`/`draw_gun_base` **page** XORs stay out of this harness
//! only because it runs `screen: None`; the `$6C5B` once flag no longer does —
//! it is RAM (`$6C5B` is a spare byte between the `rts` at `$6C5A` and the
//! `php` at `$6C5C`) and rides the board, so the explode edge's 0→1 store is a
//! predicted transition rather than a side effect. The `$42E9` old-angle latch is pure
//! RAM and now rides the board: the `$4159` call is the `BEQ` no-op that
//! keeps the seeded value, and the explode edge's redraw_gun tail
//! (`LDA $42EA; STA $42E9`) latches the zeroed angle. The six spawn bytes,
//! the timer DEC/reload, the latch and the warm-init copy are the
//! observable remainder.

use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::{
    check_button_step, gun_timer_step, promote_high_score, update_shrapnel, Bcd16, ButtonWorld,
    GunTimerOutcome, GunTimerWorld, Shrapnel, SHRAPNEL_SLOTS,
};

const GUN_TIMER: u16 = 0x42e8;
const HIGH_LO: u16 = 0x42e6;
const HIGH_HI: u16 = 0x42e7;
const SET_TO_ONE: u16 = 0x4263;
const FLIER_CREATE_COUNTER: u16 = 0x42d7;
const CP_CHECK_CTR: u16 = 0x42bb;
const DELAY_COUNTER: u16 = 0x42d9;
const BOMBER_MODE: u16 = 0x42da;
const BOMB_DROP_COUNTER: u16 = 0x42db;
const DIFFICULTY: u16 = 0x42e0;
const DESIRED_GUN_ANGLE: u16 = 0x42e1;
const HELI_MODE_LO: u16 = 0x42e2;
const HELI_MODE_HI: u16 = 0x42e3;
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
const OLD_GUN_ANGLE: u16 = 0x42e9;
const GUN_ANGLE: u16 = 0x42ea;
const SCORE_LO: u16 = 0x42eb;
const SCORE_HI: u16 = 0x42ec;
const PADDLE_PREV: u16 = 0x42dc;
const PADDLE_NUM: u16 = 0x42de;
const PADDLE_SEL_FLAG: u16 = 0x42df;
const PARA_DROP_THRESHOLD: u16 = 0x42ed;
const FLIER_CREATE_THRESHOLD: u16 = 0x42ee;
const WAVE_COUNTER: u16 = 0x42ef;
const FLIER_BASE: u16 = 0x4345;
const FLIER_FOOTPRINT: u16 = 4 * 10;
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
const SHR_CURSOR: u16 = 0x52e5;
/// `$6C5B`: `explode_gun`'s gun-pedestal once flag.
const GUN_BASE_ONCE: u16 = 0x6c5b;

/// The full-frame seed: the gun timer, the gun angle, the shrapnel board,
/// the scan cursor, the RNG word and the score pair.
#[derive(Clone, Copy, Debug)]
struct GunTimerSeed {
    gun_timer: u8,
    gun_angle: u8,
    shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
    cursor: u8,
    rng: u16,
    score: Bcd16,
    high_score: Bcd16,
    /// RAM `$6C5B` at seed time: whether an explosion has already drawn the
    /// gun pedestal since init. Seeded on **both** sides, so the explode
    /// edge's store is a prediction rather than an unobserved side effect.
    gun_base_drawn: bool,
}

impl GunTimerSeed {
    fn new(gun_timer: u8) -> Self {
        Self {
            gun_timer,
            gun_angle: 0x20,
            shrapnel: [Shrapnel::default(); SHRAPNEL_SLOTS],
            cursor: 0,
            rng: 0xabcd,
            score: Bcd16::new(0x34, 0x12),
            high_score: Bcd16::new(0x00, 0x00),
            gun_base_drawn: false,
        }
    }

    fn with_shrapnel(mut self, shrapnel: [Shrapnel; SHRAPNEL_SLOTS], cursor: u8) -> Self {
        self.shrapnel = shrapnel;
        self.cursor = cursor;
        self
    }

    fn with_gun_base_drawn(mut self, gun_base_drawn: bool) -> Self {
        self.gun_base_drawn = gun_base_drawn;
        self
    }

    fn with_high_score(mut self, high_score: Bcd16) -> Self {
        self.high_score = high_score;
        self
    }
}

/// The diffed board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct GunTimerBoard {
    gun_timer: u8,
    gun_angle: u8,
    old_gun_angle: u8,
    shrapnel: [Shrapnel; SHRAPNEL_SLOTS],
    cursor: u8,
    rng: u16,
    high_score: Bcd16,
    gun_base_drawn: bool,
}

/// Apply the steps the frame runs, in machine order, and run the machine
/// frame; diff the full board and return the machine-side board.
fn diff_case(name: &str, seed: &GunTimerSeed) -> GunTimerBoard {
    let mut gun_timer = seed.gun_timer;
    let mut gun_angle = seed.gun_angle;
    // The domain-side latch starts at the seeded value — the same byte the
    // machine is poked with — so the diff sees the whole latch history:
    // the `$4159` `BEQ` no-op keeps it, the explode edge lands it on zero.
    let mut old_gun_angle = seed.gun_angle;
    let mut shrapnel = seed.shrapnel;
    let mut cursor = seed.cursor;
    let mut rng = seed.rng;
    let mut sel = 0;
    let mut button_counter = 0;

    // #1 — the `$427D` call inside `do_updates` (inert: the sel flag is
    // clear).
    check_button_step(
        &mut ButtonWorld {
            paddle_sel_flag: &mut sel,
            button_fire_counter: &mut button_counter,
        },
        0,
        [false, false],
    );
    // `$52EE` — the fourteen-step RNG chain; the seed fragments move.
    update_shrapnel(&mut shrapnel, &mut rng, seed.gun_timer);
    // #2 — the `$415C` call.
    check_button_step(
        &mut ButtonWorld {
            paddle_sel_flag: &mut sel,
            button_fire_counter: &mut button_counter,
        },
        0,
        [false, false],
    );
    // `$41E8` — the tail under test; the restart case mirrors the tick's
    // warm-init prologue (the high-score copy).
    let mut gun_base_drawn = seed.gun_base_drawn;
    let outcome = gun_timer_step(&mut GunTimerWorld {
        exploding_gun_counter: &mut gun_timer,
        current_gun_angle: &mut gun_angle,
        old_gun_angle: &mut old_gun_angle,
        screen: None,
        shrapnel: &mut shrapnel,
        shrapnel_cursor: &mut cursor,
        rng: &mut rng,
        gun_base_drawn: &mut gun_base_drawn,
    });
    let mut high_score = seed.high_score;
    if outcome == GunTimerOutcome::Restart {
        high_score = promote_high_score(seed.score, high_score);
    }

    let mut m = SemanticMachine::new();
    seed_machine(&mut m, seed);
    m.button_down(0, false);
    m.button_down(1, false);
    // Both paddles released: count 0 → reading `$34`, equal to the seeded
    // previous readings — the input section's small case.
    m.set_paddle(0, 0.0);
    m.set_paddle(1, 0.0);
    m.cpu.pc = MAIN;
    m.cpu.sp = 0xfd;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    let end = m.run_frame(4_000_000);
    let expected_end = if outcome == GunTimerOutcome::Restart {
        KEYLOOP
    } else {
        MAIN
    };
    assert_eq!(
        end, expected_end,
        "{name}: the frame did not end at the expected boundary (pc=${end:04X})"
    );
    let board = GunTimerBoard {
        gun_timer: m.peek(GUN_TIMER),
        gun_angle: m.peek(GUN_ANGLE),
        old_gun_angle: m.peek(OLD_GUN_ANGLE),
        shrapnel: read_shrapnel(&m),
        cursor: m.peek(SHR_CURSOR),
        rng: m.peek(RNG_LO) as u16 | (m.peek(RNG_HI) as u16) << 8,
        high_score: Bcd16::new(m.peek(HIGH_LO), m.peek(HIGH_HI)),
        gun_base_drawn: m.peek(GUN_BASE_ONCE) != 0,
    };
    assert_eq!(
        board,
        GunTimerBoard {
            gun_timer,
            gun_angle,
            old_gun_angle,
            shrapnel,
            cursor,
            rng,
            high_score,
            gun_base_drawn,
        },
        "{name}: the board drifted from the domain tail"
    );
    board
}

fn seed_machine(m: &mut SemanticMachine, seed: &GunTimerSeed) {
    // Zero the flier footprint first — the boot image leaks ROM bytes into
    // `$4345`, and `update_fliers` moves the records every frame.
    for addr in FLIER_BASE..FLIER_BASE + FLIER_FOOTPRINT {
        m.poke(addr, 0);
    }
    // The inert-body seed: every frame the head runs the body, and the
    // body must stay clear of the diffed bytes.
    m.poke(SET_TO_ONE, 0);
    m.poke(FLIER_CREATE_COUNTER, 2);
    m.poke(CP_CHECK_CTR, 0);
    // The frame-head bytes: zero keeps the head on its simplest path (the
    // mode counters bump once and the head jumps to the update group).
    m.poke(DELAY_COUNTER, 0);
    m.poke(BOMBER_MODE, 0);
    m.poke(BOMB_DROP_COUNTER, 0);
    m.poke(DIFFICULTY, 0);
    m.poke(HELI_MODE_LO, 0);
    m.poke(HELI_MODE_HI, 0);
    m.poke(PARA_DROP_THRESHOLD, 0);
    m.poke(FLIER_CREATE_THRESHOLD, 0);
    m.poke(WAVE_COUNTER, 0);
    // The gun: target equals current (rotation delta zero), the old-angle
    // latch equals current (the `$4159` redraw is the `BEQ` no-op) and the
    // timer carries the seed.
    m.poke(DESIRED_GUN_ANGLE, seed.gun_angle);
    m.poke(GUN_ANGLE, seed.gun_angle);
    m.poke(OLD_GUN_ANGLE, seed.gun_angle);
    m.poke(GUN_TIMER, seed.gun_timer);
    m.poke(GUN_BASE_ONCE, u8::from(seed.gun_base_drawn));
    // The input bytes: the previous readings equal the released reading
    // and the sel flag is clear — both check_button calls are inert and
    // the input section runs its small case.
    m.poke(PADDLE_PREV, 0x34);
    m.poke(PADDLE_PREV + 1, 0x34);
    m.poke(PADDLE_SEL_FLAG, 0);
    m.poke(PADDLE_NUM, 0);
    // The board bytes.
    seed_shrapnel(m, &seed.shrapnel);
    m.poke(SHR_CURSOR, seed.cursor);
    m.poke(RNG_LO, (seed.rng & 0xff) as u8);
    m.poke(RNG_HI, (seed.rng >> 8) as u8);
    m.poke(SCORE_LO, seed.score.lo);
    m.poke(SCORE_HI, seed.score.hi);
    m.poke(HIGH_LO, seed.high_score.lo);
    m.poke(HIGH_HI, seed.high_score.hi);
}

fn seed_shrapnel(m: &mut SemanticMachine, slots: &[Shrapnel; SHRAPNEL_SLOTS]) {
    for (slot, s) in slots.iter().enumerate() {
        let index = slot as u16;
        m.poke(SHR_XPIX8 + index, s.x_pixel_x8);
        m.poke(SHR_XCOL + index, s.x_column);
        m.poke(SHR_XVEL + index, s.x_velocity);
        m.poke(SHR_Y + index, s.y);
        m.poke(SHR_YVEL + index, s.y_velocity);
        m.poke(SHR_STATUS + index, s.status);
        m.poke(SHR_COLOR + index, s.color);
        m.poke(SHR_OLD_XPIX8 + index, s.old_x_pixel_x8);
        m.poke(SHR_OLD_XCOL + index, s.old_x_column);
        m.poke(SHR_OLD_Y + index, s.old_y);
        m.poke(SHR_OLD_STATUS + index, s.old_status);
        m.poke(SHR_OLD_COLOR + index, s.old_color);
    }
}

fn read_shrapnel(m: &SemanticMachine) -> [Shrapnel; SHRAPNEL_SLOTS] {
    std::array::from_fn(|slot| {
        let index = slot as u16;
        Shrapnel {
            x_pixel_x8: m.peek(SHR_XPIX8 + index),
            x_column: m.peek(SHR_XCOL + index),
            x_velocity: m.peek(SHR_XVEL + index),
            y: m.peek(SHR_Y + index),
            y_velocity: m.peek(SHR_YVEL + index),
            status: m.peek(SHR_STATUS + index),
            color: m.peek(SHR_COLOR + index),
            old_x_pixel_x8: m.peek(SHR_OLD_XPIX8 + index),
            old_x_column: m.peek(SHR_OLD_XCOL + index),
            old_y: m.peek(SHR_OLD_Y + index),
            old_status: m.peek(SHR_OLD_STATUS + index),
            old_color: m.peek(SHR_OLD_COLOR + index),
        }
    })
}

#[test]
fn a_zero_timer_jumps_back_without_writing() {
    // `$41E8-$41ED`: the BNE not taken — the frame returns to `MAIN` with
    // the board untouched (the empty board's fourteen-step chain still
    // rides the RNG).
    let seed = GunTimerSeed::new(0);
    let board = diff_case("timer zero", &seed);
    assert_eq!(board.gun_timer, 0);
    assert_eq!(board.gun_angle, seed.gun_angle);
    // The `$4159` redraw is the `BEQ` no-op — the latch keeps the seed.
    assert_eq!(board.old_gun_angle, seed.gun_angle);
    assert_eq!(board.shrapnel, [Shrapnel::default(); SHRAPNEL_SLOTS]);
    assert_eq!(board.cursor, 0);
    assert_eq!(board.rng, 0xd4e8);
    assert_eq!(board.high_score, seed.high_score);
}

#[test]
fn a_live_timer_steps_down() {
    // `$41FC`: the plain DEC — `$05` → `$04`, no explode edge, no other
    // write.
    let seed = GunTimerSeed::new(0x05);
    let board = diff_case("timer 05", &seed);
    assert_eq!(board.gun_timer, 0x04);
    assert_eq!(board.gun_angle, seed.gun_angle);
    assert_eq!(board.shrapnel, [Shrapnel::default(); SHRAPNEL_SLOTS]);
    assert_eq!(board.cursor, 0);
    assert_eq!(board.rng, 0xd4e8);
    assert_eq!(board.high_score, seed.high_score);
}

#[test]
fn the_second_to_last_tick_stays_on_the_main_loop() {
    // `$02` → `$01`: the frame still returns to `MAIN` — the restart fires
    // only when the DEC hits zero, which the next frame does.
    let seed = GunTimerSeed::new(0x02);
    let board = diff_case("timer 02", &seed);
    assert_eq!(board.gun_timer, 0x01);
    assert_eq!(board.gun_angle, seed.gun_angle);
    assert_eq!(board.rng, 0xd4e8);
}

#[test]
fn the_ff_edge_explodes_the_gun() {
    // `$41F0` CMP #$FF: explode_gun zeroes the angle, spawns the burst at
    // (col_hi `$12`, col_lo `$02`, row `$A4`) and reloads `$64`; the DEC
    // lands on `$63` and the frame returns to `MAIN`.
    let seed = GunTimerSeed::new(0xff);
    let board = diff_case("timer ff", &seed);
    assert_eq!(board.gun_timer, 0x63);
    assert_eq!(board.gun_angle, 0);
    // The explode edge's redraw_gun latch (`$6C0B` tail) lands on zero.
    assert_eq!(board.old_gun_angle, 0);
    assert!(board.shrapnel.iter().any(|fragment| fragment.is_active()));
    assert_ne!(board.rng, 0xd4e8);
    assert_eq!(board.high_score, seed.high_score);
    // `$6C0E-$6C18`: nothing has drawn the pedestal since init, so this edge runs
    // `draw_gun_base` and then stores one into `$6C5B`. The board field is read
    // back out of machine RAM, so this line is the store's own witness rather
    // than the domain's say-so.
    assert!(board.gun_base_drawn, "$6C18 did not store one into $6C5B");
}

#[test]
fn a_spent_pedestal_flag_holds_through_the_explode_edge() {
    // The other side of the `$6C0E` branch: with `$6C5B` already one, `explode_gun`
    // takes `BNE $6C1B` and skips both `draw_gun_base` and its own `$6C18` store.
    // The flag therefore stays one, and — the part the machine checks rather than
    // the domain — no other byte of the board moves differently from the ungated
    // frame above. The gate reaches the page and the flag, nothing else.
    let seed = GunTimerSeed::new(0xff).with_gun_base_drawn(true);
    let board = diff_case("timer ff, pedestal spent", &seed);
    assert!(
        board.gun_base_drawn,
        "the gated edge cleared or re-ran the pedestal flag"
    );
    assert_eq!(
        board.gun_timer, 0x63,
        "the gate does not touch the timer reload"
    );
    assert_eq!(board.gun_angle, 0);
    assert_eq!(board.old_gun_angle, 0);
    assert!(board.shrapnel.iter().any(|fragment| fragment.is_active()));
}

#[test]
fn the_explosion_scan_wraps_around_an_occupied_slot() {
    // Slot 0 carries a live fragment (status 5) and the cursor sits at
    // `$0D` — the first probe wraps to slot 0, finds it occupied and takes
    // slot 1 instead. Slot 0 itself steps through the frame's `$52EE`
    // (the fizzle draw misses at this RNG, so it survives) — the diff is
    // the pin for the rest.
    let mut shrapnel = [Shrapnel::default(); SHRAPNEL_SLOTS];
    shrapnel[0] = Shrapnel {
        x_pixel_x8: 0x10,
        x_column: 5,
        x_velocity: 0x08,
        y: 0x40,
        y_velocity: 0x02,
        status: 5,
        color: 0x03,
        old_x_pixel_x8: 0x10,
        old_x_column: 5,
        old_y: 0x40,
        old_status: 5,
        old_color: 0x03,
    };
    let seed = GunTimerSeed::new(0xff).with_shrapnel(shrapnel, 0x0d);
    let board = diff_case("timer ff occupied", &seed);
    assert_eq!(board.gun_timer, 0x63);
    assert_eq!(board.gun_angle, 0);
    // The explode edge's redraw_gun latch (`$6C0B` tail) lands on zero.
    assert_eq!(board.old_gun_angle, 0);
    // The occupied slot survived the frame's motion step...
    assert_eq!(board.shrapnel[0].status, 5);
    // ...and the burst claimed the first free probe (slot 1).
    assert!(board.shrapnel[1].is_active());
}

#[test]
fn the_expiry_leaves_for_warm_init_and_copies_the_high_score() {
    // `$01`: the DEC hits zero — the machine leaves `MAIN` for `warm_init`
    // (`$400E`); `run_frame` stops at the warm-init key loop (`$4044`)
    // after the prologue: the high-score copy. The score beats the stored
    // high, so the copy lands; the angle and the empty board stay (no
    // explode edge).
    let seed = GunTimerSeed::new(1);
    let board = diff_case("timer 01 restart", &seed);
    assert_eq!(board.gun_timer, 0);
    assert_eq!(board.gun_angle, seed.gun_angle);
    // No explode edge — the latch does not run, the `$4159` `BEQ` no-op
    // keeps the seeded value.
    assert_eq!(board.old_gun_angle, seed.gun_angle);
    assert_eq!(board.high_score, seed.score);
    assert_eq!(board.shrapnel, [Shrapnel::default(); SHRAPNEL_SLOTS]);
    assert_eq!(board.cursor, 0);
    assert_eq!(board.rng, 0xd4e8);
}

#[test]
fn the_restart_copy_spares_a_beaten_high_score() {
    // The stored high outranks the score (high byte `$34` > `$12`): the
    // warm-init copy leaves it alone.
    let seed = GunTimerSeed::new(1).with_high_score(Bcd16::new(0x00, 0x34));
    let board = diff_case("restart beaten", &seed);
    assert_eq!(board.gun_timer, 0);
    assert_eq!(board.high_score, Bcd16::new(0x00, 0x34));
}
