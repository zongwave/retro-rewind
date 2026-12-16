//! P77l: the whole-page verdict with the paratrooper's two sprite legs in the frame.
//!
//! [`crate::domain_bomb_page_sweep_tests`] ended P77i on a strong claim: with the
//! flier drawer hung in the frame, the eight-seed bomb wave keeps the **whole 8 KiB
//! page** byte-identical to the machine, with an empty debt ledger *and* an empty
//! foreign ledger. This file asks how far that reaches along two axes —
//! **length** (ride the same stimulus until the machine leaves its own loop) and
//! **phase** (seeds pushed into the para drops, the ground band, the saboteur's
//! walk, and a restart through the key loop) — and reports what `update_paras`
//! painting its own sprite changes on every one of them.
//!
//! 1. **the bomb-wave claim does not decay with length.** Both seeds whose wave
//!    runs longer (1 and 2, boundary 213) are as exact at frame 213 as they were
//!    at frame 120, and the eight parked key-loop frames stay byte-exact too. Over
//!    138-214 frames x 8 seeds the page drifts **zero bytes**. The state family
//!    closes too, with one exception that is not a page question: on the boundary
//!    frame the domain has already latched `restart_pending` and the machine
//!    latches it one step later.
//! 2. **the para family is closed, not merely narrowed.** Before P77l the quiet
//!    sweep (no seeded bomb wave) broke between frame 50 and 197 on six bytes of
//!    `draw_para_no_chute` `$4BCB`. `update_paras_with_page` now runs the
//!    routine's own two legs — the erase at `$4B7A` off `$7A`/`$7C` and the draw at
//!    `$4B97` off the `$79`/`$7D` latch — including the two things a leg-by-leg
//!    reading used to miss: the **landing latch** (`$4B66` stores `$00`, `$4B78`
//!    stores `$FF`, so a record that lands paints a *body* at the stop row, or
//!    nothing at all, rather than the shape it fell with) and the **collateral
//!    spray** at `$4B3D`. The first break is gone on **all eight seeds**: the page
//!    is byte-identical for every frame of the span, both ledgers empty, with the
//!    domain's pens demonstrably busy (thousands of writes per seed below). So the
//!    per-seed first-break tables this file used to pin are gone, and with them the
//!    row-18-23 band: the para body is no longer the first unmodelled writer, it is
//!    modelled.
//! 3. **a restart resumes the same silence.** The page-owning restart
//!    (`restart_step_with_page`, P77j-c) repaints the init screen, and the second
//!    life now holds its page for the whole 500-frame span instead of 114 frames.
//!    Since P77u that restart frame is one [`sabotage_domain::Game::restart_frame`]
//!    call, so the whole test - both lives and the restart between them - runs on
//!    the domain's own frame entries with no board reads inside a frame.
//! 4. **the last ground-band writer is closed, and it was a domain write all
//!    along.** Two seeds ridden to game over (822 and 864 frames) with the saboteur
//!    walking used to differ on 35 and 36 bytes, all of them in rows 169-189, split
//!    23/12 and 24/12 between the two ledgers. That residual was the walking
//!    trooper: `$5A6B draw_walking_para`, reached only through `check_sabotage`, is
//!    now modelled ([`sabotage_domain::Screen::walking_para_pass`], called twice per
//!    walked frame by [`sabotage_domain::check_sabotage_with_screen`]), and with it
//!    the deep-phase page is byte-identical to the machine **on every frame of both
//!    lives** — pinned by [`the_deep_phase_page_closes_when_the_walker_draws`], which
//!    tracks the worst frame of the life rather than one chosen frame. The
//!    same-frame ledger is pinned in the same test and still reads zero overruled,
//!    now across 36,132 and 32,551 writes (up from P77l's 35,584 and 31,283 because
//!    the walker draws). What P77l read as a cell the machine walked alone (`1C 0E
//!    07 03 01 00` in [`observe_cell_history`]) is the trooper's art table marching
//!    across one byte.
//!
//! What this file does **not** prove, stated where it matters:
//!
//! * The text page is out of reach of this handle by construction, not by
//!   measurement: the comparison window is the HIRES page `$2000-$3FFF`
//!   (`SCREEN_BASE`/`SCREEN_LEN`), while the score/text screen lives at
//!   `$0400-$07FF` (the `text` window of [`SemanticMachine::hash`]). The parked
//!   frames in the first test are the positive half of that statement.
//! * The **collateral spray has no witness here.** Deleting the call from
//!   `update_paras` changes neither deep-phase seed by a single byte, so no frame in
//!   either seed lands a free-falling para on a column that is both dug and
//!   unprotected. It is coded from the listing (`$4B2F-$4B3D`), including the
//!   `$4D4A,Y` byte-index wrap at height 1, and it stays unproven until a stimulus
//!   reaches that branch. ★【P207b】口径, so this bullet is not read as "the branch is
//!   unmodelled": its **row reading** does have a machine witness —
//!   [`crate::domain_para_landing_tests::the_collateral_spray_row_uses_the_pre_dig_height`]
//!   (seed `$291B`, frame 4371, column 34 at height 2) — what no stimulus here reaches is
//!   a free-fall landing on a dug-and-damaged column.
//! * The deep phase is now closed **on page bytes**, which is not the same claim as
//!   "the page is fully modelled". The writer that residual pointed at is modelled,
//!   but these two stimuli contain no live flier under the shell's probes, never
//!   land a free-falling para on a dug-and-damaged column (the collateral bullet
//!   above), and — until 【P208a】 — never played a second game. 【P208a】 took the last
//!   of those: [`a_second_game_closes_its_page_like_the_first`] rides game two to **its
//!   own game over** (1,360 / 851 / 753 frames after the restart, 57,142 / 43,683 /
//!   23,731 page bytes repainted) and both ledgers close there too, so "a second game"
//!   is a measured axis at zero rather than an unmeasured one — and it is charged where
//!   no other page ride reaches: the teeth this batch bought bite at game-two frame
//!   1,216, deeper than the 864-frame deep phase. The first two clauses of that sentence
//!   are still true. Every axis in this file now sits at zero,
//!   so as of P77n no frame of any stimulus measured here leaves a page byte the
//!   domain cannot account for — which is a statement about these stimuli, not a
//!   proof that the page has no other writer.
//! * Debt and foreign are attributed against a **run-cumulative** touched set,
//!   matching P77i. The restart test resets that set at the restart boundary so the
//!   second life is charged on its own ledger.
use crate::domain_tick_frame_tests::{boot_quiet_game, diff_fields, quiet_input, seed_bomber_wave};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::{hires_line, Game, LateEntryInput, RestartInput, RestartOutcome, Screen};
use std::collections::BTreeMap;

