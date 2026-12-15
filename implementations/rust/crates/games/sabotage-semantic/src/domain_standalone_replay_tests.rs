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
use crate::domain_opening_tests::domain_opening_seeded;
use crate::domain_survival_bot_tests::{
    bot_life_to_death, bot_ride_frame, cross_the_boundary, sound_of, start_a_bot_ride, FrameTruth,
    RideTap,
};
use crate::domain_tick_frame_tests::{diff_fields, quiet_input};
use sabotage_domain::{DomainSnapshot, GunInput, LateEntryInput, RestartInput, RestartOutcome};

const LIFE4_FRAMES: u32 = 400;
/// The late-entry latch measured at every boundary of this ride family
/// (`domain_survival_bot_tests::cross_the_boundary` re-asserts it per crossing;
/// the replay has no machine registers to read, so it replays the constant).
const LATE_ENTRY_LATCH: LateEntryInput = LateEntryInput { x: 0xFF, a: 0x34 };

/// One recorded frame boundary: the input the domain consumed (`None` marks a
/// restart frame), and the machine's page/text/sound truth where the ride
/// asserted equality (always present on restart frames).
#[derive(Debug)]
struct ReplayFrame {
    tick: Option<GunInput>,
    page_hash: Option<u64>,
    text_hash: Option<u64>,
    sound: Option<[u8; 4]>,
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
    fn bot_frame(&mut self, input: GunInput, truth: Option<FrameTruth<'_>>) {
        self.frames.push(ReplayFrame {
            tick: Some(input),
            page_hash: truth.map(|truth| fnv1a64(truth.page)),
            text_hash: truth.map(|truth| fnv1a64(&truth.text)),
            sound: truth.map(|truth| truth.sound),
        });
    }
    fn restart_frame(&mut self, truth: FrameTruth<'_>) {
        self.frames.push(ReplayFrame {
            tick: None,
            page_hash: Some(fnv1a64(truth.page)),
            text_hash: Some(fnv1a64(&truth.text)),
            sound: Some(truth.sound),
        });
    }
}

/// One seed: ride through three deaths with the machine, then replay the whole
/// stream with no machine at all, three axes hashed against the ride.
fn four_lives_then_replay(seed: u16, floor1: u32, floor2: u32, floor3: u32) {
    // ---- Phase A: the ride, machine-cross-checked every asserted frame.
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(seed);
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
        seed,
        floor1,
        12_000,
        &mut recorder,
    );
    let frame = cross_the_boundary(&mut m, &mut game, &mut state, frame, seed, &mut recorder);
    let (death2, frame) = bot_life_to_death(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        frame,
        seed,
        floor2,
        60_000,
        &mut recorder,
    );
    let frame = cross_the_boundary(&mut m, &mut game, &mut state, frame, seed, &mut recorder);
    let (death3, frame) = bot_life_to_death(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        frame,
        seed,
        floor3,
        60_000,
        &mut recorder,
    );
    let mut frame = cross_the_boundary(&mut m, &mut game, &mut state, frame, seed, &mut recorder);
    // Life four: a short ride, allowed to end early — a fourth latch at the
    // tail of the stream is a legal ending (the replay meets it via
    // diff_fields on restart_pending, not via a fixed "still waiting" claim).
    let mut fourth_exit: Option<u32> = None;
    for _ in 0..LIFE4_FRAMES {
        if bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame,
            &mut recorder,
        )
        .is_some()
        {
            fourth_exit = Some(frame);
            break;
        }
        frame += 1;
    }
    let boundaries = recorder
        .frames
        .iter()
        .filter(|recorded| recorded.tick.is_none())
        .count();
    assert_eq!(
        boundaries, 3,
        "the ride recorded {} restart frames, expected the three crossings",
        boundaries
    );

    // ---- Phase B: no machine, only inputs and hashes. The session is built
    // the way the ridden one was built — from the plain attract high score and
    // the boot seed, through the domain's own opening constructor — so it
    // carries the authored text page too, and the recorded text truth has a
    // domain side to meet.
    let mut replay = domain_opening_seeded(attract.high_score, seed);
    assert_eq!(
        replay.page().page(),
        opening_page.as_slice(),
        "the replayed session did not even open on the machine's opening page"
    );
    let mut pending_seen = false;
    let mut replays = 0usize;
    for (index, recorded) in recorder.frames.iter().enumerate() {
        match recorded.tick {
            Some(input) => {
                replay.tick(input);
                if replay.snapshot().restart_pending {
                    pending_seen = true;
                    if recorded.page_hash.is_some() {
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
        if let Some(hash) = recorded.page_hash {
            assert_eq!(
                fnv1a64(replay.page().page()),
                hash,
                "replay frame {index}: the machine-free session left the machine's recorded page"
            );
            let printed = replay
                .text()
                .unwrap_or_else(|| panic!("replay frame {index}: the replay lost its text page"));
            assert_eq!(
                fnv1a64(&printed.displayed()),
                recorded.text_hash.expect("truth frames carry text"),
                "replay frame {index}: the machine-free session left the machine's recorded 40-column page"
            );
            assert_eq!(
                sound_of(replay.snapshot()),
                recorded.sound.expect("truth frames carry sound"),
                "replay frame {index}: the machine-free session's sound words moved off the machine's"
            );
        }
    }
    assert_eq!(
        replays, 3,
        "seed {seed:#06x}: the replay re-opened {} lives",
        replays
    );
    println!(
        "seed {seed:#06x}: rode deaths at {death1}/{death2}/{death3}{}; replayed {} frame boundaries with no machine, {} restarts, final score {:?}",
        fourth_exit
            .map(|d| format!(" with life four ending at {d}"))
            .unwrap_or_default(),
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

/// The ledger: every rideable seed, four lives on the board (three death
/// boundaries), then the whole stream replayed with no machine. P105a: the
/// third crossing is what this file was waiting for — the domain re-opens a
/// life it has already re-opened twice, and the replay does it again without
/// the board.
#[test]
#[ignore = "long ride: four lives on the board for five seeds, then standalone"]
fn the_four_life_ride_replays_with_no_machine() {
    // Floors below the measured deaths (cumulative frames) — a younger death
    // would be a different world, and the recorded floors below would not
    // hold — all fifteen deaths measured (life one / life two / life three,
    // cumulative): 0x8ACE 2,426/7,729/12,144 · 0x1234 3,772/8,823/14,087 ·
    // 0x0001 5,446/7,095/10,950 · 0x291B 5,068/8,360/11,739 ·
    // 0xA5A5 6,706/12,450/17,456.
    for (seed, floor1, floor2, floor3) in [
        (0x8ACEu16, 2_000u32, 4_000u32, 10_000u32),
        (0x1234, 3_000, 6_000, 12_000),
        (0x0001, 4_000, 6_000, 9_000),
        (0x291B, 4_000, 7_000, 10_000),
        (0xA5A5, 5_000, 10_000, 15_000),
    ] {
        four_lives_then_replay(seed, floor1, floor2, floor3);
    }
}
