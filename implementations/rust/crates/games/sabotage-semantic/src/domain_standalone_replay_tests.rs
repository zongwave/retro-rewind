//! P100: the standalone-replay half of the final acceptance.
//!
//! The bot rides certify that `Game` and the machine agree every frame — but
//! every one of those frames also *steps* the machine, so a skeptic could ask
//! whether the domain's evolution secretly leans on the board. This file
//! separates the two halves of the end-state claim:
//!
//! * **Phase A (ride):** play 0x8ACE across two death boundaries on the
//!   machine, and per domain tick record the input byte `Game::tick` consumed,
//!   plus the machine's page hash at exactly the boundaries where the ride
//!   itself asserted byte equality (a hash recorded at an unasserted frame
//!   would pin the replay to something the ride never claimed).
//! * **Phase B (replay):** from the boot attract state and the opening page —
//!   plain data — run a fresh `Game` over the recorded inputs. The machine is
//!   never stepped again; the only oracle is the recorded hashes. The domain
//!   re-opens each life by itself: whenever its own snapshot raises
//!   `restart_pending`, the replay feeds the measured late-entry latch, and
//!   the ride's recorded stream is expected to show a restart frame right
//!   there. If the domain had needed the board mid-life, some page hash would
//!   move away from the machine's.
//!
//! What this does NOT prove: that the recorded policy is good play, or that
//! other seeds replay (the ride underneath is 0x8ACE only), or anything about
//! the CPU — it proves the *direction* of the dependency: input in, world out,
//! RAM never read.

use crate::domain_ground_band_tests::page_of;
use crate::domain_survival_bot_tests::{
    bot_life_to_death, bot_ride_frame, cross_the_boundary, start_a_bot_ride, RideTap,
};
use crate::domain_tick_frame_tests::diff_fields;
use crate::domain_tick_frame_tests::quiet_input;
use sabotage_domain::{
    DomainSnapshot, Game, GunInput, LateEntryInput, RestartInput, RestartOutcome, Screen,
};

const SEED: u16 = 0x8ACE;
const LIFE3_FRAMES: u32 = 400;
/// The late-entry latch measured at every boundary of this ride family
/// (`domain_survival_bot_tests::cross_the_boundary` re-asserts it per crossing;
/// the replay has no machine registers to read, so it replays the constant).
const LATE_ENTRY_LATCH: LateEntryInput = LateEntryInput { x: 0xFF, a: 0x34 };

/// One recorded frame boundary: the input the domain consumed (`None` marks a
/// restart frame), and the machine's page hash where the ride asserted
/// equality (always present on restart frames).
#[derive(Debug)]
struct ReplayFrame {
    tick: Option<GunInput>,
    machine_page_hash: Option<u64>,
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[derive(Default)]
struct Recorder {
    frames: Vec<ReplayFrame>,
}

impl RideTap for Recorder {
    fn bot_frame(&mut self, input: GunInput, machine_page: Option<&[u8]>) {
        self.frames.push(ReplayFrame {
            tick: Some(input),
            machine_page_hash: machine_page.map(fnv1a64),
        });
    }
    fn restart_frame(&mut self, machine_page: &[u8]) {
        self.frames.push(ReplayFrame {
            tick: None,
            machine_page_hash: Some(fnv1a64(machine_page)),
        });
    }
}

/// The ledger: ride 0x8ACE through two deaths with the machine, then replay
/// the whole stream with no machine at all, byte-hashed against the ride.
#[test]
#[ignore = "long ride: three lives on the board, then the same three lives standalone"]
fn the_three_life_ride_replays_with_no_machine() {
    // ---- Phase A: the ride, machine-cross-checked every asserted frame.
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(SEED);
    // An un-stepped machine: the attract state and opening page the replay
    // starts from, as plain exported data.
    let attract: DomainSnapshot = m.domain_snapshot();
    let opening_page = page_of(&m);
    let mut recorder = Recorder::default();

    let (death1, frame) = bot_life_to_death(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        0,
        SEED,
        2_000,
        12_000,
        &mut recorder,
    );
    let frame = cross_the_boundary(&mut m, &mut game, &mut state, frame, SEED, &mut recorder);
    let (death2, frame) = bot_life_to_death(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        frame,
        SEED,
        4_000,
        40_000,
        &mut recorder,
    );
    let mut frame = cross_the_boundary(&mut m, &mut game, &mut state, frame, SEED, &mut recorder);
    for _ in 0..LIFE3_FRAMES {
        if let Some(pc) = bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut recorder,
        ) {
            panic!("seed {SEED:#06x}: life three died at frame {frame} ({pc:#06X})");
        }
        frame += 1;
    }
    let boundaries = recorder
        .frames
        .iter()
        .filter(|recorded| recorded.tick.is_none())
        .count();
    assert_eq!(
        boundaries, 2,
        "the ride recorded {} restart frames, expected the two crossings",
        boundaries
    );

    // ---- Phase B: no machine, only inputs and hashes.
    let mut replay = Game::new(
        attract.clone(),
        Screen::from_page(&opening_page).expect("a page-sized buffer"),
    );
    let mut pending_seen = false;
    let mut replays = 0usize;
    for (index, recorded) in recorder.frames.iter().enumerate() {
        match recorded.tick {
            Some(input) => {
                replay.tick(input);
                if replay.snapshot().restart_pending {
                    pending_seen = true;
                    if recorded.machine_page_hash.is_some() {
                        // An ordinary frame may carry the death's partial page;
                        // the ride only hashes asserted frames, and a tick that
                        // raised the latch left MAIN, so it is unhashed.
                        panic!("replay frame {index}: the latch raised on a hashed ordinary frame");
                    }
                }
            }
            None => {
                assert!(
                    pending_seen,
                    "replay frame {index}: a restart arrived without the domain ever raising restart_pending"
                );
                let outcome = replay.restart_frame(
                    RestartInput {
                        keyboard: 0xd9,
                        paddle_counts: [0, 0],
                    },
                    LATE_ENTRY_LATCH,
                    quiet_input(),
                );
                assert_eq!(
                    outcome,
                    RestartOutcome::Restarted,
                    "replay frame {index}: the standalone session refused the recorded restart"
                );
                pending_seen = false;
                replays += 1;
            }
        }
        if let Some(hash) = recorded.machine_page_hash {
            assert_eq!(
                fnv1a64(replay.page().page()),
                hash,
                "replay frame {index}: the machine-free session left the machine's recorded page"
            );
        }
    }
    assert_eq!(replays, 2, "the replay re-opened {} lives", replays);
    assert!(
        !replay.snapshot().restart_pending,
        "the replayed session waits where the ridden one did not"
    );
    println!(
        "seed {SEED:#06x}: rode deaths at {death1}/{death2}; replayed {} frame boundaries with no machine, {} restarts, final score {:?}",
        recorder.frames.len(),
        replays,
        replay.snapshot().score
    );
    // The ridden session and the machine-free session end as the same state:
    // the ride's final snapshot is the one the machine cross-checked every
    // frame, so field equality here is transitively machine equality. The
    // comparison is the ride's own `diff_fields`, so it asks exactly the
    // fields the ride ever claimed — no more.
    let diffs = diff_fields(game.snapshot(), replay.snapshot());
    assert!(
        diffs.is_empty(),
        "the replay ended somewhere else: {diffs:?}"
    );
}