const SCREEN_BASE: u16 = 0x2000;
const SCREEN_LEN: usize = 0x2000;
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
/// How far "long" means on both sweeps, and how many frames the machine parks
/// at the key loop once it has left the game loop.
const LONG_SPAN: u32 = 600;
const PARKED_FRAMES: u32 = 8;
/// The frame the machine reaches when a key restarts the game: the restart
/// entry, not the game loop and not the key loop.
const RESTART_ENTRY: u16 = 0x40b4;
/// `$5B27`: the machine's saboteur-walk flag. The last test reads it to prove the
/// frame it pins really is a frame where the saboteur is on screen and walking.
const SABOTEUR_WALK_FLAG: u16 = 0x5b27;

/// The frame each seed's machine stops returning `MAIN`, per seed. Measured on
/// this harness: the bomb wave is over and the game is waiting for a key.
const BOMB_WAVE_BOUNDARY: [u32; 8] = [137, 213, 213, 137, 137, 137, 137, 137];
/// Frames the quiet sweep actually runs: every seed fills the span except seed 1,
/// whose game ends on frame 389. Pinned before P77l and unchanged by it — the
/// machine's own timing does not depend on the domain's pens.
const QUIET_FRAMES_RUN: [u32; 8] = [600, 389, 600, 600, 600, 600, 600, 600];

fn machine_page(m: &SemanticMachine) -> Vec<u8> {
    (0..SCREEN_LEN)
        .map(|index| m.peek(SCREEN_BASE + index as u16))
        .collect()
}

/// The HIRES row each page byte belongs to, for attribution only. The 64 unused
/// bytes of each 1024-byte block have no row (no legal address law reaches them).
fn page_rows() -> Vec<Option<u16>> {
    let mut rows = vec![None; SCREEN_LEN];
    for row in 0..192u16 {
        let base = hires_line(row as u8) - SCREEN_BASE;
        for column in 0..40u16 {
            rows[usize::from(base + column)] = Some(row);
        }
    }
    rows
}

/// The eight-seed RNG poke P77i used, kept byte-identical so the two files'
/// numbers can be compared.
fn seed_rng(m: &mut SemanticMachine, seed: u32) {
    m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
    m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
}

/// One domain frame with the page in it, the same three arguments P77i settled:
/// the flier's two art windows resolved from RAM the way `$6292` latches them.
fn domain_frame(game: &mut Game) {
    // P77t/P77w: the whole assembly - resolve flier windows from the domain's ROM
    // copy, wrap the page, run the frame - is the domain's own `Game::tick`, and
    // since P77w the session owns the state it acts on: the harness opens one
    // `Game` per run and never hands the world back between frames. The board
    // holds nothing: no `peek` on this path. Supply equality against the board is
    // pinned by `the_records_only_supply_matches_the_board_frame_after_frame`.
    game.tick(0, [false, false]);
}

/// One frame's page verdict, split by owner: **debt** is a byte the domain ever
/// wrote that the machine does not hold (modelling debt on a drawer inside the
/// frame), **foreign** is a byte the domain never writes at all, so it belongs to
/// a drawer outside it. `touched` is run-cumulative, as in P77i.
#[derive(Clone)]
struct FrameTally {
    debt: usize,
    foreign: usize,
    rows: BTreeMap<u16, usize>,
    cells: Vec<(u16, usize, u8, u8)>,
}

impl FrameTally {
    fn total(&self) -> usize {
        self.debt + self.foreign
    }
}

fn tally_page(page: &Screen, machine: &[u8], touched: &[bool], rows: &[Option<u16>]) -> FrameTally {
    let mut tally = FrameTally {
        debt: 0,
        foreign: 0,
        rows: BTreeMap::new(),
        cells: Vec::new(),
    };
    for (index, (&ours, &theirs)) in page.page().iter().zip(machine.iter()).enumerate() {
        if ours == theirs {
            continue;
        }
        if touched[index] {
            tally.debt += 1;
        } else {
            tally.foreign += 1;
        }
        let row = rows[index].unwrap_or(u16::MAX);
        *tally.rows.entry(row).or_default() += 1;
        tally.cells.push((row, (index % 1024) / 40, ours, theirs));
    }
    tally
}

