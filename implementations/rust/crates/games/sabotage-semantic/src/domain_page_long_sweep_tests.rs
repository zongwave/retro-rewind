//! P77j-a: pushing the whole-page zero-drift verdict past 8 seeds x 120 frames.
//!
//! [`crate::domain_bomb_page_sweep_tests`] ended P77i on a strong claim: with the
//! flier drawer hung in the frame, the eight-seed bomb wave keeps the **whole 8 KiB
//! page** byte-identical to the machine for all 120 frames, with an empty debt
//! ledger *and* an empty foreign ledger. This file asks the only question that
//! claim leaves open — **how far does it actually reach?** Two axes are pushed:
//!
//! * **length**: the same stimulus ridden until the machine itself leaves the
//!   game loop (frame 137 on six seeds, 213 on two), plus eight parked frames.
//! * **phase**: seeds pushed into phases P77i never entered — the para drops, the
//!   ground/box band, the saboteur's own walk, and a restart through the key loop.
//!
//! What the measurement pass settled, and what the assertions below pin:
//!
//! 1. **the bomb-wave claim does not decay with length.** Both seeds whose wave
//!    runs longer (1 and 2, boundary 213) are as exact at frame 213 as they were at
//!    frame 120, and the eight parked key-loop frames stay byte-exact too. Over
//!    138-214 frames x 8 seeds the page drifts **zero bytes**: no debt, no
//!    foreign. The state family closes too, with exactly one exception that is not
//!    a page question — on the boundary frame the domain has already latched
//!    `restart_pending` and the machine latches it one step later. So the residual
//!    does **not** reappear at game over.
//! 2. **it reappears when the phase changes, and the owner is named.** Without the
//!    seeded bomb wave the same harness starts paras falling, and the page breaks
//!    within 50-197 frames (per-seed table below). The first break is always the
//!    same six bytes: **rows 18-23 of one page column**, `08 3E 5D 1C 14 22` in
//!    the machine and `00` on the domain side, and always `debt = 0, foreign = 6`.
//!    On that very frame the para snapshot field-for-field equals the machine's
//!    (`$436D` slot 0, status `84`, y `11`) — the domain knows the paratrooper's
//!    position exactly and paints nothing for it, one row band below `y`. That is
//!    the para **body** drawer: `draw_para_no_chute` `$4BCB`, reached once per
//!    record from `update_paras` (erase at `$4B88`, draw at `$4BA5`), whose six
//!    literal masks `$08` (`$4BDB`), `$3E` (`$4C41`) and `$5D/$1C/$14/$22`
//!    (`$4C8E`) match this band row for row — P77k pins that byte for byte in
//!    [`crate::domain_restart_tests`]. **Not** the `$59F9`/`$5A67` pair
//!    [`sabotage_domain`] documents as "rendering, outside the domain model":
//!    those JSRs reach `draw_walking_para` `$5A6B`, whose image comes out of RAM
//!    `$5B58-$5B5B` and whose x comes from `parwalk_x_lo` doubled — a different
//!    drawer, and the candidate for the ground-band mass the last test pins.
//!    Every byte is attributed by construction, so the split is
//!    not an inference: over the full 600-frame rides **debt stays zero on all
//!    eight seeds** — not one byte the domain wrote is ever overruled.
//! 3. **the later residuals are the same kind of hole, not a new one.** As the run
//!    wears on the foreign mass grows (6 -> 60 bytes on seed 7) and spreads down
//!    every row from 18 to 189: the falling para body walks the screen, and from
//!    frame 190-337 (per seed) it reaches the rows at and below 175 — the ground,
//!    the box sides, the pedestal, the walking saboteur. Still `foreign`, never
//!    `debt`: these are drawers the domain does not model, listed in
//!    [`crate::domain_bomb_page_sweep_tests`]'s P77h note, not modelling debt on a
//!    drawer it does.
//! 4. **a restart resumes zero drift, then repeats the same first residual.** The
//!    page-owning restart (`restart_step_with_page`, P77j-c) repaints the init
//!    screen, so the restart frame is byte-exact and the state diff is empty; the
//!    restarted game then holds the page for 114 more frames and breaks on the
//!    **same six-byte band, rows 18-23** — the same missing drawer, a second life.
//!
//! What this file does **not** prove, stated where it matters:
//!
//! * The text page is out of reach of this handle by construction, not by
//!   measurement: the comparison window is the HIRES page `$2000-$3FFF`
//!   (`SCREEN_BASE`/`SCREEN_LEN`), while the score/text screen lives at
//!   `$0400-$07FF` (the `text` window of [`SemanticMachine::hash`]). The parked
//!   frames in the first test are the positive half of that statement: the key
//!   loop moves **no** byte of the compared window (8 frames x 8 seeds exact), so
//!   nothing about a title/text phase can show up here.
//! * Attribution is "the domain never wrote this byte" plus a row band plus a
//!   same-frame RAM witness. This file names no drawer on its own authority: the
//!   `$4BCB` attribution above is imported from P77k's byte-level witness in
//!   [`crate::domain_restart_tests`], which also reads the record in-frame and so
//!   can claim what this file deliberately does not — that the six bytes sit in
//!   the para's own column (here `x` is read one frame after the paint, so the
//!   correlation is loose and left unclaimed).
//! * Debt is attributed against a **run-cumulative** touched set, matching P77i.
//!   The restart test resets that set at the restart boundary so the second life
//!   is charged on its own ledger; the same run without the reset reports those
//!   six bytes as `debt` instead, because the first life wrote that band.
use crate::domain_tick_frame_tests::{boot_quiet_game, diff_fields, quiet_input, seed_bomber_wave};
use crate::flier_windows::{flier_bmp_windows, flier_leg_art};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::{
    hires_line, late_entry_step, restart_step_with_page, tick_with_screen, update_game_with_screen,
    DomainSnapshot, LateEntryInput, PageFrame, RestartInput, RestartOutcome, Screen,
};
use std::collections::BTreeMap;

