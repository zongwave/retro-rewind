//! 【P207】One frame's side effects come out of the session as **one** ordered stream,
//! and that stream is the machine's bus order.
//!
//! # What the three windows could not say
//!
//! 【P174a】placed the frame's speaker bursts, 【P192a】its `$5BB8` score stores and
//! 【P195a】-【P199c】its random-number steps, each on the frame's write axis. Three
//! windows, three private orders. Read together they still leave a question unanswered,
//! and the question is the whole subject of this file: **did the rotor burst land before
//! or after the store that paid for the kill?** No window can say. Each is ordered only
//! against itself, and the only thing that ever held a cross-kind order was the board's
//! bus, which is not present at runtime.
//!
//! [`sabotage_domain::Screen::side_effects`] is the session's claim to hold that order —
//! one stream, three kinds, each entry naming its row in the window it came from. This
//! witness pays for the claim the only way it can be paid: it rides a **firing** life
//! (the volley law, so the kill side of the frame really runs) with the fused layer off,
//! folds the raw bus into the same three kinds, and compares the two sequences per frame —
//! length, kind order, and the store count each side says had already happened.
//!
//! # The fold is the honest part
//!
//! Raw bus accesses are not events. Nine `$C030` reads are one `make_sounds` call, and an
//! `INC $42E5` is one draw wearing two stores ([`CensusBus::logical_draws`]'s fold, reused).
//! ★The run boundary is measured on the machine's own clock rather than read off the
//! domain's expectation: the witness pins the widest gap that still belongs to one burst
//! and the narrowest gap that separates two of them, so the threshold in
//! [`STROBE_RUN_MAX_CYCLES`] is a fact about the ROM's loops with room on both sides — and
//! a burst the session failed to place could not be hidden by moving it.
//!
//! What this does **not** prove: that the *net* position ([`sabotage_domain::SideEffect::
//! position`], the changed-byte currency) is what the bus would report — the bus has no
//! such currency, and that half stays a domain-only claim. Nor does it cover a frame the
//! ride never reaches: the bursts of the key loop's own `make_sounds` belong to the parked
//! screen, and this ride stops at the death frame like the ones before it.
use crate::domain_export;
use crate::domain_rng_arrival_tests::{
    BusEffectKind, Ridden, DRAW_SCORE_ROUTINE, STROBE_RUN_MAX_CYCLES,
};
use crate::domain_survival_bot_tests::{decide, BotHistory, BotView, Latch};
use crate::domain_tick_frame_tests::boot_quiet_game;
use crate::{KEYLOOP, MAIN};
use sabotage_domain::machine_shape::MachineShape;
use sabotage_domain::{EffectKind, Game, Screen};
use std::collections::BTreeMap;

/// The bus's kind, read as the kind the session would have called it.
fn kind_of(kind: BusEffectKind) -> EffectKind {
    match kind {
        BusEffectKind::Speaker => EffectKind::Speaker,
        BusEffectKind::Score => EffectKind::Score,
        BusEffectKind::Rng => EffectKind::Rng,
    }
}

/// `$6360`: the rotor's busy-wait — the frame's second speaker instruction, whose strobe
/// count is the `+$6429` word the flier pass just wrote.
const ROTOR_DELAY_SITE: u16 = 0x6360;
/// `$6CBE`: the `make_sounds` loop, which both `make_sounds` calls (`$4138` and `$4280`)
/// reach through the same instruction — which is exactly why a burst boundary needs the
/// clock as well as the pc.
const MAKE_SOUNDS_SITE: u16 = 0x6CBE;

/// Strobes this ride read `$C030` at [`ROTOR_DELAY_SITE`].
const ROTOR_STROBES: u64 = 116_878;
/// Strobes it read it at [`MAKE_SOUNDS_SITE`]. Together the two are the whole of the
/// frame's sound: no third instruction touches the speaker inside `MAIN`.
const MAKE_SOUNDS_STROBES: u64 = 63_369;

/// The ride: a life under the shipped volley law, ending at its death frame. The same
/// 5,128 frames 【P199c】's kill-side census rides, so the two witnesses read one world.
const RIDE_FRAMES: u32 = 5_128;
/// Cross-kind effects the two sides agreed on, summed over every frame.
const RIDE_EFFECTS: usize = 90_704;
/// The busiest single frame. The window's ceiling
/// ([`sabotage_domain::SIDE_EFFECT_STREAM_CAPACITY`]) is stated against this.
const BUSIEST_FRAME: usize = 80;
/// ★Frames whose kind sequence returns to a kind it had left — the frames a per-kind
/// window cannot describe. This is the number the batch exists to earn: three windows
/// agree about each burst, payment and draw, and still cannot say this about any of them.
const INTERLEAVED_FRAMES: u32 = 318;
/// Frames carrying at least one burst, and at least one payment.
const FRAMES_WITH_SPEAKER: u32 = 4_979;
/// Frames carrying a payment.
const FRAMES_WITH_SCORE: u32 = 95;
/// Payments the ride dated, all of them at the second digit pass of one `IncreaseScore`
/// call — the same 95 the `$5BC1` score-XOR store census counts.
const SCORE_PAYMENTS: u64 = 95;

