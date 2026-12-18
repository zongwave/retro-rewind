//! D5 differential: the sound pair `$6CD5:$6CD6` across a whole machine frame,
//! driven by the domain's own [`tick`].
//!
//! **What is tested.** P69a pinned the player `$6C5C` against [`advance_sound`]
//! call by call. P69b-1 wired the *other* writers of the same two bytes into the
//! domain — the para landing legs (`ParaWorld::sound`: `7/0` for free fall at
//! `$4B50`/`$4B57`, `0/0` for an open chute at `$4B6D`/`$4B70`), the fire tail
//! (`FireWorld::sound`: conditionally `1/0` at `$5E74`/`$5E78`) and, already
//! there, the three shell hit tails (`3`/`4`/`6`/`8`). P70b then made the pair
//! domain state (`DomainSnapshot::sound_pair`) and moved **both** player calls
//! into `clock::tick`, at their machine moments and behind different gates. This
//! file runs that pair against the machine byte for byte at the frame boundary,
//! on eight tapes and two bands.
//!
//! **The domain side is the domain.** Nothing here re-implements the frame: the
//! harness adopts the *whole* snapshot from RAM at every boundary (so no
//! unrelated field can chain into the reading and the pair the tick starts from
//! is the machine's own), calls [`tick`] once, and compares
//! `snapshot.sound_pair` with `$6CD5:$6CD6`. The PC interceptions left in this
//! file are witnesses only — they read RAM and never write a model.
//!
//! **Oracle.** The other side is the semantic machine, and `$4ABE`, `$423F`,
//! `$6C5C`, `$5EAC`, `$5DEA`, `$69D6`, `$628A` and `$427A` are all registered
//! idioms (`semantic_routines::dispatch`), so this is domain-vs-semantic, not
//! domain-vs-ROM. The semantic layer's standing is
//! [`routine_equiv_tests`](crate::routine_equiv_tests); the player's four branch
//! exits are already pinned there shell-vs-reference-machine under the
//! `make_sounds` cases `no-force-advance`, `no-force-play`, `no-force-set9`,
//! `force-play`, `force-advance6` and `random0` (`spkr` and `spkr_toggles`
//! compared per instruction), and [`domain_sound_tests`] re-pins the same
//! branches plus the `$C030` read formula against machine RAM. The tail-to-pair
//! mapping is pinned in [`domain_shell_tails_tests`]
//! (`assert_eq!(sound, outcome_sound)`) and the two landing legs in
//! [`domain_para_landing_tests`] (`a_chute_safe_lands_and_raises_the_ground` →
//! `0/0`, `a_free_fall_on_undamaged_ground_bursts_once` → `7/0`). So this file
//! adds the *frame*: who writes when, and in what order relative to the two
//! calls.
//!
//! **The frame, as the listing runs it** (`$412F`-`$419E`, `do_updates` inlined):
//!
//! ```text
//! $4132  jsr $4ABE   para legs write 7/0 or 0/0
//! $4135  jsr $423F   check_button #1  - may JSR $5DEA, arming 1/0
//! $4138  jsr $6C5C   >>> CALL A <<<   gates: last frame's $69D6 / $628A
//! $413B  jsr $5EAC   shell tails write 3/4/6/8
//! $413E  jsr $69D6   recomputes $6CD7  (mute gate)
//! $4151  jsr $427A   do_updates: $628A recomputes $42D5, check_button #2
//!                     (may arm 1/0), $4280 jsr $6C5C  >>> CALL B <<< gates:
//!                     THIS frame's, $52EE (touches neither byte)
//! $415C  jsr $423F   check_button #3 - may arm 1/0, AFTER call B
//! $419E  jsr $5DEA   keyboard fire, AFTER call B
//! ```
//!
//! Three facts the witnesses below exist to keep honest:
//!
//! 1. The player runs **twice** a frame (JSR sites `$4138`/`$4280`, the only two
//!    in the ROM) and `tick` reproduces both, with call A behind the *previous*
//!    frame's gates and call B behind this frame's. A PC probe only ever counts
//!    call A, because `do_updates` drives call B with `jsr_push(0x5C,0x6C);
//!    run_to(0x4283)` inside a single outer `step()`. `$6CD7`/`$42D5` are both
//!    recomputed between the two calls, so `gate_shift` counts the frames where
//!    the two moments actually disagreed — the machine's one-frame lag, and the
//!    reason one call per frame cannot lockstep.
//! 2. A third shape makes even the call count unreliable: when `$42D9` reaches
//!    `$00` with the bomber phase open, `main_loop` falls into `$40DD`
//!    `late_entry`, which runs the wave bookkeeping inside one outer step and was
//!    measured carrying the pair through that whole step (its `pairwrites` entry
//!    steps the step byte twice). It fires on 48 of 16 000 phase-band frames
//!    (`opaque_frames`, printed). The domain does not care — its two calls are
//!    inside `tick`, not behind a PC hook — which is precisely why the pair is
//!    modelled there and not here, and why no rhythm claim is made off the
//!    sighting counts.
//! 3. `check_button` runs three times a frame and the keyboard fire `$419E` a
//!    fourth, and the last two sit *after* call B: a shot made there arms `1/0`
//!    as the frame's last write, so the pair leaves the frame on step 0.
//!    [`fire_can_arm_the_pair_after_the_second_call`] pins both sides.
//!
//! **The OBS family, and why it is not a softening.** `tick`'s `update_shells`
//! is motion-only: the `$5EAC` hit tails that write `3`/`4`/`6`/`8` are not in
//! the tick, and neither are the screen-gated (`$81`) contact routes that retire
//! bombs, fliers and paras — the domain has no screen. So a frame on which the
//! machine ran one of those routes can legitimately end with a different pair,
//! and that is the registered divergence family
//! `probe_hit || target_retired || bomb_retired` from
//! [`domain_tick_frame_tests`] `classify_frame`, which lists `sound_pair` among
//! the fields it licenses (its sample, `f197 domain=ff/00 machine=08/01`, is the
//! same event as the `ram=[08,01]` against `model=[ff,00]` seen here).
//!
//! The retirement signature alone does not cover the family, and the bands say so
//! twice: the `$6018` chute leg writes `3/0` while retiring **nothing** — the
//! para it strips goes to `$FF`, which is still an active free fall, and a
//! grazed shell keeps flying — so `probe_hit`/`target_retired`/`bomb_retired`
//! are all empty on such a frame (tape seed 987654 `f814` and seed 13 `f1738`,
//! both `ram=[03,01]` with `$5EAC` the only writer). This file therefore licenses
//! a mismatch by *"a pair-writing tail ran inside the `$5EAC` window" **or** the
//! retirement family, counts the two separately (`obs_tail`, `obs_retire`, plus
//! `obs_tail_only` for the frames only the first half covers), and requires a
//! non-zero witness somewhere in the sweep — a band that never ran a tail and
//! never retired a record would be vacuous rather than clean. Every mismatch
//! outside both is hard, on both frame shapes (`mm_visible`, `mm_opaque`). What
//! the bands then show is that the two licenses do not overlap in practice: on
//! 15 991 tape frames all 147 mismatches sat on tail frames and none on a
//! retirement-only frame, i.e. the unwired `$5EAC` tails are the whole residue.
//!
//! **Input mirroring.** `$416C` reads `$C000` non-strobing and `$423F` reads
//! `$C061,X`, so the domain gets exactly the bytes the machine will read this
//! frame: [`GunInput::keyboard`] is the bus key byte (bit 7 included, as
//! `soft_read($00)` returns it) and `paddle_buttons` the two bus buttons.
//! `paddle_count` stays 0, as in every other tick lockstep: the paddle section
//! cannot reach either byte, and the gun angle it steers can only matter to the
//! pair through a shell hit, which is the OBS family above.
//!
//! **No band pokes the pair or either gate byte.** The only poke is `$42DA`, the
//! bomber-phase byte, needed because `make_tape`'s keys and paddles never
//! complete a wave and the wave-progress block at `$4113` is what arms the
//! bomber wave. With the phase open, `$6CD7` and `$42D5` fill themselves in
//! through their real writers — `inc $6CD7` at `$6A12` once per falling bomb,
//! `inc $42D5` at `$62B7` once per `status >= 6` flier record. A pure tape band
//! keeps both gates at `$00`, so it pins the wiring and the rhythm but has no
//! teeth on the phase; that split is reported, not hidden.

