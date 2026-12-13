//! D4 differential: the `fire_shell` routine (`$5DEA-$5E82`) and its two
//! in-frame call sites against `fire_shell_step`.
//!
//! The board runs a whole machine frame from `MAIN` and diffs the bytes the
//! routine and its callers own: the eight shell records (`$42F5`, stride
//! `$09`), `$42D8` (the debounce counter), `$42EB/$42EC` (the BCD score)
//! and `$42E4/$42E5` (the RNG word, low byte in the low half).
//!
//! The frame seed keeps the machine's fire path isolated:
//! - `$4263` = 0 skips the `$412F` group — with it `update_shells`, so an
//!   allocated shell keeps the muzzle state the fire leaves (no motion
//!   budget), and the frame runs exactly two `check_button` calls, the
//!   `do_updates` one at `$427D` and the `$415C` one;
//! - `$42E8` = 0 opens the routine's entry gate and degenerates the frame
//!   tail to a bare `JMP MAIN` (no DEC), while `$4159` runs `redraw_gun` —
//!   the seed latches `$42E9` to the current angle, so the redraw is the
//!   `BEQ` no-op;
//! - the gated case uses `$42E8` = `$02`, never `$01`: the tail DEC would
//!   hit zero and `warm_init` would restart the game, breaking the seed;
//! - the keyboard reads `$C000` = `$00` (no key latched), so the `$419E`
//!   fire branch stays inert and the only fire source is the paddle
//!   button through `$C061`;
//! - the flier-create counter stays above its gate (`$02` → `$01`), the
//!   copy-protection counter clears its wrap (`$00` → `$01`), the flier
//!   footprint is zeroed and the paddles read released (`$34`, equal to
//!   the seeded previous readings) — the input section runs its small
//!   case and touches nothing the diff reads.
//!
//! Between the two `check_button` calls the machine runs `update_shrapnel`
//! (`$52EE`), which spends the fourteen-step RNG chain even on an empty
//! board — the domain side replays it with empty fragment records. The sound
//! tail (`$6CD5/$6CD6`) stays out of this module's comparison — the frame's
//! own sound player advances that pair, which is
//! [`crate::domain_sound_wiring_tests`]' business; here it only has to show
//! whether a tail armed it. What P75b brings **in** is the drawing: the
//! muzzle-flash XOR (`$5E5B-$5E67`) and the scoreboard passes the fire leg's
//! `JSR $5BE6` owns are now domain work ([`fire_shell_step`] with
//! `screen: Some(..)`), and
//! [`a_fire_frame_draws_the_muzzle_and_the_scoreboard_and_nothing_else`]
//! compares the whole 8 KiB page for exactly that reason.
//!
//! P76a runs the same comparison **across frames**: [`run_fire_frames`] carries the
//! shell board, the RNG word, the score pair, the debounce counter and the page from
//! one frame into the next and re-runs the whole-page zero-exemption diff after every
//! frame, which is what turns up the two facts a single frame cannot show — an idle
//! frame writes no page byte at all, and the muzzle pixel is never erased except by
//! the next shot from the same angle.

use crate::{SemanticMachine, MAIN};
use sabotage_domain::{
    check_button_step, fire_shell_step, update_shrapnel, Bcd16, ButtonWorld, FireWorld, Fixed8x8,
    Screen, Shell, Shrapnel, HIRES_PAGE_BASE, HIRES_PAGE_SIZE, SCORE_FIRST_COLUMN, SCORE_FIRST_ROW,
    SCORE_GLYPHS, SCORE_GLYPH_ROWS, SHELL_MUZZLE_ANGLE_TABLE, SHELL_MUZZLE_SCREEN_HI_TABLE,
    SHELL_MUZZLE_SCREEN_LO_TABLE, SHELL_MUZZLE_X_TABLE, SHELL_MUZZLE_Y_TABLE, SHELL_SLOTS,
    SHRAPNEL_SLOTS,
};

const SHELL_BASE: u16 = 0x42f5;
const SHELL_STRIDE: u16 = 9;
const BUTTON_FIRE_COUNTER: u16 = 0x42d8;
const SET_TO_ONE: u16 = 0x4263;
const FLIER_CREATE_COUNTER: u16 = 0x42d7;
const GUN_TIMER: u16 = 0x42e8;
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

const MUZZLE_ANGLE_TABLE: u16 = 0x469d;
const MUZZLE_X_TABLE: u16 = 0x5e83;
const MUZZLE_Y_TABLE: u16 = 0x5e84;
const SCREEN_HI_TABLE: u16 = 0x4d5e;
const SCREEN_LO_TABLE: u16 = 0x4e1e;

/// The full-frame seed: the shell records, the debounce counter, the gun
/// angle and timer, the score, the RNG word and the paddle buttons.
#[derive(Clone, Copy, Debug)]
struct FireSeed {
    shells: [Shell; SHELL_SLOTS],
    button_fire_counter: u8,
    gun_angle: u8,
    gun_timer: u8,
    score: Bcd16,
    rng: u16,
    paddle_buttons: [bool; 2],
}

impl FireSeed {
    fn new(button_fire_counter: u8, gun_angle: u8, gun_timer: u8) -> Self {
        Self {
            shells: [Shell::default(); SHELL_SLOTS],
            button_fire_counter,
            gun_angle,
            gun_timer,
            score: Bcd16::new(0x34, 0x12),
            rng: 0xabcd,
            paddle_buttons: [true, false],
        }
    }

