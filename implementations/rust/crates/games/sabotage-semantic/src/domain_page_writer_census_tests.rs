//! P96a: the **page-writer census** — which ROM store sites actually paint the
//! `$2000-$3FFF` page during natural play, and whether the domain has a drawer
//! that answers for each of them.
//!
//! Until now "is every drawer wired into the frame?" was answered by reading the
//! frame body and trusting the list in `clock::tick_with_screen`'s doc. That is
//! the wrong shape of evidence for a coverage question: a routine the frame never
//! runs looks exactly like a routine the frame forgot. This module turns it into a
//! counted statement over a real ride.
//!
//! ## The method, and why it is exact rather than sampled
//!
//! The static side is the disassembly's own store sites: 61 `STA (zp),Y` sites
//! plus the seven absolute `abs,Y` stores in `do_draw_score`, attributed to their
//! routine by the listing's range table ([`SITES`] below). Every one of the 68 is
//! watched, not a selection.
//!
//! The dynamic side rides the board **instruction by instruction** with the fused
//! routine layer defused — [`crate::SemanticMachine::defuse_routines`] — because a fused
//! dispatch consumes a whole routine in one `step()` and its interior stores would
//! be invisible. Before each instruction the census asks whether that pc is a
//! watched site, and if so computes the store's *target* from the live machine
//! state (the zero-page pointer pair plus `Y`, or the absolute base plus `Y`), so
//! a site whose pointer happens to sit in the text page is classified by what it
//! really did, not by which routine it belongs to.
//!
//! Then the completeness check is exact: at each frame boundary the census
//! compares the page bytes the board actually changed against the set of page
//! addresses its own sites wrote during that frame. **Every changed byte must have
//! a writer in the table.** A site missing from the static list cannot hide — its
//! byte changes with nothing claiming it — and that is the property that makes
//! "every writer that fires has a named domain drawer" a checked claim rather than
//! an inventory.
//!
//! ## What this module does not prove
//!
//! Not that the domain's drawer computes the *right* bytes for a site — the
//! byte-for-byte page axis in the rides owns that, and the census would still pass
//! if a drawer painted the right addresses wrongly. Not coverage beyond the seeds
//! and the length it rides (see the ledger test's own print), and nothing about
//! writers outside natural play: the title-screen and boot-time sites in the table
//! are there to be *excluded by measurement*, which is why they stay in it. One
//! boundary the P96a window could not reach is now inside the family —
//! [`the_page_writer_census_survives_a_restart`] rides past game over, so
//! `init_game`'s clear-and-repaint is measured, not assumed away; `erase_and_start`
//! stays unreachable on purpose, because a *warm* restart re-enters through
//! `warm_init_key_loop`/`init_game` and never through the power-on stub.
//!

use crate::domain_ground_band_tests::page_of;
use crate::domain_opening_tests::{booted_machine_seeded, domain_opening_seeded};
use crate::domain_survival_bot_tests::{decide, BotHistory, BotView, Latch, RIDE_HIGH_SCORE};
use crate::domain_tick_frame_tests::quiet_input;
use crate::domain_tick_frame_tests::tick_on_record;
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::machine_shape::{LateEntryInput, MachineShape, RestartInput};
use sabotage_domain::RestartOutcome;

/// One watched store site: where it is, what it stores through, whose routine it
/// is, and which domain drawer answers for it. `drawer` = `"UNMATCHED"` is a
/// registered gap, and the gate test fails if such a site writes the page.
pub(crate) struct Site {
    /// The store instruction's own address.
    pc: u16,
    /// Zero-page pointer pair for the `(zp),Y` form.
    zp: Option<u8>,
    /// Absolute base for the `abs,Y` form.
    abs: Option<u16>,
    routine: &'static str,
    drawer: &'static str,
}