use crate::domain_export::snapshot;
use crate::domain_gate_forensics_tests::{apply, make_tape};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::machine_shape::GunInput;
use sabotage_domain::{
    advance_sound, tick, DomainSnapshot, ShellTailKind, SoundGate, SoundTick, BOMB_SLOTS,
    FLIER_SLOTS, PARA_SLOTS, SHELL_SLOTS,
};

/// `$4138` — the only player call a PC probe can see (call A).
const PLAYER: u16 = 0x6c5c;
/// `$4132` — the para frame step, which owns both landing legs.
const PARAS: u16 = 0x4abe;
/// `$4135` / `$415C` — the `check_button` sightings block A offers.
const BUTTON: u16 = 0x423f;
/// `$413B` — the shell frame, whose three hit tails write the pair.
const SHELLS: u16 = 0x5eac;
/// `$419E` — the keyboard fire, a plain `JSR $5DEA` after call B.
const FIRE: u16 = 0x5dea;
/// `$4151` -> `$427A` — `do_updates`, which hides `$628A`, `check_button` #2,
/// call B and `$52EE` inside one outer step.
const UPDATES: u16 = 0x427a;
/// `$40DD` — `late_entry`: the frame shape that swallows both calls (fact 2).
const LATE: u16 = 0x40dd;

