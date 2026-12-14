//! P77t: the domain assembles its own frames, and the machine agrees.
//!
//! `sabotage_domain::Game` is the first frame entry with **no caller-side
//! assembly**: it resolves the flier windows from the domain's ROM copy
//! (P77r/P77s) and runs the frame body, while the harness merely holds the
//! state between frames. This marker rides that entry end to end and demands
//! what the end state demands: at every frame boundary the domain's page is
//! byte-identical to the machine's, the snapshot diffs are empty (bar the one
//! known restart-latch boundary), and the run was not a still life - pages
//! were painted and fliers were lit. The board's only remaining job is
//! ground truth: `run_frame` plus `peek` for the witness, never a supply.

use crate::domain_ground_band_tests::page_of;
use crate::domain_tick_frame_tests::{boot_quiet_game, diff_fields, quiet_input, seed_bomber_wave};
use crate::MAIN;
use sabotage_domain::Game;

const SEEDS: [u32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
const DEEP_FRAMES: u32 = 900;
const RNG_LO: u16 = 0x42E4;
const RNG_HI: u16 = 0x42E5;

/// One Game-driven ride. `wave` seeds the P50 bomber-wave stimulus (a parked
/// status-8 helicopter), the stimulus class that forced the art widening.
/// Returns `(write_events, lit_flier_frames, frames_run)`.
fn game_ride(seed: u32, wave: bool) -> (usize, u32, u32) {
    let mut m = boot_quiet_game(seed);
    m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
    m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
    if wave {
        seed_bomber_wave(&mut m);
    }
    let mut snap = m.domain_snapshot();
    let mut page = sabotage_domain::Screen::from_page(&page_of(&m)).expect("a page-sized buffer");
    let mut write_events = 0usize;
    let mut lit_frames = 0u32;
    let mut frames_run = 0u32;
    for frame in 0..DEEP_FRAMES {
        {
            let mut game = Game::new(&mut snap, &mut page);
            let before = game.page().page().to_vec();
            game.tick(quiet_input());
            write_events += before
                .iter()
                .zip(game.page().page().iter())
                .filter(|(was, now)| *was != *now)
                .count();
            lit_frames += u32::from(
                game.snapshot()
                    .fliers
                    .iter()
                    .any(|flier| flier.status != 0 && flier.old_status != 0),
            );
        }
        let pc = m.run_frame(400_000);
        frames_run = frame + 1;
        assert_eq!(
            page.page(),
            page_of(&m).as_slice(),
            "seed {seed} wave={wave} frame {frame}: the Game-driven page left the machine's"
        );
        let diffs = diff_fields(&snap, &m.domain_snapshot());
        if pc != MAIN {
            assert_eq!(
                diffs,
                vec!["restart_pending: domain=true machine=false".to_string()],
                "seed {seed} wave={wave} frame {frame}: the leaving frame opened more than the restart latch"
            );
            break;
        }
        assert!(
            diffs.is_empty(),
            "seed {seed} wave={wave} frame {frame}: the state family opened: {diffs:?}"
        );
    }
    (write_events, lit_frames, frames_run)
}

/// Sixteen Game-driven rides (eight seeds x {quiet, bomber wave}) with the
/// whole page byte-equal at every boundary. If Game's assembly ever diverges
/// from what the board used to feed, this is where it goes red - and the
/// counters below keep it honest about actually having ridden.
#[test]
fn the_domain_game_frame_equals_the_machine_frame_after_frame() {
    let mut total_writes = 0usize;
    let mut total_lit = 0u32;
    let mut total_frames = 0u32;
    for seed in SEEDS {
        for wave in [false, true] {
            let (writes, lit, frames) = game_ride(seed, wave);
            total_writes += writes;
            total_lit += u32::from(lit > 0);
            total_frames += frames;
            println!("seed {seed} wave={wave}: {frames} frames, {writes} page writes, {lit} lit flier frames");
        }
    }
    assert!(
        total_writes > 1000,
        "the Game barely painted: {total_writes}"
    );
    assert!(
        total_frames > 4000,
        "the rides were cut short: {total_frames}"
    );
    assert!(
        total_lit >= 8,
        "no flier flew on the Game-driven path: {total_lit}"
    );
}