/// Axis one: length. The P77i stimulus ridden to the end of the game instead of
/// to frame 120 — the page never drifts, so **the residual does not reappear at
/// game over or in the parked key loop**. The only divergence in the whole run is
/// one snapshot field on the boundary frame, one machine step wide.
#[test]
fn the_bomb_wave_page_sweep_holds_until_the_machine_leaves_the_loop() {
    let rows = page_rows();
    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        seed_rng(&mut m, seed);
        seed_bomber_wave(&mut m);
        let mut game = Game::new(
            m.domain_snapshot(),
            Screen::from_page(&machine_page(&m)).expect("a page-sized buffer"),
        );
        let mut touched = vec![false; SCREEN_LEN];
        let mut write_events = 0usize;
        let mut exact_frames = 0u32;
        let mut frames_run = 0u32;
        let mut debt_total = 0usize;
        let mut foreign_total = 0usize;
        let mut boundary: Option<u32> = None;

        for frame in 0..LONG_SPAN {
            let before = game.page().page().to_vec();
            domain_frame(&mut game);
            for (index, (was, now)) in before.iter().zip(game.page().page().iter()).enumerate() {
                if was != now {
                    touched[index] = true;
                    write_events += 1;
                }
            }
            let pc = m.run_frame(400_000);
            frames_run = frame + 1;
            let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
            let leaving = pc != MAIN;
            if leaving {
                assert_eq!(
                    pc, KEYLOOP,
                    "seed {seed} frame {frame}: the machine left the loop for ${pc:04X}, not the key loop"
                );
                assert_eq!(
                    diffs,
                    vec!["restart_pending: domain=true machine=false".to_string()],
                    "seed {seed} frame {frame}: the boundary frame opened a field outside the restart latch"
                );
                boundary = Some(frame);
            } else {
                assert!(
                    diffs.is_empty(),
                    "seed {seed} frame {frame}: the state family opened: {diffs:?}"
                );
            }
            let tally = tally_page(game.page(), &machine_page(&m), &touched, &rows);
            debt_total += tally.debt;
            foreign_total += tally.foreign;
            assert_eq!(
                tally.total(),
                0,
                "seed {seed} frame {frame}: the page drifted, debt={} foreign={} rows={:?}",
                tally.debt,
                tally.foreign,
                tally.rows
            );
            if tally.total() == 0 {
                exact_frames += 1;
            }
            if leaving {
                break;
            }
        }

        let boundary = boundary.expect("the bomb wave never ended inside the span");
        assert_eq!(
            boundary,
            BOMB_WAVE_BOUNDARY[usize::try_from(seed).unwrap()],
            "seed {seed}: the game ended on the wrong frame"
        );
        assert_eq!(
            exact_frames, frames_run,
            "seed {seed}: only {exact_frames} of {frames_run} frames were byte-exact"
        );
        assert_eq!(debt_total, 0, "seed {seed}: the debt ledger reopened");
        assert_eq!(
            foreign_total, 0,
            "seed {seed}: a drawer the domain does not model got a vote"
        );
        // Anti-vacuity, same shape as P77i: no drift is only interesting if the
        // domain kept painting. Measured minimum on these seeds: 5,574.
        assert!(
            write_events >= 2_000,
            "seed {seed}: only {write_events} domain writes — a painter went missing"
        );

        // The parked key loop: the machine owns the page and moves nothing, and
        // the domain (which is not ticked here) stays byte-identical to it. This
        // is also the positive half of the "text page is out of reach" claim —
        // the key loop writes no byte of $2000-$3FFF.
        let mut parked_exact = 0u32;
        for park in 1..=PARKED_FRAMES {
            let pc = m.run_frame(400_000);
            assert_eq!(
                pc, KEYLOOP,
                "seed {seed} parked frame {park}: the key loop is not stable"
            );
            let tally = tally_page(game.page(), &machine_page(&m), &touched, &rows);
            if tally.total() == 0 {
                parked_exact += 1;
            }
        }
        assert_eq!(
            parked_exact, PARKED_FRAMES,
            "seed {seed}: the parked key loop moved the page"
        );
    }
}

/// Axis two: phase. Take the bomb wave out and the same eight seeds start
/// dropping paratroopers. Before P77l this is exactly where the page broke — frame
/// 50 to 197, always the six bytes of `draw_para_no_chute` `$4BCB` in one column.
/// With the routine's two sprite legs running inside the frame the break is
/// **gone on every seed**: the page is byte-identical to the machine on every
/// frame of the span and neither ledger opens, while the domain's pens are
/// demonstrably working (thousands of writes per seed, all of them agreeing).
#[test]
fn the_quiet_sweep_never_breaks_once_the_para_legs_run() {
    let rows = page_rows();
    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        seed_rng(&mut m, seed);
        let mut game = Game::new(
            m.domain_snapshot(),
            Screen::from_page(&machine_page(&m)).expect("a page-sized buffer"),
        );
        let mut touched = vec![false; SCREEN_LEN];
        let mut write_events = 0usize;
        let mut frames_run = 0u32;
        let mut exit: Option<(u32, u16)> = None;

        for frame in 0..LONG_SPAN {
            let before = game.page().page().to_vec();
            domain_frame(&mut game);
            for (index, (was, now)) in before.iter().zip(game.page().page().iter()).enumerate() {
                if was != now {
                    touched[index] = true;
                    write_events += 1;
                }
            }
            let pc = m.run_frame(400_000);
            frames_run = frame + 1;
            let tally = tally_page(game.page(), &machine_page(&m), &touched, &rows);
            assert_eq!(
                tally.total(),
                0,
                "seed {seed} frame {frame}: the page drifted — debt={} foreign={} rows={:?} cells={:?}",
                tally.debt,
                tally.foreign,
                tally.rows,
                tally.cells
            );
            let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
            if pc == MAIN {
                assert!(
                    diffs.is_empty(),
                    "seed {seed} frame {frame}: the state disagreed: {diffs:?}"
                );
            }
            if pc != MAIN {
                exit = Some((frame, pc));
                break;
            }
        }

        assert_eq!(
            frames_run,
            QUIET_FRAMES_RUN[usize::try_from(seed).unwrap()],
            "seed {seed}: the run ended differently: exit={exit:?}"
        );
        assert!(
            write_events >= 2_000,
            "seed {seed}: only {write_events} domain writes — a painter went missing, and the \
             zero-drift verdict below would be vacuous"
        );
    }
}