const SOUND_NUM: u16 = 0x6cd5;
const SOUND_CTR: u16 = 0x6cd6;
const MUTE_GATE: u16 = 0x6cd7;
const BOMBER_GATE: u16 = 0x42d5;
/// `$42DA` — the bomber-phase byte the phase band opens at the boundary.
const BOMBER_PHASE: u16 = 0x42da;
/// The effect byte the fire tail parks when it arms (`$5E72` `LDX #$01`).
const FIRE_EFFECT: u8 = 1;

/// Per-band tallies. Everything is printed; the hard ones are named in the
/// assertions rather than implied.
#[derive(Default)]
struct Band {
    seed: u32,
    /// Frame boundaries compared (the machine returned to `$40B4`).
    frames: u64,
    /// Frames that left the loop mid-flight (game over / restart): dropped, not
    /// compared — the key loop is not a `tick` frame shape.
    dropped: u64,
    /// Outer-visible `$6C5C` entries — call A. `frames - calls_a` is how many
    /// frames the `$40DD` idiom hid, which is why the tick owns the rhythm.
    calls_a: u64,
    /// The `do_updates` sightings, i.e. frames where call B could be witnessed.
    calls_b: u64,
    /// Frames that ran through `$40DD` `late_entry`.
    opaque_frames: u64,
    stepped: u64,
    frozen: u64,
    rearmed: u64,
    /// Call A entries behind a nonzero `$6CD7` …
    muted: u64,
    /// …and behind a nonzero `$42D5`.
    bomber_open: u64,
    /// The same two, counted at call B's moment (after `$628A`).
    muted_b: u64,
    bomber_open_b: u64,
    /// Frames whose two moments saw *different* gate bytes.
    gate_shift: u64,
    /// Pair writes attributed to a landing leg, by the value written — the two
    /// legs write different effect bytes, so the byte alone identifies the leg.
    para_safe: u64,
    para_free: u64,
    para_other: u64,
    fire_armed: u64,
    /// A pair write seen at a check-button sighting that is not the fire
    /// tail's `1/0` arm (`$5E74`/`$5E78`). Hard zero.
    fire_wrong_value: u64,
    /// Shots armed before call A (`$4135`) — call A then steps the fresh `1/0`.
    fire_before_a: u64,
    /// Shots armed after call B (`$415C`, `$419E`) — the pair exits the frame on
    /// step 0, which is only right because the arming came last. Arms made
    /// inside `do_updates` are invisible to a PC probe and in neither bucket.
    fire_after_b: u64,
    tail_chute: u64,
    tail_body: u64,
    tail_bomb: u64,
    tail_flier: u64,
    /// Frames in which at least one shell hit tail ran.
    tail_frames: u64,
    /// Frames where more than one ran, so their relative order is not resolved
    /// by the record deltas. Printed, never assumed away.
    multi_tail: u64,
    /// Frames in which the machine retired a record — half the OBS witness.
    retire_frames: u64,
    /// OBS disagreements licensed by a pair-writing `$5EAC` tail in the same
    /// frame (the other half of the witness, and the only one that covers the
    /// `$6018` chute leg, which retires neither the para nor the shell).
    obs_tail: u64,
    /// …of which the frame retired nothing, i.e. the retirement signature alone
    /// would have left this mismatch unlicensed (`obs_strict` below).
    obs_tail_only: u64,
    /// OBS disagreements licensed only by a retirement, with no pair-writing tail
    /// in the frame — the screen-gated (`$81`) contact routes.
    obs_retire: u64,
    /// Unlicensed disagreements, by frame shape. Hard zero.
    mm_visible: u64,
    mm_opaque: u64,
    /// Disagreements measured at call A's own exit. Hard zero.
    call_a_mismatch: u64,
    /// `$C030` read-count disagreements at call A. Hard zero.
    spkr_mismatch: u64,
    mismatch: u64,
    samples: Vec<String>,
}

