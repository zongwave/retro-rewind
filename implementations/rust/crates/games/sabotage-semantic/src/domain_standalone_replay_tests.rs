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
//!   `awaits_key`, the replay calls [`sabotage_domain::Game::restart_after_death`], which
//!   derives the `$40DD` late-entry pair from the session's own state
//!   (【P134a】's `restart_late_entry`), and the ride's recorded stream is
//!   expected to show a restart frame right there. ★【P135a】That deletes the last
//!   machine-derived constant this file used to hand the domain: until now the
//!   replay carried a copied `{ x: $FF, a: $34 }`, which made "no machine" mean
//!   "no machine, plus two bytes of one". Whether the recorded truth would have
//!   noticed a wrong pair is no longer assumed — 【`the_recorded_truth_notices_a_wrong_restart_latch`】
//!   measures it. If the domain had needed the board mid-life, some recorded truth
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
//!
//! ★【P188a】both long rides stopped being something someone has to remember to run
//! and entered the ordinary gate: [`the_four_life_ride_replays_with_no_machine`] and
//! [`a_second_policy_rides_the_contract_and_replays_with_no_machine`] were `#[ignore]`d
//! as "long ride" long before the rides got their page-truth stride, and the claim they
//! carry — the end-state claim, "the session runs a life with no board stepped" — is the
//! one the final acceptance is written against. Measured on the tree that gated them
//! (`9bdf7b6`, before the attribute came off): the five-seed ride **159.8 s** run alone
//! (68,381 machine-free boundaries, 3 restarts per seed, all 8,192 page bytes compared at
//! every boundary), the spray-policy ride **6.4 s** (2,870 boundaries). With both in the
//! ordinary gate the whole `--lib` gate reads **565 passed / 36 ignored**, measured twice
//! on behaviourally identical bytes: **156.3 s** then **159.1 s** (171.7 s wall, 696 MB
//! peak for the whole `cargo test` invocation) — the rides share the
//! harness thread pool, so carrying them costs ~30 s of wall clock rather than their own
//! sum. The price is written down here so nobody re-silences the claim by reflex.
//! ★What moved in 【P190a】: Phase B no longer *replays* the player's key. Each frame the
//! session asks 【P189a】's own volley law, which reads the session's own `VolleySight` and
//! answers with a key or keeps both hands off — so the claim is now "the domain, alone,
//! decides the key stream, and the world it then evolves is still the board's page byte for
//! byte". ★What 【P191a】 moved next: the **paddle** half stopped being a recorded reading too. Every
//! frame the session answers its own `$42DE` for which port to read and turns the knob positions
//! into a count (`Game::tick_positions`), and the recorded board reading is what that derivation
//! is checked against — so on the honest path the session consumes **no recorded input at all**,
//! and the stream's `tick` field survives as device *truth* plus the policy/restart marker.
//! ★What it still does not buy: the knob positions themselves are the rest premise the rides were
//! built on (`device_readings` debug-asserts both ports at `0.0`), not a knob a front end turned;
//! a stream is played back with the policy *shape* Phase A chose rather than having one chosen
//! for it; the cross-check truth is that same Phase A ride (which did step the board) rather than
//! an independent spec; and the law is the measured shipped shape, not a policy the domain picked
//! because it plays well.

use crate::domain_ground_band_tests::page_of;
use crate::domain_opening_tests::domain_opening_seeded_at_positions;
use crate::domain_survival_bot_tests::{
    bot_life_to_death, bot_ride_frame, cross_the_boundary, sound_of, start_a_bot_ride,
    start_a_bot_ride_parked, BotPolicy, FrameTruth, RideTap,
};
use crate::domain_tick_frame_tests::{diff_fields, quiet_input};
use sabotage_domain::machine_shape::{GunInput, LateEntryInput, MachineShape, RestartInput};
use sabotage_domain::rules::{FLIER_THRESHOLDS, PARA_THRESHOLDS};
use sabotage_domain::{
    next_cadence_only_key, next_volley_key, read_paddle_value, Bcd16, DomainSnapshot, Game,
    Printout, RestartOutcome, TextPage, VolleyMemory, DISPLAYED_CELLS, HIRES_PAGE_SIZE,
    KEY_CODE_BITS, KEY_STROBE_BIT, TEXT_COLS,
};

const LIFE4_FRAMES: u32 = 400;

/// The value `$42DE` holds when the poll loop reads **port 1**; `0` is port 0. It is the same
/// index 【P139a】's alternation walks, the one `STEERING_PADDLE` names from the policy side and
/// `RELOAD_TAIL_BODY_PADDLE` names from the reload tail's side.
const PADDLE_PORT_ONE: u8 = 1;

/// 【P191a】The two trimpots Phase B holds for the session, and the name of its premise.
///
/// Every ride that produced one of these streams holds both pots at rest: that is what
/// `SemanticMachine::device_readings` debug-asserts (`bus.paddle == [0.0, 0.0]`) and why it may
/// name one count per frame at all. So the honest machine-free question is not "what count did
/// the board leave in `Y`" but "given knobs at rest, what count does **this** session derive for
/// the port **its own** `$42DE` names" — and the recorded board reading stays on the stream as
/// the truth that claim is checked against, per frame.
///
/// A pair apart from rest (e.g. `[0.05, 0.30]`, what `domain_host_position_tests` parks its
/// knobs at) makes the derived count nonzero, which is why the same const is the tooth.
const POTS_AT_REST: [f64; 2] = [0.0, 0.0];

/// ★【P202a】A pair parked apart from rest — the pair `domain_host_position_tests` parks its
/// knobs at, first used by 【P201a】's short parked witness. From this batch the **flagship
/// five-seed stream itself** is recorded here, so every ordinary frame of it carries a live
/// derived count instead of the resting `0`. Written once at module level so the flagship and
/// the 【P201a】 witness cannot drift apart.
const PARK: [f64; 2] = [0.05, 0.30];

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
    /// 【P193a】How many bytes the board's page **net** changed across this frame.
    /// The speaker count above is the sound axis' read quantity; this is its page
    /// counterpart, and it is the only page quantity the board can answer with no
    /// write stream of its own. The replayed session has to produce the same number
    /// from its own frame window ([`sabotage_domain::Screen::net_page_changed`]).
    net_bytes: Option<usize>,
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
    /// 【P190a】Which policy **shape** played this stream. The stream has to declare it,
    /// because Phase B now re-*decides* the key instead of replaying it (see
    /// [`decide_and_tick`]) and a decision needs the same law the ride was played with —
    /// `Cadenced` steers and hands off during the explode countdown, `Spray` does neither.
    policy: BotPolicy,
}

