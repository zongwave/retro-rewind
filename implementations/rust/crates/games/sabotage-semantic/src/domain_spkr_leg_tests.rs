//! P122a: the speaker axis moves from **one number per frame** to a **per-leg,
//! cycle-stamped stream**.
//!
//! 【P118a】closed the speaker axis as a total: every frame of the ride, the board's
//! `$C030` delta against [`FrameSound::spkr_reads`]. A total cannot say *who* spent
//! the reads. `FrameSound` names three sources in a known machine order — call A
//! (`$4138` `JSR $6C5C`, behind the **previous** frame's gates), the rotor delay in
//! the `$628A` flier pass's tail, and call B (`$4280` `JSR $6C5C`) — and A and B
//! deliberately read *different gate vintages*. A domain that handed call A this
//! frame's effect pair and call B the previous frame's would keep every total it
//! ever printed and still be wrong.
//!
//! What the board answers when asked, over a ride on the shipped policy:
//!
//! * **Two routine entries strobe, never a third.** `$6C5C` itself (that is call A,
//!   reached by the `JSR` at `$4138`) and `$427A` — `do_updates`, which is a single
//!   defused step and therefore swallows both of its own strobing children: the
//!   rotor delay's `$6360` loop *and* call B's `JSR $6C5C` at `$4280`. That
//!   containment is exactly why a total-only check could not separate the legs, and
//!   it is why this file attributes by **step** first and by **cycle stride** second.
//! * The rotor loop strides the speaker at a constant **11 cycles** — `BIT $C030`
//!   (4) `NOP` (2) `DEY` (2) `BNE taken` (3) — while a `make_sounds` call writes its
//!   nine strobes at a stride set by the voice byte's inner `NOP` ladder. The two
//!   shapes never overlap, and A's stride and B's stride may differ from each other
//!   in the same frame (measured: 61 against 76), which is the cycle-level print of
//!   the two calls holding different gate vintages.
//!
//! So the check this file runs is a *prediction of the strobe stream*: given the
//! domain's `(call A, rotor, call B)` counts, the frame's cycle-stamped strobes have
//! to be call A's run inside the `$6C5C` step, then a run of exactly `rotor` strobes
//! at 11-cycle stride inside `do_updates`, then call B's run inside the same step.
//! Swapping rotor with call B, or moving a strobe across the step boundary, is a
//! failure — see [`the_leg_check_bites_on_a_swapped_rotor_and_call_b`].
//!
//! What this does NOT prove: cycle counts outside the speaker (the domain models no
//! CPU timing, so the strides are read off the board, not predicted); the *value* of
//! the voice byte at each call (the pair itself is closed on the `sound_pair` axis);
//! anything about the 逐笔 order *within* a run — nine reads from one loop are one
//! burst, and this file treats them as such.

use crate::domain_survival_bot_tests::{start_a_bot_ride, BotView};
use crate::domain_tick_frame_tests::tick_on_record;
use crate::{SemanticMachine, KEYLOOP, MAIN};

/// `do_updates` — the defused routine that contains both the rotor delay and call B.
const DO_UPDATES: u16 = 0x427A;
/// `make_sounds`, entered directly by call A's `JSR` at `$4138`.
const MAKE_SOUNDS: u16 = 0x6C5C;
/// The rotor loop's measured stride: `BIT $C030; NOP; DEY; BNE` = 11 cycles.
const ROTOR_STRIDE: u64 = 11;
/// One `make_sounds` call writes this many strobes when the voice byte is non-zero
/// (`$6C5C` loads `X = 9` and loops), zero when it is silent.
const CALL_READS: u64 = 9;

/// One strobing step: the routine entry the machine entered on, how many `$C030`
/// reads it produced, and where its toggles start in the frame's cycle list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct StrobeStep {
    entry: u16,
    reads: u64,
    first_toggle: usize,
}

/// The frame's `$C030` activity, read off the board step by step.
#[derive(Debug)]
struct FrameStrobes {
    /// Which loop head the frame came back to.
    pc: u16,
    /// Cycle stamps of every read this frame made, in order.
    cycles: Vec<u64>,
    steps: Vec<StrobeStep>,
}