impl Band {
    fn report(&self, band: &str) {
        println!(
            "[sound-wire] band={band} seed={} frames={} dropped={} calls_a={} calls_b={} opaque_frames={} \
             stepped={} frozen={} rearmed={} muted={} bomber_open={} muted_b={} bomber_open_b={} gate_shift={} \
             para_safe={} para_free={} para_other={} fire_armed={} fire_wrong_value={} fire_before_a={} fire_after_b={} \
             tail_chute={} tail_body={} tail_bomb={} tail_flier={} tail_frames={} multi_tail={} \
             retire_frames={} mismatch={} obs_tail={} (tail_only={}) obs_retire={} \
             mm_visible={} mm_opaque={} call_a_mismatch={} spkr_mismatch={}", 
            self.seed,
            self.frames,
            self.dropped,
            self.calls_a,
            self.calls_b,
            self.opaque_frames,
            self.stepped,
            self.frozen,
            self.rearmed,
            self.muted,
            self.bomber_open,
            self.muted_b,
            self.bomber_open_b,
            self.gate_shift,
            self.para_safe,
            self.para_free,
            self.para_other,
            self.fire_armed,
            self.fire_wrong_value,
            self.fire_before_a,
            self.fire_after_b,
            self.tail_chute,
            self.tail_body,
            self.tail_bomb,
            self.tail_flier,
            self.tail_frames,
            self.multi_tail,
            self.retire_frames,
            self.mismatch,
            self.obs_tail,
            self.obs_tail_only,
            self.obs_retire,
            self.mm_visible,
            self.mm_opaque,
            self.call_a_mismatch,
            self.spkr_mismatch,
        );
        for sm in &self.samples {
            println!("[sound-wire]   {sm}");
        }
    }

    fn tails(&self) -> u64 {
        self.tail_chute + self.tail_body + self.tail_bomb + self.tail_flier
    }

    fn fold(&mut self, o: &Band) {
        self.frames += o.frames;
        self.dropped += o.dropped;
        self.calls_a += o.calls_a;
        self.calls_b += o.calls_b;
        self.opaque_frames += o.opaque_frames;
        self.stepped += o.stepped;
        self.frozen += o.frozen;
        self.rearmed += o.rearmed;
        self.muted += o.muted;
        self.bomber_open += o.bomber_open;
        self.muted_b += o.muted_b;
        self.bomber_open_b += o.bomber_open_b;
        self.gate_shift += o.gate_shift;
        self.para_safe += o.para_safe;
        self.para_free += o.para_free;
        self.para_other += o.para_other;
        self.fire_armed += o.fire_armed;
        self.fire_wrong_value += o.fire_wrong_value;
        self.fire_before_a += o.fire_before_a;
        self.fire_after_b += o.fire_after_b;
        self.tail_chute += o.tail_chute;
        self.tail_body += o.tail_body;
        self.tail_bomb += o.tail_bomb;
        self.tail_flier += o.tail_flier;
        self.tail_frames += o.tail_frames;
        self.multi_tail += o.multi_tail;
        self.retire_frames += o.retire_frames;
        self.mismatch += o.mismatch;
        self.obs_retire += o.obs_retire;
        self.obs_tail += o.obs_tail;
        self.obs_tail_only += o.obs_tail_only;
        self.mm_visible += o.mm_visible;
        self.mm_opaque += o.mm_opaque;
        self.call_a_mismatch += o.call_a_mismatch;
        self.spkr_mismatch += o.spkr_mismatch;
    }
}

pub(crate) fn gates(m: &SemanticMachine) -> SoundGate {
    SoundGate {
        mute: m.peek(MUTE_GATE),
        idle_arm: m.peek(BOMBER_GATE),
    }
}

pub(crate) fn pair(m: &SemanticMachine) -> [u8; 2] {
    [m.peek(SOUND_NUM), m.peek(SOUND_CTR)]
}

/// The frame's input, read off the board rather than invented: `$416C` reads
/// `$C000` (which returns the bus key byte, strobe bit included) and `$423F`
/// reads `$C061,X` for the two paddle buttons.
pub(crate) fn gun_input(m: &SemanticMachine) -> GunInput {
    GunInput {
        keyboard: m.bus.key,
        paddle_count: 0,
        paddle_buttons: [m.bus.button[0], m.bus.button[1]],
    }
}

fn classify(band: &mut Band, tick: SoundTick) {
    match tick {
        SoundTick::Frozen { .. } => band.frozen += 1,
        SoundTick::Stepped { .. } => band.stepped += 1,
        SoundTick::Rearmed { .. } => band.rearmed += 1,
    }
}

/// The registered OBS family's frame witness, verbatim from
/// [`domain_tick_frame_tests`] `classify_frame`: `probe_hit` (a shell retired —
/// the `$688A` test retires it with its target), `target_retired` (a para or a
/// flier retired) or `bomb_retired`. Because the snapshot is adopted from RAM at
/// the frame start, `prev` *is* the machine's frame-start state, which is what
/// makes "active before, gone after" the same signature that file uses.
pub(crate) fn retire_witness(prev: &DomainSnapshot, now: &DomainSnapshot) -> bool {
    (0..SHELL_SLOTS).any(|i| prev.shells[i].is_active() && !now.shells[i].is_active())
        || (0..PARA_SLOTS).any(|i| prev.paras[i].is_active() && !now.paras[i].is_active())
        || (0..FLIER_SLOTS).any(|i| prev.fliers[i].is_active() && !now.fliers[i].is_active())
        || (0..BOMB_SLOTS).any(|i| prev.bombs[i].is_active() && !now.bombs[i].is_active())
}