impl RideTap for Recorder {
    fn bot_frame(&mut self, input: GunInput, truth: Option<FrameTruth<'_>>) {
        self.frames.push(ReplayFrame {
            tick: Some(input),
            page_bytes: truth.map(|truth| Box::new(page_array(truth.page))),
            sound: truth.map(|truth| truth.sound),
            spkr_reads: truth.map(|truth| truth.spkr_reads),
            net_bytes: truth.map(|truth| truth.net_changed),
        });
    }
    fn restart_frame(&mut self, truth: FrameTruth<'_>) {
        self.frames.push(ReplayFrame {
            tick: None,
            page_bytes: Some(Box::new(page_array(truth.page))),
            sound: Some(truth.sound),
            spkr_reads: Some(truth.spkr_reads),
            net_bytes: Some(truth.net_changed),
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
    /// 【P193a】Net-page-change counts the stream carries, in the unit the board
    /// measures (a `usize` per truth boundary — bytes, not page images).
    net: usize,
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
            net: usize::from(self.net_bytes.is_some()) * std::mem::size_of::<usize>(),
            // Nothing in the stream carries text cells any more: the printout is
            // derived from the session's own claim.
            text: 0,
        }
    }
}

impl Recorder {
    /// A stream that declares the shape it was played with. `Recorder::default()` is the
    /// shipped `Cadenced` shape, so only the other rows of the tuning ledger need this.
    fn played_with(policy: BotPolicy) -> Self {
        Self {
            frames: Vec::new(),
            policy,
        }
    }

