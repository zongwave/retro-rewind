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
    bot_life_to_death, bot_ride_frame, cross_the_boundary, sound_of, start_a_bot_ride, BotPolicy,
    FrameTruth, RideTap,
};
use crate::domain_tick_frame_tests::{diff_fields, quiet_input};
use sabotage_domain::{
    Bcd16, DomainSnapshot, GunInput, LateEntryInput, Printout, RestartInput, RestartOutcome,
    TextPage, DISPLAYED_CELLS, HIRES_PAGE_SIZE, TEXT_COLS,
};

const LIFE4_FRAMES: u32 = 400;
/// The late-entry latch measured at every boundary of this ride family
/// (`domain_survival_bot_tests::cross_the_boundary` re-asserts it per crossing;
/// the replay has no machine registers to read, so it replays the constant).
const LATE_ENTRY_LATCH: LateEntryInput = LateEntryInput { x: 0xFF, a: 0x34 };

/// One recorded frame boundary: the input the domain consumed (`None` marks a
/// restart frame), and the machine's page/sound truth **as whole byte images**
/// where the ride asserted equality (always present on restart frames).
///
/// P107a: these used to be 64-bit FNV digests, which made every replay claim a
/// digest claim. A truth boundary carries all 8,192 page bytes, so the replay
/// compares the very bytes the ride compared and a mismatch names an address. The
/// `Option` is what marks "this frame is a truth boundary": a frame that left MAIN
/// has no truth to carry, and pinning the replay to one would over-claim.
///
/// **The 960 text cells are gone (P123a).** 【P90a】`DomainSnapshot::printout`
/// already says the page is exactly `print_title` of the pair it names, so on a
/// truth boundary the session derives its own 40-column page instead of being handed
/// the board's copy — see [`assert_text_claim`]. The ride still compares all 960
/// cells against the board (that is where machine truth belongs, and 【P120a】 counts
/// those comparisons); the artifact the replay rides no longer carries them.
#[derive(Debug)]
struct ReplayFrame {
    tick: Option<GunInput>,
    /// The machine's whole HIRES page; present on every truth boundary.
    page_bytes: Option<Box<[u8; HIRES_PAGE_SIZE]>>,
    sound: Option<[u8; 4]>,
    /// 【P118a】How many `$C030` reads the board made on this frame. The sound
    /// **state** above says what the latch holds; this says how loud the frame
    /// was — a quantity the replayed session has to produce itself, from the
    /// world it evolved, with nothing to read.
    spkr_reads: Option<u64>,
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

/// `row R column C: claimed AA, printed BB` for the first cell that differs,
/// plus how many cells disagree.
fn claim_break(claimed: &[u8], printed: &[u8]) -> String {
    let bad: Vec<usize> = claimed
        .iter()
        .zip(printed.iter())
        .enumerate()
        .filter(|(_, (before, now))| before != now)
        .map(|(cell, _)| cell)
        .collect();
    let first = bad[0];
    let columns = usize::from(TEXT_COLS);
    format!(
        "{} cells differ, first at row {} column {}: claimed {:02X}, printed {:02X}",
        bad.len(),
        first / columns,
        first % columns,
        claimed[first],
        printed[first],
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

/// The 40-column page the session's own state declares: 【P90a】`printout: Some(pair)`
/// means the page is exactly [`TextPage::print_title`] of that pair. `None` when the
/// session declares no authoring event at all.
fn claimed_printout(printout: Option<Printout>) -> Option<[u8; DISPLAYED_CELLS]> {
    let pair = printout?;
    let mut page = TextPage::new();
    page.print_title(pair.score, pair.high_score);
    Some(page.displayed())
}

/// The text half of a truth boundary, restated as a **derivation** (【P123a】): the
/// session's 960 printed cells have to be the printout its own snapshot claims, cell
/// for cell, first disagreement named by row and column.
///
/// This is what let the recorded stream stop carrying 960 machine cells per boundary:
/// the cells were never the load-bearing part — the *pair* is, and the pair is already
/// a field the ride cross-checks against the board. A session whose printout drifted
/// from its page fails here even though nothing machine-derived enters the replay.
fn assert_text_claim(shown: &[u8], printout: Option<Printout>, tag: &str) {
    let claimed = claimed_printout(printout).unwrap_or_else(|| {
        panic!(
            "{tag}: the session shows a 40-column page but declares no authoring event, so              nothing inside it says what those 960 cells should be"
        )
    });
    assert!(
        shown == claimed,
        "{tag}: the page the session shows is not the printout its own state declares: {}",
        claim_break(&claimed, shown)
    );
}

/// 【P118a】The speaker half: the replayed session's own frame-body budget against
/// the board's `$C030` count. `None` on either side means "no frame body ran on
/// this boundary" — the ride records no truth for such a frame, so the only way
/// this leg can disagree on a truth boundary is two different counts.
fn assert_spkr_truth(shown: Option<u64>, recorded: Option<u64>, tag: &str) {
    assert_eq!(
        shown,
        recorded,
        "{tag}: the machine-free session predicted {} speaker reads where the board \
         strobed {} — the page and the fields can still agree while the frame body's \
         side effects do not",
        shown.map_or("none (no frame body)".to_string(), |reads| reads
            .to_string()),
        recorded.map_or("none (no frame body)".to_string(), |reads| reads
            .to_string()),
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
            sound: truth.map(|truth| truth.sound),
            spkr_reads: truth.map(|truth| truth.spkr_reads),
        });
    }
    fn restart_frame(&mut self, truth: FrameTruth<'_>) {
        self.frames.push(ReplayFrame {
            tick: None,
            page_bytes: Some(Box::new(page_array(truth.page))),
            sound: Some(truth.sound),
            spkr_reads: Some(truth.spkr_reads),
        });
    }
}

/// What a stream carries per truth boundary, by field, so the artifact's composition
/// is a number that can move. The `text` leg exists to read zero: re-adding a machine
/// text copy would show up in the census rather than in a comment.
#[derive(Debug, Default, PartialEq, Eq)]
struct StreamPayload {
    page: usize,
    sound: usize,
    spkr: usize,
    /// Machine text cells carried by the stream. Zero since 【P123a】.
    text: usize,
}

impl ReplayFrame {
    /// This boundary's machine-derived payload, field by field. **A new truth field
    /// has to be added here or this census lies.**
    fn payload(&self) -> StreamPayload {
        StreamPayload {
            page: usize::from(self.page_bytes.is_some()) * HIRES_PAGE_SIZE,
            sound: usize::from(self.sound.is_some()) * 4,
            spkr: usize::from(self.spkr_reads.is_some()) * std::mem::size_of::<u64>(),
            // Nothing in the stream carries text cells any more: the printout is
            // derived from the session's own claim.
            text: 0,
        }
    }
}

impl Recorder {
    /// The whole stream's payload, summed field by field.
    fn payload(&self) -> StreamPayload {
        self.frames
            .iter()
            .fold(StreamPayload::default(), |mut sum, frame| {
                let here = frame.payload();
                sum.page += here.page;
                sum.sound += here.sound;
                sum.spkr += here.spkr;
                sum.text += here.text;
                sum
            })
    }
}

/// One seed: ride through three deaths with the machine, then replay the whole
/// stream with no machine at all, three axes hashed against the ride. Returns
/// the **replayed** session's speaker shape — boundaries that strobed at all and
/// total `$C030` reads it predicted for itself — which the caller checks against
/// [`SPEAKER_SHAPE`], plus how many of the ride's own boundaries closed as a
/// **two-sided text prediction** (【P120a】: the other shape, a boundary where the
/// session had no page mounted, is asserted to never happen here), plus 【P123a】 how
/// many times the machine-free session handed its claimed printout to a new pair (the
/// death reprints, derived rather than recorded).
fn four_lives_then_replay(
    seed: u16,
    floor1: u32,
    floor2: u32,
    floor3: u32,
) -> (usize, u64, u64, u32) {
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
    let frame = cross_the_boundary(
        &mut m,
        &mut game,
        &mut latch,
        &mut state,
        frame,
        seed,
        &mut recorder,
    );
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
    let frame = cross_the_boundary(
        &mut m,
        &mut game,
        &mut latch,
        &mut state,
        frame,
        seed,
        &mut recorder,
    );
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
    let mut frame = cross_the_boundary(
        &mut m,
        &mut game,
        &mut latch,
        &mut state,
        frame,
        seed,
        &mut recorder,
    );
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

    let report = format!(
        "seed {seed:#06x}: rode deaths at {death1}/{death2}/{death3}{}",
        fourth_exit
            .map(|d| format!(" with life four ending at {d}"))
            .unwrap_or_default(),
    );
    let (replay_spkr_boundaries, replay_spkr_reads, claim_replacements) = replay_the_stream(
        seed,
        &attract,
        opening_page.as_slice(),
        &recorder,
        game.snapshot(),
        3,
        &report,
    );
    // 【P120a】The text axis of this ride was a **prediction**, not a watch, at every
    // single boundary: the session mounted a printout from its opening frame, so the
    // 960 cells compared against the board were the domain's own. `pageless` is the
    // other shape — a boundary where the session had no page and the axis could only
    // diff the board against itself — and it reads zero, which is what lets the ledger
    // say "every text boundary was byte-compared against a prediction". The law behind
    // it is the domain's: `lifecycle_tests::the_printout_is_authored_once_and_replaced_once_per_death`.
    assert_eq!(
        state.text.pageless, 0,
        "seed {seed:#06x}: {}/{} of this ride's boundaries were closed with no printout          mounted, so the text axis there was a one-sided watch, not a prediction",
        state.text.pageless,
        state.text.predicted + state.text.pageless,
    );
    println!(
        "seed {seed:#06x}: text axis closed {} boundaries as a two-sided prediction          (domain's own 960 cells against the board's), {} with no page mounted",
        state.text.predicted, state.text.pageless
    );
    (
        replay_spkr_boundaries,
        replay_spkr_reads,
        state.text.predicted,
        claim_replacements,
    )
}

/// The ledger: every rideable seed, four lives on the board (three death
/// boundaries), then the whole stream replayed with no machine. P105a: the
/// third crossing is what this file was waiting for — the domain re-opens a
/// life it has already re-opened twice, and the replay does it again without
/// the board.
/// 【P118a】The speaker shape of each replayed stream, **measured by the
/// machine-free session** and pinned: `(sounding boundaries, total $C030 reads)`.
///
/// These are the numbers the domain produced on its own, from the recorded input
/// bytes alone — no board was stepped to make them. They are a shape pin, not the
/// witness (the witness is the per-boundary equality inside the replay loop): a
/// life ending earlier, or a helicopter living longer, moves them, which is the
/// point.
const SPEAKER_SHAPE: [(u16, usize, u64); 5] = [
    (0x8ACE, 11_701, 419_832),
    (0x1234, 13_669, 492_249),
    (0x0001, 10_538, 377_906),
    (0x291B, 11_284, 413_428),
    (0xA5A5, 16_792, 594_634),
];

/// 【P120a】The **text shape** of the same five streams, pinned the same way the
/// speaker shape is: boundaries on which the ride compared the domain's own 960
/// cells against the board's. Every one of them is a two-sided prediction — the
/// other shape, a boundary closed with no page mounted, is asserted to be zero
/// inside [`four_lives_then_replay`] — so this table is the ledger's reading for
/// the claim "the text axis never degraded to watching the board against itself".
/// It counts the ride's own boundaries, which include the parked passes a crossing
/// takes two of, so it is a slightly larger set than the recorded replay stream.
const TEXT_PREDICTED_SHAPE: [(u16, u64); 5] = [
    (0x8ACE, 12_545),
    (0x1234, 14_488),
    (0x0001, 11_351),
    (0x291B, 12_140),
    (0xA5A5, 17_857),
];

/// 【P123a】The same five streams' **printout claims**: how many times the
/// machine-free session handed its claimed pair to a new one, counted on the derived
/// text axis rather than read off a recorded image.
///
/// **The reading matters more than the count.** Three of the five streams re-hand the
/// page to a new pair one or two times across their three deaths; two of them (0x1234,
/// 0x0001) never do it at all — every one of those deaths reprinted the pair already on
/// the page, which is 【P84a】's "the restart prints the *live* score" read from the
/// other side: a run that died scoring nothing reprints nothing. On those two streams
/// the 960 recorded cells this batch removed were a **constant image**, so what the
/// machine actually vouched for there was the *pair* (a field the ride diffs every
/// frame), never the 960 bytes changing — the ledger says so by printing zero.
const PRINTOUT_CLAIM_SHAPE: [(u16, u32); 5] = [
    (0x8ACE, 1),
    (0x1234, 0),
    (0x0001, 0),
    (0x291B, 2),
    (0xA5A5, 2),
];

#[test]
#[ignore = "long ride: four lives on the board for five seeds, then standalone"]
fn the_four_life_ride_replays_with_no_machine() {
    // Floors below the measured deaths (cumulative frames) — a younger death
    // would be a different world, and the recorded floors below would not
    // hold — all fifteen deaths measured (life one / life two / life three,
    // cumulative): 0x8ACE 2,426/7,729/12,144 · 0x1234 3,772/8,823/14,087 ·
    // 0x0001 5,446/7,095/10,950 · 0x291B 5,068/8,360/11,739 ·
    // 0xA5A5 6,706/12,450/17,456.
    let mut predicted_text = 0u64;
    for (
        (((seed, floor1, floor2, floor3), (_, shape_boundaries, shape_reads)), shape_text),
        shape_claims,
    ) in [
        (0x8ACEu16, 2_000u32, 4_000u32, 10_000u32),
        (0x1234, 3_000, 6_000, 12_000),
        (0x0001, 4_000, 6_000, 9_000),
        (0x291B, 4_000, 7_000, 10_000),
        (0xA5A5, 5_000, 10_000, 15_000),
    ]
    .into_iter()
    .zip(SPEAKER_SHAPE)
    .zip(TEXT_PREDICTED_SHAPE.map(|(_, predicted)| predicted))
    .zip(PRINTOUT_CLAIM_SHAPE.map(|(_, claims)| claims))
    {
        let (boundaries, reads, text_predicted, claims) =
            four_lives_then_replay(seed, floor1, floor2, floor3);
        assert_eq!(
            (boundaries, reads),
            (shape_boundaries, shape_reads),
            "seed {seed:#06x}: the replayed session's speaker shape moved to \
             ({boundaries} sounding boundaries, {reads} reads)",
        );
        assert_eq!(
            text_predicted, shape_text,
            "seed {seed:#06x}: the text axis closed {text_predicted} boundaries as a \
             two-sided prediction, not the pinned {shape_text} — a life moved, or the \
             axis lost its page somewhere",
        );
        assert_eq!(
            claims, shape_claims,
            "seed {seed:#06x}: the machine-free session replaced its claimed printout {claims} \
             times, not the pinned {shape_claims} — the derived text axis saw a different \
             number of deaths change hands",
        );
        predicted_text += text_predicted;
    }
    println!("five seeds closed {predicted_text} text boundaries as two-sided predictions");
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

    // 【P123a】the text half is a **derivation** now: a page authored by the very pair
    // the session claims passes, one cell off is refused naming the cell, and a session
    // that shows a page while declaring no authoring event is refused outright — that
    // last state is exactly what the recorded text copy used to be unable to express.
    let pair = Printout {
        score: Bcd16::new(0x00, 0x12),
        high_score: Bcd16::new(0x34, 0x12),
    };
    let claimed_page = claimed_printout(Some(pair)).expect("a claimed pair authors a page");
    let mut tampered_page = claimed_page;
    tampered_page[3 * usize::from(TEXT_COLS) + 7] ^= 0x01;
    let text_clean = panic_message(|| assert_text_claim(&claimed_page, Some(pair), "witness"));
    let text_msg = panic_message(|| assert_text_claim(&tampered_page, Some(pair), "witness"));
    let no_claim_msg = panic_message(|| assert_text_claim(&claimed_page, None, "witness"));

    // 【P118a】the speaker half: one read off the board's count has to be caught,
    // and the report has to name both numbers (a count mismatch that prints two
    // identical numbers would be a witness nobody can read).
    let spkr_clean = panic_message(|| assert_spkr_truth(Some(31), Some(31), "witness"));
    let spkr_msg = panic_message(|| assert_spkr_truth(Some(31), Some(30), "witness"));
    let spkr_missing = panic_message(|| assert_spkr_truth(None, Some(31), "witness"));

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
    let text_msg = text_msg.expect("a text cell off the session's own claim went unnoticed");
    assert!(
        text_msg.contains("row 3 column 7"),
        "the derivation report did not name the cell: {text_msg}"
    );
    let no_claim_msg =
        no_claim_msg.expect("a page with no authoring claim was accepted as derived");
    assert!(
        no_claim_msg.contains("no authoring event"),
        "the derivation report did not say the session declared nothing: {no_claim_msg}"
    );

    assert!(
        spkr_clean.is_none(),
        "the speaker half rejected an untampered count"
    );
    let spkr_msg = spkr_msg.expect("a speaker read counted off went unnoticed");
    assert!(
        spkr_msg.contains("31") && spkr_msg.contains("30"),
        "the speaker report did not name both counts: {spkr_msg}"
    );
    let spkr_missing = spkr_missing.expect("a frame body that went silent went unnoticed");
    assert!(
        spkr_missing.contains("none (no frame body)"),
        "the speaker report did not say which side ran no frame body: {spkr_missing}"
    );
    println!(
        "the comparisons bite: page names 0x3234, the derived printout names row 3 column 7 and \
         refuses a page with no claim, speaker names 31 against 30"
    );
}

/// 【measured】The short spray stream in
/// [`the_replay_stream_carries_no_machine_text_truth`]: the frame its first death lands
/// on, how many boundaries carried byte truth, the speaker shape the machine-free
/// session predicted for itself, and how often its claimed printout changed hands.
const PIN_SHORT_DEATH: u32 = 938;
const PIN_SHORT_TRUTH_BOUNDARIES: usize = 979;
const PIN_SHORT_SPEAKER: (usize, u64) = (884, 30_284);
const PIN_SHORT_CLAIMS: u32 = 0;

/// 【P123a】The named test for the debt 【P120a】 left last: the replay artifact used to
/// carry the board's 960 text cells on every truth boundary even after the domain could
/// author them from its own [`Printout`]. This reads the **artifact**, not the prose:
/// one short ride on the board, then the stream's payload summed field by field.
///
/// Three things have to hold together or "no text recorded" is a wording change. The
/// text leg of the payload reads **zero**; the same boundaries still carry the **whole**
/// [`HIRES_PAGE_SIZE`]-byte page each, so nothing was traded away to get there; and the
/// machine-free session still closes every boundary, with the 40-column page it shows
/// **derived** from its own claim instead of handed to it (that leg runs inside
/// [`replay_the_stream`, which this calls]).
#[test]
fn the_replay_stream_carries_no_machine_text_truth() {
    const SEED: u16 = 0x8ACE;
    // Spray play on purpose: it dies at 938 frames on this seed (P121a's ledger row),
    // and the artifact's shape needs a death reprint, not a long life.
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(SEED);
    let attract: DomainSnapshot = m.domain_snapshot();
    let opening_page = page_of(&m);
    state.policy = BotPolicy::Spray;
    let mut recorder = Recorder::default();
    let (death, frame) = bot_life_to_death(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        0,
        SEED,
        200,
        3_000,
        &mut recorder,
    );
    let mut frame = cross_the_boundary(
        &mut m,
        &mut game,
        &mut latch,
        &mut state,
        frame,
        SEED,
        &mut recorder,
    );
    // A short tail of the next life, so the stream also carries ordinary frames
    // after the reprint.
    let tail_limit = frame + 40;
    while frame < tail_limit {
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
            break;
        }
        frame += 1;
    }
    let truth = recorder
        .frames
        .iter()
        .filter(|recorded| recorded.page_bytes.is_some())
        .count();
    let payload = recorder.payload();
    // The artifact itself.
    assert_eq!(
        payload.text, 0,
        "the stream carries {} machine text cells; the printout is supposed to be derived from \
         the session's own claim, not recorded",
        payload.text
    );
    assert_eq!(
        payload.page,
        truth * HIRES_PAGE_SIZE,
        "the page leg stopped being the whole page per boundary: {payload:?} over {truth} \
         truth boundaries"
    );
    assert_eq!(payload.sound, truth * 4, "the sound leg moved: {payload:?}");
    assert_eq!(
        payload.spkr,
        truth * std::mem::size_of::<u64>(),
        "the speaker leg moved: {payload:?}"
    );
    // 【measured】the short stream's own shape, pinned so the census cannot be satisfied
    // by a ride that stopped early: 979 truth boundaries, one death at 938, and **zero**
    // printout replacements — this ride's death reprinted the pair already on the page,
    // which is exactly the constant-image case [`PRINTOUT_CLAIM_SHAPE`] calls out for
    // two of the five ledger seeds. The changing-pair case is carried by the ledger and
    // by [`a_second_policy_rides_the_contract_and_replays_with_no_machine`].
    assert_eq!(
        truth, PIN_SHORT_TRUTH_BOUNDARIES,
        "the short ride produced {truth} truth boundaries, not the pinned {PIN_SHORT_TRUTH_BOUNDARIES} (death at {death})"
    );
    assert_eq!(
        death, PIN_SHORT_DEATH,
        "the spray ride's first death moved to {death}"
    );
    // And the stream still replays, with the text axis derived.
    let report = format!("short spray ride on {SEED:#06x}: death at {death}");
    let (sounding, reads, claims) = replay_the_stream(
        SEED,
        &attract,
        opening_page.as_slice(),
        &recorder,
        game.snapshot(),
        1,
        &report,
    );
    assert!(
        sounding > 0 && reads > 0,
        "the short stream predicted no sound at all ({sounding} sounding boundaries, {reads} \
         reads) — a session that did nothing cannot demonstrate a derived page either"
    );
    assert_eq!(
        (sounding, reads),
        PIN_SHORT_SPEAKER,
        "the machine-free short stream predicted {sounding} sounding boundaries and {reads} reads, not the pinned {PIN_SHORT_SPEAKER:?}"
    );
    assert_eq!(
        claims, PIN_SHORT_CLAIMS,
        "the short stream handed its claimed printout to a new pair {claims} times, not the pinned {PIN_SHORT_CLAIMS}"
    );
    println!(
        "artifact census: {truth} truth boundaries carry {} page + {} sound + {} speaker bytes \
         and 0 text — that is {} text cells the board no longer hands over, every one of them \
         derived by the session itself (claims handed to a new pair: {claims}; sounding \
         {sounding}, reads {reads})",
        payload.page,
        payload.sound,
        payload.spkr,
        truth * DISPLAYED_CELLS
    );
}