/// Step one instruction (an idiom runs whole here) and remember whether the two
/// sound bytes moved, with the PC that moved them — the sample lines a red band
/// gets printed with.
fn step_log(m: &mut SemanticMachine, pair_log: &mut Vec<String>) {
    let before_pc = m.cpu.pc;
    let before = pair(m);
    m.step();
    let after = pair(m);
    if before != after {
        pair_log.push(format!(
            "${before_pc:04X}->{:04X} {before:02x?}->{after:02x?}",
            m.cpu.pc
        ));
    }
}

/// One band of natural play: one [`tick`] per machine frame, pair compared at the
/// boundary.
///
/// `bomber_phase` opens `$42DA` at the frame boundary — the byte the wave
/// progression itself writes — and nothing else. See the header for why the band
/// needs it and for what each interception point witnesses.
fn lockstep(seed: u32, frames_want: u64, bomber_phase: bool) -> Band {
    let tape = make_tape(frames_want, seed);
    let mut m = SemanticMachine::new();
    m.boot_to_title(None);

    let mut band = Band {
        seed,
        ..Band::default()
    };
    // The frame in flight: the snapshot the tick started from (the machine's own
    // frame-start state), the pair the tick produced, and the tape index.
    let mut pending: Option<(u64, DomainSnapshot, [u8; 2])> = None;
    // This frame's call-A gate, kept so the boundary can say whether the two
    // moments really differed.
    let mut gate_a: Option<SoundGate> = None;
    // Call B has run for this frame, so a later fire is an *after* fire.
    let mut call_b_done = false;
    // Frame-shape witnesses, reset at every boundary.
    let mut had_late = false;
    let mut frame_tails = 0u32;
    let mut pair_log: Vec<String> = Vec::new();
    let mut log: Vec<String> = Vec::new();
    let mut shown = 0u32;
    let mut injected = false;
    let mut restart_key = false;
    let mut idx = 0u64;

    for _ in 0..500_000_000u64 {
        let pc = m.cpu.pc;
        if pc == KEYLOOP {
            // The machine left the loop (game over) or is waiting for the
            // restart key: the frame in flight is dropped, never compared.
            if pending.take().is_some() {
                band.dropped += 1;
            }
            if !injected {
                m.key_down(b'Y');
                injected = true;
            } else if !restart_key {
                m.key_down(0xd9);
                restart_key = true;
            }
        } else if pc == MAIN {
            if restart_key {
                m.key_up();
                restart_key = false;
            }
            // ---- the frame-boundary verdict ----
            if let Some((f, prev, dom)) = pending.take() {
                let ram = pair(&m);
                let now = m.domain_snapshot();
                band.frames += 1;
                let bad = dom != ram;
                band.mismatch += u64::from(bad);
                let retired = retire_witness(&prev, &now);
                band.retire_frames += u64::from(retired);
                let tailed = frame_tails > 0;
                let witness = retired || tailed;
                if bad && tailed {
                    band.obs_tail += 1;
                    band.obs_tail_only += u64::from(!retired);
                } else if bad && retired {
                    band.obs_retire += 1;
                } else if bad && had_late {
                    band.mm_opaque += 1;
                } else if bad {
                    band.mm_visible += 1;
                }
                // Frames the retirement signature alone would not license, and
                // frames no signature licenses at all, always get a sample;
                // anything else gets two per band, enough to see what the
                // machine actually wrote.
                if bad && (!witness || !retired || shown < 2) {
                    shown += 1;
                    band.samples.push(format!(
                        "f{f} model={dom:02x?} ram={ram:02x?} gates={:02x}/{:02x} tails={frame_tails} \
                         late={had_late} tail={tailed} retired={retired} frame=[{}] pairwrites=[{}]",
                        m.peek(MUTE_GATE),
                        m.peek(BOMBER_GATE),
                        log.join(" | "),
                        pair_log.join(" , ")
                    ));
                }
            }
            band.opaque_frames += u64::from(had_late);
            gate_a = None;
            call_b_done = false;
            had_late = false;
            frame_tails = 0;
            log.clear();
            pair_log.clear();
            if idx >= frames_want {
                break;
            }
            // ---- start the next frame ----
            if let Some(ev) = tape.get(&idx) {
                apply(&mut m, ev);
            }
            if bomber_phase && idx > 40 {
                m.poke(BOMBER_PHASE, 1);
            }
            let input = gun_input(&m);
            let adopted = m.domain_snapshot();
            let mut snap = adopted.clone();
            tick(&mut snap, input);
            pending = Some((idx, adopted, snap.sound_pair));
            log.push(format!(
                "f{idx} IN ram={:02x?} dom={:02x?}",
                pair(&m),
                snap.sound_pair
            ));
            idx += 1;
        } else if pc == LATE {
            had_late = true;
        } else if pc == PARAS {
            // `$4132`: the landing legs are the only pair writers inside this
            // idiom, and the two legs write different effect bytes, so the byte
            // written identifies the leg — read off RAM, not modelled.
            let before = pair(&m);
            step_log(&mut m, &mut pair_log);
            let after = pair(&m);
            if after != before {
                log.push(format!("para{after:02x?}"));
                match after {
                    [0, 0] => band.para_safe += 1,
                    [7, 0] => band.para_free += 1,
                    _ => band.para_other += 1,
                }
            }
            continue;
        } else if pc == PLAYER {
            // `$4138`: call A, behind the gates the *previous* frame left. The
            // per-call oracle is P69a's: the player's own transition, predicted
            // from the RAM pair at entry, has to match the RAM pair at exit, and
            // `$C030` has to have moved exactly `9 · (voice != 0)` times.
            let gate = gates(&m);
            let entered = pair(&m);
            let mut predicted = entered;
            let spkr = m.bus.spkr;
            let tick = advance_sound(&mut predicted, gate);
            band.calls_a += 1;
            band.muted += u64::from(gate.mute != 0);
            band.bomber_open += u64::from(gate.idle_arm != 0);
            classify(&mut band, tick);
            gate_a = Some(gate);
            log.push(format!("A{:?}v{:02x}", gate, tick.tone()));
            step_log(&mut m, &mut pair_log);
            band.call_a_mismatch += u64::from(predicted != pair(&m));
            band.spkr_mismatch += u64::from(m.bus.spkr - spkr != tick.spkr_reads());
            if predicted != pair(&m) && shown < 4 {
                band.samples.push(format!(
                    "f{idx} callA {entered:02x?}->{:02x?} model={predicted:02x?} gate={gate:?} \
                     reads={}",
                    pair(&m),
                    m.bus.spkr - spkr
                ));
            }
            continue;
        } else if pc == SHELLS {
            // `$413B`: the three hit tails. Which one ran comes off the records
            // they kill — status `$00` for a body/bomb/flier kill, `$FF` for a
            // chute stripped to free fall — taken inside a window where nothing
            // else touches those bytes, since `$4ABE`, `$69D6` and `$628A` all
            // run outside it. Witness only: `tick` does not run these tails,
            // which is exactly the OBS family.
            let pre = snapshot(&m.bus);
            step_log(&mut m, &mut pair_log);
            let post = snapshot(&m.bus);
            let mut fired: Vec<ShellTailKind> = Vec::new();
            for i in 0..PARA_SLOTS {
                if pre.paras[i].status != 0 && post.paras[i].status == 0 {
                    fired.push(ShellTailKind::ParaBody);
                } else if (pre.paras[i].status as i8) > 0 && post.paras[i].status == 0xff {
                    fired.push(ShellTailKind::ParaChute);
                }
            }
            for i in 0..BOMB_SLOTS {
                if pre.bombs[i].status != 0 && post.bombs[i].status == 0 {
                    fired.push(ShellTailKind::Bomb);
                }
            }
            for i in 0..FLIER_SLOTS {
                if pre.fliers[i].status != 0 && post.fliers[i].status == 0 {
                    fired.push(ShellTailKind::Flier);
                }
            }
            if !fired.is_empty() {
                band.tail_frames += 1;
                frame_tails += 1;
            }
            if fired.len() > 1 {
                band.multi_tail += 1;
            }
            for kind in fired {
                log.push(format!("tail{kind:?}"));
                match kind {
                    ShellTailKind::ParaChute => band.tail_chute += 1,
                    ShellTailKind::ParaBody => band.tail_body += 1,
                    ShellTailKind::Bomb => band.tail_bomb += 1,
                    ShellTailKind::Flier => band.tail_flier += 1,
                }
            }
            continue;
        } else if pc == BUTTON || pc == FIRE || pc == UPDATES {
            // The fire tail lives inside `$5DEA`, which `check_button` reaches at
            // `$4258`. Its only pair write is the `1/0` arm, so a pair that moved
            // to `1/0` at a `check_button` or `$5DEA` sighting is an arming, and
            // `call_b_done` says which side of call B it landed on.
            let before = pair(&m);
            step_log(&mut m, &mut pair_log);
            let after = pair(&m);
            if pc != UPDATES && before != after {
                band.fire_armed += 1;
                if call_b_done {
                    band.fire_after_b += 1;
                } else {
                    band.fire_before_a += 1;
                }
                band.fire_wrong_value += u64::from(after != [FIRE_EFFECT, 0]);
                log.push(format!(
                    "fire{}{:02x?}->{:02x?}",
                    if call_b_done { "B" } else { "A" },
                    before,
                    after
                ));
            }
            if pc == UPDATES {
                // The step just taken ran `$628A` -> `check_button` #2 -> `$6C5C`
                // -> `$52EE`, so call B has already happened and the gate bytes
                // still hold what it used: `$6CD7` was last written at `$413E`,
                // `$42D5` here at `$628A`, and `$52EE` reaches neither.
                let gate_b = gates(&m);
                band.calls_b += 1;
                band.muted_b += u64::from(gate_b.mute != 0);
                band.bomber_open_b += u64::from(gate_b.idle_arm != 0);
                if matches!(gate_a, Some(a) if a != gate_b) {
                    band.gate_shift += 1;
                }
                call_b_done = true;
                log.push(format!(
                    "B{:?}g={:02x}/{:02x}",
                    gate_b, gate_b.mute, gate_b.idle_arm
                ));
            }
            continue;
        }
        step_log(&mut m, &mut pair_log);
    }
    band
}

