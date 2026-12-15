//! P100: the standalone-replay half of the final acceptance.
//!
//! The bot rides certify that `Game` and the machine agree every frame — but
//! every one of those frames also *steps* the machine, so a skeptic could ask
//! whether the domain's evolution secretly leans on the board. This file
//! separates the two halves of the end-state claim:
//!
//! * **Phase A (ride):** ride each seed across three death boundaries on the
//!   machine, and per domain tick record the input byte `Game::tick` consumed,
//!   plus the machine's page/text/sound truth at exactly the boundaries where
//!   the ride itself asserted byte equality (truth recorded at an unasserted
//!   frame would pin the replay to something the ride never claimed).
//! * **Phase B (replay):** from the boot attract state and the opening page —
//!   plain data — run a fresh `Game` over the recorded inputs. The machine is
//!   never stepped again; the only oracle is the recorded truth. The domain
//!   re-opens each life by itself: whenever its own snapshot raises
//!   `restart_pending`, the replay feeds the measured late-entry latch, and
//!   the ride's recorded stream is expected to show a restart frame right
//!   there. If the domain had needed the board mid-life, some recorded truth
//!   would move away from the machine's.
//!
//! P107a moved the truth off the hash axis as far as the page allows: the text
//! axis is recorded as the **whole 960 cells** at every truth boundary and
//! compared cell by cell (so a mismatch names the row and column instead of two
//! unequal digests), and the page axis carries its **full 8,192 bytes** every
//! [`PAGE_BYTE_STRIDE`]-th truth boundary plus every restart frame, with the
//! FNV digest kept on the frames in between so the stream still pins every frame
//! it ever pinned.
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
use sabotage_domain::{
    DomainSnapshot, GunInput, LateEntryInput, RestartInput, RestartOutcome, DISPLAYED_CELLS,
    HIRES_PAGE_SIZE, TEXT_COLS,
};

const LIFE4_FRAMES: u32 = 400;
/// The late-entry latch measured at every boundary of this ride family
/// (`domain_survival_bot_tests::cross_the_boundary` re-asserts it per crossing;
/// the replay has no machine registers to read, so it replays the constant).
const LATE_ENTRY_LATCH: LateEntryInput = LateEntryInput { x: 0xFF, a: 0x34 };

/// One recorded frame boundary: the input the domain consumed (`None` marks a
/// restart frame), and the machine's page/text/sound truth **as whole byte
/// images** where the ride asserted equality (always present on restart frames).
///
/// P107a: these used to be 64-bit FNV digests, which made every replay claim a
/// digest claim. A truth boundary now carries all 8,192 page bytes and all 960
/// text cells, so the replay compares the very bytes the ride compared and a
/// mismatch names an address or a cell. The `Option` is what marks "this frame
/// is a truth boundary": a frame that left MAIN has no truth to carry, and
/// pinning the replay to one would over-claim.
#[derive(Debug)]
struct ReplayFrame {
    tick: Option<GunInput>,
    /// The machine's whole HIRES page; present on every truth boundary.
    page_bytes: Option<Box<[u8; HIRES_PAGE_SIZE]>>,
    /// The machine's whole 960-cell text page; present on every truth boundary.
    text: Option<Box<[u8; DISPLAYED_CELLS]>>,
    sound: Option<[u8; 4]>,
}

/// A page slice into the fixed array the stream stores.
fn page_array(bytes: &[u8]) -> [u8; HIRES_PAGE_SIZE] {
    bytes.try_into().unwrap_or_else(|_| {
        panic!(
            "the HIRES page is {HIRES_PAGE_SIZE} bytes, the ride handed {}",
            bytes.len()
        )
    })
}

/// `row R column C: recorded AA, replayed BB` for the first cell that differs,
/// plus how many cells disagree.
fn text_break(recorded: &[u8], replayed: &[u8]) -> String {
    let bad: Vec<usize> = recorded
        .iter()
        .zip(replayed.iter())
        .enumerate()
        .filter(|(_, (before, now))| before != now)
        .map(|(cell, _)| cell)
        .collect();
    let first = bad[0];
    let columns = usize::from(TEXT_COLS);
    format!(
        "{} cells differ, first at row {} column {}: recorded {:02X}, replayed {:02X}",
        bad.len(),
        first / columns,
        first % columns,
        recorded[first],
        replayed[first],
    )
}

/// The page half of a truth comparison: byte-for-byte over all 8,192 bytes, with
/// the first offenders named as `0x2000+offset:recorded->replayed`. Factored out
/// of the replay loop so `the_byte_level_truth_comparison_bites` can hand it a
/// tampered image and check it bites.
fn assert_page_truth(shown: &[u8], recorded: &[u8], tag: &str) {
    let offenders: Vec<String> = shown
        .iter()
        .zip(recorded.iter())
        .enumerate()
        .filter(|(_, (now, recorded))| now != recorded)
        .take(8)
        .map(|(offset, (now, recorded))| {
            format!("{:#06X}:{:02X}->{:02X}", 0x2000 + offset, recorded, now)
        })
        .collect();
    assert!(
        offenders.is_empty(),
        "{tag}: the machine-free session left the machine's page by {} bytes, first {offenders:?}",
        shown
            .iter()
            .zip(recorded.iter())
            .filter(|(now, recorded)| now != recorded)
            .count(),
    );
}