/// The whole ROM: every `STA (zp),Y` store in the listing plus the seven
/// `do_draw_score` absolute stores, generated from `DISASSEMBLY.md`'s own lines
/// (68 sites) so the census cannot quietly forget one.
const SITES: &[Site] = &[
    Site {
        pc: 0x1D32,
        zp: Some(0x00),
        abs: None,
        routine: "fill_holes",
        drawer: "boot-time ROM copy, not the playfield",
    },
    Site {
        pc: 0x1D6C,
        zp: Some(0x7A),
        abs: None,
        routine: "fill_holes",
        drawer: "boot-time ROM copy, not the playfield",
    },
    Site {
        pc: 0x4270,
        zp: Some(0x74),
        abs: None,
        routine: "self_destruct",
        drawer: "copy-protection kill path ($4266): overwrites the program with $00 — if this ever fires the ROM copy is broken, which is a different failure than a missing drawer",
    },
    Site {
        pc: 0x42C8,
        zp: Some(0x74),
        abs: None,
        routine: "erase_and_start",
        drawer: "boot stub: clears $1D00-$1FFF then JMP $4000 cold_init; runs before the census window opens",
    },
    Site {
        pc: 0x4665,
        zp: Some(0x76),
        abs: None,
        routine: "redraw_gun",
        drawer: "Screen::gun_swing_pass",
    },
    Site {
        pc: 0x4673,
        zp: Some(0x76),
        abs: None,
        routine: "redraw_gun",
        drawer: "Screen::gun_swing_pass",
    },
    Site {
        pc: 0x4681,
        zp: Some(0x76),
        abs: None,
        routine: "redraw_gun",
        drawer: "Screen::gun_swing_pass",
    },
    Site {
        pc: 0x468F,
        zp: Some(0x76),
        abs: None,
        routine: "redraw_gun",
        drawer: "Screen::gun_swing_pass",
    },
    Site {
        pc: 0x4BEE,
        zp: Some(0x76),
        abs: None,
        routine: "draw_para_no_chute",
        drawer: "Screen::para_sprite_pass",
    },
    Site {
        pc: 0x4BFF,
        zp: Some(0x76),
        abs: None,
        routine: "draw_para_no_chute",
        drawer: "Screen::para_sprite_pass",
    },
    Site {
        pc: 0x4C10,
        zp: Some(0x76),
        abs: None,
        routine: "draw_para_no_chute",
        drawer: "Screen::para_sprite_pass",
    },
    Site {
        pc: 0x4C21,
        zp: Some(0x76),
        abs: None,
        routine: "draw_para_no_chute",
        drawer: "Screen::para_sprite_pass",
    },
    Site {
        pc: 0x4C32,
        zp: Some(0x76),
        abs: None,
        routine: "draw_para_no_chute",
        drawer: "Screen::para_sprite_pass",
    },
    Site {
        pc: 0x4C43,
        zp: Some(0x76),
        abs: None,
        routine: "draw_para_body",
        drawer: "Screen::para_sprite_pass",
    },
    Site {
        pc: 0x4C58,
        zp: Some(0x76),
        abs: None,
        routine: "draw_para_body",
        drawer: "Screen::para_sprite_pass",
    },
    Site {
        pc: 0x4C69,
        zp: Some(0x76),
        abs: None,
        routine: "draw_para_body",
        drawer: "Screen::para_sprite_pass",
    },
    Site {
        pc: 0x4C7A,
        zp: Some(0x76),
        abs: None,
        routine: "draw_para_body",
        drawer: "Screen::para_sprite_pass",
    },
    Site {
        pc: 0x4C8B,
        zp: Some(0x76),
        abs: None,
        routine: "draw_para_body",
        drawer: "Screen::para_sprite_pass",
    },
    Site {
        pc: 0x4CA1,
        zp: Some(0x76),
        abs: None,
        routine: "draw_para_body",
        drawer: "Screen::para_sprite_pass",
    },
    Site {
        pc: 0x4CB7,
        zp: Some(0x76),
        abs: None,
        routine: "draw_para_body",
        drawer: "Screen::para_sprite_pass",
    },
    Site {
        pc: 0x4CCD,
        zp: Some(0x76),
        abs: None,
        routine: "draw_para_body",
        drawer: "Screen::para_sprite_pass",
    },
    Site {
        pc: 0x4CE3,
        zp: Some(0x76),
        abs: None,
        routine: "draw_para_body",
        drawer: "Screen::para_sprite_pass",
    },
    Site {
        pc: 0x544D,
        zp: Some(0x80),
        abs: None,
        routine: "draw_shrap_frag",
        drawer: "shrapnel_draw_leg / Screen::shrapnel_pass",
    },
    Site {
        pc: 0x5457,
        zp: Some(0x80),
        abs: None,
        routine: "draw_shrap_frag",
        drawer: "shrapnel_draw_leg / Screen::shrapnel_pass",
    },
    Site {
        pc: 0x5A99,
        zp: Some(0x76),
        abs: None,
        routine: "draw_walking_para",
        drawer: "check_sabotage_with_screen (ground band)",
    },
    Site {
        pc: 0x5AA1,
        zp: Some(0x76),
        abs: None,
        routine: "draw_walking_para",
        drawer: "check_sabotage_with_screen (ground band)",
    },
    Site {
        pc: 0x5AB3,
        zp: Some(0x76),
        abs: None,
        routine: "draw_walking_para",
        drawer: "check_sabotage_with_screen (ground band)",
    },
    Site {
        pc: 0x5ABB,
        zp: Some(0x76),
        abs: None,
        routine: "draw_walking_para",
        drawer: "check_sabotage_with_screen (ground band)",
    },
    Site {
        pc: 0x5ACD,
        zp: Some(0x76),
        abs: None,
        routine: "draw_walking_para",
        drawer: "check_sabotage_with_screen (ground band)",
    },
    Site {
        pc: 0x5AD5,
        zp: Some(0x76),
        abs: None,
        routine: "draw_walking_para",
        drawer: "check_sabotage_with_screen (ground band)",
    },
    Site {
        pc: 0x5AE7,
        zp: Some(0x76),
        abs: None,
        routine: "draw_walking_para",
        drawer: "check_sabotage_with_screen (ground band)",
    },
    Site {
        pc: 0x5AEF,
        zp: Some(0x76),
        abs: None,
        routine: "draw_walking_para",
        drawer: "check_sabotage_with_screen (ground band)",
    },
    Site {
        pc: 0x5B01,
        zp: Some(0x76),
        abs: None,
        routine: "draw_walking_para",
        drawer: "check_sabotage_with_screen (ground band)",
    },
    Site {
        pc: 0x5B09,
        zp: Some(0x76),
        abs: None,
        routine: "draw_walking_para",
        drawer: "check_sabotage_with_screen (ground band)",
    },
    Site {
        pc: 0x5B1B,
        zp: Some(0x76),
        abs: None,
        routine: "draw_walking_para",
        drawer: "check_sabotage_with_screen (ground band)",
    },
    Site {
        pc: 0x5B23,
        zp: Some(0x76),
        abs: None,
        routine: "draw_walking_para",
        drawer: "check_sabotage_with_screen (ground band)",
    },
    Site {
        pc: 0x5C5D,
        zp: None,
        abs: Some(0x3350),
        routine: "do_draw_score",
        drawer: "Screen::score_pass / increase_score_with_screen",
    },
    Site {
        pc: 0x5C66,
        zp: None,
        abs: Some(0x3750),
        routine: "do_draw_score",
        drawer: "Screen::score_pass / increase_score_with_screen",
    },
    Site {
        pc: 0x5C6F,
        zp: None,
        abs: Some(0x3B50),
        routine: "do_draw_score",
        drawer: "Screen::score_pass / increase_score_with_screen",
    },
    Site {
        pc: 0x5C78,
        zp: None,
        abs: Some(0x3F50),
        routine: "do_draw_score",
        drawer: "Screen::score_pass / increase_score_with_screen",
    },
    Site {
        pc: 0x5C81,
        zp: None,
        abs: Some(0x23D0),
        routine: "do_draw_score",
        drawer: "Screen::score_pass / increase_score_with_screen",
    },
    Site {
        pc: 0x5C8A,
        zp: None,
        abs: Some(0x27D0),
        routine: "do_draw_score",
        drawer: "Screen::score_pass / increase_score_with_screen",
    },
    Site {
        pc: 0x5C93,
        zp: None,
        abs: Some(0x2BD0),
        routine: "do_draw_score",
        drawer: "Screen::score_pass / increase_score_with_screen",
    },
    Site {
        pc: 0x5D8B,
        zp: Some(0x76),
        abs: None,
        routine: "init_game",
        drawer: "restart_step_with_page (opening picture)",
    },
    Site {
        pc: 0x5DA6,
        zp: Some(0x76),
        abs: None,
        routine: "init_game",
        drawer: "restart_step_with_page (opening picture)",
    },
    Site {
        pc: 0x5DAC,
        zp: Some(0x76),
        abs: None,
        routine: "init_game",
        drawer: "restart_step_with_page (opening picture)",
    },
    Site {
        pc: 0x5DC6,
        zp: Some(0x76),
        abs: None,
        routine: "init_game",
        drawer: "restart_step_with_page (opening picture)",
    },
    Site {
        pc: 0x5DCB,
        zp: Some(0x76),
        abs: None,
        routine: "init_game",
        drawer: "restart_step_with_page (opening picture)",
    },
    Site {
        pc: 0x5DD4,
        zp: Some(0x76),
        abs: None,
        routine: "init_game",
        drawer: "restart_step_with_page (opening picture)",
    },
    Site {
        pc: 0x5E67,
        zp: Some(0x76),
        abs: None,
        routine: "fire_shell",
        drawer: "fire_shell_step (muzzle flash)",
    },
    Site {
        pc: 0x5EE2,
        zp: Some(0x76),
        abs: None,
        routine: "update_shells",
        drawer: "update_shells_with_page_and_tails ($5ECA/$5F9B)",
    },
    Site {
        pc: 0x5FA0,
        zp: Some(0x76),
        abs: None,
        routine: "update_shells",
        drawer: "update_shells_with_page_and_tails ($5ECA/$5F9B)",
    },
    Site {
        pc: 0x63BA,
        zp: Some(0x82),
        abs: None,
        routine: "erase_draw_flier",
        drawer: "Screen::flier_swing_pass (both legs)",
    },
    Site {
        pc: 0x63C5,
        zp: Some(0x82),
        abs: None,
        routine: "erase_draw_flier",
        drawer: "Screen::flier_swing_pass (both legs)",
    },
    Site {
        pc: 0x63D0,
        zp: Some(0x82),
        abs: None,
        routine: "erase_draw_flier",
        drawer: "Screen::flier_swing_pass (both legs)",
    },
    Site {
        pc: 0x63DB,
        zp: Some(0x82),
        abs: None,
        routine: "erase_draw_flier",
        drawer: "Screen::flier_swing_pass (both legs)",
    },
    Site {
        pc: 0x63EB,
        zp: Some(0x8D),
        abs: None,
        routine: "erase_draw_flier",
        drawer: "Screen::flier_swing_pass (both legs)",
    },
    Site {
        pc: 0x63F6,
        zp: Some(0x8D),
        abs: None,
        routine: "erase_draw_flier",
        drawer: "Screen::flier_swing_pass (both legs)",
    },
    Site {
        pc: 0x6401,
        zp: Some(0x8D),
        abs: None,
        routine: "erase_draw_flier",
        drawer: "Screen::flier_swing_pass (both legs)",
    },
    Site {
        pc: 0x640C,
        zp: Some(0x8D),
        abs: None,
        routine: "erase_draw_flier",
        drawer: "Screen::flier_swing_pass (both legs)",
    },
    Site {
        pc: 0x6AA5,
        zp: Some(0x7D),
        abs: None,
        routine: "draw_bomb",
        drawer: "Screen::bomb_pass",
    },
    Site {
        pc: 0x6AB5,
        zp: Some(0x7D),
        abs: None,
        routine: "draw_bomb",
        drawer: "Screen::bomb_pass",
    },
    Site {
        pc: 0x6C43,
        zp: Some(0x74),
        abs: None,
        routine: "draw_gun_base",
        drawer: "Screen::gun_base_pass",
    },
    Site {
        pc: 0x6C4A,
        zp: Some(0x74),
        abs: None,
        routine: "draw_gun_base",
        drawer: "Screen::gun_base_pass",
    },
    Site {
        pc: 0x6C51,
        zp: Some(0x74),
        abs: None,
        routine: "draw_gun_base",
        drawer: "Screen::gun_base_pass",
    },
    Site {
        pc: 0x6D9C,
        zp: Some(0x76),
        abs: None,
        routine: "print_title",
        drawer: "TextPage::print_title (text page, not the HiRES page)",
    },
    Site {
        pc: 0x719E,
        zp: Some(0x76),
        abs: None,
        routine: "output_char",
        drawer: "TextPage::output_char (text page, not the HiRES page)",
    },
    Site {
        pc: 0x7366,
        zp: Some(0x76),
        abs: None,
        routine: "text_dup",
        drawer: "text page; no domain model for text_dup (never ran in any ride)",
    },
];