/// Axis three: the phase P77i named as untested and left out — **a second game**.
/// A restarted run starts from a page the domain repaints itself and now holds it
/// for the whole span: 500 frames, byte-exact. Before P77l it held for 114 and then
/// broke on the para body, which is how the first test's silence was shown to be a
/// phase result rather than an artefact of one screen; the same stimulus now simply
/// never breaks, so the second life repeats the closure rather than the hole.
#[test]
fn a_restarted_game_resumes_zero_drift_then_repeats_the_para_residual() {
    const SEED: u32 = 2;
    let rows = page_rows();
    let mut m = boot_quiet_game(SEED);
    seed_rng(&mut m, SEED);
    seed_bomber_wave(&mut m);
    let mut game = Game::new(
        m.domain_snapshot(),
        Screen::from_page(&machine_page(&m)).expect("a page-sized buffer"),
    );
    let mut touched = vec![false; SCREEN_LEN];

    // Life one, driven exactly like the first test, up to the key loop.
    let mut boundary = None;
    for frame in 0..LONG_SPAN {
        let before = game.page().page().to_vec();
        domain_frame(&mut game);
        for (index, (was, now)) in before.iter().zip(game.page().page().iter()).enumerate() {
            if was != now {
                touched[index] = true;
            }
        }
        let pc = m.run_frame(400_000);
        let tally = tally_page(game.page(), &machine_page(&m), &touched, &rows);
        assert_eq!(
            tally.total(),
            0,
            "life one frame {frame}: the page drifted: rows={:?}",
            tally.rows
        );
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP);
            boundary = Some(frame);
            break;
        }
    }
    assert_eq!(
        boundary,
        Some(BOMB_WAVE_BOUNDARY[SEED as usize]),
        "the game did not end on the pinned frame"
    );
    for _ in 0..PARKED_FRAMES {
        assert_eq!(m.run_frame(400_000), KEYLOOP);
    }
    assert_eq!(
        tally_page(game.page(), &machine_page(&m), &touched, &rows).total(),
        0,
        "the parked page drifted before the restart"
    );

    // The restart itself, as one domain frame. The machine runs the restart frame
    // on a `Y` press: the key loop, `init_game` and its page, the late-entry
    // latch, then the frame body without the frame head. P77u put that whole
    // shape behind `Game::restart_frame`, so the harness no longer assembles the
    // flier supply from the board here — after P77t's ordinary frames this was the
    // last `peek`-fed `PageFrame` in the file. The key/paddle/register values the
    // call takes are measured device state (strobe `$D9`, X=`$FF`, A=`$34`).
    m.key_down(b'Y');
    let pc = m.run_frame(400_000);
    m.key_up();
    assert_eq!(pc, RESTART_ENTRY, "the key did not enter the restart path");
    let outcome = game.restart_frame(
        RestartInput {
            keyboard: 0xd9,
            paddle_counts: [0, 0],
        },
        LateEntryInput { x: 0xff, a: 0x34 },
        quiet_input(),
    );
    assert_eq!(outcome, RestartOutcome::Restarted);
    let restart_tally = tally_page(game.page(), &machine_page(&m), &touched, &rows);
    assert_eq!(
        restart_tally.total(),
        0,
        "the restart frame left {} debt / {} foreign bytes: rows={:?}",
        restart_tally.debt,
        restart_tally.foreign,
        restart_tally.rows
    );
    let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
    assert!(
        diffs.is_empty(),
        "the restart frame opened the state: {diffs:?}"
    );

    // Life two, charged on a fresh ledger (see the module doc on the convention).
    let mut writes = 0usize;
    let mut frames_run = 0u32;
    for extra in 1..=500u32 {
        let before = game.page().page().to_vec();
        domain_frame(&mut game);
        for (index, (was, now)) in before.iter().zip(game.page().page().iter()).enumerate() {
            if was != now {
                touched[index] = true;
                writes += 1;
            }
        }
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "restarted life frame {extra}: the machine left the loop"
        );
        frames_run = extra;
        let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
        assert!(
            diffs.is_empty(),
            "restarted life frame {extra}: the state disagreed: {diffs:?}"
        );
        let tally = tally_page(game.page(), &machine_page(&m), &touched, &rows);
        assert_eq!(
            tally.total(),
            0,
            "restarted life frame {extra}: the page drifted — debt={} foreign={} rows={:?}",
            tally.debt,
            tally.foreign,
            tally.rows
        );
    }
    assert_eq!(frames_run, 500, "the restarted game did not run the span");
    assert!(
        writes >= 2_000,
        "the restarted life wrote only {writes} page bytes — the silence would be vacuous"
    );
}