/// The eight tapes every band runs on, `domain_sound_tests`' seed first.
const SEEDS: [u32; 8] = [987_654, 1, 2, 3, 5, 7, 11, 13];
const BAND_FRAMES: u64 = 2_000;

/// The per-band hard claims, applied to a finished band. `min_frames` keeps a
/// band that stalled out (game over, a machine that never returns to `$40B4`)
/// from passing on an empty comparison set.
fn assert_band(band: &Band, label: &str, min_frames: u64) {
    let seed = band.seed;
    assert!(
        band.frames >= min_frames,
        "{label} seed {seed}: the band only compared {} frames, too short to test anything",
        band.frames
    );
    assert_eq!(
        band.call_a_mismatch, 0,
        "{label} seed {seed}: {} calls where the player's own transition disagreed with RAM at \
         call A's exit",
        band.call_a_mismatch
    );
    assert_eq!(
        band.spkr_mismatch, 0,
        "{label} seed {seed}: {} calls whose $C030 read count disagreed with the tick's nine",
        band.spkr_mismatch
    );
    assert_eq!(
        band.fire_wrong_value, 0,
        "{label} seed {seed}: {} pair writes at a check-button sighting were not the fire tail's 1/0",
        band.fire_wrong_value
    );
    assert_eq!(
        band.mm_visible, 0,
        "{label} seed {seed}: {} ordinary frames whose frame-end pair disagreed with RAM with no \
         tail and no retirement to license it",
        band.mm_visible
    );
    assert_eq!(
        band.mm_opaque, 0,
        "{label} seed {seed}: {} late-entry frames whose frame-end pair disagreed with RAM with no \
         tail and no retirement to license it",
        band.mm_opaque
    );
}