/// Bytes in the HiRES page, and the word count of the per-frame written-set.
const PAGE_LEN: usize = 0x2000;
const PAGE_WORDS: usize = PAGE_LEN / 64;

/// What one ride measured.
struct Ledger {
    /// Page-writing stores per site index.
    page_hits: Vec<u64>,
    /// Same sites' stores that landed outside the page (text page, records, ...).
    other_hits: Vec<u64>,
    /// Frame boundaries at which a changed page byte had no writer in the table.
    unexplained: usize,
    /// Frames ridden to completion (page axis intact through each).
    frames: u32,
    /// Game-over pc if the ride ended, else `None`.
    exit_pc: Option<u16>,
    /// Restart boundaries crossed (only when the caller asked the ride to keep
    /// playing past a death).
    restarts: usize,
}

/// The registers every restart boundary in the repo has reported at `$40DD`:
/// `X = $FF`, `A = $34` (`domain_game_restart_tests` measured them on eight
/// boundaries; a crossing census re-measures instead of importing). The step
/// count is deliberately NOT part of the constant: the 46 there counts in
/// *fused-dispatch* granularity, and a census rides with the fusion defused,
/// where `init_game`'s clear alone is tens of thousands of steps.
const LATE_ENTRY: u16 = 0x40DD;
const LATE_ENTRY_LATCH: (u8, u8) = (0xFF, 0x34);