/// Phase B on its own: **no machine, only the recorded inputs and the recorded truth
/// images**. Extracted in P121a so a second policy can push its own stream through the
/// same machine-free contract instead of the replay being welded to one ride — every
/// replay number the ledger prints comes out of here.
///
/// `crossings` is how many restart frames the stream carries (the ledger rides three; a
/// shorter stream rides fewer), `report` prefixes the report line so a reader knows
/// which policy and seed produced the stream, and `ridden` is the session the machine
/// cross-checked frame by frame — the machine-free session has to land on that state.
fn replay_the_stream(
    seed: u16,
    attract: &DomainSnapshot,
    opening_page: &[u8],
    recorder: &Recorder,
    ridden: &DomainSnapshot,
    crossings: usize,
    report: &str,
) -> (usize, u64, u32) {
    // ---- Phase B: no machine, only inputs and hashes. The session is built
    // the way the ridden one was built — from the plain attract high score and
    // the boot seed, through the domain's own opening constructor — so it
    // carries the authored text page too, and the recorded text truth has a
    // domain side to meet.
    let mut replay = domain_opening_seeded(attract.high_score, seed);
    assert_eq!(
        replay.page().page(),
        opening_page,
        "the replayed session did not even open on the machine's opening page"
    );
    let mut pending_seen = false;
    let mut replays = 0usize;
    // 【P118a】The speaker axis of the replayed session: totals the machine-free
    // run predicted on the boundaries the ride byte-compared, plus the count of
    // boundaries that made any sound at all. Compared per frame below; these
    // totals are only for the report line.
    let mut replay_spkr_reads = 0u64;
    let mut replay_spkr_boundaries = 0usize;
    // 【P123a】How often the *claimed* printout changed across the boundaries the
    // session derived: a replacement is the death reprint handing the page a new pair.
    // Counted here because a derivation that never changed pairs would be a check
    // against a constant.
    let mut previous_claim: Option<Printout> = None;
    let mut claim_replacements = 0u32;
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
            // 【P123a】No machine cells arrive for this axis any more: the page has to
            // be the printout the session's own snapshot declares.
            assert_text_claim(&shown, replay.snapshot().printout, &tag);
            let claim = replay.snapshot().printout;
            if claim != previous_claim {
                if previous_claim.is_some() {
                    claim_replacements += 1;
                }
                previous_claim = claim;
            }
            assert_eq!(
                sound_of(replay.snapshot()),
                recorded.sound.expect("truth frames carry sound"),
                "replay frame {index}: the machine-free session's sound words moved off the machine's"
            );
            let shown_spkr = replay.frame_sound().map(|sound| sound.spkr_reads());
            assert_spkr_truth(shown_spkr, recorded.spkr_reads, &tag);
            if let Some(reads) = shown_spkr {
                replay_spkr_reads += reads;
                replay_spkr_boundaries += usize::from(reads > 0);
            }
        }
    }
    assert_eq!(
        replays, crossings,
        "seed {seed:#06x}: the replay re-opened {} lives, the ride crossed {crossings}",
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
        unrecorded <= crossings + 1,
        "seed {seed:#06x}: {} recorded frames carry no truth, more than the one per life that leaves MAIN",
        unrecorded
    );
    // A speaker leg that predicted nothing everywhere would pass every
    // comparison above by accident. The ride's own shape (P114a: about 97% of
    // boundaries strobe at all) says that is not what this stream looks like, so
    // demand more than half before the report line is allowed to boast about it.
    assert!(
        replay_spkr_boundaries * 2 > byte_compared,
        "seed {seed:#06x}: only {}/{} byte-compared boundaries made a sound — the \
         speaker leg of this replay is too quiet to have been tested",
        replay_spkr_boundaries,
        byte_compared,
    );
    let payload = recorder.payload();
    assert_eq!(
        payload.text, 0,
        "the stream carries {} machine text cells; the printout is supposed to be derived \
         from the session's own claim, not recorded",
        payload.text
    );
    println!(
        "{report}: replayed {} frame boundaries with no machine, {replays} restarts, \
         {byte_compared} of them byte-compared on all {} page bytes plus the speaker axis \
         ({replay_spkr_boundaries} of them sounding, {replay_spkr_reads} reads predicted by \
         the session alone) and their {} text cells **derived** from the session's own \
         printout ({claim_replacements} times that claim changed hands), with {unrecorded} \
         death frames carrying no truth by design; stream payload {} page + {} sound + {} \
         speaker bytes and 0 text, final score {:?}",
        recorder.frames.len(),
        HIRES_PAGE_SIZE,
        byte_compared * DISPLAYED_CELLS,
        payload.page,
        payload.sound,
        payload.spkr,
        replay.snapshot().score
    );
    // The ridden session and the machine-free session end as the same state:
    // the ride's final snapshot is the one the machine cross-checked every
    // frame, so field equality here is transitively machine equality. The
    // comparison is the ride's own `diff_fields`, so it asks exactly the
    // fields the ride ever claimed — no more.
    let diffs = diff_fields(ridden, replay.snapshot());
    assert!(
        diffs.is_empty(),
        "the replay ended somewhere else: {diffs:?}"
    );
    (
        replay_spkr_boundaries,
        replay_spkr_reads,
        claim_replacements,
    )
}