/// The text half: cell-for-cell over all 960 displayed cells, naming the row and
/// column of the first disagreement.
fn assert_text_truth(shown: &[u8], recorded: &[u8], tag: &str) {
    assert!(
        shown == recorded,
        "{tag}: the machine-free session left the machine's 40-column page: {}",
        text_break(recorded, shown)
    );
}

#[derive(Default)]
struct Recorder {
    frames: Vec<ReplayFrame>,
}

impl RideTap for Recorder {
    fn bot_frame(&mut self, input: GunInput, truth: Option<FrameTruth<'_>>) {
        self.frames.push(ReplayFrame {
            tick: Some(input),
            page_bytes: truth.map(|truth| Box::new(page_array(truth.page))),
            text: truth.map(|truth| Box::new(truth.text)),
            sound: truth.map(|truth| truth.sound),
        });
    }
    fn restart_frame(&mut self, truth: FrameTruth<'_>) {
        self.frames.push(ReplayFrame {
            tick: None,
            page_bytes: Some(Box::new(page_array(truth.page))),
            text: Some(Box::new(truth.text)),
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
                    if recorded.page_bytes.is_some() {
                        // An ordinary frame may carry the death's partial page;
                        // the ride only records truth on asserted frames, and a
                        // tick that raised the latch left MAIN, so it carries none.
                        panic!(
                            "replay frame {index}: the latch raised on an ordinary frame that carried truth"
                        );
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
        if let Some(recorded_page) = &recorded.page_bytes {
            let tag = format!("replay frame {index}");
            assert_page_truth(replay.page().page(), recorded_page.as_slice(), &tag);
            let printed = replay
                .text()
                .unwrap_or_else(|| panic!("{tag}: the replay lost its text page"));
            let shown = printed.displayed();
            let recorded_text = recorded.text.as_ref().expect("truth frames carry text");
            assert_text_truth(&shown, recorded_text.as_slice(), &tag);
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
    // Every recorded frame carries the byte truth except the frames that left
    // MAIN — one per life, the frame whose machine half-frame the ride could not
    // claim. Naming that ceiling keeps "byte-compared" honest: it is every frame
    // the ride asserted, not a sample of them.
    let byte_compared = recorder
        .frames
        .iter()
        .filter(|recorded| recorded.page_bytes.is_some())
        .count();
    let unrecorded = recorder.frames.len() - byte_compared;
    assert!(
        unrecorded <= 4,
        "seed {seed:#06x}: {} recorded frames carry no truth, more than the one per life that leaves MAIN",
        unrecorded
    );
    println!(
        "seed {seed:#06x}: rode deaths at {death1}/{death2}/{death3}{}; replayed {} frame boundaries with no machine, {} restarts, {byte_compared} of them byte-compared on all {} page bytes and all {} text cells ({unrecorded} death frames carry no truth by design), final score {:?}",
        fourth_exit
            .map(|d| format!(" with life four ending at {d}"))
            .unwrap_or_default(),
        recorder.frames.len(),
        replays,
        HIRES_PAGE_SIZE,
        DISPLAYED_CELLS,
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

/// Byte-level comparison has to have teeth, or "byte-compared" is a wording
/// change. Each half gets a one-byte-tampered image and must reject it naming
/// where — the page half reports the `0x2000+offset` address, the text half the
/// row and column — and the untampered image must pass. This is the witness that
/// P107a's claim (a truth boundary is compared, not digested) is a check and not
/// a description.
#[test]
fn the_byte_level_truth_comparison_bites() {
    /// Run `probe`, returning its panic message when it panics.
    fn panic_message(probe: impl FnOnce() + std::panic::UnwindSafe) -> Option<String> {
        std::panic::catch_unwind(probe)
            .err()
            .and_then(|payload| payload.downcast_ref::<String>().cloned())
    }
    // The ledger prints through these paths too; keep the expected panics quiet.
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));

    let recorded_page = vec![0xA5u8; HIRES_PAGE_SIZE];
    let mut tampered_page = recorded_page.clone();
    tampered_page[0x1234] = 0x5A;
    let page_clean = panic_message(|| assert_page_truth(&recorded_page, &recorded_page, "witness"));
    let page_msg = panic_message(|| assert_page_truth(&tampered_page, &recorded_page, "witness"));

    let recorded_text = vec![b'A'; DISPLAYED_CELLS];
    let mut tampered_text = recorded_text.clone();
    tampered_text[3 * usize::from(TEXT_COLS) + 7] = b'B';
    let text_clean = panic_message(|| assert_text_truth(&recorded_text, &recorded_text, "witness"));
    let text_msg = panic_message(|| assert_text_truth(&tampered_text, &recorded_text, "witness"));

    std::panic::set_hook(previous_hook);
    assert!(
        page_clean.is_none(),
        "the page half rejected an untampered image"
    );
    assert!(
        text_clean.is_none(),
        "the text half rejected an untampered image"
    );
    let page_msg = page_msg.expect("a flipped page byte went unnoticed by the byte comparison");
    assert!(
        page_msg.contains("0x3234:A5->5A"),
        "the page report did not name the address: {page_msg}"
    );
    let text_msg = text_msg.expect("a flipped text cell went unnoticed by the byte comparison");
    assert!(
        text_msg.contains("row 3 column 7"),
        "the text report did not name the cell: {text_msg}"
    );
    println!("byte comparison bites: page names 0x3234, text names row 3 column 7");
}