/// `pc -> site index` for the watched sites, so the per-instruction test is one
/// array read.
fn site_table() -> Vec<i16> {
    let mut table = vec![-1i16; 0x10000];
    for (i, site) in SITES.iter().enumerate() {
        table[site.pc as usize] = i as i16;
    }
    table
}

/// Step the board one instruction at a time, sampling the watched store sites,
/// until `stop` accepts the pc. Returns the pc that stopped us and the step
/// count. The per-instruction half of [`census`], extracted so a restart frame —
/// key loop, `init_game`, late entry, frame body — is sampled under exactly the
/// same eyes as an ordinary frame.
fn step_sampled(
    m: &mut SemanticMachine,
    table: &[i16],
    ledger: &mut Ledger,
    written: &mut [u64],
    seed: u16,
    frame: u32,
    stop: impl Fn(u16, u64) -> bool,
) -> (u16, u64) {
    let mut steps = 0u64;
    let pc = loop {
        let pc = m.cpu.pc;
        if stop(pc, steps) {
            break pc;
        }
        let slot = table[pc as usize];
        if slot >= 0 {
            let site = &SITES[slot as usize];
            let y = m.cpu.y as u16;
            let target = if let Some(zp) = site.zp {
                let (lo, hi) = {
                    let ram = m.ram();
                    (ram[zp as usize] as u16, ram[zp as usize + 1] as u16)
                };
                (lo | (hi << 8)).wrapping_add(y)
            } else {
                site.abs.expect("abs site has a base").wrapping_add(y)
            };
            if (0x2000..0x4000).contains(&target) {
                ledger.page_hits[slot as usize] += 1;
                let byte = (target - 0x2000) as usize;
                written[byte / 64] |= 1u64 << (byte % 64);
            } else {
                ledger.other_hits[slot as usize] += 1;
            }
        }
        m.step();
        steps += 1;
        assert!(
            steps < 4_000_000,
            "seed {seed:#06x} frame {frame}: no frame boundary"
        );
    };
    (pc, steps)
}