const SCREEN_BASE: u16 = 0x2000;
const SCREEN_LEN: usize = 0x2000;
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
/// `$436D`, five bytes per slot: status, old_status, x, y, old_y (`domain_export`).
const PARA_BASE: u16 = 0x436d;
const PARA_STRIDE: u16 = 5;
/// How far "long" means on both sweeps, and how many frames the machine parks
/// at the key loop once it has left the game loop.
const LONG_SPAN: u32 = 600;
const PARKED_FRAMES: u32 = 8;
/// The frame the machine reaches when a key restarts the game: the restart
/// entry, not the game loop and not the key loop.
const RESTART_ENTRY: u16 = 0x40b4;
/// The first unmodelled drawer's fingerprint: the para body, one row band under
/// the record's `y` (`$11` -> rows 18-23), six rows of one page column.
const PARA_BODY_ROWS: [u16; 6] = [18, 19, 20, 21, 22, 23];
const PARA_BODY_ART: [u8; 6] = [0x08, 0x3e, 0x5d, 0x1c, 0x14, 0x22];
const PARA_WITNESS_STATUS: u8 = 0x84;
const PARA_WITNESS_Y: u8 = 0x11;
/// The first row that is no longer open sky: below it sit the box sides, the
/// ground strip and the pedestal, none of them modelled as drawers.
const GROUND_BAND_FIRST_ROW: u16 = 175;
/// `$5B27`: the machine's saboteur-walk flag. The last test reads it to prove the
/// frame it pins really is a frame where the saboteur is on screen and walking.
const SABOTEUR_WALK_FLAG: u16 = 0x5b27;

/// The frame each seed's machine stops returning `MAIN`, per seed. Measured on
/// this harness: the bomb wave is over and the game is waiting for a key.
const BOMB_WAVE_BOUNDARY: [u32; 8] = [137, 213, 213, 137, 137, 137, 137, 137];
/// Quiet sweep (no `seed_bomber_wave`): first frame the page differs at all.
const QUIET_FIRST_DIFF: [u32; 8] = [92, 92, 113, 197, 71, 92, 50, 92];
/// The page column that first break sits in.
const QUIET_FIRST_COLUMN: [usize; 8] = [6, 6, 6, 6, 6, 7, 7, 7];
/// First frame a foreign byte appears at row 175 or lower (the ground band).
const QUIET_GROUND_FRAME: [u32; 8] = [232, 274, 253, 337, 211, 232, 190, 232];
/// Frames actually run: every seed fills the span except seed 1, whose game ends.
const QUIET_FRAMES_RUN: [u32; 8] = [600, 389, 600, 600, 600, 600, 600, 600];
/// Foreign bytes still on the page on the last frame run.
const QUIET_FOREIGN_LAST: [usize; 8] = [44, 12, 28, 18, 18, 24, 39, 61];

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
fn domain_frame(m: &SemanticMachine, snap: &mut DomainSnapshot, page: &mut Screen) {
    let windows = flier_bmp_windows(&mut |addr| m.peek(addr), &snap.fliers);
    let legs = flier_leg_art(&mut |addr| m.peek(addr), &snap.fliers);
    let mut frame_page = PageFrame::new(page, &windows, &legs);
    tick_with_screen(snap, &mut frame_page, quiet_input());
}