/// Step one frame exactly the way [`SemanticMachine::run_frame`] does (stop when the
/// PC returns to `MAIN`/`KEYLOOP`), but record every `$C030` read with its cycle
/// stamp and the routine step that made it.
fn frame_strobes(m: &mut SemanticMachine) -> FrameStrobes {
    let first = m.bus.spkr_toggles.len();
    let mut steps: Vec<StrobeStep> = Vec::new();
    let mut walked = 0usize;
    let mut steps_taken = 0u64;
    let pc = loop {
        assert!(
            steps_taken < 400_000,
            "the frame never came back to a loop head"
        );
        let entry = m.cpu.pc;
        let before = m.bus.spkr;
        m.step();
        steps_taken += 1;
        let reads = m.bus.spkr - before;
        if reads > 0 {
            steps.push(StrobeStep {
                entry,
                reads,
                first_toggle: first + walked,
            });
            walked += reads as usize;
        }
        let pc = m.cpu.pc;
        if pc == MAIN || pc == KEYLOOP {
            break pc;
        }
    };
    let cycles = m.bus.spkr_toggles[first..].to_vec();
    // Keep the ring from growing across the ride: everything up to `first + walked`
    // belongs to frames already handed back.
    m.bus.spkr_toggles.truncate(first);
    FrameStrobes { pc, cycles, steps }
}

/// The routine step a strobe index belongs to.
fn step_of(strobes: &FrameStrobes, index: usize) -> &StrobeStep {
    strobes
        .steps
        .iter()
        .find(|step| index >= step.first_toggle && index < step.first_toggle + step.reads as usize)
        .unwrap_or_else(|| panic!("strobe {index} belongs to no strobing step: {strobes:?}"))
}

/// The stride inside `[from, to)`, requiring every gap to be the same and reporting
/// which one; `None` when the run has a single strobe (no gap to measure).
fn uniform_stride(cycles: &[u64], from: usize, to: usize) -> Option<u64> {
    let run = &cycles[from..to];
    let first = run.windows(2).next().map(|w| w[1] - w[0])?;
    for w in run.windows(2) {
        assert_eq!(
            w[1] - w[0],
            first,
            "a strobe run changed stride inside [{from}..{to}): {run:?}"
        );
    }
    Some(first)
}

/// Check one frame's strobe stream against the domain's per-leg counts.
///
/// `counts` is the frame's predicted `(call A, rotor, call B)`. The stream has to be
/// call A's run (in the `make_sounds` step), then `rotor` strobes at 11-cycle stride
/// inside `do_updates`, then call B's run in the same step — same length, same order,
/// same owning step, same stride shape.
fn assert_strobe_stream(strobes: &FrameStrobes, counts: (u64, u64, u64), tag: &str) {
    let (call_a, rotor, call_b) = counts;
    for (reads, name) in [(call_a, "call A"), (call_b, "call B")] {
        assert!(
            reads == 0 || reads == CALL_READS,
            "{tag}: the domain handed {name} {reads} reads, but one `make_sounds` call \
             writes {CALL_READS} or none"
        );
    }
    let total = call_a + rotor + call_b;
    assert_eq!(
        strobes.cycles.len() as u64,
        total,
        "{tag}: the frame strobed {} times while the domain's legs add up to {total} \
         (call A {call_a} + rotor {rotor} + call B {call_b})",
        strobes.cycles.len(),
    );
    let a_end = call_a as usize;
    let rotor_end = a_end + rotor as usize;
    let b_end = rotor_end + call_b as usize;
    for index in 0..a_end {
        let step = step_of(strobes, index);
        assert_eq!(
            step.entry, MAKE_SOUNDS,
            "{tag}: strobe {index} was charged to call A but the board made it inside \
             {:#06x}, not `make_sounds`",
            step.entry,
        );
    }
    for index in a_end..rotor_end {
        let step = step_of(strobes, index);
        assert_eq!(
            step.entry, DO_UPDATES,
            "{tag}: strobe {index} was charged to the rotor but the board made it outside \
             `do_updates` (in {:#06x})",
            step.entry,
        );
    }
    for index in rotor_end..b_end {
        let step = step_of(strobes, index);
        assert_eq!(
            step.entry, DO_UPDATES,
            "{tag}: strobe {index} was charged to call B but the board made it outside \
             `do_updates` (in {:#06x})",
            step.entry,
        );
    }
    // The rotor is a tight loop: every gap inside it is the same 11 cycles. Call B is
    // a `make_sounds` call, whose stride is the voice ladder — so a run cannot be both.
    if rotor >= 2 {
        let stride = uniform_stride(&strobes.cycles, a_end, rotor_end)
            .expect("a rotor run of two or more strobes has a gap");
        assert_eq!(
            stride, ROTOR_STRIDE,
            "{tag}: the run charged to the rotor strides {stride} cycles, not the rotor \
             loop's {ROTOR_STRIDE} — the legs are being charged in the wrong order",
        );
    }
    if call_b >= 2 && rotor >= 2 {
        let rotor_stride = uniform_stride(&strobes.cycles, a_end, rotor_end).expect("rotor gap");
        let first_b = strobes.cycles[rotor_end] - strobes.cycles[rotor_end - 1];
        assert_ne!(
            first_b, rotor_stride,
            "{tag}: call B's first strobe continues the rotor's stride, so the rotor count \
             is short of what the board strobed",
        );
    }
    if call_a >= 2 {
        uniform_stride(&strobes.cycles, 0, a_end).expect("call A gap");
    }
    if call_b >= 2 {
        uniform_stride(&strobes.cycles, rotor_end, b_end).expect("call B gap");
    }
}