/// Ride one power-on word with instruction-level page-writer sampling.
///
/// The policy, the two-reader check and the device latch are the ride's own
/// ([`decide`]), so "natural play" here means exactly the play the whole-game gate
/// rides — the census measures the same trajectories the page axis already
/// certifies, not a second, easier game.
fn census(seed: u16, cap: u32, restarts: usize) -> Ledger {
    let mut m = booted_machine_seeded(RIDE_HIGH_SCORE, seed);
    let attract = m.domain_snapshot();
    m.key_down(0xd9);
    assert_eq!(
        m.run_frame(400_000),
        MAIN,
        "seed {seed:#06x}: the steer key should open a game"
    );
    m.key_up();
    let mut game = domain_opening_seeded(attract.high_score, seed);
    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    let table = site_table();
    let mut ledger = Ledger {
        page_hits: vec![0; SITES.len()],
        other_hits: vec![0; SITES.len()],
        unexplained: 0,
        frames: 0,
        exit_pc: None,
        restarts: 0,
    };
    let mut restarts_left = restarts;
    // A fused routine swallows its own stores in one step(); unfuse so every
    // instruction is sampled at its own pc.
    m.defuse_routines(true);
    let mut previous_page = page_of(&m);
    let mut written = vec![0u64; PAGE_WORDS];
    for frame in 0..cap {
        written.iter_mut().for_each(|word| *word = 0);
        let domain_view = BotView::from_snapshot(game.snapshot());
        let machine_view = BotView::from_snapshot(&m.domain_snapshot());
        assert_eq!(
            domain_view, machine_view,
            "seed {seed:#06x} frame {frame}: the readers diverged"
        );
        if let Some(key) = decide(&domain_view, &mut history, latch.frame) {
            m.key_down(key);
            latch.issue(key);
        }
        assert_eq!(
            m.device_readings(),
            latch.input(),
            "seed {seed:#06x} frame {frame}: the device ports diverged"
        );
        tick_on_record(&mut game, latch.input());
        latch.advance();
        // The frame, instruction by instruction. `run_frame`'s shape: at least one
        // instruction, then stop on a boundary pc.
        let (pc, _) = step_sampled(
            &mut m,
            &table,
            &mut ledger,
            &mut written,
            seed,
            frame,
            |pc, steps| steps > 0 && (pc == MAIN || pc == KEYLOOP),
        );
        if pc != MAIN {
            assert_eq!(
                pc, KEYLOOP,
                "seed {seed:#06x} frame {frame}: left MAIN to {pc:#06X}, which is not the key loop"
            );
            if restarts_left == 0 {
                ledger.exit_pc = Some(pc);
                ledger.frames = frame + 1;
                return ledger;
            }
            restarts_left -= 1;
            // One parked pass through the key loop first: the board must stand
            // still while it waits for a key.
            let parked = page_of(&m);
            assert_eq!(
                m.run_frame(400_000),
                KEYLOOP,
                "seed {seed:#06x} frame {frame}: the park left the key loop"
            );
            assert_eq!(
                page_of(&m),
                parked,
                "seed {seed:#06x} frame {frame}: a parked frame moved the page"
            );
            // The steer key, sampled like every other instruction: the key loop
            // and `init_game`'s clear-and-repaint between this iteration's
            // frame boundary and the next, with the latch at `$40DD` re-measured
            // rather than imported.
            m.key_down(0xd9);
            let (_, steps_dd) = step_sampled(
                &mut m,
                &table,
                &mut ledger,
                &mut written,
                seed,
                frame,
                |pc, _steps| pc == LATE_ENTRY,
            );
            let latch = (m.cpu.x, m.cpu.a);
            let (pc, _) = step_sampled(
                &mut m,
                &table,
                &mut ledger,
                &mut written,
                seed,
                frame,
                |pc, steps| steps > 0 && pc == MAIN,
            );
            m.key_up();
            assert_eq!(
                pc, MAIN,
                "seed {seed:#06x} frame {frame}: the steer key did not enter the restart path"
            );
            assert_eq!(
                latch, LATE_ENTRY_LATCH,
                "seed {seed:#06x} frame {frame}: the restart latch moved ($40DD reached in {steps_dd} defused steps)"
            );
            let outcome = game.restart_frame(
                RestartInput {
                    keyboard: 0xd9,
                    paddle_counts: [0, 0],
                },
                LateEntryInput {
                    x: latch.0,
                    a: latch.1,
                },
                quiet_input(),
            );
            assert_eq!(
                outcome,
                RestartOutcome::Restarted,
                "seed {seed:#06x} frame {frame}: the domain did not restart with the board"
            );
            ledger.restarts += 1;
        }
        // The exact completeness check: nothing may change a page byte unclaimed.
        let page = page_of(&m);
        for (index, (now, before)) in page.iter().zip(previous_page.iter()).enumerate() {
            if now != before && written[index / 64] & (1u64 << (index % 64)) == 0 {
                ledger.unexplained += 1;
                assert!(
                    ledger.unexplained <= 5,
                    "seed {seed:#06x} frame {frame}: ${:04X} changed with no watched site claiming it",
                    0x2000 + index
                );
            }
        }
        previous_page = page;
        ledger.frames = frame + 1;
    }
    ledger
}