    /// Whether either of the frame's two fire calls reached the sound tail.
    /// The tail arms `1/0` over an idle pair, so this is what the domain's
    /// own pair has to show after the frame.
    pub fn armed(&self) -> bool {
        let mut sel = 1;
        let mut counter = self.button_fire_counter;
        let mut shells = self.shells;
        let mut rng = self.rng;
        let mut score = self.score;
        let mut sound = [0xff, 0x00];
        for _ in 0..2 {
            if check_button_step(
                &mut ButtonWorld {
                    paddle_sel_flag: &mut sel,
                    button_fire_counter: &mut counter,
                },
                0,
                self.paddle_buttons,
            ) {
                fire_shell_step(&mut FireWorld {
                    shells: &mut shells,
                    gun_angle: self.gun_angle,
                    exploding_gun_counter: self.gun_timer,
                    rng: &mut rng,
                    score: &mut score,
                    screen: None,
                    sound: &mut sound,
                });
            }
            update_shrapnel(
                &mut [Shrapnel::default(); SHRAPNEL_SLOTS],
                &mut rng,
                self.gun_timer,
            );
        }
        sound == [1, 0]
    }

    fn with_shells(mut self, shells: [Shell; SHELL_SLOTS]) -> Self {
        self.shells = shells;
        self
    }

    fn with_score(mut self, score: Bcd16) -> Self {
        self.score = score;
        self
    }
}

/// Apply the steps the frame runs, in machine order, to the domain's own state.
///
/// The page is a parameter because it is the seam P75b opens: with `Some(page)`
/// the fire legs draw where the machine draws — the one-pixel muzzle flash at
/// `$5E5B-$5E67` and the scoreboard pair at `$5BEC`/`$5C0E` — and with `None`
/// exactly the same records, RNG word, score pair and sound pair come out with no
/// page work, which `sabotage_domain`'s `a_page_changes_no_fire_state_at_all` pins
/// across the angle range. [`diff_case`] uses `None` because those cases diff RAM;
/// the page case uses `Some` and diffs the page.
fn domain_fire_frame(
    name: &str,
    seed: &FireSeed,
    page: &mut Option<Screen>,
) -> ([Shell; SHELL_SLOTS], u8, Bcd16, u16) {
    let mut expected_shells = seed.shells;
    let mut rng = seed.rng;
    let mut score = seed.score;
    let mut sel = 1;
    let mut counter = seed.button_fire_counter;
    // `$6CD5`/`$6CD6`, borrowed by the fire tails. The machine's own player
    // advances the pair twice a frame, which is `domain_sound_wiring_tests`'
    // business; here the pair only has to show whether a tail armed it.
    let mut sound = [0xff, 0x00];

    // #1 — the `$427D` call inside `do_updates`.
    if check_button_step(
        &mut ButtonWorld {
            paddle_sel_flag: &mut sel,
            button_fire_counter: &mut counter,
        },
        0,
        seed.paddle_buttons,
    ) {
        fire_shell_step(&mut FireWorld {
            shells: &mut expected_shells,
            gun_angle: seed.gun_angle,
            exploding_gun_counter: seed.gun_timer,
            rng: &mut rng,
            score: &mut score,
            screen: page.as_mut(),
            sound: &mut sound,
        });
    }
    // `$52EE` — the fourteen-step RNG chain; the fragments stay empty.
    update_shrapnel(
        &mut [Shrapnel::default(); SHRAPNEL_SLOTS],
        &mut rng,
        seed.gun_timer,
    );
    // #2 — the `$415C` call.
    if check_button_step(
        &mut ButtonWorld {
            paddle_sel_flag: &mut sel,
            button_fire_counter: &mut counter,
        },
        0,
        seed.paddle_buttons,
    ) {
        fire_shell_step(&mut FireWorld {
            shells: &mut expected_shells,
            gun_angle: seed.gun_angle,
            exploding_gun_counter: seed.gun_timer,
            rng: &mut rng,
            score: &mut score,
            screen: page.as_mut(),
            sound: &mut sound,
        });
    }
    assert_eq!(
        sound,
        if seed.armed() { [1, 0] } else { [0xff, 0x00] },
        "{name}: a shot arms 1/0 over an idle pair, a frame without one does not"
    );
    (expected_shells, counter, score, rng)
}

/// Run [`domain_fire_frame`] pageless, run the machine frame, and diff the bytes
/// the routine and its callers own in RAM.
fn diff_case(name: &str, seed: &FireSeed) -> ([Shell; SHELL_SLOTS], u8, Bcd16, u16) {
    let (expected_shells, counter, score, rng) = domain_fire_frame(name, seed, &mut None::<Screen>);

    let mut m = SemanticMachine::new();
    seed_machine(&mut m, seed);
    m.button_down(0, seed.paddle_buttons[0]);
    m.button_down(1, seed.paddle_buttons[1]);
    // Both paddles released: count 0 → reading `$34`, equal to the seeded
    // previous readings — the input section's small case, after both
    // check_button calls and outside the diff anyway.
    m.set_paddle(0, 0.0);
    m.set_paddle(1, 0.0);
    m.cpu.pc = MAIN;
    m.cpu.sp = 0xfd;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    let end = m.run_frame(4_000_000);
    assert_eq!(
        end, MAIN,
        "{name}: the frame did not return to the boundary (pc=${end:04X})"
    );
    assert_eq!(read_shells(&m), expected_shells, "{name}: shell records");
    assert_eq!(
        m.peek(BUTTON_FIRE_COUNTER),
        counter,
        "{name}: button fire counter"
    );
    assert_eq!(
        Bcd16::new(m.peek(SCORE_LO), m.peek(SCORE_HI)),
        score,
        "{name}: score"
    );
    let machine_rng = m.peek(RNG_LO) as u16 | (m.peek(RNG_HI) as u16) << 8;
    assert_eq!(machine_rng, rng, "{name}: rng");
    (expected_shells, counter, score, rng)
}