/// The eight tapes with the bomber phase open — the band with teeth.
///
/// Hard, per tape: the tick's `sound_pair` agrees with RAM byte for byte on every
/// frame that carried neither a pair-writing `$5EAC` tail nor a retirement, the
/// player's own transition agrees at call A's exit, and `$C030` moved exactly
/// `9 · (voice != 0)` times per call (nine, not ten — `sound.rs::spkr_reads`).
///
/// Hard, across the sweep, because a band that never armed anything would prove
/// nothing: at least one fire arming, one shell tail, one retirement, one call
/// behind each open gate, and at least one frame where the two call moments saw
/// different gates. A zero here is a failure, not an observation. The landing
/// legs are **not** among these: with `$42DA` held open the `$441C` drop gate
/// refuses paras, so no para lands anywhere on a phase band (`para_safe=para_free=0`
/// over all 15 962 frames). The legs are the tape band's job, and it has them.
#[test]
fn the_wired_pair_locksteps_across_the_eight_seed_sweep() {
    let mut bands = Vec::new();
    for seed in SEEDS {
        let band = lockstep(seed, BAND_FRAMES, true);
        band.report("phase");
        bands.push(band);
    }
    let mut totals = Band::default();
    for band in &bands {
        assert_band(band, "phase", BAND_FRAMES - 500);
        totals.fold(band);
    }
    totals.report("phase-total");
    let started: u64 = bands.iter().map(|b| b.frames + b.dropped).sum();
    println!(
        "[sound-wire] phase sweep: rhythm {} frames compared over {} started, call A sighted {} \
         times, call B {} times, {} frames ran through $40DD; mismatches {} = {} tail-licensed + {} \
         retire-licensed + {} unlicensed; the retirement signature alone would have left {} of them \
         unlicensed",
        totals.frames,
        started,
        totals.calls_a,
        totals.calls_b,
        totals.opaque_frames,
        totals.mismatch,
        totals.obs_tail,
        totals.obs_retire,
        totals.mm_visible + totals.mm_opaque,
        totals.obs_tail_only,
    );
    assert!(
        totals.fire_armed > 0,
        "the fire tail never armed the pair, so its idle-or-effect-1 condition was never exercised"
    );
    assert!(
        totals.tails() > 0,
        "no shell tail ran, so 3/4/6/8 was never exercised"
    );
    assert!(
        totals.retire_frames > 0,
        "no record was ever retired, so the OBS family licensed nothing and the band is vacuous"
    );
    assert!(
        totals.muted > 0 || totals.muted_b > 0,
        "the mute gate never opened, so its branch was never exercised by the game itself"
    );
    assert!(
        totals.bomber_open > 0 || totals.bomber_open_b > 0,
        "the bomber gate never opened, so the re-arm to row 9 was never exercised by the game itself"
    );
    assert!(
        totals.gate_shift > 0,
        "the two call moments never saw different gates across {} frames: the band has no teeth on \
         the one-frame phase the machine actually runs",
        totals.frames
    );
}