/// Aggregate the ledger into one row per routine, which is the level the domain
/// drawer table is written at.
fn routine_rows(ledger: &Ledger) -> Vec<(&'static str, &'static str, u64, u64)> {
    let mut rows: Vec<(&'static str, &'static str, u64, u64)> = Vec::new();
    for (site, hits) in SITES.iter().zip(&ledger.page_hits) {
        if *hits == 0 {
            continue;
        }
        if let Some(row) = rows.iter_mut().find(|row| row.0 == site.routine) {
            row.2 += *hits;
            row.3 += 1;
        } else {
            rows.push((site.routine, site.drawer, *hits, 1));
        }
    }
    rows.sort_by_key(|row| std::cmp::Reverse(row.2));
    rows
}

/// The gate: over a real ride, every page byte the board changed is claimed by a
/// watched site, and every site that fired has a domain drawer.
///
/// Deliberately short (one seed, a few hundred frames) so it stays in the normal
/// test run: the census's job here is to keep the **table** honest — a site that
/// someone deleted, or a new writer the domain never modelled, fails within
/// seconds. The long-window ledger
/// ([`the_page_writer_census_reports_which_drawers_a_ride_actually_uses`]) is what
/// measures how much of the table natural play uses at all.
#[test]
fn every_page_byte_the_board_changes_has_a_watched_writer() {
    let ledger = census(0x1234, 300, 0);
    assert_eq!(
        ledger.unexplained, 0,
        "the site table does not explain the board's page writes"
    );
    let rows = routine_rows(&ledger);
    assert!(
        rows.len() >= 8,
        "a 300-frame ride that paints fewer than 8 routines measures nothing: {rows:?}"
    );
    for (routine, drawer, hits, _) in &rows {
        assert_ne!(
            *drawer, "UNMATCHED",
            "{routine} painted the page {hits} times and the domain has no drawer for it"
        );
    }
    let sites_fired = ledger.page_hits.iter().filter(|hits| **hits > 0).count();
    assert!(
        sites_fired >= 12,
        "only {sites_fired} of {} sites wrote the page: the census is too shallow to mean anything",
        SITES.len()
    );
}