/// Frames the leg census runs over. Long enough to cross every shape the ride meets
/// in a life (the shipped policy's first death on this seed is at 2,426), short
/// enough to stay in the default gate.
const CENSUS_FRAMES: u32 = 2_000;

/// 【measured】the census on the `0x8ACE` ride, pinned by equality so that "the legs
/// agree" cannot be satisfied by a ride where the legs fell quiet, nor by a ride that
/// charged the wrong leg more often. `silent` frames hold `(0, 0, 0)`; `rotor_sounding`
/// frames hold a non-zero rotor; `legs_split` frames are those where call A and call B
/// were handed a different count (the different-vintages case the total-only check in
/// 【P118a】could not see); the roster numbers are the total `$C030` reads each of the
/// two strobing entries spent over all 2,000 frames.
const PIN_SILENT_FRAMES: u32 = 133;
const PIN_ROTOR_FRAMES: u32 = 1_514;
const PIN_ROTOR_LOW: u64 = 19;
const PIN_ROTOR_HIGH: u64 = 31;
const PIN_CALL_B_FRAMES: u32 = 1_292;
const PIN_LEGS_SPLIT_FRAMES: u32 = 27;
const PIN_DO_UPDATES_READS: u64 = 54_898;
const PIN_MAKE_SOUNDS_READS: u64 = 11_727;

/// Ride the shipped policy and ask the board, frame by frame, which leg spent each
/// `$C030` read. The census on the right pins what the answer looked like, so "the
/// legs agree" cannot quietly become "nothing was charged to anyone".
#[test]
fn the_three_speaker_legs_answer_for_their_own_reads() {
    let (mut m, mut game, mut latch, mut history, state) = start_a_bot_ride(0x8ACE);
    m.bus.capture_spkr = true;
    let mut frames = 0u32;
    let mut silent = 0u32;
    let mut rotor_frames = 0u32;
    let mut call_b_frames = 0u32;
    let mut legs_split = 0u32;
    let mut rotor_low = u64::MAX;
    let mut rotor_high = 0u64;
    let mut roster: std::collections::BTreeMap<u16, u64> = std::collections::BTreeMap::new();

    for _ in 0..CENSUS_FRAMES {
        let view = BotView::from_snapshot(game.snapshot());
        if let Some(key) = state.policy.decide(&view, &mut history, latch.frame) {
            m.key_down(key);
            latch.issue(key);
        }
        let input = latch.input();
        tick_on_record(&mut game, input);
        latch.advance();
        let predicted = game
            .frame_sound()
            .expect("a frame inside MAIN ran the frame body");
        let strobes = frame_strobes(&mut m);
        if strobes.pc != MAIN {
            break;
        }
        let counts = (
            predicted.call_a.spkr_reads(),
            u64::from(predicted.rotor_strobes),
            predicted.call_b.spkr_reads(),
        );
        assert_strobe_stream(
            &strobes,
            counts,
            &format!("frame {frames} of the 0x8ACE ride"),
        );
        for step in &strobes.steps {
            *roster.entry(step.entry).or_default() += step.reads;
        }
        frames += 1;
        silent += usize::from(counts == (0, 0, 0)) as u32;
        rotor_frames += usize::from(counts.1 > 0) as u32;
        call_b_frames += usize::from(counts.2 > 0) as u32;
        legs_split += usize::from(counts.0 != counts.2) as u32;
        if counts.1 > 0 {
            rotor_low = rotor_low.min(counts.1);
        }
        rotor_high = rotor_high.max(counts.1);
    }

    assert_eq!(
        frames, CENSUS_FRAMES,
        "the ride left MAIN after {frames} frames, before the census finished"
    );
    // 【measured】exactly two routine entries strobe the speaker over the whole
    // census: call A's direct `JSR $6C5C`, and `do_updates` (rotor + call B).
    let roster_seen: Vec<u16> = roster.keys().copied().collect();
    assert_eq!(
        roster_seen,
        vec![DO_UPDATES, MAKE_SOUNDS],
        "the strobe roster changed: {roster:?}"
    );
    // 【measured】the census shape, so the witness cannot be satisfied by a ride in
    // which nobody ever sounded — nor by one where a leg shifted by a frame.
    assert_eq!(silent, PIN_SILENT_FRAMES, "silent frames moved: {silent}");
    assert_eq!(
        rotor_frames, PIN_ROTOR_FRAMES,
        "the rotor leg sounded in {rotor_frames}/{CENSUS_FRAMES} frames"
    );
    assert_eq!(
        (rotor_low, rotor_high),
        (PIN_ROTOR_LOW, PIN_ROTOR_HIGH),
        "the rotor's per-frame strobe count left {PIN_ROTOR_LOW}..{PIN_ROTOR_HIGH}"
    );
    assert_eq!(
        call_b_frames, PIN_CALL_B_FRAMES,
        "call B sounded in {call_b_frames}/{CENSUS_FRAMES} frames"
    );
    assert_eq!(
        legs_split, PIN_LEGS_SPLIT_FRAMES,
        "the number of frames where call A and call B differ moved to {legs_split}; the          total-only check would not have noticed any of them"
    );
    assert_eq!(
        roster.get(&DO_UPDATES).copied(),
        Some(PIN_DO_UPDATES_READS),
        "the `do_updates` roster (rotor + call B) changed: {roster:?}"
    );
    assert_eq!(
        roster.get(&MAKE_SOUNDS).copied(),
        Some(PIN_MAKE_SOUNDS_READS),
        "the `make_sounds` roster (call A) changed: {roster:?}"
    );
    println!(
        "speaker legs closed on {frames} frames: silent {silent}, rotor {rotor_frames} \
         (rotor count {rotor_low}..{rotor_high}), call B {call_b_frames}; frames where \
         call A and call B differ: {legs_split}; roster {roster:?}"
    );
}