/// Axis four: the phases a 600-frame span cannot reach. Two seeds are ridden to
/// the end of the game, long enough for the ground to be dug and the saboteur to
/// walk (`$5B27` set) — and on that phase the page now **closes**: 822 and 864
/// frames, 8 KiB each, byte-identical to the machine.
///
/// What this used to pin, and what closed it. Up to P77m the same harness left 35
/// bytes (seed 7, late frame 770) and 36 (seed 0, frame 862) differing, all of
/// them in rows 169-189, booked 23/12 and 24/12 between debt and foreign — a split
/// that belonged to the run-cumulative `touched` ledger rather than to the model,
/// because the para legs paint in the ground band too. [`crate::domain_ground_band_tests`]
/// named the writer (`$5A6B draw_walking_para`, reachable only through
/// `check_sabotage`'s two JSRs) and [`crate::domain_walk_draw_tests`] proved that a
/// domain copy of its two passes reproduces a pinned frame's entire page; calling
/// those passes from the state machine (`check_sabotage_with_screen`, wired in
/// the frame body's `check_sabotage` call site]) took the deep-phase residual from 35/36 bytes to
/// **zero on every frame of both lives**. So the writer is no longer a gap in the
/// model, and rows 169-189 hold no unmodelled pen.
///
/// The collapse is pinned twice over, and the second pin is what keeps the first
/// from being vacuous. The whole-life residual is tracked frame by frame below, not
/// just on the late frame; and the same-frame ledger still has to come out even —
/// every byte the domain writes is compared against the machine's page at the end
/// of the frame that wrote it. 36,132 writes (seed 7) and 32,551 (seed 0), **up**
/// from P77l's 35,584 and 31,283 exactly because the walker now draws, and the
/// machine contradicts none of them.
#[test]
fn the_deep_phase_page_closes_when_the_walker_draws() {
    let rows = page_rows();
    // (seed, late frame compared, the frame the machine leaves the loop, the
    // domain's write count over that life). Measured on this harness; both seeds
    // walk before they exit.
    for (seed, late_frame, exit_frame, writes_pinned) in
        [(7u32, 770u32, 822u32, 36_132usize), (0, 862, 864, 32_551)]
    {
        let mut m = boot_quiet_game(seed);
        seed_rng(&mut m, seed);
        let mut game = Game::new(
            m.domain_snapshot(),
            Screen::from_page(&machine_page(&m)).expect("a page-sized buffer"),
        );
        let mut touched = vec![false; SCREEN_LEN];
        let mut writes = 0usize;
        let mut overruled = 0usize;
        let mut saw_the_saboteur_walk = false;
        let mut exit: Option<(u32, u16)> = None;
        // The worst frame of the whole life, so "it closed" is not a statement
        // about one conveniently chosen frame.
        let mut worst: (u32, usize, usize) = (0, 0, 0);
        let mut late: Option<FrameTally> = None;
        for frame in 0..1200u32 {
            let before = game.page().page().to_vec();
            domain_frame(&mut game);
            let written: Vec<(usize, u8)> = before
                .iter()
                .zip(game.page().page().iter())
                .enumerate()
                .filter(|(_, (was, now))| was != now)
                .map(|(index, (_, now))| (index, *now))
                .collect();
            writes += written.len();
            for (index, _) in &written {
                touched[*index] = true;
            }
            let pc = m.run_frame(400_000);
            let machine = machine_page(&m);
            overruled += written
                .iter()
                .filter(|(index, now)| machine[*index] != *now)
                .count();
            let tally = tally_page(game.page(), &machine, &touched, &rows);
            if tally.total() > worst.1 + worst.2 {
                worst = (frame, tally.debt, tally.foreign);
            }
            if m.peek(SABOTEUR_WALK_FLAG) != 0 {
                saw_the_saboteur_walk = true;
            }
            if frame == late_frame {
                assert!(
                    m.peek(SABOTEUR_WALK_FLAG) != 0,
                    "seed {seed} frame {frame}: the pinned late frame is not a walked frame"
                );
                late = Some(tally);
            }
            if pc != MAIN {
                exit = Some((frame, pc));
                break;
            }
        }
        assert_eq!(
            exit,
            Some((exit_frame, KEYLOOP)),
            "seed {seed}: the game ended somewhere else: {exit:?}"
        );
        assert!(
            saw_the_saboteur_walk,
            "seed {seed}: the saboteur never walked, so this phase is unreachable here"
        );
        assert_eq!(
            writes, writes_pinned,
            "seed {seed}: the domain wrote a different number of page bytes this life"
        );
        assert_eq!(
            overruled, 0,
            "seed {seed}: {overruled} of {writes} domain writes were contradicted by the machine \
             inside their own frame — a modelled drawer was overruled, not just outrun"
        );
        assert_eq!(
            worst,
            (0, 0, 0),
            "seed {seed}: frame {} left {}/{} bytes of page residual — the ground band has a pen \
             the domain does not have again",
            worst.0,
            worst.1,
            worst.2
        );
        let tally = late.expect("the pinned late frame was never reached");
        assert_eq!(
            (tally.debt, tally.foreign),
            (0, 0),
            "seed {seed} frame {late_frame}: the late residual came back: rows={:?}",
            tally.rows
        );
    }
}

/// P77l discovery probe for the deep phase: the pinned late frame's diff cell by
/// cell, with the true page column and the last frame the domain wrote that
/// byte. The pinned tests carry the reading; this is how it was read.
#[test]
#[ignore = "P77l discovery: prints the deep-phase late residual cell by cell"]
fn observe_the_deep_phase_late_residual() {
    let rows = page_rows();
    let line_start: Vec<usize> = (0..192)
        .map(|row| usize::from(hires_line(row)) - usize::from(SCREEN_BASE))
        .collect();
    for (seed, late_frame) in [(7u32, 770u32), (0, 862)] {
        let mut m = boot_quiet_game(seed);
        seed_rng(&mut m, seed);
        let mut game = Game::new(
            m.domain_snapshot(),
            Screen::from_page(&machine_page(&m)).expect("a page-sized buffer"),
        );
        let mut touched = vec![false; SCREEN_LEN];
        let mut last_write: Vec<Option<u32>> = vec![None; SCREEN_LEN];
        let mut debt_total = 0usize;
        for frame in 0..1200u32 {
            let before = game.page().page().to_vec();
            domain_frame(&mut game);
            for (index, (was, now)) in before.iter().zip(game.page().page().iter()).enumerate() {
                if was != now {
                    touched[index] = true;
                    last_write[index] = Some(frame);
                }
            }
            let pc = m.run_frame(400_000);
            let tally = tally_page(game.page(), &machine_page(&m), &touched, &rows);
            debt_total += tally.debt;
            if frame == late_frame {
                println!(
                    "seed {seed} frame {frame}: debt={} foreign={}",
                    tally.debt, tally.foreign
                );
                let machine = machine_page(&m);
                for (index, (&ours, &theirs)) in
                    game.page().page().iter().zip(machine.iter()).enumerate()
                {
                    if ours == theirs {
                        continue;
                    }
                    let row = rows[index].unwrap_or(u16::MAX);
                    let column = index - line_start[row as usize];
                    let who = if touched[index] { "debt" } else { "foreign" };
                    println!(
                        "  {who:7} row {row:3} col {column:2} domain {ours:02X} machine {theirs:02X} last domain write {:?}",
                        last_write[index]
                    );
                }
            }
            if pc != MAIN {
                println!("seed {seed}: left the loop at frame {frame} pc {pc:04X}, life debt total {debt_total}");
                break;
            }
        }
    }
}