    /// The whole stream's payload, summed field by field.
    fn payload(&self) -> StreamPayload {
        self.frames
            .iter()
            .fold(StreamPayload::default(), |mut sum, frame| {
                let here = frame.payload();
                sum.page += here.page;
                sum.sound += here.sound;
                sum.spkr += here.spkr;
                sum.net += here.net;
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
/// death reprints, derived rather than recorded), plus 【P202a】 the replayed session's
/// **derived-count census** — the rows [`replay_the_stream`] refuses to leave unchecked.
///
/// ★【P202a】`pots` is the knob premise the stream is recorded **and** replayed under: at
/// [`POTS_AT_REST`] the ride takes the historical path verbatim ([`start_a_bot_ride`]), at any
/// other pair it is [`start_a_bot_ride_parked`] and every count axis is live.
fn four_lives_then_replay(
    seed: u16,
    floor1: u32,
    floor2: u32,
    floor3: u32,
    net_sum: u64,
    pots: [f64; 2],
) -> (usize, u64, u64, u32, std::collections::BTreeMap<u8, u32>) {
    // ---- Phase A: the ride, machine-cross-checked every asserted frame.
    let (mut m, mut game, mut latch, mut history, mut state) = if pots == POTS_AT_REST {
        start_a_bot_ride(seed)
    } else {
        start_a_bot_ride_parked(seed, pots)
    };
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
    // diff_fields on awaits_key, not via a fixed "still waiting" claim).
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
    let (replay_spkr_boundaries, replay_spkr_reads, claim_replacements, census) = replay_the_stream(
        seed,
        &attract,
        opening_page.as_slice(),
        &recorder,
        game.snapshot(),
        &StreamClaims {
            report: &report,
            crossings: 3,
            net_sum,
        },
        pots,
        None,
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
        census,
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
fn the_four_life_ride_replays_with_no_machine() {
    // Floors below the measured deaths (cumulative frames) — a younger death
    // would be a different world, and the recorded floors below would not
    // hold — all fifteen deaths measured (life one / life two / life three,
    // cumulative): 0x8ACE 2,426/7,729/12,144 · 0x1234 3,772/8,823/14,087 ·
    // 0x0001 5,446/7,095/10,950 · 0x291B 5,068/8,360/11,739 ·
    // 0xA5A5 6,706/12,450/17,456.
    // The fifth column is 【P193a】's **net-page shape**: the board's byte-by-byte page
    // difference summed over every boundary that stream compares. Measured on this
    // batch's run, pinned the same way the speaker and text shapes are — a ride whose
    // trajectory moved moves this number too, and a page write that stops being recorded
    // moves only the session's half of the per-frame equality, never this sum alone.
    let mut predicted_text = 0u64;
    // The only two counts the pots at [`PARK`] can answer, derived rather than copied so the
    // premise and the assertion cannot drift apart.
    let port_zero_count = sabotage_domain::paddle_count_for_position(PARK[0]);
    let port_one_count = sabotage_domain::paddle_count_for_position(PARK[1]);
    for (
        (((seed, floor1, floor2, floor3, net_pin), (_, shape_boundaries, shape_reads)), shape_text),
        shape_claims,
    ) in [
        (0x8ACEu16, 2_000u32, 4_000u32, 10_000u32, 912_188),
        (0x1234, 3_000, 6_000, 12_000, 1_145_748),
        (0x0001, 4_000, 6_000, 9_000, 843_869),
        (0x291B, 4_000, 7_000, 10_000, 932_319),
        (0xA5A5, 5_000, 10_000, 15_000, 1_510_662),
    ]
    .into_iter()
    .zip(SPEAKER_SHAPE)
    .zip(TEXT_PREDICTED_SHAPE.map(|(_, predicted)| predicted))
    .zip(PRINTOUT_CLAIM_SHAPE.map(|(_, claims)| claims))
    {
        let (boundaries, reads, text_predicted, claims, census) =
            four_lives_then_replay(seed, floor1, floor2, floor3, net_pin, PARK);
        assert_eq!(
            census.keys().copied().collect::<Vec<_>>(),
            [port_zero_count, port_one_count],
            "seed {seed:#06x}: the parked flagship stream derived {census:?} — a parked stream              owes exactly the two counts its knobs can answer, and both of them carry frames              because the port census above forces both ports a real share",
        );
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
/// 【measured·P193a】The same stream summed on the **net-page** axis: the board's
/// byte-by-byte difference across each compared boundary, added up. The ride asserts the
/// equality per frame ( [`bot_ride_frame`]'s net check) and the machine-free replay
/// re-derives it per boundary; this says the shape of that axis did not move either.
const PIN_SHORT_NET_SUM: u64 = 42_436;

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
    let mut recorder = Recorder::played_with(BotPolicy::Spray);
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
    let (sounding, reads, claims, _) = replay_the_stream(
        SEED,
        &attract,
        opening_page.as_slice(),
        &recorder,
        game.snapshot(),
        &StreamClaims {
            report: &report,
            crossings: 1,
            net_sum: PIN_SHORT_NET_SUM,
        },
        POTS_AT_REST,
        None,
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

/// How many byte-compared boundaries follow the restart in the stream below: the death
/// sits at frame 938 (【P121a】's pin), the restart is the next boundary, and the ride stops
/// 40 frames later. This is the **scope** of [`the_recorded_truth_notices_a_wrong_restart_latch`].
const PICTURE_BOUNDARIES_AFTER_RESTART: usize = 40;

/// Ride one short spray stream on the board — one life, one death boundary, then 40 frames
/// of tail — and record it the way every ride in this file records. Extracted by 【P135a】 as
/// a `fn` (it used to be a closure called where it was declared, which is a warning this
/// crate's known clippy set does not carry) so the borrow of the machine provably ends
/// before any replay of the stream begins.
fn ride_a_short_spray_stream(seed: u16) -> (DomainSnapshot, Vec<u8>, Recorder, Game) {
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(seed);
    let attract: DomainSnapshot = m.domain_snapshot();
    let opening_page = page_of(&m);
    state.policy = BotPolicy::Spray;
    let mut recorder = Recorder::played_with(BotPolicy::Spray);
    let (_death, frame) = bot_life_to_death(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        0,
        seed,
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
        seed,
        &mut recorder,
    );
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
    (attract, opening_page, recorder, game)
}

/// ★【P135a】Which claim of the recorded artifact would notice a **wrong** `$40DD` pair?
///
/// 【P134a】 deleted the copied latch from the honest path, so the question is live rather than
/// historical: if the session derives the pair and the derivation went wrong, does this file's
/// "no machine" replay even notice — and **on which axis**? One short spray stream (【P121a】's
/// shape: seed 0x8ACE, death at 938, a 40-frame tail) is ridden once and replayed four ways,
/// and the answer is a measurement rather than a confidence:
///
/// * the **derived** replay (honest path) and the **board pair** replay (handed the two bytes
///   `cross_the_boundary` reads at `$40DD` and pins on every crossing) both close every
///   boundary — 【P134a】's "the two are indistinguishable", read through this artifact;
/// * a wrong **X** (`$00`, so late-entry `INX` leaves difficulty 1 and both thresholds read
///   table entry 1) *is* caught, and so is a wrong **A** (`$00` arming the drop budget instead
///   of `read_paddle_value(0)`) — but ★**neither one moves a byte of the picture** on any of
///   the 979 boundaries that carry all 8,192 page bytes. Both fail on the **state** axis, once,
///   at the end, and they trip **disjoint** fields: X names `difficulty` plus the two threshold
///   fields (whose expected values are read out of the domain's own threshold tables), A names
///   `bomb_drop_counter` alone.
///
/// The scope is part of the finding: only [`PICTURE_BOUNDARIES_AFTER_RESTART`] of those 979
/// boundaries exist after the restart, and 【P132a】 measured that after a reset the traffic
/// needs ≈4,608 frames to come back — so no flier and no bomb paints in either world inside
/// that window. On this artifact, then, **the picture does not pin the restart latch at all:
/// the state axis does.** That is why the closing [`diff_fields`] comparison inside
/// [`replay_the_stream`] is load-bearing for the "no machine" claim instead of a formal extra
/// — delete it and a wrong latch replays green.
///
/// What this does **not** prove: that a wrong latch stays page-invisible when the restart sits
/// early in a long stream (that shape is what 【P133a】's ladder rides look like, and it is the
/// honest next witness); that the two pokes cover the pair (2 bytes poked one at a time, the
/// other 255×255 pairs unmeasured); or that Phase B compares fields per boundary — the
/// recorder carries page/sound/speaker truth, never the ridden snapshot, so the state axis can
/// only be asked once, at the end.
#[test]
fn the_recorded_truth_notices_a_wrong_restart_latch() {
    /// Run a replay, reporting the panic message when it fails.
    fn replay_break(probe: impl FnOnce() + std::panic::UnwindSafe) -> Option<String> {
        std::panic::catch_unwind(probe)
            .err()
            .and_then(|payload| payload.downcast_ref::<String>().cloned())
    }
    /// The field lines out of a `diff_fields` failure message, so the pins below compare
    /// **fields** instead of hoping a substring of a debug-formatted list stays unique.
    fn diff_lines(message: &str) -> Vec<String> {
        let (_, list) = message
            .split_once(": [")
            .unwrap_or_else(|| panic!("not a state-axis failure, so the probe missed: {message}"));
        let list = list.strip_suffix(']').unwrap_or(list);
        list.split("\", \"")
            .map(|line| line.trim_matches('"').to_string())
            .collect()
    }
    // Four replays per stream below; keep the expected panics off the report.
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));

    const SEED: u16 = 0x8ACE;
    let (attract, opening_page, recorder, ridden) = ride_a_short_spray_stream(SEED);
    let ridden = ridden.snapshot().clone();
    // Borrow, do not move: the closure runs four times over one stream.
    let attract = &attract;
    let recorder = &recorder;
    let ridden = &ridden;
    let opening_page = opening_page.as_slice();
    let run = |handed: Option<LateEntryInput>, tag: &str| -> Option<String> {
        let tag = tag.to_string();
        replay_break(move || {
            replay_the_stream(
                SEED,
                attract,
                opening_page,
                recorder,
                ridden,
                &StreamClaims {
                    report: &tag,
                    crossings: 1,
                    // Same stream as [`PIN_SHORT_NET_SUM`]: this witness rides
                    // `ride_a_short_spray_stream` and two of its four replays are
                    // expected to close every boundary, so the net pin is read here too.
                    net_sum: PIN_SHORT_NET_SUM,
                },
                POTS_AT_REST,
                handed,
            );
        })
    };

    // ★How much of this stream can the pair act on at all? The stream ends 40 byte-compared
    // boundaries after the restart, which is the whole reason the picture answer below is
    // "nothing" — record it as a number, not as prose.
    let restart_at = recorder
        .frames
        .iter()
        .position(|recorded| recorded.tick.is_none())
        .expect("the ridden stream carries the restart frame it was built with");
    let after_restart = recorder.frames[restart_at + 1..]
        .iter()
        .filter(|recorded| recorded.page_bytes.is_some())
        .count();
    assert_eq!(
        after_restart, PICTURE_BOUNDARIES_AFTER_RESTART,
        "the scope of the two probes below moved: {after_restart} byte-compared boundaries \
         follow the restart, not {PICTURE_BOUNDARIES_AFTER_RESTART}"
    );

    // Two pokes, each one byte off the board's own pair. `POKED_X` is interesting precisely
    // because the late-entry head starts with `INX`: it leaves the difficulty that byte plus
    // one, and the two thresholds follow it into the **next** table entry.
    const POKED_X: u8 = 0x00;
    const POKED_A: u8 = 0;
    /// 【P134a】 keeps an equality pin on this pair on **every** crossing of every ride in the
    /// ledger, so handing it here is handing what the board reported, not a copied guess.
    const BOARD_PAIR: LateEntryInput = LateEntryInput { x: 0xFF, a: 0x34 };
    let poked_difficulty = usize::from(POKED_X.wrapping_add(1));

    // All four replays run before the panic hook comes back: the last two are expected to
    // blow up, and their payloads are the finding.
    let derived = run(None, "derived latch");
    let board_pair = run(Some(BOARD_PAIR), "board pair");
    let wrong_x = run(
        Some(LateEntryInput {
            x: POKED_X,
            ..BOARD_PAIR
        }),
        "wrong X",
    );
    let wrong_a = run(
        Some(LateEntryInput {
            a: POKED_A,
            ..BOARD_PAIR
        }),
        "wrong A",
    );
    std::panic::set_hook(previous_hook);

    // ① Honest (derived) and board pair (handed): both close every boundary.
    assert_eq!(
        (derived, board_pair),
        (None, None),
        "a replay with the session-derived pair, or with the pair the board itself reported, \
         should close every boundary"
    );
    let wrong_x =
        wrong_x.expect("a restart leaving difficulty 1 instead of 0 changed nothing anywhere");
    let wrong_a = wrong_a.expect(
        "a drop budget of 0 instead of the resting paddle reading changed nothing anywhere",
    );

    // ② ★The finding first, as a negative: on this artifact the picture pins **neither** byte.
    // Every one of the 979 truth boundaries compares all 8,192 page bytes, and neither probe
    // trips that assertion.
    for (tag, message) in [("wrong X", &wrong_x), ("wrong A", &wrong_a)] {
        assert!(
            !message.contains("left the machine's page"),
            "{tag} moved the picture, which these {after_restart} post-restart boundaries were \
             measured not to do: {message}"
        );
    }
    // ③ The state axis pins both, on disjoint fields, and the expected bytes come from the
    // domain's own tables rather than from re-typed numbers: a wrong X is pinned by
    // `difficulty` (the poked byte + 1, which is `INX` read out) and by both thresholds
    // reading entry `poked_difficulty` where the ridden session reads entry 0; a wrong A is
    // pinned by the drop budget alone, at `read_paddle_value(0)` on the ridden side.
    assert_eq!(
        diff_lines(&wrong_x),
        vec![
            format!("difficulty: domain={poked_difficulty} machine=0"),
            format!(
                "para_drop_threshold: domain={} machine={}",
                PARA_THRESHOLDS[poked_difficulty], PARA_THRESHOLDS[0]
            ),
            format!(
                "flier_create_threshold: domain={} machine={}",
                FLIER_THRESHOLDS[poked_difficulty], FLIER_THRESHOLDS[0]
            ),
        ],
        "a wrong X should trip exactly the difficulty and the two thresholds, nothing else: {wrong_x}"
    );
    assert_eq!(
        diff_lines(&wrong_a),
        vec![format!(
            "bomb_drop_counter: domain={POKED_A} machine={}",
            read_paddle_value(0)
        )],
        "a wrong A should trip the drop budget and nothing else: {wrong_a}"
    );
    println!(
        "the artifact's picture pins neither byte of the $40DD pair (only {} of {} byte-compared \
         boundaries follow the restart); its state axis pins both — X on difficulty plus the two \
         thresholds, A on the drop budget alone",
        after_restart,
        recorder
            .frames
            .iter()
            .filter(|r| r.page_bytes.is_some())
            .count()
    );
}

/// What the caller of [`replay_the_stream`] claims about the stream it hands in: how many
/// restart frames the ride crossed, and the tag its report line opens with. Both are the
/// caller's own pins rather than recorded truth, so they travel together — bundled in
/// 【P135a】 so the witness seam could join the arguments without pushing the function past
/// clippy's argument budget.
struct StreamClaims<'a> {
    report: &'a str,
    crossings: usize,
    /// 【P193a】The summed board-measured net page bytes this stream is pinned to
    /// carry. The per-frame equality in [`replay_the_stream`] is the witness; this
    /// number is the shape pin that says the axis moved real bytes across the stream.
    net_sum: u64,
}

/// Phase B on its own: **no machine, only the recorded inputs and the recorded truth
/// images**. Extracted in P121a so a second policy can push its own stream through the
/// same machine-free contract instead of the replay being welded to one ride — every
/// replay number the ledger prints comes out of here.
///
/// [`StreamClaims`] is what the caller independently pins about the stream: how many
/// restart frames it carries (the ledger rides three; a shorter stream rides fewer),
/// 【P193a】the summed net page bytes it is pinned to carry, and the
/// tag its report line opens with, so a reader knows which policy and seed produced it.
/// `ridden` is the session the machine cross-checked frame by frame — the machine-free
/// session has to land on that state.
///
/// `handed` is a **witness-only** seam added by 【P135a】: `None` is the honest path (the
/// session derives its own `$40DD` pair), while `Some(pair)` hands a latch in and exists
/// only so [`the_recorded_truth_notices_a_wrong_restart_latch`] can ask which claim of the
/// recorded artifact a *wrong* pair breaks. Every production-shaped caller passes `None`.
/// One machine-free frame where the **player's side is decided, not replayed** (【P190a】).
///
/// 【P189a】 gave the domain its volley law; this is the seam that lets a *session with no
/// machine* use it: read the session's own [`sabotage_domain::VolleySight`], ask the law for
/// this frame, press what it answers (or nothing), then tick with the recorded **paddle** half.
/// The recorded frame is still on the stream, and it is the cross-check: its keyboard byte is
/// the one the board's `$C000` held while the machine was in the loop, so each frame asks two
/// separate questions — did the domain *decide* the same press the ride made (a decision, from
/// world state alone), and did the session's own latch then answer the same byte (the strobe
/// spent at the same moment). The first is the autonomy claim; the second is why the page
/// downstream of it can still be expected to match.
///
/// Returns the frame the session ran together with the port its `$42DE` named *before* the
/// frame — the caller censuses that byte, because a derivation that always answered the same
/// port would not have been asked a question at all.
///
/// `issued` is the caller's clock and stays the caller's: the sweep phase belongs with
/// whatever counts frames, exactly as 【P121a】 left it with the ride's latch.
fn decide_and_tick(
    replay: &mut Game,
    memory: &mut VolleyMemory,
    policy: BotPolicy,
    issued: u32,
    recorded: GunInput,
    pots: [f64; 2],
    tag: &str,
) -> (GunInput, u8) {
    let key = match policy {
        BotPolicy::Cadenced => {
            let sight = replay.snapshot().volley_sight();
            next_volley_key(memory, &sight, issued)
        }
        BotPolicy::Spray => next_cadence_only_key(memory),
    };
    let strobed = recorded.keyboard & KEY_STROBE_BIT != 0;
    assert_eq!(
        strobed,
        key.is_some(),
        "{tag}: the board held a {} key while the domain's own {} law answered {} — \
         one side is deciding from a world the other is not looking at",
        if strobed { "strobed" } else { "bare" },
        if matches!(policy, BotPolicy::Cadenced) {
            "cadenced"
        } else {
            "cadence-only"
        },
        key.map_or("nothing".to_string(), |key| format!("{key:#04x}")),
    );
    if let Some(key) = key {
        assert_eq!(
            recorded.keyboard & KEY_CODE_BITS,
            key,
            "{tag}: both sides pressed on this frame but not the same key: the ride issued \
             {:#04x}, the domain's law named {:#04x}",
            recorded.keyboard & KEY_CODE_BITS,
            key,
        );
        replay.press_key(key);
    }
    // ★【P191a】The other half of the frame: the session is asked, not told. `tick_positions`
    // reads **this session's** `$42DE` for which port the frame reads and derives the count from
    // the knob position, so no count, window or port index crosses from the recording into the
    // session. The recorded device answer is what that derivation owes an account to.
    // ★【P201a】what that account is worth depends on the premise: with both pots at rest every
    // port answers `0`, so the equality below pins the **label** only, and the assert in
    // [`replay_the_stream`] says so out loud. With the pots apart the two answers differ, and the
    // same line becomes the per-frame witness that the session's own `$42DE` law is the ridden
    // session's law — which is what the parked stream below exists to buy.
    let num_before = replay.snapshot().paddle_num;
    let ran = replay.tick_positions(pots, false);
    assert_eq!(
        ran.paddle_count, recorded.paddle_count,
        "{tag}: the session derived count {} for the port its own `$42DE` named ({num_before}), \
         where the board left count {} — either the knobs moved from rest or the two `$42DE` laws \
         (【P137a】's alternation, 【P139a】's arming) are not the same law",
        ran.paddle_count, recorded.paddle_count,
    );
    assert_eq!(
        ran.paddle_buttons, recorded.paddle_buttons,
        "{tag}: the session played its button as {:?} where the board held {:?}",
        ran.paddle_buttons, recorded.paddle_buttons,
    );
    (ran, num_before)
}

/// Replay a recorded stream with **no machine stepped**, against the ride's recorded truth.
///
/// ★【P201a】`pots` is the same pair of trimpot positions the ride held, and it enters Phase B at
/// three doors: the opening (whose reload tail calibrates `$42DB` from them), every ordinary
/// frame's count, and the restart frame's calibration pair plus its body count. At rest the three
/// doors answer the same byte whichever port they name; apart, they do not, which is what makes
/// the returned census of **derived counts** worth reading.
// The stream's whole contract travels together — the artifact, the truth it is checked against,
// the knobs it was recorded under, and the seam this file's own witness pokes — so the argument
// list is the shape of the claim, not a design accident.
#[allow(clippy::too_many_arguments)]
fn replay_the_stream(
    seed: u16,
    attract: &DomainSnapshot,
    opening_page: &[u8],
    recorder: &Recorder,
    ridden: &DomainSnapshot,
    claims: &StreamClaims<'_>,
    pots: [f64; 2],
    handed: Option<LateEntryInput>,
) -> (usize, u64, u32, std::collections::BTreeMap<u8, u32>) {
    // ---- Phase B: no machine, only inputs and hashes. The session is built
    // the way the ridden one was built — from the plain attract high score and
    // the boot seed, through the domain's own opening constructor — so it
    // carries the authored text page too, and the recorded text truth has a
    // domain side to meet.
    let mut replay = domain_opening_seeded_at_positions(attract.high_score, seed, pots);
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
    // 【P190a】The session plays itself: its own policy memory, and its own clock. `issued`
    // counts the **policy** frames of this stream — a restart frame carries no decision, which
    // is exactly how the ride's latch counter skipped it — so the sweep phase lines up with the
    // ride's without anyone handing a frame number across.
    let mut volley = VolleyMemory::at_rest();
    let mut issued: u32 = 0;
    let mut decisions = 0u32;
    let mut port_named_one = 0usize;
    // ★【P201a】The **count** axis of the replayed session: how many frames derived each count.
    // A stream recorded with both pots at rest has exactly one row here (`0`), which is the
    // vacuity the parked witness below removes.
    let mut derived_counts: std::collections::BTreeMap<u8, u32> = std::collections::BTreeMap::new();
    // 【P193a】the net-page axis of the replayed session: per-frame equality against
    // the recorded board number happens in the truth block below; these totals are
    // the shape census pinned by `claims.net_sum`.
    let mut replay_net_sum = 0u64;
    let mut replay_net_boundaries = 0usize;
    // 【P194a】the byte-by-byte form of that axis needs a **board** baseline, and the
    // baseline is only as good as the last recorded page image: the frame that leaves
    // MAIN carries no truth by design (the ride could not claim its half-frame), so the
    // boundary after it has no two board images to diff and falls back to the count
    // equality. The ride covers those boundaries per byte instead — it still has the
    // machine. `baseline_lost` counts exactly how many boundaries this loop could not
    // check per byte, and the assert below ties it to the death frames.
    let mut baseline_page: Option<&[u8]> = None;
    let mut net_bytes_checked = 0usize;
    // The count axis' total over exactly the boundaries the byte axis could cover; the two
    // have to be the **same** number, which is the identity that makes `net_bytes_checked`
    // a liveness statement instead of an arbitrary floor.
    let mut net_sum_covered = 0usize;
    let mut baseline_lost = 0usize;
    for (index, recorded) in recorder.frames.iter().enumerate() {
        match recorded.tick {
            Some(input) => {
                let (answered, port_before) = decide_and_tick(
                    &mut replay,
                    &mut volley,
                    recorder.policy,
                    issued,
                    input,
                    pots,
                    &format!("replay frame {index}"),
                );
                port_named_one += usize::from(port_before == PADDLE_PORT_ONE);
                *derived_counts.entry(answered.paddle_count).or_default() += 1;
                assert_eq!(
                    answered.keyboard, input.keyboard,
                    "replay frame {index}: the session's own latch answered {:#04x} where the ride \
                     left {:#04x} — a key the domain decided (or refused) here spent or set its \
                     strobe at a moment the board's did not",
                    answered.keyboard, input.keyboard,
                );
                decisions += u32::from(answered.keyboard & KEY_STROBE_BIT != 0);
                issued += 1;
                if replay.snapshot().awaits_key {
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
                    "replay frame {index}: a restart arrived without the domain ever raising awaits_key"
                );
                // ★【P190a】The crossing presses its own key on the **session**, the way
                // the ride does (`cross_the_boundary` presses `'Y'` on the domain before it
                // restarts), and then walks the **hand** door — which reads the strobed byte
                // from that latch for the key loop and the bare code for the restart frame's
                // body, and leaves the latch resting on the bare code. Until this batch the
                // replay reached the crossing through the byte door (`keyboard: 0xd9`) without
                // ever pressing, so after a restart the ride's latch held `'Y'` while the
                // replay's still held the bot's last volley key: the frame body asks nothing of
                // a byte below the strobe, so nothing downstream noticed — until the new
                // per-frame latch comparison 【P190a】 added in [`decide_and_tick`] asked what
                // the session answers on a frame the policy leaves **idle**, and it answered
                // `0x20` where the ride had left `0x59` (frame 1776 of the spray stream).
                replay.press_key(b'Y');
                // ★【P135a】The honest path hands in **nothing**: the session says what
                // the reload tail left at `$40DD`, and the recorded truth below is what
                // says whether that answer is the machine's. `handed` exists only for
                // the witness that pokes this seam with a wrong pair, and that seam is a
                // machine-shaped door by nature — it has to name the latch it corrupts.
                let restart = RestartInput {
                    keyboard: 0xd9,
                    paddle_counts: [0, 0],
                };
                let outcome = match handed {
                    // ★【P191a】the same knobs, and no count written by hand: the calibration
                    // pair and the body's count both come out of [`POTS_AT_REST`], with the body
                    // reading the port the **reload tail** ends on (【P185a】's two laws).
                    None => replay.restart_from_press_at_positions(pots, false),
                    Some(latch) => replay.restart_frame(restart, latch, quiet_input()),
                };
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
            // 【P193a】the page axis' read quantity: the session's own frame-window
            // net against the board's two-image net, every truth boundary. Like the
            // speaker leg, the page and fields could still agree byte-for-byte while
            // this count came from a window opened at the wrong instant or a store
            // primitive that forgot to mark — the number catches exactly that.
            let shown_net = replay.page().net_page_changed();
            let recorded_net = recorded
                .net_bytes
                .expect("truth frames carry the net count");
            assert_eq!(
                shown_net, recorded_net,
                "{tag}: the machine-free session's frame window netted {shown_net} page bytes \
                 where the board's two page images differ by {recorded_net} — byte-identical \
                 boundaries can still disagree about **how** the page got there",
            );
            replay_net_sum += recorded_net as u64;
            replay_net_boundaries += usize::from(recorded_net > 0);
            // ★【P194a】the law, per byte: **whenever the board's two images differ at an
            // address, this session's own write window has to hold a mark there.** The
            // count equality just above is one number per frame, so a store primitive that
            // forgot to record itself only has to be offset by one spurious mark in the same
            // frame to pass it; this cannot be offset, and it names the address. No machine
            // is running here — the baseline is the recorded board image, the marks are the
            // session's own, which is the whole point of this file.
            if let Some(baseline) = baseline_page {
                net_sum_covered += recorded_net;
                for (offset, (before, now)) in baseline.iter().zip(recorded_page.iter()).enumerate()
                {
                    if before == now {
                        continue;
                    }
                    net_bytes_checked += 1;
                    assert!(
                        replay.page().net_marked_at(offset),
                        "{tag}: the board's page images differ at ${addr:04X} ({before:#04X} -> \
                         {now:#04X}) while the machine-free session's frame window holds no mark \
                         on it — a store that did not record itself, hidden by the two counts \
                         matching anyway",
                        addr = usize::from(sabotage_domain::HIRES_PAGE_BASE) + offset,
                    );
                }
            }
            baseline_page = Some(recorded_page.as_slice());
        } else {
            // A frame with no recorded page image — the death frame — also ends the
            // baseline: the next boundary has no board image to diff against.
            baseline_page = None;
            baseline_lost += 1;
        }
    }
    assert_eq!(
        replays, claims.crossings,
        "seed {seed:#06x}: the replay re-opened {} lives, the ride crossed {}",
        replays, claims.crossings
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
        unrecorded <= claims.crossings + 1,
        "seed {seed:#06x}: {} recorded frames carry no truth, more than the one per life that leaves MAIN",
        unrecorded
    );
    // 【P194a】the per-byte law has to have actually run, and the hole in it has to be
    // the hole this file already admits to: the byte-by-byte check needs two recorded
    // board images, and the only boundaries without them are the death frames counted by
    // `unrecorded`. Name the coverage instead of hiding it.
    assert_eq!(
        baseline_lost, unrecorded,
        "seed {seed:#06x}: {baseline_lost} boundaries lost their board baseline while {unrecorded} \
         frames carry no truth — those are supposed to be the same frames, and the byte-by-byte \
         claim below is only as honest as that equation",
    );
    assert_eq!(
        net_bytes_checked, net_sum_covered,
        "seed {seed:#06x}: the byte-by-byte law named {net_bytes_checked} differing bytes while \
         the count axis counted {net_sum_covered} over the same covered boundaries — one of the two \
         is not looking at the same pair of board images",
    );
    assert!(
        net_bytes_checked > 1_000,
        "seed {seed:#06x}: the per-byte net law compared only {net_bytes_checked} differing bytes \
         across the machine-free stream — too few to have constrained anything",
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
    // 【P193a】the net axis has to have been a live axis, not a column of zeros:
    // more than half of byte-compared boundaries move page bytes on these streams.
    assert!(
        replay_net_boundaries * 2 > byte_compared,
        "seed {seed:#06x}: only {}/{} byte-compared boundaries netted any page byte — the \
         net-page leg of this replay is too still to have been tested",
        replay_net_boundaries,
        byte_compared,
    );
    assert_eq!(
        replay_net_sum, claims.net_sum,
        "seed {seed:#06x}: the net-page axis summed {replay_net_sum} net bytes across the \
         stream, not the pinned {}",
        claims.net_sum,
    );
    let payload = recorder.payload();
    assert_eq!(
        payload.text, 0,
        "the stream carries {} machine text cells; the printout is supposed to be derived \
         from the session's own claim, not recorded",
        payload.text
    );
    // A law that had silently gone mute would pass the per-frame equality only by never
    // pressing; the report line below claims the session played, so make it pay for it.
    assert!(
        decisions * 4 > issued,
        "seed {seed:#06x}: the domain's own law issued {decisions} keys over {issued} policy \
         frames — too few to be the player this stream was measured with",
    );
    // And the port question has to have been **asked**: a session whose `$42DE` answered one side
    // for every frame would derive a count without ever consulting the state 【P139a】 measured.
    // Both sides must carry a real share of the stream (the rides land near an even split).
    assert!(
        port_named_one * 4 > issued as usize
            && (issued as usize - port_named_one) * 4 > issued as usize,
        "seed {seed:#06x}: the session's own `$42DE` named port 1 on {port_named_one} of {issued} \
         policy frames — one side answering almost everything means no port question was asked here",
    );
    // ★【P201a】the count leg, stated as a checked fact instead of a footnote: on a resting
    // stream every policy frame derives the byte a resting port answers, so the per-frame count
    // equality inside [`decide_and_tick`] cannot distinguish one port from the other — the one
    // row of this census says so. With the pots apart the same leg is a live axis, and then it
    // has to have **two** rows: the existing port census above already forces both ports to
    // carry a real share of the stream, so a single distinct count here would mean the session
    // answered one port's question with the other port's number.
    let distinct_counts: Vec<u8> = derived_counts.keys().copied().collect();
    if pots == [0.0, 0.0] {
        assert_eq!(
            distinct_counts,
            vec![0],
            "a stream replayed with both pots at rest derived counts {derived_counts:?} — the \
             resting premise this stream was recorded under is no longer what it says, so the \
             vacuity note in this function has to be rewritten",
        );
    } else {
        assert!(
            distinct_counts.len() > 1,
            "a stream replayed with the pots at {pots:?} derived only {derived_counts:?} — with \
             two ports answering different counts, one row means the port question was never \
             asked on this stream",
        );
    }
    let report = claims.report;
    println!(
        "{report}: replayed {} frame boundaries with no machine, {replays} restarts, \
         {decisions} keys decided by the session's own law over {issued} policy frames \
         (its own `$42DE` named port 1 on {port_named_one} of them, port 0 on the rest, \
         deriving {derived_counts:?} at the pots {pots:?}), \
         {byte_compared} of them byte-compared on all {} page bytes plus the speaker axis \
         ({replay_spkr_boundaries} of them sounding, {replay_spkr_reads} reads predicted by \
         the session alone) plus the net-page axis ({replay_net_boundaries} of them moving \
         bytes, {replay_net_sum} net bytes summed, every one matched by the session's own window, \
         and {net_bytes_checked} of those differing bytes named one by one against the session's \
         write marks — {baseline_lost} boundaries left out, the frames carrying no board image) \
         and their {} text cells **derived** from the session's own \
         printout ({claim_replacements} times that claim changed hands), with {unrecorded} \
         death frames carrying no truth by design; stream payload {} page + {} sound + {} \
         speaker bytes plus {} net-page counts and 0 text, final score {:?}",
        recorder.frames.len(),
        HIRES_PAGE_SIZE,
        byte_compared * DISPLAYED_CELLS,
        payload.page,
        payload.sound,
        payload.spkr,
        payload.net,
        replay.snapshot().score
    );
    // The ridden session and the machine-free session end as the same state:
    // the ride's final snapshot is the one the machine cross-checked every
    // frame, so field equality here is transitively machine equality. The
    // comparison is the ride's own `diff_fields`, so it asks exactly the
    // fields the ride ever claimed — no more.
    //
    // Argument order is not cosmetic: `diff_fields` labels its first argument
    // `domain` and its second `machine`, and in Phase B the *replay* is the
    // domain while the ridden snapshot stands in for the machine (transitively,
    // via the ride's per-boundary comparison). 【P135a】 put the replay first
    // because its witness pokes the two sessions apart, and a message reading
    // `difficulty: domain=0 machine=1` when the replay is the one holding 1
    // sends the next reader to the wrong half of the file.
    let diffs = diff_fields(replay.snapshot(), ridden);
    assert!(
        diffs.is_empty(),
        "the replay ended somewhere else: {diffs:?}"
    );
    (
        replay_spkr_boundaries,
        replay_spkr_reads,
        claim_replacements,
        derived_counts,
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

/// 【measured·P193a】The same ride's **net-page shape**: 2,867 truth boundaries summing
/// 138,521 bytes that the board's two page images ended different — 4.5× the short spray
/// stream's [`PIN_SHORT_NET_SUM`] over 3.1× its boundaries, so the axis is a live column
/// here and not a tail of zeros.
const SPRAY_NET_SUM: u64 = 138_521;

#[test]
fn a_second_policy_rides_the_contract_and_replays_with_no_machine() {
    let seed = 0x8ACEu16;
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(seed);
    let attract: DomainSnapshot = m.domain_snapshot();
    let opening_page = page_of(&m);
    // The seam: nothing else about the ride changes.
    state.policy = BotPolicy::Spray;
    let mut recorder = Recorder::played_with(BotPolicy::Spray);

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
    let (boundaries, reads, claim_replacements, _) = replay_the_stream(
        seed,
        &attract,
        opening_page.as_slice(),
        &recorder,
        game.snapshot(),
        &StreamClaims {
            report: &report,
            crossings: 3,
            net_sum: SPRAY_NET_SUM,
        },
        POTS_AT_REST,
        None,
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

/// ★【P201a】A machine-free stream recorded with the knobs **apart**, where the port question has
/// an answer the board can refuse.
///
/// Every stream this file had was recorded with both trimpots at rest, and [`decide_and_tick`]
/// said so in a comment: the session derived a count for the port its own `$42DE` named, the
/// recorded board answer came back, and **both numbers were `0` on every frame**. So the claim
/// "the session answered its own port" was carried by a leg that could not have felt a wrong
/// answer — the port was observable in the [`crate::domain_host_position_tests`] rides, which step
/// the board, and nowhere in the replay. This witness moves the same ride's knobs apart and lets
/// the recorded truth notice.
///
/// What changes when the pots sit at [`PARK`] instead of resting, all through doors the domain
/// already had:
///
/// * **every ordinary frame** answers `12` or `75` depending on which port the session names, so
///   the per-frame count equality in [`decide_and_tick`] is a live axis for the first time — the
///   census it returns is asserted to hold **both** rows, and the existing port census above
///   already forces both ports to carry a real share of the frames;
/// * the **opening's** reload tail calibrates `$42DB` from two different readings, so the byte the
///   first bomber is picked with now depends on 【P134a】's derived port ordering rather than on a
///   byte every port answers identically;
/// * the **restart frame** carries the tail's calibration pair as two different numbers and ends
///   on port 1 — the second of 【P185a】's "one port question, two questions".
///
/// The `0` row is not hidden: [`replay_the_stream`] asserts on a resting stream that the census is
/// exactly `{{0: everything}}`, so the vacuity of the resting streams stays a checked fact instead
/// of a paragraph.
#[test]
fn a_parked_knob_stream_replays_and_both_ports_have_been_answered() {
    const SEED: u16 = 0x8ACE;
    // The only two counts the pots at [`PARK`] can answer, per port. Written as the positions'
    // own derivation rather than copied, so the ride and this witness cannot drift apart.
    let port_zero_count = sabotage_domain::paddle_count_for_position(PARK[0]);
    let port_one_count = sabotage_domain::paddle_count_for_position(PARK[1]);
    /// Measured on the tree that added this witness: with the knobs apart the ride is no longer
    /// the resting ride, so the death is pinned the same way the resting streams pin theirs.
    const PIN_PARKED_DEATH: u32 = 2426;
    /// Frames of life two to ride past the crossing — long enough that the replay carries the
    /// restarted session's own frames, short enough to stay a cheap witness.
    const LIFE2_FRAMES: u32 = 200;
    /// The parked stream's net-page census, pinned so a quieter replay is caught.
    const PIN_PARKED_NET_SUM: u64 = 165_114;

    assert_ne!(
        port_zero_count, port_one_count,
        "the two parked positions answer the same count ({port_zero_count}), so this witness \
         would be back to asking a question with one answer"
    );

    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride_parked(SEED, PARK);
    let attract: DomainSnapshot = m.domain_snapshot();
    let opening_page = page_of(&m);
    let mut recorder = Recorder::default();

    let (death, frame) = bot_life_to_death(
        &mut m,
        &mut game,
        &mut latch,
        &mut history,
        &mut state,
        0,
        SEED,
        1_000,
        12_000,
        &mut recorder,
    );
    assert_eq!(
        death, PIN_PARKED_DEATH,
        "the parked ride's first death moved to frame {death}"
    );
    let frame = cross_the_boundary(
        &mut m,
        &mut game,
        &mut latch,
        &mut state,
        frame,
        SEED,
        &mut recorder,
    );
    let mut lived = 0u32;
    for offset in 0..LIFE2_FRAMES {
        if bot_ride_frame(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            frame + offset,
            &mut recorder,
        )
        .is_some()
        {
            break;
        }
        lived += 1;
    }
    assert_eq!(
        lived, LIFE2_FRAMES,
        "the parked ride died {LIFE2_FRAMES} frames into life two, so the stream below is not \
         the one whose pins were measured"
    );

    let report = format!(
        "parked-knob stream on {SEED:#06x}: death at {death}, then {lived} frames of life two \
         with the pots at {PARK:?}"
    );
    let (sounding, reads, _replacements, counts) = replay_the_stream(
        SEED,
        &attract,
        opening_page.as_slice(),
        &recorder,
        game.snapshot(),
        &StreamClaims {
            report: &report,
            crossings: 1,
            net_sum: PIN_PARKED_NET_SUM,
        },
        PARK,
        None,
    );

    // ★The census is the point of the batch: the machine-free session answered **both** ports'
    // numbers, and the per-frame equality inside `replay_the_stream` is what ties each of them to
    // the frame that asked.
    let total: u32 = counts.values().sum();
    assert_eq!(
        counts.keys().copied().collect::<Vec<u8>>(),
        vec![port_zero_count, port_one_count],
        "the parked session derived {counts:?} over {total} policy frames — with the pots at \
         {PARK:?} the only counts available are port 0's {port_zero_count} and port 1's \
         {port_one_count}",
    );
    assert!(
        counts[&port_zero_count] * 4 > total && counts[&port_one_count] * 4 > total,
        "the parked session leaned on one knob: {counts:?} over {total} frames means the port \
         question was asked but barely answered",
    );
    assert!(
        sounding > 0 && reads > 0,
        "the parked replay made no sound at all ({sounding} sounding boundaries, {reads} reads), \
         so its truth axes are too still to have carried the claim",
    );
    println!(
        "parked knobs: {} policy frames derived {counts:?} (port 0 answered {port_zero_count}, \
         port 1 answered {port_one_count}); {sounding} sounding boundaries, {reads} reads, all of \
         it against the ridden stream's own recorded answers",
        counts.values().sum::<u32>(),
    );
}