/// A panic payload is either an owned `String` (what `assert!` formats) or a
/// `&str` literal; both shapes show up, so read whichever the payload holds.
fn panic_message(payload: Box<dyn std::any::Any + Send>) -> Option<String> {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_string()))
}

/// Frames the swap witness rides. Short because the swap bites early and often.
const SWAP_FRAMES: u32 = 200;
/// 【measured】over `SWAP_FRAMES` frames of the `0x8ACE` ride, how many frames the
/// rotor/call-B swap the stream check refuses, and how many it must stay quiet on
/// (those hold the same count on both legs, so the swap is invisible to any check
/// that only counts). Together they say how much of the witness the counts alone
/// cannot cover — the stride and the owning step carry the rest.
const PIN_SWAP_CAUGHT: u32 = 196;
const PIN_SWAP_QUIET: u32 = 4;

/// The swap witness: charge the rotor's strobes to call B and call B's to the rotor,
/// and the stream check has to refuse — naming the stride that gave it away. Frames
/// where the two legs hold the same count stay quiet, which is why the witness pins
/// how many frames the swap actually touched.
#[test]
fn the_leg_check_bites_on_a_swapped_rotor_and_call_b() {
    let (mut m, mut game, mut latch, mut history, state) = start_a_bot_ride(0x8ACE);
    m.bus.capture_spkr = true;
    let mut caught = 0u32;
    let mut untouched = 0u32;
    let mut first_message: Option<String> = None;
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for frame in 0..200u32 {
        let view = BotView::from_snapshot(game.snapshot());
        if let Some(key) = state.policy.decide(&view, &mut history, latch.frame) {
            m.key_down(key);
            latch.issue(key);
        }
        let input = latch.input();
        tick_on_record(&mut game, input);
        latch.advance();
        let predicted = game
            .frame_sound()
            .expect("a frame inside MAIN ran the frame body");
        let strobes = frame_strobes(&mut m);
        if strobes.pc != MAIN {
            break;
        }
        let honest = (
            predicted.call_a.spkr_reads(),
            u64::from(predicted.rotor_strobes),
            predicted.call_b.spkr_reads(),
        );
        let swapped = (honest.0, honest.2, honest.1);
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert_strobe_stream(&strobes, swapped, &format!("frame {frame}"))
        }));
        match outcome {
            Err(payload) => {
                caught += 1;
                if first_message.is_none() {
                    first_message = panic_message(payload);
                }
            }
            Ok(()) => untouched += 1,
        }
    }
    std::panic::set_hook(previous_hook);
    assert_eq!(
        caught, PIN_SWAP_CAUGHT,
        "the rotor/call-B swap was refused on {caught} of {SWAP_FRAMES} frames, not on \
         {PIN_SWAP_CAUGHT}"
    );
    assert_eq!(
        untouched, PIN_SWAP_QUIET,
        "the swap went unnoticed on {untouched} frames, not on {PIN_SWAP_QUIET}: those are \
         the frames where the two legs hold the same count"
    );
    let message = first_message.expect("the swap produced a report");
    assert!(
        message.contains("rotor") || message.contains("call B"),
        "the swap was caught but the report did not name a leg: {message}"
    );
    println!(
        "the swap is caught on {caught} frames and correctly quiet on {untouched} \
         (the quiet ones hold the same count on both legs): {message}"
    );
}