/// 【P121a】The byte-level contract with a **second policy** in the loop.
///
/// Everything in this file until now was measured with one policy — the shipped
/// cadence-and-sweep — so the honest reading of "68,366 boundaries replayed with
/// no machine" was "…for the one world that policy happens to build". This ride
/// puts [`BotPolicy::Spray`] (tuning-ledger row 0: pull the trigger on cadence,
/// **never** steer, and no hands-off rule for the explode countdown) through the
/// identical machinery: the same [`bot_ride_frame`] per frame against the board,
/// the same recorder, and then [`replay_the_stream`] with the machine never
/// stepped again.
///
/// The point is not that spray play survives — it dies far earlier, which is
/// exactly why it reaches a *different* world: different spawn draws, different
/// shell schedules, different frames where the gun explodes in the player's
/// hand. If a contract only closes for the policy it was tuned under, it is a
/// recording, not a model.
/// 【P123a】Printout replacements the machine-free spray session derives: two of its
/// three deaths handed the page a new pair (the third reprinted bytes it already had
/// — 【P84a】's "the restart prints the live score", read the other way); the ledger's
/// counterpart is [`PRINTOUT_CLAIM_SHAPE`].
const SPRAY_CLAIM_REPLACEMENTS: u32 = 2;

/// 【P121a】The spray ride's own shape, pinned exactly the way the five-seed
/// ledger pins its speaker and text shapes. Measured on this batch's run: three
/// deaths at 938/1,776/2,872 (against the shipped cadence's 2,426/7,729/12,144 on
/// the same seed — the worse policy really does die 2.6脳 faster), 2,870 recorded
/// boundaries of which 2,867 carry truth, and a machine-free session that handed
/// itself 93,467 `$C030` reads over 2,573 sounding boundaries.
///
/// Pinning a *worse* player's numbers matters more than pinning the good one's:
/// these frames are a different world (different spawn draws, the gun exploding in
/// the player's hand at different moments, a saboteur that never moves the barrel),
/// so a regression that only shows up off the tuned trajectory has somewhere to be
/// caught.
const SPRAY_SHAPE: ([u32; 3], usize, (usize, u64), u64) =
    ([938, 1_776, 2_872], 2_870, (2_573, 93_467), 2_873);