/// P97a: the census across a **restart**. `init_game` (`$5CEC`) paints the fresh
/// opening picture — the largest single-frame page event the game performs, and
/// the one clear that a page the domain has been painting for thousands of
/// frames has to land on byte-exact. It only runs behind the key loop, so no
/// ride that stops at game over ever sees it: the P96a ledger recorded
/// `init_game` as *never ran* on all five rides, honestly, and this test is the
/// window that window was missing. Crossing the boundary must keep the exact
/// property — every byte the clear and the opening picture move is still
/// claimed by a watched site — and the sites that fire belong to a named drawer
/// (`restart_step_with_page`), which the gate's UNMATCHED guard already covers.
#[test]
fn the_page_writer_census_survives_a_restart() {
    // P98a: a seed family, not one seed. Under this ride's own policy 0x8ACE
    // dies at frame 2426 and 0x1234 at 3772 — different deaths, different
    // opening pictures on the fresh life. The latch assertion lives inside
    // `census`: ($ff,$34) at `$40DD` was measured on eight bomber-wave
    // boundaries (`domain_game_restart_tests`) plus one census crossing; a
    // second census seed says the latch is a property of the restart path,
    // not of one trajectory.
    for (seed, cap) in [(0x8ACEu16, 3_600u32), (0x1234, 4_200)] {
        let ledger = census(seed, cap, 1);
        assert_eq!(
            ledger.restarts,
            1,
            "seed {seed:#06x}: the ride never reached a restart boundary (frames {}, exit {:04X})",
            ledger.frames,
            ledger.exit_pc.unwrap_or(0)
        );
        assert_eq!(
            ledger.unexplained, 0,
            "seed {seed:#06x}: the site table does not explain the restart's clear-and-repaint"
        );
        let init = SITES
            .iter()
            .zip(&ledger.page_hits)
            .filter(|(site, _)| site.routine == "init_game");
        let stores: u64 = init.clone().map(|(_, hits)| *hits).sum();
        let fired = init.filter(|(_, hits)| **hits > 0).count();
        assert!(
            stores >= 4_096,
            "seed {seed:#06x}: init_game painted only {stores} stores across a restart — a full-page clear is thousands: {fired} of its sites fired"
        );
        assert!(
            fired >= 3,
            "seed {seed:#06x}: only {fired} of init_game's six sites fired; the crossing did not ride an opening picture"
        );
        println!(
            "seed {seed:#06x}: restart at frame {}, init_game {stores} stores over {fired}/6 sites, unexplained {}",
            ledger.frames, ledger.unexplained
        );
    }
}