fn seed_machine(m: &mut SemanticMachine, seed: &FireSeed) {
    // Zero the flier footprint first — the boot image leaks ROM bytes into
    // `$4345`, and `update_fliers` moves the records every frame.
    for addr in FLIER_BASE..FLIER_BASE + FLIER_FOOTPRINT {
        m.poke(addr, 0);
    }
    // The inert-body seed: every frame the head runs the body, and the
    // body must stay clear of the diffed bytes.
    m.poke(SET_TO_ONE, 0);
    m.poke(FLIER_CREATE_COUNTER, 2);
    m.poke(GUN_TIMER, seed.gun_timer);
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
    // The gun: target equals current (rotation delta zero) and the old-angle
    // latch equals current, so `redraw_gun` is the `BEQ` no-op.
    m.poke(DESIRED_GUN_ANGLE, seed.gun_angle);
    m.poke(GUN_ANGLE, seed.gun_angle);
    m.poke(OLD_GUN_ANGLE, seed.gun_angle);
    // The input bytes: the previous readings equal the released reading,
    // so the input section runs its small case.
    m.poke(PADDLE_PREV, 0x34);
    m.poke(PADDLE_PREV + 1, 0x34);
    m.poke(PADDLE_SEL_FLAG, 1);
    m.poke(PADDLE_NUM, 0);
    // The board bytes.
    seed_shells(m, &seed.shells);
    m.poke(BUTTON_FIRE_COUNTER, seed.button_fire_counter);
    m.poke(SCORE_LO, seed.score.lo);
    m.poke(SCORE_HI, seed.score.hi);
    m.poke(RNG_LO, (seed.rng & 0xff) as u8);
    m.poke(RNG_HI, (seed.rng >> 8) as u8);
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

fn pin_table(name: &str, table: &[u8], base: u16) {
    let m = SemanticMachine::new();
    let ram = (0..table.len())
        .map(|i| m.peek(base + i as u16))
        .collect::<Vec<u8>>();
    assert_eq!(table, ram.as_slice(), "{name}");
}

#[test]
fn the_muzzle_angle_table_matches_boot_ram() {
    pin_table(
        "muzzle angle",
        &SHELL_MUZZLE_ANGLE_TABLE,
        MUZZLE_ANGLE_TABLE,
    );
}

#[test]
fn the_muzzle_x_table_matches_boot_ram() {
    pin_table("muzzle x", &SHELL_MUZZLE_X_TABLE, MUZZLE_X_TABLE);
}

#[test]
fn the_muzzle_y_table_matches_boot_ram() {
    pin_table("muzzle y", &SHELL_MUZZLE_Y_TABLE, MUZZLE_Y_TABLE);
}

#[test]
fn the_screen_hi_table_matches_boot_ram() {
    pin_table("screen hi", &SHELL_MUZZLE_SCREEN_HI_TABLE, SCREEN_HI_TABLE);
}

#[test]
fn the_screen_lo_table_matches_boot_ram() {
    pin_table("screen lo", &SHELL_MUZZLE_SCREEN_LO_TABLE, SCREEN_LO_TABLE);
}

#[test]
fn a_button_fire_allocates_a_shell_at_the_muzzle() {
    // Angle `$20` (muzzle `$14`): the record wakes at ($7d,$00)/($9c,$00),
    // the score loses one, the three mixes ride 0xABCD to 0x9A60 and the
    // shrapnel chain carries it to 0xC37B. Call #1 reloads `$0C`; call #2
    // burns it to `$0B`.
    let seed = FireSeed::new(0, 0x20, 0);
    let (shells, counter, score, rng) = diff_case("button fire", &seed);
    assert_eq!(shells[0].active, 1);
    assert_eq!(shells[0].x, Fixed8x8::new(0x7d, 0x00));
    assert_eq!(shells[0].y, Fixed8x8::new(0x9c, 0x00));
    assert_eq!(shells[0].dx, Fixed8x8::new(0xff, 0xc5));
    assert_eq!(shells[0].dy, Fixed8x8::new(0x00, 0xf9));
    assert_eq!(shells[1], Shell::default());
    assert_eq!(counter, 0x0b);
    assert_eq!(score, Bcd16::new(0x33, 0x12));
    assert_eq!(rng, 0xc37b);
}

#[test]
fn the_gun_timer_gates_the_fire_but_not_the_reload() {
    // `$42E8` = `$02`: the routine returns at its entry gate, but
    // check_button still reloads `$0C` after the JSR — the machine's
    // quirk — so the counter still lands on `$0B`. Only the fourteen-step
    // chain touches the RNG, and the tail DEC takes the timer to `$01`.
    let seed = FireSeed::new(0, 0x20, 2);
    let (shells, counter, score, rng) = diff_case("gated", &seed);
    assert_eq!(shells, [Shell::default(); SHELL_SLOTS]);
    assert_eq!(counter, 0x0b);
    assert_eq!(score, Bcd16::new(0x34, 0x12));
    assert_eq!(rng, 0xd4e8);
}

#[test]
fn a_full_board_returns_without_writing() {
    // No free record: the find loop runs out at X = $48 and the routine
    // returns before the tail — no shell, no RNG mix, no score change.
    let mut shells = [Shell::default(); SHELL_SLOTS];
    for shell in &mut shells {
        *shell = Shell {
            active: 1,
            ..Shell::default()
        };
    }
    let seed = FireSeed::new(0, 0x20, 0).with_shells(shells);
    let (shells, counter, score, rng) = diff_case("full board", &seed);
    assert_eq!(shells, seed.shells);
    assert_eq!(counter, 0x0b);
    assert_eq!(score, Bcd16::new(0x34, 0x12));
    assert_eq!(rng, 0xd4e8);
}

#[test]
fn the_score_clamps_at_zero() {
    // reduce_score(1, 0) on a zero score: the borrow clamps to $0000.
    let seed = FireSeed::new(0, 0x20, 0).with_score(Bcd16::ZERO);
    let (shells, counter, score, rng) = diff_case("score clamp", &seed);
    assert_eq!(shells[0].active, 1);
    assert_eq!(counter, 0x0b);
    assert_eq!(score, Bcd16::ZERO);
    assert_eq!(rng, 0xc37b);
}

#[test]
fn an_occupied_first_slot_pushes_the_shell_to_the_second() {
    // The find loop walks the records in order; the occupied slot 0 stays
    // untouched and the shell wakes at slot 1.
    let mut shells = [Shell::default(); SHELL_SLOTS];
    shells[0] = Shell {
        active: 1,
        ..Shell::default()
    };
    let seed = FireSeed::new(0, 0x20, 0).with_shells(shells);
    let (shells, counter, score, rng) = diff_case("slot push", &seed);
    assert_eq!(shells[0], seed.shells[0]);
    assert_eq!(shells[1].active, 1);
    assert_eq!(shells[1].x, Fixed8x8::new(0x7d, 0x00));
    assert_eq!(shells[1].y, Fixed8x8::new(0x9c, 0x00));
    assert_eq!(counter, 0x0b);
    assert_eq!(score, Bcd16::new(0x33, 0x12));
    assert_eq!(rng, 0xc37b);
}

#[test]
fn the_high_angle_boundary_allocates_at_its_muzzle() {
    // Angle `$34` (muzzle `$22`) — the last contract angle.
    let seed = FireSeed::new(0, 0x34, 0);
    let (shells, counter, score, rng) = diff_case("angle $34", &seed);
    assert_eq!(shells[0].x, Fixed8x8::new(0x70, 0x00));
    assert_eq!(shells[0].y, Fixed8x8::new(0xa4, 0x00));
    assert_eq!(shells[0].dx, Fixed8x8::new(0xff, 0x04));
    assert_eq!(shells[0].dy, Fixed8x8::new(0x00, 0x2c));
    assert_eq!(counter, 0x0b);
    assert_eq!(score, Bcd16::new(0x33, 0x12));
    assert_eq!(rng, 0xc308);
}

/// Run one machine frame from `seed` over a **dark** page, and compare the whole
/// 8 KiB against a domain page that ran the same frame with `screen: Some(..)`.
/// Returns the domain page and the shared lit footprint.
///
/// Both sides start dark, so the domain cannot pass by inheriting a page the
/// machine drew: any byte the machine lights that the domain does not draw shows
/// up as a mismatch, and any byte the domain draws that the machine does not shows
/// up the same way. Nothing is excused.
fn assert_fire_frame_page(seed: &FireSeed) -> (Screen, Vec<u16>) {
    let mut page = Some(Screen::new());
    let (shells, _, _, _) = domain_fire_frame("fired frame", seed, &mut page);
    let page = page.take().expect("the frame hands its page back");
    assert!(
        shells.iter().any(|shell| shell.active != 0),
        "angle {:02X}: this seed is one that fires",
        seed.gun_angle
    );

    let mut m = SemanticMachine::new();
    seed_machine(&mut m, seed);
    m.button_down(0, seed.paddle_buttons[0]);
    m.button_down(1, seed.paddle_buttons[1]);
    m.set_paddle(0, 0.0);
    m.set_paddle(1, 0.0);
    for addr in 0x2000..0x4000u16 {
        m.poke(addr, 0);
    }
    m.cpu.pc = MAIN;
    m.cpu.sp = 0xfd;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    let end = m.run_frame(4_000_000);
    assert_eq!(
        end, MAIN,
        "angle {:02X}: the frame did not return to the boundary (pc=${end:04X})",
        seed.gun_angle
    );

    let mismatched: Vec<String> = (0x2000..0x4000u16)
        .filter(|addr| m.peek(*addr) != page.byte_at(*addr))
        .take(8)
        .map(|addr| {
            format!(
                "${addr:04X}: machine ${:02X}, domain ${:02X}",
                m.peek(addr),
                page.byte_at(addr)
            )
        })
        .collect();
    assert!(
        mismatched.is_empty(),
        "angle {:02X}: whole-page diff, no exemptions — {}",
        seed.gun_angle,
        mismatched.join("; ")
    );
    let lit = (0x2000..0x4000u16)
        .filter(|addr| m.peek(*addr) != 0)
        .collect();
    assert_eq!(
        lit,
        (0..HIRES_PAGE_SIZE)
            .filter(|offset| page.page()[*offset] != 0)
            .map(|offset| HIRES_PAGE_BASE + offset as u16)
            .collect::<Vec<u16>>(),
        "angle {:02X}: the lit footprint is the same set",
        seed.gun_angle
    );
    (page, lit)
}

/// The muzzle entry the gun's current angle aims at.
fn muzzle_of(angle: u8) -> (u16, u8) {
    let index = usize::from(SHELL_MUZZLE_ANGLE_TABLE[usize::from(angle)]);
    (
        u16::from(SHELL_MUZZLE_X_TABLE[index]),
        SHELL_MUZZLE_Y_TABLE[index],
    )
}

/// P75b: the fire frame read as a **drawing** frame. This seed lets exactly one
/// routine touch the page — `fire_shell`, whose muzzle flash (`$5E5B-$5E67`) and
/// whose `JSR $5BE6` scoreboard passes are now domain work — so a dark machine page
/// and a dark domain page have to agree over the full 8 KiB with **no exempt
/// addresses**. That is the difference from the RAM cases above: those ask whether
/// the records match; this asks whether a frame leaves any page change the domain
/// cannot account for.
#[test]
fn a_fire_frame_draws_the_muzzle_and_the_scoreboard_and_nothing_else() {
    let seed = FireSeed::new(0, 0x20, 0);
    let (page, lit) = assert_fire_frame_page(&seed);

    // Non-vacuity, part one: the flash is really on the page, at the address the
    // domain's own geometry names for the muzzle (`$7d`, `$9c` at angle `$20`).
    let (muzzle_x, muzzle_y) = muzzle_of(seed.gun_angle);
    let addr = Screen::pixel_addr(muzzle_y, muzzle_x);
    assert!(
        page.byte_at(addr) != 0,
        "the muzzle pixel ${addr:04X} is lit: the flash was drawn"
    );

    // Non-vacuity, part two — and a fact about the scoreboard worth writing down.
    // The pair goes `$3412` to `$3312`, so `$5BEC` erases the digits the frame's own
    // first pass put down and `$5C0E` draws the new ones: the three columns that did
    // not change cancel exactly, and what stays lit is the **changed** column's glyph
    // rows plus the one muzzle pixel. The page is a parity surface, and the frame
    // proves it end to end rather than in a drawer test.
    assert_eq!(lit.len(), SCORE_GLYPH_ROWS + 1, "lit footprint: {lit:04X?}");
    let on_scoreboard = |addr: u16| {
        (180..189u8).any(|row| {
            let base = sabotage_domain::hires_line(row);
            base <= addr && addr < base + 40
        })
    };
    assert_eq!(
        lit.iter().filter(|addr| on_scoreboard(**addr)).count(),
        SCORE_GLYPH_ROWS,
        "the changed column's glyph rows"
    );
    assert!(
        !on_scoreboard(addr),
        "the muzzle line ${addr:04X} sits outside the scoreboard rows, so the two footprints are separate witnesses"
    );
}

/// The same comparison over the routine's whole contract input: every gun angle
/// the game can aim (the `4..=52` window `$5DEA` admits) is a different muzzle
/// entry, a different line, column and bit, and a different RNG trail. All 49
/// frames come out with the same zero-exemption page agreement, so the muzzle leg
/// is not tuned to the one angle the other cases use.
#[test]
fn every_aimed_gun_angle_fire_frame_draws_only_the_muzzle_and_the_digits() {
    for angle in 4u8..=52 {
        let seed = FireSeed::new(0, angle, 0);
        let (page, lit) = assert_fire_frame_page(&seed);
        let (muzzle_x, muzzle_y) = muzzle_of(angle);
        let addr = Screen::pixel_addr(muzzle_y, muzzle_x);
        assert_ne!(page.byte_at(addr), 0, "angle {angle:#04x}: the flash");
        assert_eq!(
            lit.len(),
            SCORE_GLYPH_ROWS + 1,
            "angle {angle:#04x}: lit footprint {lit:04X?}"
        );
    }
}

/// `$5E45`/`$5E50` build the muzzle's page pointer from `$4D5E`/`$4E1E` — the same
/// pair [`hires_line`](sabotage_domain::hires_line) is built from, both pinned
/// against RAM in this module and in [`crate::domain_screen_pin_tests`]. Stated
/// here anyway because [`sabotage_domain::muzzle_flash_pass`] reuses
/// [`Screen::pixel_addr`] instead of carrying a second copy of the geometry: if the
/// fire leg's pair ever stops being the row table, the leg that depends on it fails
/// first.
#[test]
fn the_muzzle_screen_pointer_is_the_hires_row_table() {
    assert_eq!(
        SHELL_MUZZLE_SCREEN_HI_TABLE.len(),
        SHELL_MUZZLE_SCREEN_LO_TABLE.len()
    );
    for (row, (&hi, &lo)) in SHELL_MUZZLE_SCREEN_HI_TABLE
        .iter()
        .zip(&SHELL_MUZZLE_SCREEN_LO_TABLE)
        .enumerate()
    {
        let row = u8::try_from(row).expect("the muzzle table stays inside a byte row");
        assert_eq!(
            u16::from(hi) << 8 | u16::from(lo),
            sabotage_domain::hires_line(row),
            "row {row}: the fire leg's pointer is not the row table"
        );
    }
}

/// The domain's state as it carries across a run of fire frames — the bytes the
/// frame itself hands to the next one.
///
/// [`domain_fire_frame`] exists for the single-frame cases, where every byte starts
/// from a [`FireSeed`]; this is the same frame replay with the carry made explicit,
/// because P76a's questions (does an idle frame write anything? does the muzzle
/// pixel ever get erased? when does the debounce let the next shot through?) can
/// only be asked across frames.
#[derive(Clone, Copy, Debug)]
struct FireRun {
    /// `$42F5` — the shell board, which only ever gains records.
    shells: [Shell; SHELL_SLOTS],
    /// `$42D8` — the debounce counter.
    counter: u8,
    /// `$42DF` — the paddle sel flag that gates the debounce.
    sel: u8,
    /// `$42E4/$42E5`.
    rng: u16,
    /// `$42EB/$42EC`.
    score: Bcd16,
}

impl FireRun {
    fn new(seed: &FireSeed) -> Self {
        Self {
            shells: seed.shells,
            counter: seed.button_fire_counter,
            sel: 1,
            rng: seed.rng,
            score: seed.score,
        }
    }

    /// One frame, in the machine's order — the `$427D` call inside `do_updates`,
    /// `update_shrapnel` (`$52EE`), then the `$415C` call — returning how many
    /// shells the frame allocated.
    fn frame(&mut self, seed: &FireSeed, page: &mut Option<Screen>) -> u8 {
        // `$6CD5`/`$6CD6`: same stand-in as domain_fire_frame's — the frame's own
        // sound player advances the pair, which is
        // [`crate::domain_sound_wiring_tests`]' business. Nothing in this replay
        // reads it, so the run's page and records do not depend on it.
        let mut sound = [0xff, 0x00];
        let mut shots = 0;
        for call in 0..2 {
            let pressed = check_button_step(
                &mut ButtonWorld {
                    paddle_sel_flag: &mut self.sel,
                    button_fire_counter: &mut self.counter,
                },
                0,
                seed.paddle_buttons,
            );
            if pressed
                && fire_shell_step(&mut FireWorld {
                    shells: &mut self.shells,
                    gun_angle: seed.gun_angle,
                    exploding_gun_counter: seed.gun_timer,
                    rng: &mut self.rng,
                    score: &mut self.score,
                    screen: page.as_mut(),
                    sound: &mut sound,
                })
            {
                shots += 1;
            }
            // `$52EE` sits between the two calls; the frame moves on after the
            // second one without calling it again.
            if call == 0 {
                update_shrapnel(
                    &mut [Shrapnel::default(); SHRAPNEL_SLOTS],
                    &mut self.rng,
                    seed.gun_timer,
                );
            }
        }
        shots
    }
}

/// One frame of a run, as the two sides leave it.
#[derive(Clone, Debug)]
struct FireRunFrame {
    /// Which frame this is, 1-based.
    index: usize,
    /// Shells the frame allocated, as the **domain** counted them.
    shots: u8,
    /// `$42D8` at frame end, read back out of the machine.
    machine_counter: u8,
    /// The page bytes this frame changed, as addresses.
    changed: Vec<u16>,
    /// The muzzle byte at frame end.
    flash_byte: u8,
}

/// Run `frames` fire frames on both sides — the machine from `MAIN`, the domain from
/// [`FireRun`] — and after **every** frame compare the whole 8 KiB page with no
/// exempt addresses. Panics on the first frame where the two pages differ, so a
/// green run means: for every one of these frames, the domain accounted for every
/// page byte the machine touched, and for every byte it did not touch.
fn run_fire_frames(seed: &FireSeed, frames: usize) -> (Vec<FireRunFrame>, Screen) {
    let mut run = FireRun::new(seed);
    let mut page = Some(Screen::new());
    let (flash_x, flash_y) = muzzle_of(seed.gun_angle);
    let flash_addr = Screen::pixel_addr(flash_y, flash_x);

    let mut m = SemanticMachine::new();
    seed_machine(&mut m, seed);
    m.button_down(0, seed.paddle_buttons[0]);
    m.button_down(1, seed.paddle_buttons[1]);
    m.set_paddle(0, 0.0);
    m.set_paddle(1, 0.0);
    for addr in 0x2000..0x4000u16 {
        m.poke(addr, 0);
    }
    m.cpu.pc = MAIN;
    m.cpu.sp = 0xfd;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;

    let mut previous: Vec<u8> = (0x2000..0x4000u16).map(|addr| m.peek(addr)).collect();
    let mut log = Vec::new();
    for index in 1..=frames {
        let shots = run.frame(seed, &mut page);
        let end = m.run_frame(4_000_000);
        assert_eq!(
            end, MAIN,
            "frame {index}: the frame did not return to the boundary (pc=${end:04X})"
        );
        let now: Vec<u8> = (0x2000..0x4000u16).map(|addr| m.peek(addr)).collect();
        let changed: Vec<u16> = (0x2000..0x4000u16)
            .filter(|addr| {
                let offset = usize::from(addr - HIRES_PAGE_BASE);
                now[offset] != previous[offset]
            })
            .collect();
        let mismatched: Vec<String> = (0x2000..0x4000u16)
            .filter(|addr| {
                let offset = usize::from(addr - HIRES_PAGE_BASE);
                now[offset] != page.as_ref().expect("the run owns a page").byte_at(*addr)
            })
            .take(8)
            .map(|addr| {
                let offset = usize::from(addr - HIRES_PAGE_BASE);
                format!(
                    "${addr:04X}: machine ${:02X}, domain ${:02X}",
                    now[offset],
                    page.as_ref().expect("the run owns a page").byte_at(addr)
                )
            })
            .collect();
        assert!(
            mismatched.is_empty(),
            "frame {index}: whole-page diff, no exemptions — {}",
            mismatched.join("; ")
        );
        previous = now;
        log.push(FireRunFrame {
            index,
            shots,
            machine_counter: m.peek(BUTTON_FIRE_COUNTER),
            changed,
            flash_byte: m.peek(flash_addr),
        });
    }
    (log, page.take().expect("the run hands its page back"))
}

/// The rows on which one digit's glyph differs from another's — the prediction the
/// per-frame footprints are checked against. `SCORE_GLYPHS` keeps the machine's
/// stride (`X = digit * 8`, seven bytes read), so this is read off the table rather
/// than remembered from a failing run.
fn differing_glyph_rows(from: u8, to: u8) -> Vec<usize> {
    (0..SCORE_GLYPH_ROWS)
        .filter(|row| {
            SCORE_GLYPHS[usize::from(from) * 8 + row] != SCORE_GLYPHS[usize::from(to) * 8 + row]
        })
        .collect()
}

/// The page addresses of the units column on those rows.
fn units_column_rows(rows: &[usize]) -> Vec<u16> {
    rows.iter()
        .map(|row| {
            sabotage_domain::hires_line(
                SCORE_FIRST_ROW + u8::try_from(*row).expect("a glyph row fits a byte"),
            ) + u16::from(SCORE_FIRST_COLUMN)
                + 3
        })
        .collect()
}

/// P76a: the fire leg across frames, with the page carried from one frame to the
/// next. After **every** frame the machine's 8 KiB and the domain's page agree byte
/// for byte with no exempt addresses — the per-frame version of P75b's single-frame
/// claim, over a run in which the shell board, the RNG word, the score pair, the
/// debounce counter and the page all carry forward.
///
/// The footprint of each frame is predicted, not remembered: a firing frame changes
/// exactly the glyph rows on which the units digit differs (read off
/// [`SCORE_GLYPHS`]) plus the muzzle pixel, and a frame that fires nothing changes
/// **no byte at all**.
#[test]
fn a_twelve_frame_fire_run_leaves_no_page_change_the_domain_cannot_account_for() {
    let seed = FireSeed::new(0, 0x20, 0);
    let (log, _) = run_fire_frames(&seed, 12);
    let (flash_x, flash_y) = muzzle_of(seed.gun_angle);
    let flash = Screen::pixel_addr(flash_y, flash_x);

    // Frame 1: `$3412` -> `$3312` moves the units column 4 -> 3, and every one of
    // that glyph's seven rows differs.
    let first = &log[0];
    assert_eq!(first.shots, 1, "a held button with a clear counter fires");
    let mut predicted = units_column_rows(&differing_glyph_rows(4, 3));
    predicted.push(flash);
    predicted.sort();
    assert_eq!(
        first.changed, predicted,
        "frame 1: the changed digits' rows plus the muzzle pixel, and nothing else"
    );

    // The middle of the run: nothing fires, so nothing is drawn. This is the frame
    // model's "no drawer ran" case measured as a page, not assumed.
    for frame in &log[1..6] {
        assert_eq!(frame.shots, 0, "frame {}: still debouncing", frame.index);
        assert!(
            frame.changed.is_empty(),
            "frame {}: an idle frame wrote {n} page bytes: {frames:04X?}",
            frame.index,
            n = frame.changed.len(),
            frames = frame.changed
        );
    }

    // The shot that follows: `$3312` -> `$3311` moves the same column 3 -> 2, whose
    // glyph differs in four rows, plus the muzzle pixel going back **off**.
    let second = &log[6];
    assert_eq!(second.shots, 1, "frame 7: the debounce has burnt down");
    let mut predicted = units_column_rows(&differing_glyph_rows(3, 2));
    predicted.push(flash);
    predicted.sort();
    assert_eq!(
        second.changed, predicted,
        "frame 7: the changed rows plus the muzzle pixel toggling off"
    );
    for frame in &log[7..] {
        assert!(
            frame.changed.is_empty(),
            "frame {}: an idle frame wrote {n} page bytes",
            frame.index,
            n = frame.changed.len()
        );
    }
}

/// P76a's headline: **the muzzle flash has no eraser.** The fire leg XORs one pixel
/// and no routine anywhere takes it back off — so the pixel sits on the page through
/// every frame that follows, idle or not, until the **next shot from the same angle**
/// XORs the same pixel and cancels it. That is the page as a parity surface, read off
/// a frame sequence rather than a drawer test: the lit footprint at frame 6 is not
/// "what is on screen", it is the history of shots nobody erased.
#[test]
fn the_muzzle_pixel_survives_every_frame_until_the_next_shot_cancels_it() {
    let seed = FireSeed::new(0, 0x20, 0);
    let (log, page) = run_fire_frames(&seed, 12);
    let (flash_x, flash_y) = muzzle_of(seed.gun_angle);
    let flash = Screen::pixel_addr(flash_y, flash_x);
    let mask = sabotage_domain::x_pixel_mask(flash_x);

    assert_eq!(log[0].flash_byte, mask, "the shot lights its own bit");
    for frame in &log[1..6] {
        assert_eq!(
            frame.flash_byte, mask,
            "frame {}: nothing between shots erases the muzzle pixel",
            frame.index
        );
    }
    assert_eq!(
        log[6].flash_byte, 0,
        "the second shot at the same angle is the only thing that takes it off"
    );
    for frame in &log[7..] {
        assert_eq!(frame.flash_byte, 0, "frame {} stays dark", frame.index);
    }
    assert_eq!(
        page.byte_at(flash),
        0,
        "and the domain page carries the same history"
    );
    // The page still holds the scoreboard the last shot drew, so the dark muzzle byte
    // is a cancellation, not some later wipe of the whole page.
    assert!(
        (0..HIRES_PAGE_SIZE).any(|offset| page.page()[offset] != 0),
        "the page is not blank at the end of the run"
    );
}

/// The cadence itself is domain-side: `check_button_step` decrements `$42D8` once per
/// call and the frame calls it twice, so a fresh `$0C` reload takes frames of
/// *decrements* before the next shot. Read back out of the machine after every frame,
/// the counter and the shot frames agree — which is what makes the two firing frames
/// above a predicted cadence rather than an observed coincidence.
#[test]
fn the_debounce_cadence_the_domain_predicts_is_the_cadence_the_machine_keeps() {
    let seed = FireSeed::new(0, 0x20, 0);
    let (log, _) = run_fire_frames(&seed, 12);
    // The counter the domain carried and the byte in `$42D8` after each frame.
    let counters: Vec<u8> = log.iter().map(|frame| frame.machine_counter).collect();
    assert_eq!(
        counters,
        vec![0x0b, 0x09, 0x07, 0x05, 0x03, 0x01, 0x0c, 0x0a, 0x08, 0x06, 0x04, 0x02],
        "two decrements a frame, reload on the frame that fires"
    );
    let shot_frames: Vec<usize> = log
        .iter()
        .filter(|frame| frame.shots > 0)
        .map(|frame| frame.index)
        .collect();
    assert_eq!(
        shot_frames,
        vec![1, 7],
        "one shot every six frames on a held button"
    );
}

/// Every page byte `changed` claims, classified: is it inside the scoreboard's four
/// columns (rows 180-186, columns `$11`-`$14` of those lines) or is it the muzzle
/// pixel? Anything else is a byte the fire leg has no business touching.
fn outside_the_fire_legs_reach(changed: &[u16], flash: u16) -> Vec<u16> {
    let scoreboard = |addr: u16| {
        (0..SCORE_GLYPH_ROWS).any(|row| {
            let line = sabotage_domain::hires_line(
                SCORE_FIRST_ROW + u8::try_from(row).expect("glyph row"),
            );
            (SCORE_FIRST_COLUMN..SCORE_FIRST_COLUMN + 4)
                .any(|column| line + u16::from(column) == addr)
        })
    };
    changed
        .iter()
        .filter(|addr| !scoreboard(**addr) && **addr != flash)
        .copied()
        .collect()
}

/// P76b: run the same page-carried fire seed for **ninety** frames and keep asking
/// the whole-page zero-exemption question, which is how far the P76a claim actually
/// reaches — and what ends it.
///
/// Nothing off the fire leg ever answers: across all ninety frames no page byte moves
/// that the domain did not draw. What changes is the *rhythm*. Eight frames allocate a
/// shell (`$42F5` has eight records and this seed never moves them, because `$4263`
/// keeps `update_shells` out of the frame), and from the frame the eighth record is
/// taken the run goes **page-silent**: `fire_shell` reaches its "no free record" exit
/// ahead of the muzzle draw and ahead of `JSR $5BE6`, so a full board means no flash,
/// no score redraw, and — measured here — no page byte at all, for the remaining
/// forty-four frames.
#[test]
fn a_ninety_frame_fire_run_holds_until_the_board_fills_and_then_goes_silent() {
    let seed = FireSeed::new(0, 0x20, 0);
    let (log, page) = run_fire_frames(&seed, 90);
    let (flash_x, flash_y) = muzzle_of(seed.gun_angle);
    let flash = Screen::pixel_addr(flash_y, flash_x);

    assert_eq!(log.len(), 90, "the run really is ninety frames");
    let firing: Vec<usize> = log
        .iter()
        .filter(|frame| frame.shots > 0)
        .map(|frame| frame.index)
        .collect();
    assert_eq!(
        firing,
        vec![1, 7, 14, 20, 27, 33, 40, 46],
        "eight shells, on the debounce's own cadence — the gaps are six or seven frames because the reload happens on the frame's second call"
    );

    // Every byte any of those frames moved is inside the fire leg's own reach.
    for frame in &log {
        assert!(
            outside_the_fire_legs_reach(&frame.changed, flash).is_empty(),
            "frame {} touched a byte outside the scoreboard columns and the muzzle pixel: {:04X?}",
            frame.index,
            outside_the_fire_legs_reach(&frame.changed, flash)
        );
    }

    // The plateau: the board holds eight records, so every later request exits early.
    let after = &log[46..];
    assert_eq!(after.len(), 44, "frames 47-90");
    assert!(
        after.iter().all(|frame| frame.shots == 0),
        "no record frees itself in a seed that never runs update_shells"
    );
    assert!(
        after.iter().all(|frame| frame.changed.is_empty()),
        "a full board draws nothing: the first silent frame is {}",
        after
            .iter()
            .find(|frame| !frame.changed.is_empty())
            .map_or(0, |frame| frame.index)
    );
    // Eight shots, one BCD unit each, and an even number of flashes.
    assert_eq!(
        page.byte_at(flash),
        0,
        "eight flashes at one angle cancel to dark, not to a wiped page"
    );
    assert!(
        (0..HIRES_PAGE_SIZE).any(|offset| page.page()[offset] != 0),
        "the scoreboard the eighth shot drew is still on the page"
    );
}