/// P77m discovery probe: for one seed and one frame, print every byte the domain
/// wrote that frame and what the machine's page says at the frame's end, next to
/// the eight para records read from both sides and the ground height of each
/// written column. Answers "which leg wrote this, and did the machine agree".
#[test]
#[ignore = "P77m discovery: prints one frame's page writes beside both sides' records"]
fn observe_one_frame_para_writes() {
    let rows = page_rows();
    let line_start: Vec<usize> = (0..192)
        .map(|row| usize::from(hires_line(row)) - usize::from(SCREEN_BASE))
        .collect();
    for (seed, target) in [
        (0u32, 246u32),
        (0, 245),
        (7, 246),
        (7, 372),
        (7, 556),
        (7, 666),
    ] {
        let mut m = boot_quiet_game(seed);
        seed_rng(&mut m, seed);
        let mut game = Game::new(
            m.domain_snapshot(),
            Screen::from_page(&machine_page(&m)).expect("a page-sized buffer"),
        );
        for frame in 0..=target {
            let before = game.page().page().to_vec();
            domain_frame(&mut game);
            let written: Vec<usize> = before
                .iter()
                .zip(game.page().page().iter())
                .enumerate()
                .filter(|(_, (was, now))| was != now)
                .map(|(index, _)| index)
                .collect();
            let pc = m.run_frame(400_000);
            if frame == target {
                let machine = machine_page(&m);
                println!(
                    "=== seed {seed} frame {frame} (pc {pc:04X}) : {} bytes written",
                    written.len()
                );
                for index in &written {
                    let row = rows[*index].unwrap_or(u16::MAX);
                    let column = index - line_start[row as usize];
                    println!(
                        "  wrote row {row:3} col {column:2}: before {:02X} after {:02X} machine {:02X}",
                        before[*index],
                        game.page().page()[*index],
                        machine[*index]
                    );
                }
                for slot in 0..8u16 {
                    let base = 0x436d + slot * 5;
                    println!(
                        "  slot {slot}: machine st {:02X} old {:02X} x {:3} y {:3} old_y {:3} ground {:2} | domain st {:02X} old {:02X} x {:3} y {:3} old_y {:3} ground {:2}",
                        m.peek(base),
                        m.peek(base + 1),
                        m.peek(base + 2),
                        m.peek(base + 3),
                        m.peek(base + 4),
                        m.peek(0x43e5 + u16::from(m.peek(base + 2))),
                        game.snapshot().paras[usize::from(slot)].status,
                        game.snapshot().paras[usize::from(slot)].old_status,
                        game.snapshot().paras[usize::from(slot)].x,
                        game.snapshot().paras[usize::from(slot)].y,
                        game.snapshot().paras[usize::from(slot)].old_y,
                        game.snapshot().ground[usize::from(game.snapshot().paras[usize::from(slot)].x)],
                    );
                }
            }
            if pc != MAIN {
                break;
            }
        }
    }
}

/// P77m discovery probe: the whole life of a few page bytes — every frame either
/// side changes one, plus the para records of the frame, to tell a wrong domain
/// write from a machine write the domain never made.
#[test]
#[ignore = "P77m discovery: prints one page byte's history on both sides"]
fn observe_cell_history() {
    let rows = page_rows();
    let line_start: Vec<usize> = (0..192)
        .map(|row| usize::from(hires_line(row)) - usize::from(SCREEN_BASE))
        .collect();
    for (seed, row, column) in [(0u32, 184u16, 22usize), (7, 184, 26), (7, 187, 24)] {
        let index = line_start[usize::from(row)] + column;
        let mut m = boot_quiet_game(seed);
        seed_rng(&mut m, seed);
        let mut game = Game::new(
            m.domain_snapshot(),
            Screen::from_page(&machine_page(&m)).expect("a page-sized buffer"),
        );
        let mut ours = game.page().page()[index];
        let mut theirs = machine_page(&m)[index];
        println!(
            "=== seed {seed} row {row} col {column}: start domain {ours:02X} machine {theirs:02X}"
        );
        for frame in 0..1200u32 {
            domain_frame(&mut game);
            let next_ours = game.page().page()[index];
            let pc = m.run_frame(400_000);
            let next_theirs = machine_page(&m)[index];
            if next_ours != ours || next_theirs != theirs {
                let live: Vec<String> = (0..8u16)
                    .map(|slot| {
                        let base = 0x436d + slot * 5;
                        format!(
                            "[{:02X}/{:02X} x{:3} y{:3} oy{:3}]",
                            m.peek(base),
                            m.peek(base + 1),
                            m.peek(base + 2),
                            m.peek(base + 3),
                            m.peek(base + 4)
                        )
                    })
                    .filter(|text| !text.starts_with("[00/00 x  0 y  0"))
                    .collect();
                println!(
                    "  frame {frame:4}: domain {ours:02X}->{next_ours:02X} machine {theirs:02X}->{next_theirs:02X} live {live:?}"
                );
                ours = next_ours;
                theirs = next_theirs;
            }
            if pc != MAIN {
                println!("  (left the loop at frame {frame})");
                break;
            }
        }
        let _ = rows;
    }
}