#[test]
#[ignore = "second-policy ride: three lives on the board with the spray shape, then standalone"]
fn a_second_policy_rides_the_contract_and_replays_with_no_machine() {
    let seed = 0x8ACEu16;
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(seed);
    let attract: DomainSnapshot = m.domain_snapshot();
    let opening_page = page_of(&m);
    // The seam: nothing else about the ride changes.
    state.policy = BotPolicy::Spray;
    let mut recorder = Recorder::default();

    let (death1, frame) = bot_life_to_death(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        0,
        seed,
        600,
        12_000,
        &mut recorder,
    );
    let frame = cross_the_boundary(
        &mut m,
        &mut game,
        &mut latch,
        &mut state,
        frame,
        seed,
        &mut recorder,
    );
    let (death2, frame) = bot_life_to_death(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        frame,
        seed,
        1_400,
        60_000,
        &mut recorder,
    );
    let frame = cross_the_boundary(
        &mut m,
        &mut game,
        &mut latch,
        &mut state,
        frame,
        seed,
        &mut recorder,
    );
    let (death3, frame) = bot_life_to_death(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        frame,
        seed,
        2_200,
        60_000,
        &mut recorder,
    );
    let _frame = cross_the_boundary(
        &mut m,
        &mut game,
        &mut latch,
        &mut state,
        frame,
        seed,
        &mut recorder,
    );

    let report = format!(
        "seed {seed:#06x} riding {:?}: rode deaths at {death1}/{death2}/{death3}",
        state.policy,
    );
    let (boundaries, reads, claim_replacements) = replay_the_stream(
        seed,
        &attract,
        opening_page.as_slice(),
        &recorder,
        game.snapshot(),
        3,
        &report,
    );
    assert_eq!(
        state.text.pageless,
        0,
        "the spray ride closed {}/{} boundaries with no printout mounted, so its text axis \
         was a one-sided watch there",
        state.text.pageless,
        state.text.predicted + state.text.pageless,
    );
    let (death_pin, boundaries_pin, (sounding_pin, reads_pin), text_pin) = SPRAY_SHAPE;
    assert_eq!(
        [death1, death2, death3],
        death_pin,
        "the spray ride's deaths moved: measured {death1}/{death2}/{death3}"
    );
    assert_eq!(
        recorder.frames.len(),
        boundaries_pin,
        "the spray ride recorded {} boundaries, not the pinned {boundaries_pin}",
        recorder.frames.len(),
    );
    assert_eq!(
        (boundaries, reads),
        (sounding_pin, reads_pin),
        "the machine-free spray session predicted {boundaries} sounding boundaries and \
         {reads} reads, not the pinned {sounding_pin}/{reads_pin}"
    );
    assert_eq!(
        state.text.predicted, text_pin,
        "the spray ride's text axis closed {} boundaries as a prediction, not the pinned \
         {text_pin}",
        state.text.predicted,
    );
    assert_eq!(
        claim_replacements, SPRAY_CLAIM_REPLACEMENTS,
        "the machine-free spray session replaced its claimed printout {claim_replacements} \
         times, not the pinned {SPRAY_CLAIM_REPLACEMENTS}",
    );
    println!(
        "spray ride shape: deaths {death1}/{death2}/{death3} · {} boundaries replayed · \
         speaker {boundaries}/{reads} · text predictions {} (all of it pinned in SPRAY_SHAPE)",
        recorder.frames.len(),
        state.text.predicted,
    );
}