/// The same eight tapes with no poke at all — the negative half, and the band
/// where the pair's writers run.
///
/// With no bomber phase both gates stay `$00`, so the tick never has to choose the
/// mute buzz or the re-arm, and the wiring still has to hold — while all three
/// writers are exercised: both landing legs (63 `0/0` and 15 `7/0` across the
/// eight tapes), all three hit tails, and 1308 fire armings. Hard across the
/// sweep: one leg of each kind, one arming, one tail, one retirement.
/// `gate_shift`, `muted` and `bomber_open` come out zero and are printed as such:
/// that is *why* the band above is the one with teeth on the phase, and it is
/// reported rather than asserted away.
#[test]
fn the_wired_pair_locksteps_on_a_pure_tape_band() {
    let mut bands = Vec::new();
    for seed in SEEDS {
        let band = lockstep(seed, BAND_FRAMES, false);
        band.report("tape");
        bands.push(band);
    }
    let mut totals = Band::default();
    for band in &bands {
        assert_band(band, "tape", BAND_FRAMES - 500);
        totals.fold(band);
    }
    totals.report("tape-total");
    println!(
        "[sound-wire] tape band: gate_shift={} muted={} bomber_open={} over {} frames; {} shots armed \
         the pair, of which {} landed after call B",
        totals.gate_shift, totals.muted, totals.bomber_open, totals.frames, totals.fire_armed, totals.fire_after_b
    );
    assert!(
        totals.fire_armed > 0,
        "no shot armed the pair even on a pure tape band, which would mean the harness is not \
         watching the fire tail at all"
    );
    assert!(
        totals.para_free > 0,
        "no free-fall leg ran on {} tape frames, so the 7/0 wiring was never exercised",
        totals.frames
    );
    assert!(
        totals.para_safe > 0,
        "no chute landing ran on {} tape frames, so the 0/0 wiring was never exercised",
        totals.frames
    );
    assert!(
        totals.tails() > 0,
        "no shell tail ran on a tape band either, so 3/4/6/8 was never exercised"
    );
    assert!(
        totals.retire_frames > 0,
        "no record was ever retired on a natural tape either, so the OBS family licensed nothing \
         and the band is vacuous"
    );
}

/// The ordering fact the wiring turned on: `check_button` is called at `$4135`,
/// `$427D` and `$415C`, and only the first is ahead of call B. A shot made at
/// `$415C` (or by the keyboard at `$419E`) arms `1/0` **after** call B has
/// stepped the pair, so the frame ends on step 0.
///
/// Both sides of that boundary have to actually happen for the model to be tested
/// on it, so this asserts a positive count on each. Applying every fire tail
/// before call B — the natural first guess — offsets the step byte by one for the
/// rest of a run and put ~570 of 2000 boundary frames red on seed 987654; the
/// counter pair below is what keeps that from coming back.
#[test]
fn fire_can_arm_the_pair_after_the_second_call() {
    let mut bands = Vec::new();
    for seed in [987_654, 1] {
        let band = lockstep(seed, 1_000, true);
        band.report("phase-order");
        bands.push(band);
    }
    let mut totals = Band::default();
    for band in &bands {
        assert_band(band, "phase-order", 500);
        totals.fold(band);
    }
    println!(
        "[sound-wire] arming sides: before call A = {}, after call B = {} over {} frames",
        totals.fire_before_a, totals.fire_after_b, totals.frames
    );
    assert!(
        totals.fire_before_a > 0,
        "no shot landed ahead of call A, so the pre-call arming path was never exercised"
    );
    assert!(
        totals.fire_after_b > 0,
        "no shot landed behind call B, so the frame's last-writer ordering was never exercised"
    );
}