/// The widest gap between two same-instruction `$C030` reads that still belongs to one
/// burst (the rotor's delay loop, which idles far longer than `make_sounds` does).
const STROBE_GAP_WITHIN_RUN_MAX: u64 = 256;
/// The narrowest gap that separates two bursts. Both numbers are asserted against
/// [`STROBE_RUN_MAX_CYCLES`], which sits between them.
const STROBE_GAP_BETWEEN_RUNS_MIN: u64 = 9_236;

/// 【P207】Ride a firing life with the census on and compare **one** cross-kind stream
/// against the bus, every frame.
#[test]
fn a_firing_life_places_the_side_effects_in_bus_order() {
    let mut r = Ridden::attach(boot_quiet_game(0x8ACE));
    let snapshot = domain_export::snapshot(&r.census().inner);
    let page = Screen::from_page(&r.page()).expect("the board's page is a page");
    let mut game = Game::new(snapshot, page);
    game.arm_page_change_log();
    game.arm_sound_arrivals();

    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    let mut frames = 0u32;
    let mut effects = 0usize;
    let mut busiest_frame = 0usize;
    // Frames whose kind sequence is **not** a run of one kind then the next: the frames
    // where three windows genuinely are not enough, because something of one kind sits
    // between two of another.
    let mut interleaved_frames = 0u32;
    // Which routine dated each payment.
    let mut score_pcs: BTreeMap<u16, u64> = BTreeMap::new();
    let mut gaps: Vec<u64> = Vec::new();
    let mut speaker_pcs: BTreeMap<u16, u64> = BTreeMap::new();
    let mut frames_with_speaker = 0u32;
    let mut frames_with_score = 0u32;

    loop {
        let view = BotView::from_snapshot(game.snapshot());
        let key = decide(&view, &mut history, latch.frame);
        if let Some(key) = key {
            r.machine().key_down(key);
            latch.issue(key);
            game.press_key(key);
        }
        let buttons = [r.census().inner.button[0], r.census().inner.button[1]];
        let _ = game.tick(0, buttons);
        latch.advance();
        r.census_mut().begin_frame();
        let pc = r.run_frame(400_000);
        r.machine().key_up();
        if pc != MAIN {
            assert_eq!(pc, KEYLOOP, "frame {frames}: left MAIN to {pc:#06X}");
            break;
        }

        // The two sides still agree about the page, or the shared currency means nothing.
        assert_eq!(
            r.census().page_stores(),
            game.page().frame_store_count(),
            "frame {frames}: the machine stored {} HIRES bytes while the session counted {}",
            r.census().page_stores(),
            game.page().frame_store_count()
        );

        // ★The claim: one sequence, in the bus's order, at the bus's positions.
        let machine = r.census().grouped_effects();
        let stream = game.side_effects();
        assert_eq!(
            machine.len(),
            stream.len(),
            "frame {frames}: the bus made {} side effects while the session placed {}\n\
             bus: {:?}\nsession: {:?}",
            machine.len(),
            stream.len(),
            machine,
            stream
                .iter()
                .map(|e| (e.kind, e.index, e.detail, e.stores_before))
                .collect::<Vec<_>>()
        );
        for (slot, (m, e)) in machine.iter().zip(stream.iter()).enumerate() {
            assert_eq!(
                kind_of(m.kind),
                e.kind,
                "frame {frames} effect {slot}: the bus made {:?} where the session placed \
                 {:?}",
                m.kind,
                e.kind
            );
            assert_eq!(
                m.page_before, e.stores_before,
                "frame {frames} effect {slot} ({:?}): the bus had taken {} HIRES stores \
                 before this one while the session had taken {}",
                m.kind, m.page_before, e.stores_before
            );
            if m.kind == BusEffectKind::Speaker {
                assert_eq!(
                    m.strobes, e.detail,
                    "frame {frames} effect {slot}: the burst read `$C030` {} times while \
                     the session says it spent {}",
                    m.strobes, e.detail
                );
            }
        }

        // ---- measurements the batch pins below
        effects += machine.len();
        busiest_frame = busiest_frame.max(machine.len());
        if machine.iter().any(|m| m.kind == BusEffectKind::Speaker) {
            frames_with_speaker += 1;
        }
        if machine.iter().any(|m| m.kind == BusEffectKind::Score) {
            frames_with_score += 1;
        }
        // A kind sequence that returns to a kind it already left.
        let mut seen: Vec<BusEffectKind> = Vec::new();
        let mut interleaved = false;
        for m in &machine {
            if let Some(at) = seen.iter().position(|k| *k == m.kind) {
                if at + 1 != seen.len() {
                    interleaved = true;
                }
            } else {
                seen.push(m.kind);
            }
        }
        if interleaved {
            interleaved_frames += 1;
        }
        let mut prev_speaker: Option<(u16, u64)> = None;
        for e in r.census().effects() {
            if e.kind != BusEffectKind::Speaker {
                continue;
            }
            *speaker_pcs.entry(e.pc).or_default() += 1;
            if let Some((prev_pc, prev_cycle)) = prev_speaker {
                let gap = e.cycle.wrapping_sub(prev_cycle);
                // Only the same-instruction population can move the threshold: a run
                // changes with the reading instruction whatever the clock says.
                if prev_pc == e.pc {
                    gaps.push(gap);
                }
            }
            prev_speaker = Some((e.pc, e.cycle));
        }
        for e in r.census().effects() {
            if e.kind == BusEffectKind::Score {
                *score_pcs.entry(e.pc).or_default() += 1;
            }
        }
        assert_eq!(
            game.side_effects_overflow(),
            0,
            "frame {frames}: the frame outgrew the cross-kind window"
        );
        frames += 1;
    }

    // ---- the ride's shape, pinned the way the speaker and text shapes are
    let within = gaps
        .iter()
        .filter(|g| **g <= STROBE_RUN_MAX_CYCLES)
        .max()
        .copied()
        .unwrap_or(0);
    let between = gaps
        .iter()
        .filter(|g| **g > STROBE_RUN_MAX_CYCLES)
        .min()
        .copied()
        .unwrap_or(0);
    assert_eq!(frames, RIDE_FRAMES, "the volley ride changed length");
    assert_eq!(
        effects, RIDE_EFFECTS,
        "the frame model placed a different number of side effects over the life"
    );
    assert_eq!(
        busiest_frame, BUSIEST_FRAME,
        "one frame carried a different number of effects; the window's ceiling is stated \
         against this number"
    );
    assert_eq!(
        interleaved_frames, INTERLEAVED_FRAMES,
        "the number of frames where three windows genuinely are not enough moved"
    );
    assert_eq!(
        (frames_with_speaker, frames_with_score),
        (FRAMES_WITH_SPEAKER, FRAMES_WITH_SCORE),
        "the ride's sound/pay mix moved, so the interleaving above is not the same sample"
    );
    assert_eq!(
        score_pcs.len(),
        1,
        "payments came from more than one place: {score_pcs:?}"
    );
    assert_eq!(
        score_pcs[&DRAW_SCORE_ROUTINE], SCORE_PAYMENTS,
        "the ride dated a different number of payments at the second digit pass"
    );
    let sites: BTreeMap<u16, u64> = BTreeMap::from([
        (ROTOR_DELAY_SITE, ROTOR_STROBES),
        (MAKE_SOUNDS_SITE, MAKE_SOUNDS_STROBES),
    ]);
    assert_eq!(
        speaker_pcs, sites,
        "the frame's speaker work no longer comes from exactly the rotor delay and the \
         make_sounds loop"
    );
    // ★The threshold is between two measured populations, with a margin on both sides.
    assert_eq!(
        within, STROBE_GAP_WITHIN_RUN_MAX,
        "the widest gap that still belongs to one burst moved"
    );
    assert_eq!(
        between, STROBE_GAP_BETWEEN_RUNS_MIN,
        "the narrowest gap separating two bursts moved"
    );
    assert!(
        within < STROBE_RUN_MAX_CYCLES && STROBE_RUN_MAX_CYCLES < between,
        "the run threshold {STROBE_RUN_MAX_CYCLES} no longer separates {within} from {between}"
    );
    assert!(
        interleaved_frames > 0,
        "no frame on this ride interleaves kinds, and the stream would prove nothing"
    );
    println!(
        "P207 ride: {frames} frames, {effects} side effects, busiest frame {busiest_frame}; \
         interleaved {interleaved_frames}, speaker frames {frames_with_speaker}, score frames \
         {frames_with_score}; strobe gaps: within a run up to {within}, between runs from \
         {between} (threshold {STROBE_RUN_MAX_CYCLES}); payments {SCORE_PAYMENTS} at \
         $5C12; speaker sites {speaker_pcs:?}"
    );
}