/// The ledger, not the gate: which drawers a full-length ride actually uses, and
/// which sites in the table natural play never reaches. Run with `-- --nocapture`.
#[test]
#[ignore = "ledger census: rides five seeds to game over and prints the per-routine page-write table"]
fn the_page_writer_census_reports_which_drawers_a_ride_actually_uses() {
    // Five rides to game over, then rides that keep playing across restarts so
    // the printout also shows which drawers only ever run behind the key loop:
    // two single crossings on different death seeds (P98a) and one double
    // crossing (P99a — 0x8ACE dies again at frame 7,729, so 8,500 rides a
    // restart, a second life, a second restart, and the start of life three).
    let rides = [
        (0x0001u16, 8_000, 0usize),
        (0x1234, 8_000, 0),
        (0x291B, 8_000, 0),
        (0x8ACE, 8_000, 0),
        (0xA5A5, 8_000, 0),
        (0x8ACE, 4_000, 1),
        (0x291B, 5_400, 1),
        (0x8ACE, 8_500, 2),
    ];
    for (seed, cap, restarts) in rides {
        let ledger = census(seed, cap, restarts);
        let rows = routine_rows(&ledger);
        let fired = ledger.page_hits.iter().filter(|hits| **hits > 0).count();
        println!(
            "seed {seed:#06x}: {} frames (exit {:04X}, restarts {}), {} of {} sites wrote the page, unexplained {}",
            ledger.frames,
            ledger.exit_pc.unwrap_or(0),
            ledger.restarts,
            fired,
            SITES.len(),
            ledger.unexplained
        );
        for (routine, drawer, hits, sites) in &rows {
            println!("  {routine:20} {sites:2}/{sites:<2} sites {hits:9} stores  -> {drawer}");
        }
        // Silent routines, aggregated: a routine whose sites store only outside
        // the page ran but painted elsewhere; a routine with zero stores at all
        // simply never ran in this window.
        let mut silent: Vec<(&'static str, u64, u64)> = Vec::new();
        for (index, (site, hits)) in SITES.iter().zip(&ledger.page_hits).enumerate() {
            if *hits != 0 {
                continue;
            }
            if let Some(row) = silent.iter_mut().find(|row| row.0 == site.routine) {
                row.1 += 1;
                row.2 += ledger.other_hits[index];
            } else {
                silent.push((site.routine, 1, ledger.other_hits[index]));
            }
        }
        println!("  silent routines (no page store in this ride):");
        for (routine, sites, other) in &silent {
            let ran = if *other > 0 {
                "ran, stored off-page"
            } else {
                "never ran"
            };
            println!("  {routine:20} {sites:2} sites  {other:8} non-page stores  [{ran}]");
        }

        assert_eq!(ledger.unexplained, 0, "seed {seed:#06x}");
        assert!(
            ledger.restarts >= restarts,
            "seed {seed:#06x}: the ride budgeted {restarts} restart(s) but crossed {}",
            ledger.restarts
        );
    }
}