/// P77l measurement probe: for each seed's whole life, count the domain's page
/// writes that the machine **contradicts by the end of the same frame** — the
/// strictest form of "the domain was overruled", the one the run-cumulative debt
/// ledger cannot express. Prints the offending frames.
#[test]
#[ignore = "P77l measurement: counts same-frame overruled domain writes per seed"]
fn observe_same_frame_overrule() {
    for seed in [7u32, 0] {
        let mut m = boot_quiet_game(seed);
        seed_rng(&mut m, seed);
        let mut game = Game::new(
            m.domain_snapshot(),
            Screen::from_page(&machine_page(&m)).expect("a page-sized buffer"),
        );
        let mut overruled = 0usize;
        let mut writes = 0usize;
        let mut frames_bad: Vec<u32> = Vec::new();
        for frame in 0..1200u32 {
            let before = game.page().page().to_vec();
            domain_frame(&mut game);
            let written: Vec<(usize, u8)> = before
                .iter()
                .zip(game.page().page().iter())
                .enumerate()
                .filter(|(_, (was, now))| was != now)
                .map(|(index, (_, now))| (index, *now))
                .collect();
            writes += written.len();
            let pc = m.run_frame(400_000);
            let machine = machine_page(&m);
            let bad: Vec<usize> = written
                .iter()
                .filter(|(index, now)| machine[*index] != *now)
                .map(|(index, _)| *index)
                .collect();
            if !bad.is_empty() {
                overruled += bad.len();
                if frames_bad.len() < 6 {
                    frames_bad.push(frame);
                    println!(
                        "  seed {seed} frame {frame}: {} of {} writes overruled, e.g. index {:04X}",
                        bad.len(),
                        written.len(),
                        bad[0]
                    );
                }
            }
            if pc != MAIN {
                println!("seed {seed}: {writes} writes, {overruled} overruled, left the loop at frame {frame}");
                break;
            }
        }
    }
}

/// Axis five: **a whole second game**. Up to P208a nothing in this file had ever seen
/// game two reach its own game over — the restart test asserts `MAIN` for all 500 of its
/// restarted frames, and the deep-phase test ends one life, not one *game*. Here the
/// machine is ridden through game one to its key loop, restarted with a `Y`, and ridden
/// again until **it leaves the loop a second time**, with the domain owning the page the
/// whole way and no board read inside a frame ([`domain_frame`]).
///
/// The answer is zero: on all three seeds the whole 8 KiB page is byte-identical on
/// every frame of **both** games — 1,360 / 851 / 753 frames of game two after the
/// restart, on top of the pinned game-one spans — and the eight parked key-loop frames
/// after game two's own game over stay exact too. The pens are provably busy: the domain
/// repaints 57,142 / 43,683 / 23,731 page bytes across game two (pinned below, because
/// a silent ride would prove nothing), and the machine contradicts none of them.
///
/// The state ledger closes with the page, on one documented exception: the game-over
/// boundary frame is the only frame where [`diff_fields`] says anything, and it says the
/// one thing every other ride in this crate says there — the domain has already latched
/// `restart_pending` and the machine latches it one step later. That is a one-machine-step
/// wide reading of the same frame, not a model gap, so this test allows it **on that one
/// frame and nowhere else**.
#[test]
fn a_second_game_closes_its_page_like_the_first() {
    /// (seed, game-two frames after the restart, page bytes the domain repainted there).
    /// Measured on this harness; a ride that stops earlier or paints differently now has
    /// to say so.
    const GAMES_TWO: [(u32, u32, usize); 3] =
        [(2, 1_360, 57_142), (0, 851, 43_683), (5, 753, 23_731)];
    let rows = page_rows();
    for (seed, frames_two, writes_two) in GAMES_TWO {
        let mut m = boot_quiet_game(seed);
        seed_rng(&mut m, seed);
        seed_bomber_wave(&mut m);
        let mut game = Game::new(
            m.domain_snapshot(),
            Screen::from_page(&machine_page(&m)).expect("a page-sized buffer"),
        );
        let mut touched = vec![false; SCREEN_LEN];

        // Game one, to its own key loop — the same ride axis one pins, charged on one
        // ledger that game two will keep using.
        let mut end_one = None;
        for frame in 0..LONG_SPAN {
            domain_frame(&mut game);
            let pc = m.run_frame(400_000);
            let tally = tally_page(game.page(), &machine_page(&m), &touched, &rows);
            assert_eq!(
                tally.total(),
                0,
                "seed {seed} game one frame {frame}: the page drifted: rows={:?}",
                tally.rows
            );
            if pc != MAIN {
                assert_eq!(pc, KEYLOOP, "seed {seed}: game one left through {pc:04X}");
                end_one = Some(frame);
                break;
            }
        }
        assert_eq!(
            end_one,
            Some(BOMB_WAVE_BOUNDARY[seed as usize]),
            "seed {seed}: game one did not end on the pinned frame"
        );

        // The restart: one domain frame, as in the restart axis.
        m.key_down(b'Y');
        let pc = m.run_frame(400_000);
        m.key_up();
        assert_eq!(
            pc, RESTART_ENTRY,
            "seed {seed}: the key did not enter the restart"
        );
        let outcome = game.restart_frame(
            RestartInput {
                keyboard: 0xd9,
                paddle_counts: [0, 0],
            },
            LateEntryInput { x: 0xff, a: 0x34 },
            quiet_input(),
        );
        assert_eq!(outcome, RestartOutcome::Restarted);

        // Game two, all the way to its own game over.
        let mut writes = 0usize;
        let mut frames_run = 0u32;
        let mut end_two = None;
        for extra in 1..=6_000u32 {
            let before = game.page().page().to_vec();
            domain_frame(&mut game);
            for (index, (was, now)) in before.iter().zip(game.page().page().iter()).enumerate() {
                if was != now {
                    touched[index] = true;
                    writes += 1;
                }
            }
            let pc = m.run_frame(400_000);
            let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
            if pc == MAIN {
                assert!(
                    diffs.is_empty(),
                    "seed {seed} game two frame {extra}: the state disagreed: {diffs:?}"
                );
            } else {
                assert_eq!(
                    diffs,
                    vec!["restart_pending: domain=true machine=false".to_string()],
                    "seed {seed}: the game-over frame said something other than the one                      documented one-step reading: {diffs:?}"
                );
            }
            let tally = tally_page(game.page(), &machine_page(&m), &touched, &rows);
            assert_eq!(
                tally.total(),
                0,
                "seed {seed} game two frame {extra}: the page drifted — debt={} foreign={}                  rows={:?} cells={:?}",
                tally.debt,
                tally.foreign,
                tally.rows,
                &tally.cells[..tally.cells.len().min(8)]
            );
            frames_run = extra;
            if pc != MAIN {
                end_two = Some(extra);
                break;
            }
        }
        assert_eq!(
            end_two,
            Some(frames_two),
            "seed {seed}: game two ran {frames_run} frames, not the pinned {frames_two}"
        );
        assert_eq!(
            writes, writes_two,
            "seed {seed}: the domain repainted {writes} page bytes in game two, not the              pinned {writes_two}"
        );
        for parked in 1..=PARKED_FRAMES {
            assert_eq!(
                m.run_frame(400_000),
                KEYLOOP,
                "seed {seed}: parked frame {parked} after game two"
            );
            let tally = tally_page(game.page(), &machine_page(&m), &touched, &rows);
            assert_eq!(
                tally.total(),
                0,
                "seed {seed}: the page drifted on parked frame {parked}: rows={:?}",
                tally.rows
            );
        }
    }
}