/// One live para record read back out of machine RAM: `(slot, status, x, y)`.
type ParaWitness = (u16, u8, u8, u8);

/// The machine's live para records.
fn live_paras(m: &SemanticMachine) -> Vec<ParaWitness> {
    (0..8u16)
        .filter_map(|slot| {
            let base = PARA_BASE + slot * PARA_STRIDE;
            let status = m.peek(base);
            (status != 0).then(|| (slot, status, m.peek(base + 2), m.peek(base + 3)))
        })
        .collect()
}

/// The first frame a sweep drifted, with everything that was true **on that
/// frame**: the byte split, the row band, the state diff, and the machine's para
/// records. Read later, the records have moved on — the witness only means
/// anything captured in frame.
struct FirstBreak {
    frame: u32,
    tally: FrameTally,
    state: Vec<String>,
    paras: Vec<ParaWitness>,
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

    /// Lowest foreign row at or below `floor` (rows grow downward).
    fn lowest_band(&self, floor: u16) -> Option<u16> {
        self.rows.keys().find(|row| **row >= floor).copied()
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
        let mut snap = m.domain_snapshot();
        let mut page = Screen::from_page(&machine_page(&m)).expect("a page-sized buffer");
        let mut touched = vec![false; SCREEN_LEN];
        let mut write_events = 0usize;
        let mut exact_frames = 0u32;
        let mut frames_run = 0u32;
        let mut debt_total = 0usize;
        let mut foreign_total = 0usize;
        let mut boundary: Option<u32> = None;

        for frame in 0..LONG_SPAN {
            let before = page.page().to_vec();
            domain_frame(&m, &mut snap, &mut page);
            for (index, (was, now)) in before.iter().zip(page.page().iter()).enumerate() {
                if was != now {
                    touched[index] = true;
                    write_events += 1;
                }
            }
            let pc = m.run_frame(400_000);
            frames_run = frame + 1;
            let diffs = diff_fields(&snap, &m.domain_snapshot());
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
            let tally = tally_page(&page, &machine_page(&m), &touched, &rows);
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
            let tally = tally_page(&page, &machine_page(&m), &touched, &rows);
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
/// dropping paratroopers, and the page breaks **between frame 50 and 197** — the
/// first residual after P77i, with its frame number, row band, owner and witness
/// all pinned. This is the test that says where the zero-drift claim ends.
#[test]
fn the_quiet_sweep_blames_the_para_body_first() {
    let rows = page_rows();
    for seed in 0..8u32 {
        let mut m = boot_quiet_game(seed);
        seed_rng(&mut m, seed);
        let mut snap = m.domain_snapshot();
        let mut page = Screen::from_page(&machine_page(&m)).expect("a page-sized buffer");
        let mut touched = vec![false; SCREEN_LEN];
        let mut write_events = 0usize;
        let mut frames_run = 0u32;
        let mut debt_total = 0usize;
        let mut exit: Option<(u32, u16)> = None;
        let mut first: Option<FirstBreak> = None;
        let mut ground_frame: Option<u32> = None;
        let mut last = FrameTally {
            debt: 0,
            foreign: 0,
            rows: BTreeMap::new(),
            cells: Vec::new(),
        };

        for frame in 0..LONG_SPAN {
            let before = page.page().to_vec();
            domain_frame(&m, &mut snap, &mut page);
            for (index, (was, now)) in before.iter().zip(page.page().iter()).enumerate() {
                if was != now {
                    touched[index] = true;
                    write_events += 1;
                }
            }
            let pc = m.run_frame(400_000);
            frames_run = frame + 1;
            let diffs = diff_fields(&snap, &m.domain_snapshot());
            let tally = tally_page(&page, &machine_page(&m), &touched, &rows);
            debt_total += tally.debt;
            if tally.total() > 0 && first.is_none() {
                first = Some(FirstBreak {
                    frame,
                    tally: tally.clone(),
                    state: diffs.clone(),
                    paras: live_paras(&m),
                });
            }
            if pc == MAIN {
                assert!(
                    diffs.is_empty(),
                    "seed {seed} frame {frame}: the page drifted but so did the state: {diffs:?}"
                );
            }
            if ground_frame.is_none() && tally.lowest_band(GROUND_BAND_FIRST_ROW).is_some() {
                ground_frame = Some(frame);
            }
            last = tally;
            if pc != MAIN {
                exit = Some((frame, pc));
                break;
            }
        }

        // (a) The drift starts exactly where the measurement pass says it does.
        let first_break = first.expect("the quiet sweep never drifted");
        let first_frame = first_break.frame;
        let first_tally = &first_break.tally;
        let first_state = &first_break.state;
        assert_eq!(
            first_frame,
            QUIET_FIRST_DIFF[usize::try_from(seed).unwrap()],
            "seed {seed}: the page broke on frame {first_frame}, rows {:?}",
            first_tally.rows
        );
        assert_eq!(
            frames_run,
            QUIET_FRAMES_RUN[usize::try_from(seed).unwrap()],
            "seed {seed}: the run ended differently: exit={exit:?}"
        );

        // (b) It is a drawer outside the frame, not a modelling error inside it.
        assert_eq!(
            (first_tally.debt, first_tally.foreign),
            (0, 6),
            "seed {seed}: the first break is not six foreign bytes: {:?}",
            first_tally.cells
        );
        let column = QUIET_FIRST_COLUMN[usize::try_from(seed).unwrap()];
        let found: Vec<(u16, usize, u8, u8)> = first_tally.cells.clone();
        assert!(
            found.iter().all(|(_, col, _, _)| *col == column),
            "seed {seed}: the first break is not one column: {found:?}"
        );
        let body: Vec<(u16, u8, u8)> = found
            .iter()
            .map(|(row, _, ours, theirs)| (*row, *ours, *theirs))
            .collect();
        let expect: Vec<(u16, u8, u8)> = PARA_BODY_ROWS
            .iter()
            .map(|row| {
                (
                    *row,
                    0x00,
                    PARA_BODY_ART[usize::from(*row - PARA_BODY_ROWS[0])],
                )
            })
            .collect();
        assert_eq!(
            body, expect,
            "seed {seed}: the first break is not the para body band"
        );

        // (c) The witness: on that frame the domain knows the paratrooper
        // exactly — the whole snapshot matches — and there is a live record one
        // row band above the bytes it never painted.
        assert!(
            first_state.is_empty(),
            "seed {seed}: on frame {first_frame} the state disagreed too, so the band is not a \
             missing drawer: {first_state:?}"
        );
        let paras = &first_break.paras;
        assert!(
            paras
                .iter()
                .any(|(_, status, _, y)| *status == PARA_WITNESS_STATUS && *y == PARA_WITNESS_Y),
            "seed {seed}: no para record at status {PARA_WITNESS_STATUS:02X} y {PARA_WITNESS_Y:02X} on frame {first_frame}: {paras:?}"
        );

        // (d) The rest of the ride: the residual grows and walks down into the
        // ground band, and never once turns into debt.
        assert_eq!(
            debt_total, 0,
            "seed {seed}: {debt_total} byte-reads the domain wrote were overruled"
        );
        assert_eq!(
            ground_frame,
            Some(QUIET_GROUND_FRAME[usize::try_from(seed).unwrap()]),
            "seed {seed}: the foreign mass reached row {GROUND_BAND_FIRST_ROW}+ on the wrong frame: {ground_frame:?}"
        );
        assert!(
            last.foreign > 0,
            "seed {seed}: the residual healed itself — nothing left to attribute"
        );
        assert_eq!(
            last.foreign,
            QUIET_FOREIGN_LAST[usize::try_from(seed).unwrap()],
            "seed {seed}: the last frame's foreign mass changed size: rows={:?}",
            last.rows
        );
        assert_eq!(
            last.debt, 0,
            "seed {seed}: debt reopened on the last frame: rows={:?}",
            last.rows
        );
        assert!(
            write_events >= 2_000,
            "seed {seed}: only {write_events} domain writes — a painter went missing"
        );
    }
}

/// Axis three: the phase P77i named as untested and left out — **a second game**.
/// A restarted run starts from a page the domain repaints itself, holds it for
/// 114 frames, and then breaks on the very same band, which is how you know the
/// first test's silence was a phase result and not an artefact of one screen.
#[test]
fn a_restarted_game_resumes_zero_drift_then_repeats_the_para_residual() {
    const SEED: u32 = 2;
    let rows = page_rows();
    let mut m = boot_quiet_game(SEED);
    seed_rng(&mut m, SEED);
    seed_bomber_wave(&mut m);
    let mut snap = m.domain_snapshot();
    let mut page = Screen::from_page(&machine_page(&m)).expect("a page-sized buffer");
    let mut touched = vec![false; SCREEN_LEN];

    // Life one, driven exactly like the first test, up to the key loop.
    let mut boundary = None;
    for frame in 0..LONG_SPAN {
        let before = page.page().to_vec();
        domain_frame(&m, &mut snap, &mut page);
        for (index, (was, now)) in before.iter().zip(page.page().iter()).enumerate() {
            if was != now {
                touched[index] = true;
            }
        }
        let pc = m.run_frame(400_000);
        let tally = tally_page(&page, &machine_page(&m), &touched, &rows);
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
        tally_page(&page, &machine_page(&m), &touched, &rows).total(),
        0,
        "the parked page drifted before the restart"
    );

    // The restart itself. The machine runs the restart frame on a `Y` press; the
    // domain answers with the page-owning transition plus the late-entry latch,
    // then the shared frame tail. Order matters: this is the order that was
    // measured, and the page-owning form is what makes the frame exact.
    m.key_down(b'Y');
    let pc = m.run_frame(400_000);
    m.key_up();
    assert_eq!(pc, RESTART_ENTRY, "the key did not enter the restart path");
    let outcome = restart_step_with_page(
        &mut snap,
        RestartInput {
            keyboard: 0xd9,
            paddle_counts: [0, 0],
        },
        &mut page,
    );
    assert_eq!(outcome, RestartOutcome::Restarted);
    late_entry_step(&mut snap, LateEntryInput { x: 0xff, a: 0x34 });
    {
        let windows = flier_bmp_windows(&mut |addr| m.peek(addr), &snap.fliers);
        let legs = flier_leg_art(&mut |addr| m.peek(addr), &snap.fliers);
        let mut frame_page = PageFrame::new(&mut page, &windows, &legs);
        update_game_with_screen(&mut snap, &mut frame_page, quiet_input());
    }
    let restart_tally = tally_page(&page, &machine_page(&m), &touched, &rows);
    assert_eq!(
        restart_tally.total(),
        0,
        "the restart frame left {} debt / {} foreign bytes: rows={:?}",
        restart_tally.debt,
        restart_tally.foreign,
        restart_tally.rows
    );
    let diffs = diff_fields(&snap, &m.domain_snapshot());
    assert!(
        diffs.is_empty(),
        "the restart frame opened the state: {diffs:?}"
    );

    // Life two, charged on a fresh ledger (see the module doc on the convention).
    touched.iter_mut().for_each(|slot| *slot = false);
    let mut first: Option<FirstBreak> = None;
    let mut frames_run = 0u32;
    for extra in 1..=500u32 {
        let before = page.page().to_vec();
        domain_frame(&m, &mut snap, &mut page);
        for (index, (was, now)) in before.iter().zip(page.page().iter()).enumerate() {
            if was != now {
                touched[index] = true;
            }
        }
        let pc = m.run_frame(400_000);
        assert_eq!(
            pc, MAIN,
            "restarted life frame {extra}: the machine left the loop"
        );
        frames_run = extra;
        let diffs = diff_fields(&snap, &m.domain_snapshot());
        let tally = tally_page(&page, &machine_page(&m), &touched, &rows);
        if tally.total() > 0 && first.is_none() {
            first = Some(FirstBreak {
                frame: extra,
                tally: tally.clone(),
                state: diffs.clone(),
                paras: live_paras(&m),
            });
        }
    }
    assert_eq!(frames_run, 500, "the restarted game did not run the span");
    let first_break = first.expect("the restarted page never drifted");
    let first_frame = first_break.frame;
    let tally = &first_break.tally;
    assert!(
        first_break.state.is_empty(),
        "the restarted life opened the state on frame {first_frame}: {:?}",
        first_break.state
    );
    assert_eq!(
        first_frame, 114,
        "the restarted life drifted on the wrong frame: rows={:?}",
        tally.rows
    );
    assert_eq!(
        (tally.debt, tally.foreign),
        (0, 6),
        "the restarted life did not repeat the foreign para body: {:?}",
        tally.cells
    );
    let body: Vec<(u16, u8, u8)> = tally
        .cells
        .iter()
        .map(|(row, _, ours, theirs)| (*row, *ours, *theirs))
        .collect();
    let expect: Vec<(u16, u8, u8)> = PARA_BODY_ROWS
        .iter()
        .map(|row| {
            (
                *row,
                0x00,
                PARA_BODY_ART[usize::from(*row - PARA_BODY_ROWS[0])],
            )
        })
        .collect();
    assert_eq!(
        body, expect,
        "the restarted life broke on a different band than life one"
    );
    assert!(
        first_break
            .paras
            .iter()
            .any(|(_, status, _, y)| *status == PARA_WITNESS_STATUS && *y == PARA_WITNESS_Y),
        "the restarted life broke without the para witness that owns the band: {:?}",
        first_break.paras
    );
}

/// Axis four: the phases a 600-frame span cannot reach. Ridden to the end of the
/// game instead of to a span, two seeds live long enough for the ground to be
/// dug and the saboteur to walk (`$5B27` set), and the page is compared on a
/// pinned late frame. The verdict is the same shape as the first break with a
/// different owner band: every late residual byte is foreign, none is debt, and
/// by then the sky band is clean again — the mass has moved down into rows
/// 169-189, the turret pedestal, the box sides and the ground the saboteur is
/// standing on. Those are the drawers [`crate::domain_bomb_page_sweep_tests`]
/// lists as unmodelled; this pins that they, and only they, are what is left.
#[test]
fn the_deep_phase_blames_the_ground_band_never_a_modelled_drawer() {
    let rows = page_rows();
    // (seed, late frame compared, its byte count, the frame the machine leaves
    // the loop). Measured on this harness; both seeds walk before they exit.
    for (seed, late_frame, late_bytes, exit_frame) in
        [(7u32, 770u32, 53usize, 822u32), (0, 862, 35, 864)]
    {
        let mut m = boot_quiet_game(seed);
        seed_rng(&mut m, seed);
        let mut snap = m.domain_snapshot();
        let mut page = Screen::from_page(&machine_page(&m)).expect("a page-sized buffer");
        let mut touched = vec![false; SCREEN_LEN];
        let mut debt_total = 0usize;
        let mut saw_the_saboteur_walk = false;
        let mut exit: Option<(u32, u16)> = None;
        let mut late: Option<FrameTally> = None;
        for frame in 0..1200u32 {
            let before = page.page().to_vec();
            domain_frame(&m, &mut snap, &mut page);
            for (index, (was, now)) in before.iter().zip(page.page().iter()).enumerate() {
                if was != now {
                    touched[index] = true;
                }
            }
            let pc = m.run_frame(400_000);
            let tally = tally_page(&page, &machine_page(&m), &touched, &rows);
            debt_total += tally.debt;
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
        let tally = late.expect("the pinned late frame was never reached");
        assert_eq!(
            (tally.debt, tally.total()),
            (0, late_bytes),
            "seed {seed} frame {late_frame}: expected {late_bytes} foreign bytes, got debt={} total={}: rows={:?}",
            tally.debt,
            tally.total(),
            tally.rows
        );
        assert_eq!(
            tally.foreign, late_bytes,
            "seed {seed} frame {late_frame}: the late mass is not all foreign"
        );
        let bands: Vec<u16> = tally.rows.keys().copied().collect();
        assert!(
            bands.iter().all(|row| (169..=189).contains(row)),
            "seed {seed} frame {late_frame}: the late residual left the ground band: {bands:?}"
        );
        assert!(
            !bands.iter().any(|row| (18..=23).contains(row)),
            "seed {seed} frame {late_frame}: the para band is still bleeding here, rows={bands:?}"
        );
        assert_eq!(
            debt_total, 0,
            "seed {seed}: {debt_total} overruled byte-reads over the whole life"
        );
    }
}