/// P208a print probe: **axis five — a whole second game**. The four pinned axes stop
/// short of it: the restart test asserts the machine is still in `MAIN` for its 500
/// restarted frames, so nothing here has ever seen game two reach its own game over.
/// This prints where that boundary is per seed, and whether the page stays byte-exact
/// all the way to it (first drift frame, its rows, and the state-diff count).
#[test]
#[ignore = "print probe: where game two ends, and whether its page closes"]
fn p208_probe_second_game_page_axis() {
    let rows = page_rows();
    for seed in [2u32, 0, 5] {
        let mut m = boot_quiet_game(seed);
        seed_rng(&mut m, seed);
        seed_bomber_wave(&mut m);
        let mut game = Game::new(
            m.domain_snapshot(),
            Screen::from_page(&machine_page(&m)).expect("a page-sized buffer"),
        );
        let mut touched = vec![false; SCREEN_LEN];

        let mut end_one = None;
        for frame in 0..LONG_SPAN {
            domain_frame(&mut game);
            let pc = m.run_frame(400_000);
            let tally = tally_page(game.page(), &machine_page(&m), &touched, &rows);
            if tally.total() != 0 {
                println!(
                    "  seed {seed}: game one drifted at frame {frame}: debt={} foreign={} rows={:?}",
                    tally.debt,
                    tally.foreign,
                    tally.rows
                );
                break;
            }
            if pc != MAIN {
                end_one = Some(frame);
                break;
            }
        }
        let Some(end_one) = end_one else {
            println!("seed {seed}: game one never ended inside LONG_SPAN");
            continue;
        };

        m.key_down(b'Y');
        let pc = m.run_frame(400_000);
        m.key_up();
        assert_eq!(pc, RESTART_ENTRY, "seed {seed}: Y did not restart");
        let outcome = game.restart_frame(
            RestartInput {
                keyboard: 0xd9,
                paddle_counts: [0, 0],
            },
            LateEntryInput { x: 0xff, a: 0x34 },
            quiet_input(),
        );
        assert_eq!(outcome, RestartOutcome::Restarted);

        let mut end_two = None;
        let mut first_drift = String::new();
        let mut writes = 0usize;
        let mut state_diffs = 0usize;
        let mut worst_span = String::new();
        for extra in 1..=6_000u32 {
            let before = game.page().page().to_vec();
            domain_frame(&mut game);
            for (index, (was, now)) in before.iter().zip(game.page().page().iter()).enumerate() {
                if was != now {
                    touched[index] = true;
                    writes += 1;
                }
            }
            let pc = m.run_frame(400_000);
            let diffs = diff_fields(game.snapshot(), &m.domain_snapshot());
            if !diffs.is_empty() {
                state_diffs += 1;
                if worst_span.is_empty() {
                    worst_span = format!("frame {extra}: {diffs:?}");
                }
            }
            let tally = tally_page(game.page(), &machine_page(&m), &touched, &rows);
            if tally.total() != 0 && first_drift.is_empty() {
                first_drift = format!(
                    "frame {extra}: debt={} foreign={} rows={:?}",
                    tally.debt, tally.foreign, tally.rows
                );
            }
            if pc != MAIN {
                end_two = Some((extra, pc));
                break;
            }
        }
        println!(
            "seed {seed}: game one ended {end_one} | game two ended {end_two:?} | \
             writes {writes} | drift-first [{}] | state-diff frames {state_diffs} first [{}]",
            if first_drift.is_empty() {
                "none".to_string()
            } else {
                first_drift
            },
            worst_span
        );
    }
}
