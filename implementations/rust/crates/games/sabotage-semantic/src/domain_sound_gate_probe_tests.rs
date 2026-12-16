//! D5 follow-up: **directed perturbation** of the sound pair, so every branch of
//! the player `$6C5C` is *forced* at the frame boundary instead of being waited for.
//!
//! **The debt this closes.** [`domain_sound_wiring_tests`] runs the pair through
//! natural play and reports which branches the game itself reached (`stepped` /
//! `frozen` / `rearmed`, `muted` / `bomber_open`). That is coverage by accident: a
//! branch the eight seeds never happen to combine stays untested, and nothing in
//! that file goes red if the combination never shows up. This file parks a chosen
//! `[$6CD5, $6CD6]` at the frame boundary every frame and requires each branch to
//! be reached a declared number of times.
//!
//! **Only the pair is poked — the gates are waited for, never written.**
//! `$6CD7` (mute) and `$42D5` (idle-arm) are recomputed from the world records
//! every frame (`$69D6` recounts live bombs into `$6CD7`, `$628A` recounts
//! `status >= 6` fliers into `$42D5`), and the domain recounts the same records
//! inside [`tick`]. A byte-level poke of either gate would therefore be a poke of
//! *one* side's past: it survives to call A on both sides (nothing rewrites them
//! ahead of `$4138`, which [`gate_never_moves_before_the_first_call`] turns into a
//! claim) but the two call-B gates would then be recomputed from a world that no
//! longer matches the byte — a harness artefact wearing a differential's clothes.
//! So a target declares which **honest** gate state it needs ([`GateNeed`]) and
//! only fires on a frame that already has it. The price is that some combinations
//! need luck (a falling bomb *and* a bomber on screen), which is exactly what the
//! per-target floors in [`TARGETS`] refuse to forgive: if the band never provides
//! the state, the test fails rather than quietly narrowing itself. What *is*
//! poked is `$6CD5:$6CD6` — pure state with a single reader, adopted identically
//! by both sides at the boundary.
//!
//! **Effects `$0A..=$7F` are deliberately never poked.** The pointer fetch at
//! `$6CA6` (`ASL A` / `TAX`, no range check) walks off the ten-entry table at
//! `$6D78` for those, and the byte behind the resulting pointer sits in the
//! erased-code image — a reconstruction artefact, not a machine fact, exactly as
//! [`sabotage_domain::sound_tone`] documents. `domain_sound_tests` pins the
//! pointer *arithmetic* for that gap instead. Everything poked here is a value a
//! writer in the game can arm (`1`, `3`, `6`, `9`), the idle marker `$FF`, or
//! another member of the idle *class* (`$80`, `$81`) that the `$6C7E` `BPL` test
//! treats identically and that natural play never produces.
//!
//! **Each target is a transcription of the listing, and the machine is the
//! referee.** `want_pair` / `want_reads` are written out by hand from the branch
//! map in [`sabotage_domain::advance_sound`] (`$6C6A`/`$6C6F` mute, `$6C7E`/`$6C83`
//! idle class, `$6C88-$6C8A` re-arm, `$6C8D-$6CB7` step), never computed from the
//! model. At call A the test then compares three things against each other: the
//! transcription, the model's own verdict, and the machine's RAM pair plus its
//! `$C030` read count. A row byte I mis-transcribed goes red on the machine; a
//! model that agrees with the machine but not with my reading of the listing goes
//! red on the transcription.
//!
//! **What this does *not* do.** It does not test the natural rhythm — forcing the
//! pair every frame erases the arming/tail sequence that file pins, and the three
//! pair writers ahead of call A (the two `$4ABE` landing legs and the `$5DEA` fire
//! arm) are still free to overwrite a poke; those frames are counted
//! (`clobber_para_free` / `clobber_para_safe` / `clobber_fire_arm`) and excluded
//! from the branch claims, never reinterpreted. The `$5EAC` hit tails and the
//! screen-gated (`$81`) contact routes are still outside `tick`, so a frame-end
//! mismatch is licensed by exactly the same two witnesses as there
//! ([`retire_witness`] or a pair write inside the `$5EAC` window) and anything
//! else is hard. And the bomber-phase poke (`$42DA`) is inherited from that file
//! unchanged: its keys and paddles never complete a wave, and the wave-progress
//! block at `$4113` is what arms the bomber wave that opens the gates at all.

use crate::domain_gate_forensics_tests::{apply, make_tape};
use crate::domain_sound_wiring_tests::{gates, gun_input, pair, retire_witness};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::{advance_sound, tick, DomainSnapshot, SoundGate, SoundTick};

/// `$4138` — call A, the only player entry a PC probe can see.
const PLAYER: u16 = 0x6c5c;
/// `$4132` — the para frame step: a pair writer *ahead* of call A.
const PARAS: u16 = 0x4abe;
/// `$4135` / `$415C` — `check_button`, which can reach the fire arm early.
const BUTTON: u16 = 0x423f;
/// `$413B` — the shell frame, whose hit tails are outside `tick`.
const SHELLS: u16 = 0x5eac;
/// `$419E` — the keyboard fire, after call B.
const FIRE: u16 = 0x5dea;
/// `$4151` -> `$427A` — `do_updates`, which hides call B inside one outer step.
const UPDATES: u16 = 0x427a;
/// `$40DD` — `late_entry`, the frame shape that swallows both calls.
const LATE: u16 = 0x40dd;

const SOUND_EFFECT: u16 = 0x6cd5;
const SOUND_STEP: u16 = 0x6cd6;
/// `$42DA` — the bomber-phase byte, poked exactly as the wiring band does.
const BOMBER_PHASE: u16 = 0x42da;
/// The bomber wave's **drop budget** `$42DB` — the byte the release condition reads. The
/// machine reaches its bomber reset at `$40C9` only when `$42DA != 0` **and** this byte has
/// run down to zero (【P129a】), so a latch that never releases is a statement about `$42DB`.
/// The domain exports the same byte as `DomainSnapshot::bomb_drop_counter`, so every boundary
/// in these rides already diffs it; nothing here is a private reading.
const BOMB_DROP_BUDGET: u16 = 0x42db;
/// Difficulty `$42E0` — the byte the late entry at `$40DD` raises, and `$40DD` is reached only
/// **through** the bomber reset at `$40C9` (【P129a】). So this byte reports whether a ride ever
/// spent a wave: a ride that never empties `$42DB` never raises the difficulty either, and
/// every shape it pins is then a shape of one single difficulty level.
const DIFFICULTY_BYTE: u16 = 0x42e0;
/// ★【P133a】The ceiling `$42E0` cannot pass: `$40D9` reads the difficulty and **returns before**
/// the increment once it sits at the last entry of the two threshold tables, so the ladder the
/// bomber reset climbs stops at index 5 of [`sabotage_domain::rules::PARA_THRESHOLDS`] rather than
/// running off the end of either table. Taken from the domain's own table length rather than
/// retyped, so a table that gains an entry moves this ceiling with it.
const DIFFICULTY_CEILING: u8 = sabotage_domain::rules::PARA_THRESHOLDS.len() as u8 - 1;
/// The frame head's **delay gate** `$42D9` (【P131a】): a nonzero value decrements and sends the
/// frame straight to the update group, so the bomber gate at `$40BF` — and with it the reset at
/// `$40C9` — is not even looked at. Together with [`BOMB_DROP_BUDGET`] this is the second of the
/// two inputs that decide whether a release is possible, and until now no band read it at all.
const DELAY_COUNTER: u16 = 0x42d9;
/// 【P132a】The **runtime copies** of the two difficulty tables: `$42ED` carries the paratrooper
/// drop threshold, `$42EE` the flier-create one, and the late entry loads both from the ROM
/// tables at `$440D` / `$4413` at the *new* difficulty. They are what a raised difficulty leaves
/// behind where the harness cannot reach, so a ride that finally rises reads them to say which
/// table entry the board actually loaded.
const PARA_DROP_THRESHOLD: u16 = 0x42ed;
/// 【P132a】See [`PARA_DROP_THRESHOLD`].
const FLIER_CREATE_THRESHOLD: u16 = 0x42ee;
/// The idle marker the rollover parks (`$6C9D-$6C9F`).
const IDLE: u8 = 0xff;
/// [`sabotage_domain::SOUND_BOMBER_ROAR`], spelled out here so the transcription
/// in [`TARGETS`] cannot borrow the model's constant by accident.
const ROAR: u8 = 9;

/// The honest gate state a target waits for. `mute` is `$6CD7` (live bomb count),
/// `idle_arm` is `$42D5` (live bomber count).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GateNeed {
    /// `$6CD7 != 0`: the mute gate is closed over everything but effect `6`.
    Muted,
    /// Both gates open — the pair is idle-class, the re-arm *wants* to fire, and
    /// the mute test has to win. Only reachable while a bomber wave is dropping.
    MutedWithBomber,
    /// `$6CD7 == 0`: the stepping leg is live.
    Quiet,
    /// `$6CD7 == 0` and `$42D5 != 0`: an idle pair gets re-armed with row 9.
    QuietWithBomber,
    /// Both gates shut: an idle pair must refuse to arm at all.
    BothShut,
}

fn holds(need: GateNeed, gate: SoundGate) -> bool {
    match need {
        GateNeed::Muted => gate.mute != 0,
        GateNeed::MutedWithBomber => gate.mute != 0 && gate.idle_arm != 0,
        GateNeed::Quiet => gate.mute == 0,
        GateNeed::QuietWithBomber => gate.mute == 0 && gate.idle_arm != 0,
        GateNeed::BothShut => gate.mute == 0 && gate.idle_arm == 0,
    }
}

/// One forced frame: a pair to park, the gate state it needs, and what the
/// listing says the machine must then show at call A's exit.
#[derive(Clone, Copy, Debug)]
struct Target {
    name: &'static str,
    need: GateNeed,
    /// what to store into `[$6CD5, $6CD6]` at the frame boundary.
    poke: [u8; 2],
    /// the pair the machine must hold when `$6CCE` pulls the registers back.
    want_pair: [u8; 2],
    /// how many times the call must have read `$C030` (nine per period batch,
    /// zero exactly when the `$79` delay byte came out zero).
    want_reads: u64,
    /// whether `$6CD5:$6CD6` moved at all — the branch's own signature, kept
    /// separate from the pair value so `Frozen { tone: 5 }` and
    /// `Frozen { tone: 0 }` cannot be confused by a pair that happens to be idle.
    want_moved: bool,
    /// minimum times the sweep must get to fire this target.
    floor: u64,
    /// why natural play does not hand this to the wiring band.
    why: &'static str,
}

/// The ten branches/branch-orderings the pair can be forced into.
///
/// Row bytes come from `$6CD8-$6D77` as pinned by `domain_sound_tests`: row `3`
/// starts `$08,$08,...`, row `4` starts `$01,$01,$04,...`, row `6` starts
/// `$01,$06,...`, and row `9` (the roar) is `$01,$01,$00,$04,$04,$00,$01,$01,$01,
/// $00,$02,$02,$00,$01,$01,$00` — so `row9[$02]` and `row9[$0F]` are silent while
/// `row9[$00]` is not, which is what gives the two re-arm targets *opposite* read
/// counts.
const N_TARGETS: usize = 10;
#[rustfmt::skip]
const TARGETS: [Target; N_TARGETS] = [
    Target {
        name: "mute-buzz-steps-nothing",
        need: GateNeed::Muted,
        poke: [3, 0x00],
        want_pair: [3, 0x00],
        want_reads: 9,
        want_moved: false,
        floor: 20,
        why: "a live effect behind the mute gate: $6C6A/$6C6F buzzes $79=$05 nine times and leaves both bytes alone",
    },
    Target {
        name: "detonation-passes-the-mute-gate",
        need: GateNeed::Muted,
        poke: [6, 0x00],
        want_pair: [6, 0x01],
        want_reads: 9,
        want_moved: true,
        floor: 20,
        why: "effect 6 is the detonation the gate mutes *for* ($6C6F CMP #$06 / BEQ $6C8D): it must step while row 3 freezes",
    },
    Target {
        name: "mute-is-tested-before-the-idle-class",
        need: GateNeed::Muted,
        poke: [IDLE, 0x07],
        want_pair: [IDLE, 0x07],
        want_reads: 9,
        want_moved: false,
        floor: 20,
        why: "nine reads on an idle pair is only right if $6C6A runs ahead of $6C7E; the idle leg alone would read $C030 never",
    },
    Target {
        name: "mute-outranks-the-re-arm",
        need: GateNeed::MutedWithBomber,
        poke: [IDLE, 0x07],
        want_pair: [IDLE, 0x07],
        want_reads: 9,
        want_moved: false,
        floor: 1,
        why: "with $42D5 open the same poke must NOT become [09,08]: the mute gate is tested first. Needs a bomb falling while a bomber is alive",
    },
    Target {
        name: "an-idle-pair-refuses-to-arm",
        need: GateNeed::BothShut,
        poke: [IDLE, 0x00],
        want_pair: [IDLE, 0x00],
        want_reads: 0,
        want_moved: false,
        floor: 20,
        why: "the re-arm refusal proper: $6C7E/$6C83 leave $79=0, so nine periods run without one $C030 read",
    },
    Target {
        name: "the-idle-class-is-bit7-not-the-literal-ff",
        need: GateNeed::BothShut,
        poke: [0x81, 0x03],
        want_pair: [0x81, 0x03],
        want_reads: 0,
        want_moved: false,
        floor: 5,
        why: "no writer in the game ever parks $81; only a $BPL test behaves the same as $FF, and the pointer table has a row for 3",
    },
    Target {
        name: "the-re-arm-sounds-row-9-not-the-row-of-the-idle-byte",
        need: GateNeed::QuietWithBomber,
        poke: [IDLE, 0x02],
        want_pair: [ROAR, 0x03],
        want_reads: 0,
        want_moved: true,
        floor: 5,
        why: "$6C93 reloads $6CD5 after the $6C88-$6C8A store, so the tone is row9[$02]=$00 (silent, 0 reads); row 0 would give $08 and 9 reads",
    },
    Target {
        name: "a-re-arm-on-the-last-step-parks-row-9-but-still-sounds-it",
        need: GateNeed::QuietWithBomber,
        poke: [0x80, 0x0F],
        want_pair: [IDLE, 0x00],
        want_reads: 0,
        want_moved: true,
        floor: 1,
        why: "the reload precedes the rollover store, so [$80,$0F] with the gate open exits [FF,00] having sounded row9[$0F]=$00",
    },
    Target {
        name: "the-step-counter-is-masked-to-its-low-nibble",
        need: GateNeed::Quiet,
        poke: [4, 0x10],
        want_pair: [4, 0x11],
        want_reads: 9,
        want_moved: true,
        floor: 20,
        why: "$6C90 AND #$0F is invisible to natural play, which never leaves a row past $0F: $10 must sound row4[$00]=$01 (9 reads) and exit $11, not roll over",
    },
    Target {
        name: "the-mute-gate-holds-for-a-non-ff-idle-byte",
        need: GateNeed::Muted,
        poke: [0x81, 0x03],
        want_pair: [0x81, 0x03],
        want_reads: 9,
        want_moved: false,
        floor: 5,
        why: "the same byte as target 6 behind the mute gate: 9 reads, not 0 — the two gates are tested in order and only one of them looks at the byte",
    },
];

/// One band's tallies. The `wrong_*` / `*_off` counters are the branch verdicts;
/// the `clobber_*` / `gate_moved_*` counters are the forcing method's own health.
#[derive(Default)]
struct Probe {
    seed: u32,
    frames: u64,
    dropped: u64,
    late_frames: u64,
    /// frames where no target's precondition was met, so nothing was poked.
    no_target: u64,
    /// frames where a poke was parked.
    poked: u64,
    /// ... and survived to `$6C5C` unchanged, gate included.
    applied: u64,
    /// ... but the pair reached call A holding one of the three pre-call writers.
    clobber_para_free: u64,
    clobber_para_safe: u64,
    clobber_fire_arm: u64,
    /// A pre-call-A pair write sighted at `$4ABE` (a landing leg) or at
    /// `$423F`/`$5DEA` (the fire arm). These two sightings are what licenses the
    /// value-based attribution in the clobber match below.
    pre_writer_para: u64,
    pre_writer_fire: u64,
    /// A clobber whose value named a writer the band did not sight ahead of call
    /// A — i.e. a pair writer outside the known three. Hard zero.
    clobber_unattributed: u64,
    /// `do_updates` sightings, i.e. frames where call B could be witnessed.
    calls_b: u64,
    /// ... or some other value. Hard zero unless the frame ran through `$40DD`.
    clobber_other: u64,
    clobber_other_late: u64,
    /// `$6CD7`/`$42D5` had moved between `$40B4` and `$4138`.
    gate_moved: u64,
    gate_moved_late: u64,
    /// call A was parked but never sighted in that frame.
    call_a_unseen: u64,
    hits: [u64; N_TARGETS],
    /// the machine disagreed with the transcription. Hard zero.
    wrong_pair: u64,
    wrong_reads: u64,
    wrong_moved: u64,
    /// the model disagreed with the machine, or with the transcription, or picked
    /// a branch whose pair does not move when the listing says it moves.
    model_pair_off: u64,
    model_reads_off: u64,
    model_want_off: u64,
    model_shape_off: u64,
    /// SoundTick shape across the applied frames, for the coverage story.
    frozen: u64,
    stepped: u64,
    rearmed: u64,
    /// frame-end pair disagreements with RAM, by witness.
    mismatch: u64,
    obs_tail: u64,
    obs_retire: u64,
    mm_visible: u64,
    samples: Vec<String>,
}

impl Probe {
    fn fold(&mut self, o: &Probe) {
        self.frames += o.frames;
        self.dropped += o.dropped;
        self.late_frames += o.late_frames;
        self.no_target += o.no_target;
        self.poked += o.poked;
        self.applied += o.applied;
        self.clobber_para_free += o.clobber_para_free;
        self.clobber_para_safe += o.clobber_para_safe;
        self.clobber_fire_arm += o.clobber_fire_arm;
        self.pre_writer_para += o.pre_writer_para;
        self.pre_writer_fire += o.pre_writer_fire;
        self.clobber_unattributed += o.clobber_unattributed;
        self.calls_b += o.calls_b;
        self.clobber_other += o.clobber_other;
        self.clobber_other_late += o.clobber_other_late;
        self.gate_moved += o.gate_moved;
        self.gate_moved_late += o.gate_moved_late;
        self.call_a_unseen += o.call_a_unseen;
        for (mine, theirs) in self.hits.iter_mut().zip(&o.hits) {
            *mine += theirs;
        }
        self.wrong_pair += o.wrong_pair;
        self.wrong_reads += o.wrong_reads;
        self.wrong_moved += o.wrong_moved;
        self.model_pair_off += o.model_pair_off;
        self.model_reads_off += o.model_reads_off;
        self.model_want_off += o.model_want_off;
        self.model_shape_off += o.model_shape_off;
        self.frozen += o.frozen;
        self.stepped += o.stepped;
        self.rearmed += o.rearmed;
        self.mismatch += o.mismatch;
        self.obs_tail += o.obs_tail;
        self.obs_retire += o.obs_retire;
        self.mm_visible += o.mm_visible;
    }

    fn report(&self, band: &str) {
        println!(
            "[sound-probe] band={band} seed={} frames={} dropped={} late={} no_target={} poked={} applied={} \
             clobber(para_free/para_safe/fire/other/other_late)={}/{}/{}/{}/{} gate_moved={}/{} unseen_call_a={} \
             calls_b={} pre_writer(para/fire)={}/{} unattributed={} \
             shape(frozen/stepped/rearmed)={}/{}/{} frame_end(mismatch={} tail={} retire={} unlicensed={})",
            self.seed,
            self.frames,
            self.dropped,
            self.late_frames,
            self.no_target,
            self.poked,
            self.applied,
            self.clobber_para_free,
            self.clobber_para_safe,
            self.clobber_fire_arm,
            self.clobber_other,
            self.clobber_other_late,
            self.gate_moved,
            self.gate_moved_late,
            self.call_a_unseen,
            self.calls_b,
            self.pre_writer_para,
            self.pre_writer_fire,
            self.clobber_unattributed,
            self.frozen,
            self.stepped,
            self.rearmed,
            self.mismatch,
            self.obs_tail,
            self.obs_retire,
            self.mm_visible,
        );
        for (i, t) in TARGETS.iter().enumerate() {
            println!(
                "[sound-probe]   {:<50} hits={:<5} {}",
                t.name, self.hits[i], t.why
            );
        }
        for sm in &self.samples {
            println!("[sound-probe]   ! {sm}");
        }
    }

    /// The hard claims, per band.
    fn assert_band(&self, label: &str, min_frames: u64) {
        let seed = self.seed;
        assert!(
            self.frames >= min_frames,
            "{label} seed {seed}: only {} frames compared, too short to force anything",
            self.frames
        );
        assert_eq!(
            self.wrong_pair, 0,
            "{label} seed {seed}: {} forced calls whose exit pair disagreed with the transcription of the branch map",
            self.wrong_pair
        );
        assert_eq!(
            self.wrong_reads, 0,
            "{label} seed {seed}: {} forced calls whose $C030 read count disagreed with the transcription",
            self.wrong_reads
        );
        assert_eq!(
            self.wrong_moved, 0,
            "{label} seed {seed}: {} forced calls whose pair moved when the listing says the branch freezes, or the other way round",
            self.wrong_moved
        );
        assert_eq!(
            self.model_pair_off, 0,
            "{label} seed {seed}: {} forced calls where advance_sound's pair disagreed with RAM at call A's exit",
            self.model_pair_off
        );
        assert_eq!(
            self.model_reads_off, 0,
            "{label} seed {seed}: {} forced calls where the model's $C030 count disagreed with the machine's",
            self.model_reads_off
        );
        assert_eq!(
            self.model_want_off, 0,
            "{label} seed {seed}: {} forced calls where the model agreed with neither the machine nor the transcription",
            self.model_want_off
        );
        assert_eq!(
            self.model_shape_off, 0,
            "{label} seed {seed}: {} forced calls where the model's frozen/stepped shape disagreed with the transcription",
            self.model_shape_off
        );
        assert_eq!(
            self.gate_moved, 0,
            "{label} seed {seed}: {} frames where $6CD7 or $42D5 had already moved by the time call A read them, on a frame that never sighted $40DD",
            self.gate_moved
        );
        assert_eq!(
            self.clobber_other, 0,
            "{label} seed {seed}: {} pokes that reached call A holding something other than the two landing legs' or the fire arm's value, without $40DD to explain it",
            self.clobber_other
        );
        assert_eq!(
            self.clobber_unattributed, 0,
            "{label} seed {seed}: {} clobbers whose stored pair named a writer the band never sighted \
             ahead of call A, so there is a fourth pre-call writer this file does not know about",
            self.clobber_unattributed
        );
        assert_eq!(
            self.mm_visible, 0,
            "{label} seed {seed}: {} forced frames whose frame-end pair disagreed with RAM with no tail and no retirement to license it",
            self.mm_visible
        );
    }
}

/// Park one target's pair at the boundary, run the frame, grade call A.
///
/// `bomber_phase` is the wiring band's poke, unchanged: [`make_tape`]'s keys and
/// paddles never complete a wave, and the wave-progress block at `$4113` is what
/// arms the bomber wave - without it neither gate ever opens, no target that needs
/// a gate can fire, and the para landing legs get to run (they are refused while a
/// bomber wave is live). The two bands therefore cover different halves of the
/// clobber attribution, which is why the lifetime test runs both.
fn probe(seed: u32, frames_want: u64, bomber_phase: bool) -> Probe {
    let tape = make_tape(frames_want, seed);
    let mut m = SemanticMachine::new();
    m.boot_to_title(None);

    let mut p = Probe {
        seed,
        ..Probe::default()
    };
    let mut pending: Option<(u64, DomainSnapshot, [u8; 2])> = None;
    // This frame's parked target, and the gate state it was chosen for.
    let mut target: Option<usize> = None;
    let mut frame_gate = SoundGate::default();
    let mut had_late = false;
    let mut frame_tails = 0u32;
    // Which writers ahead of call A actually ran this frame: attribution by
    // sighting, not by guessing from the value.
    let mut frame_para_wrote = false;
    let mut frame_fire_wrote = false;
    let mut injected = false;
    let mut restart_key = false;
    let mut idx = 0u64;

    for _ in 0..500_000_000u64 {
        let pc = m.cpu.pc;
        if pc == KEYLOOP {
            if pending.take().is_some() {
                p.dropped += 1;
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
            if let Some((f, prev, dom)) = pending.take() {
                let ram = pair(&m);
                let now = m.domain_snapshot();
                p.frames += 1;
                let bad = dom != ram;
                p.mismatch += u64::from(bad);
                let retired = retire_witness(&prev, &now);
                if bad && frame_tails > 0 {
                    p.obs_tail += 1;
                } else if bad && retired {
                    p.obs_retire += 1;
                } else if bad {
                    p.mm_visible += 1;
                    if p.samples.len() < 8 {
                        p.samples.push(format!(
                            "f{f} frame_end model={dom:02x?} ram={ram:02x?} gates={:02x}/{:02x} tails={frame_tails} late={had_late} retired={retired}",
                            now.active_bomb_count, now.active_bomber_count
                        ));
                    }
                }
            }
            p.late_frames += u64::from(had_late);
            target = None;
            had_late = false;
            frame_tails = 0;
            frame_para_wrote = false;
            frame_fire_wrote = false;
            if idx >= frames_want {
                break;
            }
            if let Some(ev) = tape.get(&idx) {
                apply(&mut m, ev);
            }
            if bomber_phase && idx > 40 {
                m.poke(BOMBER_PHASE, 1);
            }
            // Choose a target for the gates the machine honestly holds right now,
            // rotating the start index so no target starves behind an earlier one.
            frame_gate = gates(&m);
            let start = (idx as usize) % N_TARGETS;
            let pick = (0..N_TARGETS)
                .map(|k| (start + k) % N_TARGETS)
                .find(|&i| holds(TARGETS[i].need, frame_gate));
            if let Some(i) = pick {
                m.poke(SOUND_EFFECT, TARGETS[i].poke[0]);
                m.poke(SOUND_STEP, TARGETS[i].poke[1]);
                target = Some(i);
                p.poked += 1;
            } else {
                p.no_target += 1;
            }
            let input = gun_input(&m);
            let adopted = m.domain_snapshot();
            let mut snap = adopted.clone();
            tick(&mut snap, input);
            pending = Some((idx, adopted, snap.sound_pair));
            idx += 1;
        } else if pc == LATE {
            had_late = true;
        } else if pc == PLAYER {
            let gate = gates(&m);
            let entered = pair(&m);
            let spkr = m.bus.spkr;
            let mut predicted = entered;
            let verdict = advance_sound(&mut predicted, gate);
            m.step();
            let exit = pair(&m);
            let reads = m.bus.spkr - spkr;
            if let Some(i) = target.take() {
                let t = &TARGETS[i];
                if gate != frame_gate {
                    // The forcing method's own limit, reported rather than
                    // argued away: on this frame the gate the target was chosen
                    // for was gone before call A.
                    if had_late {
                        p.gate_moved_late += 1;
                    } else {
                        p.gate_moved += 1;
                    }
                    if p.samples.len() < 8 {
                        p.samples.push(format!(
                            "f{idx} {} gate_moved {frame_gate:?}->{gate:?} pair={entered:02x?}->{exit:02x?}",
                            t.name
                        ));
                    }
                } else if entered != t.poke {
                    // A pre-call writer got there first. Which one is decided by
                    // the value it stored, not by guesswork.
                    match entered {
                        [7, 0] => {
                            p.clobber_para_free += 1;
                            p.clobber_unattributed += u64::from(!frame_para_wrote);
                        }
                        [0, 0] => {
                            p.clobber_para_safe += 1;
                            p.clobber_unattributed += u64::from(!frame_para_wrote);
                        }
                        [1, 0] => {
                            p.clobber_fire_arm += 1;
                            p.clobber_unattributed += u64::from(!frame_fire_wrote);
                        }
                        other => {
                            if had_late {
                                p.clobber_other_late += 1;
                            } else {
                                p.clobber_other += 1;
                            }
                            if p.samples.len() < 8 {
                                p.samples.push(format!(
                                    "f{idx} {} clobber poke={:02x?} at_call_a={other:02x?}",
                                    t.name, t.poke
                                ));
                            }
                        }
                    }
                } else {
                    p.applied += 1;
                    p.hits[i] += 1;
                    let moved = exit != entered;
                    p.wrong_pair += u64::from(exit != t.want_pair);
                    p.wrong_reads += u64::from(reads != t.want_reads);
                    p.wrong_moved += u64::from(moved != t.want_moved);
                    p.model_pair_off += u64::from(predicted != exit);
                    p.model_reads_off += u64::from(verdict.spkr_reads() != reads);
                    p.model_want_off += u64::from(predicted != t.want_pair);
                    p.model_shape_off += u64::from(verdict.frozen() != !t.want_moved);
                    match verdict {
                        SoundTick::Frozen { .. } => p.frozen += 1,
                        SoundTick::Stepped { .. } => p.stepped += 1,
                        SoundTick::Rearmed { .. } => p.rearmed += 1,
                    }
                    let off = exit != t.want_pair || reads != t.want_reads || predicted != exit;
                    if off && p.samples.len() < 24 {
                        p.samples.push(format!(
                            "f{idx} {} gate={gate:?} poke={:02x?} want={:02x?}/{}reads got={exit:02x?}/{reads}reads \
                             model={predicted:02x?} verdict={verdict:?}",
                            t.name, t.poke, t.want_pair, t.want_reads
                        ));
                    }
                }
            }
            continue;
        } else if pc == PARAS || pc == BUTTON || pc == FIRE {
            // The only two pair writers that can sit *ahead* of call A: the
            // `$4ABE` landing legs and the fire arm reachable from `$423F`/`$5DEA`.
            // `target.is_some()` is the "ahead of call A" flag, since call A takes
            // the target; the `$415C`/`$419E` sightings come after it and count
            // nowhere.
            let before = pair(&m);
            m.step();
            if pair(&m) != before && target.is_some() {
                if pc == PARAS {
                    p.pre_writer_para += 1;
                    frame_para_wrote = true;
                } else {
                    p.pre_writer_fire += 1;
                    frame_fire_wrote = true;
                }
            }
            continue;
        } else if pc == UPDATES {
            m.step();
            p.calls_b += 1;
            continue;
        } else if pc == SHELLS {
            // A pair write inside the `$5EAC` window *is* a hit tail running:
            // `$4ABE`, `$69D6` and `$628A` all sit outside this sighting.
            let before = pair(&m);
            m.step();
            if pair(&m) != before {
                frame_tails += 1;
            }
            continue;
        }
        m.step();
    }
    if target.take().is_some() {
        p.call_a_unseen += 1;
    }
    p
}

const SEEDS: [u32; 6] = [987_654, 1, 2, 3, 7, 13];
const BAND_FRAMES: u64 = 1_500;

fn sweep(label: &str, bomber_phase: bool, seeds: &[u32]) -> Probe {
    let mut totals = Probe::default();
    for seed in seeds {
        let p = probe(*seed, BAND_FRAMES, bomber_phase);
        p.assert_band(label, BAND_FRAMES - 500);
        p.report(label);
        totals.fold(&p);
    }
    totals.report(label);
    totals
}

/// The point of the whole file: **each** branch of `$6C5C` was forced, a declared
/// number of times, and on every one of those frames the machine's exit pair, its
/// `$C030` read count, the model's verdict and the hand-written transcription all
/// agreed. A target that never fired is a failure, not an observation.
#[test]
fn every_branch_of_the_sound_player_is_forced_and_agrees_with_the_machine() {
    let totals = sweep("phase", true, &SEEDS);
    println!(
        "[sound-probe] sweep: {} frames, {} pokes, {} applied, {} clobbers \
         ({} para_free {} para_safe {} fire, {} other), {} late frames, {} frames with no available gate state",
        totals.frames,
        totals.poked,
        totals.applied,
        totals.clobber_para_free + totals.clobber_para_safe + totals.clobber_fire_arm + totals.clobber_other,
        totals.clobber_para_free,
        totals.clobber_para_safe,
        totals.clobber_fire_arm,
        totals.clobber_other,
        totals.late_frames,
        totals.no_target,
    );
    totals.report("sweep");
    assert_eq!(
        totals.wrong_pair + totals.wrong_reads + totals.wrong_moved,
        0,
        "see the counters above"
    );
    assert_eq!(
        totals.model_pair_off
            + totals.model_reads_off
            + totals.model_want_off
            + totals.model_shape_off,
        0,
        "see the counters above"
    );
    for (i, t) in TARGETS.iter().enumerate() {
        assert!(
            totals.hits[i] >= t.floor,
            "target {} ({}: {}) fired {} times, below its floor of {}: the branch it forces was not \
             exercised by this sweep, so the claim below about it is unsupported",
            i,
            t.name,
            t.why,
            totals.hits[i],
            t.floor
        );
    }
    assert!(
        totals.frozen > 0 && totals.stepped > 0 && totals.rearmed > 0,
        "the forced calls only ever reached one branch shape: frozen={} stepped={} rearmed={}",
        totals.frozen,
        totals.stepped,
        totals.rearmed
    );
}

/// The claim the forcing method rests on: between `$40B4` (where the band parks
/// its pair) and `$4138` (call A) nothing writes `$6CD7` or `$42D5`, so the gate
/// the target was chosen for is still the gate `$6C6A`/`$6C83` read. The two
/// recompute sites are `$413E` and inside `do_updates`, both behind call A.
#[test]
fn gate_never_moves_before_the_first_call() {
    let phase = sweep("phase-life", true, &[987_654, 1]);
    let tape = sweep("tape-life", false, &[987_654, 1]);
    for (label, totals) in [("phase", &phase), ("tape", &tape)] {
        println!(
            "[sound-probe] gate lifetime band={label}: moved {} on non-late frames, {} on $40DD frames, \
             over {} pokes; clobbers para_free={} para_safe={} fire={}",
            totals.gate_moved,
            totals.gate_moved_late,
            totals.poked,
            totals.clobber_para_free,
            totals.clobber_para_safe,
            totals.clobber_fire_arm
        );
        assert_eq!(
            totals.gate_moved, 0,
            "{label}: a gate byte moved ahead of call A"
        );
        // The pair writers ahead of call A are exactly the two landing legs and the
        // fire arm; anything else would mean the attribution is incomplete.
        assert_eq!(
            totals.clobber_other, 0,
            "{label}: an unidentified pair writer ahead of call A"
        );
        assert_eq!(
            totals.clobber_unattributed, 0,
            "{label}: a clobber whose value named a writer the band never sighted ahead of call A"
        );
    }
    // Each band is supposed to reach a different writer: the live bomber wave
    // refuses paras (so only the fire arm gets there), a pure tape runs the landing
    // legs. Neither half of the attribution may sit untested.
    assert!(
        phase.clobber_fire_arm > 0,
        "the fire arm never reached a poked pair on the bomber-wave band"
    );
    assert!(
        tape.clobber_para_free + tape.clobber_para_safe > 0,
        "neither landing leg ever reached a poked pair on a pure tape band (para_free={} \
         para_safe={}): the leg half of the clobber attribution would be untested",
        tape.clobber_para_free,
        tape.clobber_para_safe
    );
}

// ---------------------------------------------------------------------------
// 【P119a】The same directed perturbation, riding the **full frame contract**.
//
// **The debt this closes.** The band above answers one frame at a time: it adopts
// the machine's snapshot, calls [`tick`] on that copy, and reads the pair back at
// call A. That wiring cannot show the latch's *evolution* agrees — a model that
// holds the pair right for one frame and wrong afterwards is reset before anyone
// can tell, which is why the acceptance ledger kept "the perturbation has never
// reached the whole-frame `Game::tick` differential" open after P109a.
//
// **This band adopts nothing.** A bot ride runs `Game::tick` on its own state for
// three lives. At a boundary whose **honest** gate state a target needs — same
// [`GateNeed`] discipline, gates waited for and never written — the pair is parked
// on both sides: `m.poke` into `$6CD5:$6CD6`, and
// [`sabotage_domain::Game::park_sound_pair`] into the model. After that the harness
// touches nothing, and the ride's own per-frame contract has to hold on the
// perturbed frame and on every frame after it: page byte for byte, the text axis,
// the off-screen tail, every exported field including the latch itself, and since
// P118a the `$C030` read budget.
//
// **Three lives, not one, because of what `$6CD7` is.** The mute gate holds the
// live-bomb count, and a bot's first life never has a bomb on screen (measured:
// 0x8ACE dies at frame 2,426 with the mute gate open the whole way), so riding one
// life would silently drop every mute-gate target from the claim. Riding to a
// bomber wave is what makes all ten reachable, and each band's floors are what keep
// that from being a story instead of a check.
//
// **No exemption is wired here, on purpose.** The module head keeps the `$5EAC`
// hit tails and the screen-gated contact routes outside `tick`, and the band above
// needs two witnesses to license a frame-end pair it cannot explain. This band was
// written with a poke guard (only park when no shell is live) to dodge that case,
// then measured without it: across the whole three-life ride every parked pair
// ended its frame equal on both sides, so nothing needed licensing and no
// licensing exists in this file. If a hit tail ever does move the latch on a ride
// frame, this band goes red and the finding belongs in the ledger — not in a
// pre-granted exemption.
// ---------------------------------------------------------------------------

use crate::domain_opening_tests::domain_opening_seeded;
use crate::domain_survival_bot_tests::{
    bot_ride_frame, cross_the_boundary, start_a_bot_ride, BotHistory, BotPolicy, Latch, NoTap,
    RideState, RideTap,
};
use crate::domain_tick_frame_tests::diff_fields;
use sabotage_domain::{read_paddle_value, Bcd16, Game};

/// One perturbed ride. Plain counters: the census is printed, and the riding band's
/// [`Band::floors`] is what stops it passing by never firing.
#[derive(Default, Debug)]
struct PerturbedRide {
    frames: u32,
    pokes: u32,
    /// Perturbed frames that still held the parked pair at the frame end — the
    /// latch survived a whole frame of the player.
    survived: u32,
    /// Perturbed frames where one of the game's own writers took the pair over.
    /// These are the frames that test *evolution* rather than the poke.
    clobbered: u32,
    /// Perturbed frames that left `MAIN` part-way (one per death): the machine ran
    /// only half a frame body, so there is no frame end to read and the ride does
    /// not claim one.
    ended_early: u32,
    fired: [u32; N_TARGETS],
    targets_seen: usize,
    lives_ridden: u32,
    /// Boundaries where the band forced the bomber phase on both sides (【P126a】; zero on
    /// every band that does not use the lever).
    phases_poked: u32,
    /// Boundaries where `$42DA` was nonzero on a boundary the harness did **not** poke: a
    /// wave the player earned rather than was handed (【P127a】).
    ///
    /// Counted per **boundary**, not per band (【P128a】): the question is what the game did
    /// to its own phase byte where the harness did nothing, and on a lever band the warmup
    /// boundaries are just as unforced as any boundary of a quiet band. It is still a
    /// different number from [`PerturbedRide::phases_poked`] and the two are never added.
    natural_phase: u32,
    /// 【P128a】How many **separate** self-earned waves that was: boundaries where the phase
    /// byte went from zero to nonzero with no poke. P127a counted boundaries covered by a
    /// wave; this counts the waves, which is the number the "can the player reach a wave"
    /// debt actually needs.
    waves_started: u32,
    /// 【P128a】The other half of a cycle: runs that fell back to zero on their own, i.e. the
    /// game's own clear (`$40C9`) observed from a ride that never hands the byte. A ride that
    /// starts waves but never sees one clear has watched a wave **start** and never watched
    /// one **end** — the exact difference between touching a wave and finishing one.
    phase_clears: u32,
    /// 【P129a】The drop budget `$42DB` as seen at the boundary where a self-earned latch came
    /// up. This is the input the machine's release condition reads, so it is the first number
    /// to look at when a latch never lets go.
    budget_at_latch: u8,
    /// 【P129a】Lowest budget seen anywhere inside a self-earned latch run (`None` if the ride
    /// never earned one — 0 is a real budget value, so "never sampled" has to be sayable).
    /// Folded while the run is in progress, so a run that never ends is still covered.
    budget_min_while_latched: Option<u8>,
    /// 【P129a】Boundaries inside a self-earned latch where the budget had in fact reached zero
    /// — the boundaries on which the release at `$40C9` was *permitted* and still did not
    /// happen. Zero here means the latch never even got to the gate.
    budget_zero_while_latched: u32,
    /// 【P131a】Boundaries with an empty delay `$42D9` — i.e. boundaries whose frame body does
    /// not jump from `$40B4` straight to the update group, so the bomber gate actually runs.
    delay_zero_boundaries: u32,
    /// 【P131a】Boundaries with an empty drop budget `$42DB`, counted on **every** boundary and
    /// not only inside a latch run. On a forced band this is the byte that decides whether the
    /// harness's own poked phase lands on an armed wave or on an empty one.
    budget_zero_boundaries: u32,
    /// 【P131a】The largest budget seen anywhere in the ride (0 means the wave was never armed
    /// on this band at all).
    budget_max_overall: u8,
    /// 【P131a】The drop budget as the **next life opens** — read right after the boundary was
    /// crossed, before that life spends a single bomb. This is the restart-time late entry's
    /// store showing through: the domain's `late_entry_step` writes `$42DB` ← the last paddle
    /// reading at `$40E1`, while the wave flip arms the same byte with `(difficulty + 1) * 4`.
    /// So the value here says **which of the two armed the wave the life then rode**.
    /// Min/max over every restart the ride made, so the reading does not depend on how many
    /// lives the band happened to have; `None` with a `restarts_read` of 0 means never sampled.
    budget_at_restart_min: Option<u8>,
    /// 【P131a】See [`PerturbedRide::budget_at_restart_min`].
    budget_at_restart_max: u8,
    /// 【P131a】How many life crossings this ride read the budget at (3 lives → 2 restarts).
    restarts_read: u32,
    /// 【P131a】Boundaries carrying the exact conjunction the bomber reset needs: empty delay,
    /// empty budget, nonzero phase. The domain's `frame_head_step` says the frame that follows
    /// such a boundary falls through `$40BF` into `$40C9` — and `$40C9` is the only road to the
    /// late entry that raises the difficulty. So this number and `difficulty_max` are supposed
    /// to move together, and the pair is a law rather than a pin.
    release_gate_boundaries: u32,
    /// 【P132a】Boundaries where the harness handed **both sides** an empty drop budget — the
    /// count of the lever, kept apart from every reading the lever is supposed to explain.
    budgets_poked: u32,
    /// 【P132a】Boundaries where `$42DA` read zero on a boundary whose **previous** boundary had
    /// been phase-poked: the game took the wave back. [`PerturbedRide::phase_clears`] cannot see
    /// this, because it only counts runs that started unpoked and here the run is the harness's
    /// own — while inside a frame only the bomber reset writes that zero (warm init apart).
    forced_phase_cleared: u32,
    /// 【P132a】Frame of the first such clear (`0` = never). First-ness is what the batch is about,
    /// so it is kept rather than folded into a count.
    first_clear_frame: u32,
    /// 【P132a】Frame of the first boundary that read a nonzero difficulty (`0` = never). Restarts
    /// re-zero the byte, so this is the ride's **first** rise, not its last.
    first_rise_frame: u32,
    /// 【P132a】The two threshold bytes the machine held at that first rise boundary — the table
    /// entry the late entry loaded (`None` for a ride that never rose).
    thresholds_at_rise: Option<(u8, u8)>,
    /// 【P129a】The highest difficulty `$42E0` the ride ever saw, on **any** boundary. The late
    /// entry that raises it is reachable only through the bomber reset, so this is the ride's
    /// coverage claim about itself: 0 means the whole corpus was measured at difficulty zero.
    difficulty_max: u8,
    /// ★【P133a】Boundaries ridden at each difficulty level, indexed by `$42E0`. `difficulty_max`
    /// alone cannot tell a ride that spent four frames at level 3 from one that spent four
    /// thousand, and the second reading is what makes a table entry a witness rather than a
    /// glimpse. Sum of this array is `frames`.
    difficulty_hist: [u32; 6],
    /// 【P133a】The first boundary that read each level (`None` = never reached). Kept per level
    /// rather than once, because the ladder's *order* is part of the claim: level k+1 first appears
    /// after level k, and only after the reset re-armed its own delay.
    first_frame_at_difficulty: [Option<u32>; 6],
    /// 【P133a】The two threshold bytes `$440D`/`$4413` held at that first boundary. The late entry
    /// loads them in the same frame body that raises the difficulty, so this is the table entry the
    /// reset asked the board for at that level — for levels 2..5 these were prose until this batch.
    thresholds_at_difficulty: [Option<(u8, u8)>; 6],
    /// 【P129a】The ride frame on which the first self-earned latch came up (0 when none did):
    /// how long a world has to survive before the game arms bombers by itself.
    latch_frame: u32,
    /// 【P128a】Longest run of consecutive boundaries carrying a self-earned nonzero phase.
    /// Counted within one life and **whether or not the run ever ended** — on both quiet bands
    /// the measured run did not end, which is the finding, not a missing measurement. A run a
    /// death interrupts stays claimed.
    longest_phase_run: u32,
    /// The highest phase byte seen on such a boundary. `0x64` is what the game's own
    /// wave-progress block at `$4118-$411D` stores, so a band that pokes nothing and still
    /// peaks there has watched that block run for real (【P127a】).
    natural_phase_peak: u8,
    /// Boundaries where the game's **own** writers had filled a gate: `$42D5 != 0` (a live
    /// bomber) and `$6CD7 != 0` (a falling bomb), plus the highest count of each the ride
    /// saw. The phase byte is handed to both sides; these four numbers are not.
    bomber_frames: u32,
    bomb_frames: u32,
    max_bombers: u8,
    max_bombs: u8,
    /// Boundaries whose page the ride compared while a bomber or a bomb was live — the
    /// part of the contract that says the drawers kept up, not just the latch.
    busy_pages_compared: u32,
    /// How long each life actually ran, in the order ridden — 【P125a】, because the
    /// band's floors are per life and the worse player's lives are ~2.6x shorter.
    life_frames: Vec<u32>,
}

/// The wave half of a ride as one value: how much bomber world it had, and how much of
/// that world it compared whole pages inside.
///
/// 【P127a】This shape exists because two sentences 【P126a】 published about the **quiet**
/// bands were false, and a correction that stays in prose can be re-oversold by the next
/// batch. Pinned as a shape, the quiet bands say for themselves that they already had a
/// wave and already audited pages inside it; the lever bands are then judged honestly, as
/// concentration rather than as access. Every field is read off the machine at boundary
/// time; none of them is handed to either side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WaveShape {
    /// Boundaries where the player's own play left `$42DA` nonzero. Only ever zero on a lever
    /// band past its warmup, because there the harness writes that byte first (【P128a】).
    natural_phase: u32,
    /// 【P128a】Separate self-earned waves, self-earned waves that ended on their own, and the
    /// longest of those runs — the wave **cycle**, not just the wave surface. A ride can score
    /// a large `natural_phase` out of a handful of long runs or out of hundreds of one-boundary
    /// flickers, and only the second pair of numbers can tell those apart.
    waves_started: u32,
    phase_clears: u32,
    longest_phase_run: u32,
    /// 【P129a】The release condition read at the source: budget at the latch, its floor inside
    /// the run, the boundaries where it had actually reached zero, and when the latch came up.
    /// P128a could only say the byte never falls; these four say **why** it never got the
    /// chance, and they are the machine's own byte, already inside the per-frame diff.
    budget_at_latch: u8,
    budget_min_while_latched: Option<u8>,
    budget_zero_while_latched: u32,
    latch_frame: u32,
    /// 【P129a】Highest difficulty seen anywhere in the ride — the reset that raises it is the
    /// one thing these rides never reach, so this says which difficulty level the whole corpus
    /// of pinned shapes belongs to.
    difficulty_max: u8,
    /// The highest phase byte seen there — `0x64` names `$4118-$411D` as the writer.
    natural_phase_peak: u8,
    /// Boundaries with a live bomber (`$42D5 != 0`).
    bomber_frames: u32,
    /// Boundaries with a falling bomb (`$6CD7 != 0`).
    bomb_frames: u32,
    /// Boundaries whose whole-page comparison happened with a bomber or a bomb live.
    busy_pages: u32,
    peak_bombers: u8,
    peak_bombs: u8,
}

impl PerturbedRide {
    /// 【P127a】The wave this ride actually had.
    fn wave_shape(&self) -> WaveShape {
        WaveShape {
            natural_phase: self.natural_phase,
            natural_phase_peak: self.natural_phase_peak,
            waves_started: self.waves_started,
            phase_clears: self.phase_clears,
            longest_phase_run: self.longest_phase_run,
            budget_at_latch: self.budget_at_latch,
            budget_min_while_latched: self.budget_min_while_latched,
            budget_zero_while_latched: self.budget_zero_while_latched,
            latch_frame: self.latch_frame,
            difficulty_max: self.difficulty_max,
            bomber_frames: self.bomber_frames,
            bomb_frames: self.bomb_frames,
            busy_pages: self.busy_pages_compared,
            peak_bombers: self.max_bombers,
            peak_bombs: self.max_bombs,
        }
    }
}

/// The two inputs to the `$40C9` bomber reset folded over a whole ride, plus the byte that
/// decides whether the reset is allowed to run at all.
///
/// 【P131a】P129a ended at "the drop budget `$42DB` never bottoms out", which left two suspects
/// standing: the frame head reads the delay `$42D9` *before* it ever looks at the budget, so a
/// delay that is always busy would hide an armed budget behind it and a ride could not tell
/// "blocked at the delay" from "blocked at the budget". This shape separates them. Its last
/// three fields then name **which writer** armed the budget, which is where the finding is.
///
/// Every field is read off the **machine** at boundary time, and `budget_at_restart` inside the
/// life-crossing itself, before the new life spends a bomb — so none of them is handed to either
/// side, and all of them are bytes the per-frame diff already compares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ReleaseGate {
    /// Boundaries ridden. This is the same number the ride's frame-count pin asserts, so a gate
    /// measured on a different trajectory cannot pass as this one.
    frames: u32,
    /// Boundaries whose next frame falls through the delay gate instead of jumping over the
    /// whole update group. If this were small the budget count below would be unreadable: the
    /// reset would be blocked upstream, and for a different reason than the one being claimed.
    delay_zero: u32,
    /// Boundaries where the budget had in fact emptied — the boundaries the reset was *permitted*
    /// on. Zero here alongside a large [`ReleaseGate::delay_zero`] is the finding: the delay let
    /// the frame head through and the budget was the only thing still in the way.
    budget_zero: u32,
    /// Highest budget the ride ever saw. `4` would say every wave was armed by the wave flip at
    /// difficulty 0; anything larger names the other writer of that byte (see
    /// [`ReleaseGate::budget_at_restart`]).
    budget_max: u8,
    /// Boundaries carrying the full conjunction the reset needs: empty delay, empty budget, live
    /// phase byte. The prediction this makes about the *next* frame is the difficulty law asserted
    /// by the const-only witness `the_bomber_reset_is_locked_by_the_drop_budget_not_by_the_delay`.
    gate_permitted: u32,
    /// Highest difficulty `$42E0` seen anywhere in the ride — the shadow of the late entry, which
    /// only the reset can reach.
    difficulty_max: u8,
    /// The budget as the next life **opens**. Min and max over the ride's restarts collapse into
    /// one field because every restart on all four bands read the same byte; `restarts_read` says
    /// how many that was, and `None` means the ride never crossed a life boundary.
    budget_at_restart: Option<u8>,
    /// How many life crossings the budget was read at.
    restarts_read: u32,
}

impl PerturbedRide {
    /// 【P131a】The release gate this ride actually had.
    fn release_gate(&self) -> ReleaseGate {
        let budget_at_restart = match (self.budget_at_restart_min, self.budget_at_restart_max) {
            (None, unseen_max) => {
                assert_eq!(
                    unseen_max, 0,
                    "a ride read no restart yet its maximum restart budget is {unseen_max}: the \
                     min and the max are folded from the same sample, so one of them is wired wrong"
                );
                None
            }
            (Some(low), high) => {
                assert_eq!(
                    low, high,
                    "this ride's restarts armed the drop budget with two different values \
                     ({low} then {high}) — the release gate's one-field claim stopped being true \
                     and [`ReleaseGate`] has to become a range again"
                );
                Some(high)
            }
        };
        ReleaseGate {
            frames: self.frames,
            delay_zero: self.delay_zero_boundaries,
            budget_zero: self.budget_zero_boundaries,
            budget_max: self.budget_max_overall,
            gate_permitted: self.release_gate_boundaries,
            difficulty_max: self.difficulty_max,
            budget_at_restart,
            restarts_read: self.restarts_read,
        }
    }
}

/// One trajectory the band can ride: the seed, the per-life `(cap, floor)` the ride has
/// to stay inside, and the per-target hit floors **measured on that trajectory**.
///
/// 【P124a】This exists because the band's honest shortcoming was never the poke or the
/// latch — it was that everything it measured was one world. 【P121a】opened the
/// **policy** dimension for the byte-level replay contract; what stayed open in §5-A was
/// **seeds and trajectories**, so the second entry below is a different seed, not the
/// same seed played worse. A second trajectory is the only shape that can tell "the gate
/// needs this" from "this world happened to make it easy".
///
/// 【P125a】`policy` opens the dimension 【P124a】left closed on this band: until now both
/// trajectories were the **same player**, so every hit count conflated "the gate needs
/// this" with "this player never creates the state". Four bands now — two seeds x two
/// policies — which is the whole cross product, not a third sample of one row.
///
/// `lives` is a slice rather than `[_; 3]` because the worse player dies ~2.6x sooner
/// (ledger: 938 / 1,776 / 2,872 against 2,426 / 7,729 / 12,144): the spray bands need more
/// lives to reach a comparable frame budget, and a fixed three would have compared a
/// longer ride against a shorter one and called it a policy effect.
struct Band {
    seed: u16,
    policy: BotPolicy,
    lives: &'static [(u32, u32)],
    floors: [(usize, u32); N_TARGETS],
    /// 【P126a】Force the bomber-phase byte `$42DA` on **both** sides at every boundary.
    ///
    /// 【P125a】localised the seven branches no bot reaches: they all wait for a gate that
    /// only a busy world opens, and 【P109a】 measured 3 seeds x 8,000 frames of the plain
    /// survival bot without ever moving `$42DA`, `$42D5` or `$6CD7` off zero. 【P127a】 cut
    /// back the over-claim that reading invited: a **perturbed** band on the shipped policy
    /// does earn waves on its own — `$42DA` nonzero at 663 / 432 boundaries, see
    /// [`QUIET_WAVE_8ACE`] — it just earns far too few of them to reach those branches, which
    /// is what makes this lever a concentrator rather than a back door.
    /// This lever is the one honest way in: `$42DA` is a byte the game's own wave-progress
    /// dispatch writes, and once it is nonzero the game fills *both* gates through its own
    /// writers — `inc $6CD7` per falling bomb, `inc $42D5` per `status >= 6` flier. The
    /// harness still never touches a gate byte; it hands the world a wave and lets the rules
    /// decide what the gates say. Model side: [`sabotage_domain::Game::park_bomber_phase`].
    phase: bool,
    /// 【P132a】Hand the wave an **empty drop budget** (`$42DB` ← 0 on both sides) for as long as
    /// the game still sits at difficulty 0, and drop *every* poke the moment it does not.
    ///
    /// Why this lever and why self-terminating: 【P131a】 proved the bomber reset is unreachable
    /// because the budget never empties — 33,869 ridden boundaries, none of them armed empty —
    /// so nothing in this file has ever watched the reset run, watched the game take back its own
    /// `$42DA`, or read a difficulty above 0. Emptying the budget is the only way in. But a band
    /// that pokes forever measures only itself, so the poke is gated on the game's own `$42E0`:
    /// the first frame that raises the difficulty ends the perturbation, and every boundary after
    /// it is as unforced as a quiet band's — the phase byte included, which is the only reason the
    /// down-edge the reset writes is visible from a boundary at all.
    ///
    /// A restart zeroes `$42E0`, so the lever re-arms once per life. That is the same question put
    /// to each life, not a second helping of the same poke. Model side:
    /// [`sabotage_domain::Game::park_bomb_drop_budget`].
    ///
    /// 【P133a】Which level the lever lets go of the world at is now [`BudgetLever`]'s question, not
    /// this field's: the same empty budget that P132a released after one rise can now be held all
    /// the way to the difficulty ceiling instead.
    budget_lever: BudgetLever,
}

/// How long the harness keeps handing the world an empty drop budget (`$42DB` ← 0 on both sides),
/// read off the game's own difficulty byte `$42E0` at every boundary. The three settings differ
/// **only** in when the lever lets go; none of them touches a gate byte or a rule.
///
/// Why this is an enum and not a bool: 【P132a】 needed the lever to die at the first rise, because
/// that batch's whole claim was about the boundary where difficulty leaves 0 — anything later would
/// have been a different ride with a different trajectory. 【P133a】 wants the opposite: a band that
/// keeps handing the empty budget so the reset fires again roughly every `LDA #$64` frames, which is
/// the only way this ledger can ask the board for the four table entries above level 1. Two
/// lifetimes for one lever, so the lever names both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BudgetLever {
    /// Never hand an empty budget. Every boundary of these bands is what 【P131a】 measured: the
    /// budget is armed by the game (52 at a restart, `(difficulty + 1) * 4` at a wave flip) and
    /// never once reaches zero, so the bomber reset is never permitted.
    Off,
    /// 【P132a】Hand it while the game still sits at difficulty 0; the first frame that raises the
    /// difficulty ends the perturbation, so every boundary after it is as unforced as a quiet
    /// band's — the phase byte included.
    EmptyUntilFirstRise,
    /// ★【P133a】Hand it while the game sits **below the difficulty ceiling**, and let go the moment
    /// `$42E0` reads [`DIFFICULTY_CEILING`]. One empty budget buys one reset, the reset re-arms its
    /// own delay with `LDA #$64`, and the next reset comes ≈101 boundaries later — so the band rides
    /// the whole ladder (1 → 2 → 3 → 4 → 5) inside one life and then runs unforced at the ceiling.
    /// Being let go is deliberate: a band that poked forever would measure only the lever, and the
    /// difficulty-5 life is the part worth having.
    EmptyUntilCeiling,
}

/// Does this lever still want the empty budget at a boundary where the game reads `difficulty`?
fn lever_hands_budget(lever: BudgetLever, difficulty: u8) -> bool {
    match lever {
        BudgetLever::Off => false,
        BudgetLever::EmptyUntilFirstRise => difficulty == 0,
        BudgetLever::EmptyUntilCeiling => difficulty < DIFFICULTY_CEILING,
    }
}

/// Does this lever still want the wave handed to it at a boundary where the game reads
/// `difficulty`? Both empty-budget levers need a nonzero phase for as long as they hold the budget,
/// because the bomber gate at `$40BF` reads the phase byte before it will fall through to the reset.
fn lever_hands_phase(lever: BudgetLever, difficulty: u8) -> bool {
    match lever {
        // A band that never touches the budget may still hand the wave (that is what the two
        // 【P126a】 phase bands do), so this lever does not constrain the phase.
        BudgetLever::Off => true,
        BudgetLever::EmptyUntilFirstRise => difficulty == 0,
        // Letting go of both bytes at once is what buys a difficulty-ceiling life that is as
        // unforced as a quiet band's — the part of this band that is not about the lever.
        BudgetLever::EmptyUntilCeiling => difficulty < DIFFICULTY_CEILING,
    }
}

/// Lives to play through, as `(cap, floor)` per life. The floors sit just under the
/// life lengths the ledger measures for this seed family (0x8ACE dies at cumulative
/// 2,426 / 7,729 / 12,144, so the three lives run 2,426 / ~5,300 / ~4,410 frames);
/// a life that outlives its cap or ends short of its floor fails the band instead
/// of riding on with a different world under it.
const LIFE_CAPS_8ACE: [(u32, u32); 3] = [(12_000, 2_000), (60_000, 5_000), (60_000, 4_000)];

/// A poke this early in a life lands before the world has anything in it; the opening
/// frames are all quiet-gate frames and would starve every other target.
const WARMUP_FRAMES: u32 = 120;

/// Per-target floors for one three-life perturbed ride, **measured then pinned** at
/// P119a: 7 / 6 / 6 / 7 / 6,763 / 1,129 / 347 / 41 / 3,427 / 46 hits in 12,142
/// frames. A target the ride stops reaching is a branch this band no longer covers,
/// so it goes red rather than being dropped from the list.
const RIDE_FLOORS_8ACE: [(usize, u32); N_TARGETS] = [
    (0, 5),
    (1, 4),
    (2, 4),
    (3, 5),
    (4, 4_000),
    (5, 800),
    (6, 250),
    (7, 30),
    (8, 2_400),
    (9, 30),
];

/// 【P124a】The second trajectory: **seed 0x291B**, one of the five ledger seeds (dies at
/// cumulative 5,068 / 8,360 / 11,739, so the three lives run ~5,070 / ~3,290 / ~3,380
/// frames). Per-target floors are **measured then pinned at equality** — the band rides
/// deterministically, so a floor here is the census itself, and any life that moves trips
/// it rather than sliding underneath.
const RIDE_FLOORS_291B: [(usize, u32); N_TARGETS] = [
    (0, 7),
    (1, 7),
    (2, 7),
    (3, 8),
    (4, 6_656),
    (5, 1_110),
    (6, 163),
    (7, 21),
    (8, 3_350),
    (9, 45),
];

/// 【measured】The 0x8ACE band's census as pinned at 【P119a】 (floors are one-sided; this
/// is the two-sided version, kept so the second trajectory has something to differ from).
const HITS_8ACE_P119A: [u32; N_TARGETS] = [7, 6, 6, 7, 6_763, 1_129, 347, 41, 3_427, 46];

/// 【measured at P119a, pinned as data at 【P125a】】The 0x8ACE band's latch shape — 11,779
/// parked boundaries, 5,861 of them still holding the pair at the frame end, 5,915 taken
/// over, 3 dying half-way out of `MAIN`. Until now these numbers lived only in the P119a
/// prose; the survival-share claim in 【P125a】 needs them next to the other three bands.
const SHAPE_8ACE_P119A: (u32, u32, u32) = (11_779, 5_861, 5_915);

/// 【P127a】Frames the quiet 0x8ACE band rides over its three lives. The census and the latch
/// shape already pinned this band from the inside, but the wave-share ratio in
/// `the_bomber_phase_opens_the_branches_no_bot_reaches` divides by it — and a ratio whose
/// denominator floats is not a ratio, so the denominator gets pinned and asserted too.
const FRAMES_8ACE: u32 = 12_142;

/// 【measured on this batch's run】The 0x291B band's shape: 11,737 frames over three lives
/// (the ledger's 11,739 less the two frames the crossings account for differently, so the
/// deaths are the same deaths), the per-target census, and how the parked pairs fared —
/// 11,374 boundaries poked, 6,015 of them still holding the pair at the frame end, 5,356
/// taken over by a writer of the game.
///
/// Put next to 0x8ACE (7 / 6 / 6 / 7 / 6,763 / 1,129 / 347 / 41 / 3,427 / 46 and 5,861 of
/// 11,779 surviving), the two readings that matter are: **the rare branches stay rare on
/// both trajectories** (the four gate-order targets hit 6-8 times either way), so that
/// rarity is a property of how the bot plays, not of one lucky draw; and the mix is
/// genuinely a different world (re-arm-on-the-last-step 41 → 21, row-9-not-idle-row 347 →
/// 163, survival share 49.8% → 52.9%), which is what makes "the pair survived 6,015
/// frames" a statement about the rule rather than about seed 0x8ACE.
const FRAMES_291B: u32 = 11_737;
const HITS_291B: [u32; N_TARGETS] = [7, 7, 7, 8, 6_656, 1_110, 163, 21, 3_350, 45];
const POKES_291B: u32 = 11_374;
const SURVIVED_291B: u32 = 6_015;
const CLOBBERED_291B: u32 = 5_356;

/// 【P127a 勘正】The wave the two **quiet** bands already had — these bands contain no poke
/// of `$42DA` at all. 【P126a】 published the opposite twice: that "the domain's own
/// `$4118-$411D` writer path has never been reached by any ride", and that its lever band
/// was "the first time a ride has carried a bomber wave through the page axis". Both are
/// false, and measured rather than re-worded: on the shipped policy the player earns a live
/// phase at **663** of 12,142 boundaries on 0x8ACE and **432** of 11,737 on 0x291B, peaking
/// at exactly **`0x64`** — the value `$4118-$411D` stores — inside the same per-frame
/// contract (whole page, text, `$C030`, every exported field including `bomber_mode`); and
/// those quiet bands already compared a whole page **502** / **279** times with a bomber or
/// a bomb live. So the lever's value is concentration, not access: see
/// `the_bomber_phase_opens_the_branches_no_bot_reaches` for the ratio this makes possible.
const QUIET_WAVE_8ACE: WaveShape = WaveShape {
    natural_phase: 663,
    natural_phase_peak: 0x64,
    // 【P128a】One run, zero ends, and the run is the whole surface: the phase is a latch, not
    // a cycle. `phase_clears == 0` is pinned, not absent — if the game's own clear ever takes
    // the byte down in a ride that never hands it, this const has to move and someone has to
    // go and look at what changed.
    waves_started: 1,
    phase_clears: 0,
    longest_phase_run: 663,
    // 【P129a】Why the latch never lets go: the wave's drop budget `$42DB` arms at 4, spends
    // down to 2 and **never reaches zero**, so the frame head never even permits the reset.
    // The latch came up at ride frame 7,066 — in the ride's **second** life, not the first.
    budget_at_latch: 4,
    budget_min_while_latched: Some(2),
    budget_zero_while_latched: 0,
    latch_frame: 7_066,
    difficulty_max: 0,
    bomber_frames: 502,
    bomb_frames: 72,
    busy_pages: 502,
    peak_bombers: 3,
    peak_bombs: 1,
};
/// 【P127a 勘正】The same shape on the second trajectory — see [`QUIET_WAVE_8ACE`]. Note the
/// wave is not a fixed property of the seed family: the bomber share is nearly halved
/// (502 → 279) and the peak bomb count doubled.
const QUIET_WAVE_291B: WaveShape = WaveShape {
    natural_phase: 432,
    natural_phase_peak: 0x64,
    // 【P128a】Same cycle shape on the second trajectory: one latch, no release, and the
    // surface shrinks (663 → 432) while the cycle itself does not change at all.
    waves_started: 1,
    phase_clears: 0,
    longest_phase_run: 432,
    // 【P129a】Same shape on the second trajectory, one drop further spent (4 → 1) and still
    // never empty; latch at ride frame 4,637.
    budget_at_latch: 4,
    budget_min_while_latched: Some(1),
    budget_zero_while_latched: 0,
    latch_frame: 4_637,
    difficulty_max: 0,
    bomber_frames: 279,
    bomb_frames: 74,
    busy_pages: 279,
    peak_bombers: 3,
    peak_bombs: 2,
};

/// The two trajectories this band rides, in order: the P119a world and the P124a one.
const BAND_8ACE: Band = Band {
    seed: 0x8ACE,
    policy: BotPolicy::Cadenced,
    lives: &LIFE_CAPS_8ACE,
    floors: RIDE_FLOORS_8ACE,
    phase: false,
    budget_lever: BudgetLever::Off,
};
const BAND_291B: Band = Band {
    seed: 0x291B,
    policy: BotPolicy::Cadenced,
    lives: &[(12_000, 4_000), (60_000, 2_500), (60_000, 2_500)],
    floors: RIDE_FLOORS_291B,
    phase: false,
    budget_lever: BudgetLever::Off,
};

/// 【P125a】The same two worlds played by the **worse player** (tuning-ledger row 0: cadence
/// only, no steering, hands never leave the trigger). Same seeds, same ten targets, same
/// per-frame contract — only `RideState::policy` differs, so a hit count that moves is a
/// statement about how the player plays, not about the draw.
const BAND_8ACE_SPRAY: Band = Band {
    seed: 0x8ACE,
    policy: BotPolicy::Spray,
    lives: &LIFE_CAPS_SPRAY_8ACE,
    floors: spray_floors(SPRAY_FLOORS_REACHED),
    phase: false,
    budget_lever: BudgetLever::Off,
};
const BAND_291B_SPRAY: Band = Band {
    seed: 0x291B,
    policy: BotPolicy::Spray,
    lives: &LIFE_CAPS_SPRAY_291B,
    floors: spray_floors(SPRAY_FLOORS_REACHED),
    phase: false,
    budget_lever: BudgetLever::Off,
};

/// 【P126a】The lever on, the shipped policy, one world each. Eight lives because a live
/// bomber wave is brutal: the phase band's lives run 280-1,207 frames against the shipped
/// policy's 2,426+ on the same seed. Per-life floors sit just under the measured lengths;
/// per-target floors are the measured census (the equality pins below are the two-sided
/// version of the same claim).
const BAND_BOMBER_8ACE: Band = Band {
    seed: 0x8ACE,
    policy: BotPolicy::Cadenced,
    lives: &LIFE_CAPS_BOMBER_8ACE,
    floors: RIDE_FLOORS_BOMBER_8ACE,
    phase: true,
    budget_lever: BudgetLever::Off,
};
const BAND_BOMBER_291B: Band = Band {
    seed: 0x291B,
    policy: BotPolicy::Cadenced,
    lives: &LIFE_CAPS_BOMBER_291B,
    floors: RIDE_FLOORS_BOMBER_291B,
    phase: true,
    budget_lever: BudgetLever::Off,
};

/// ★【P133a】The band that climbs the ladder: the phase lever plus an empty drop budget held until
/// the game itself reaches the difficulty ceiling. Every reset re-arms its own delay with
/// `LDA #$64`, so one level costs ≈101 boundaries and one life is enough to walk the ladder once.
/// Lives and floors are deliberately wide here — this band's shape is what the batch goes on to
/// measure, and a floor written before the measurement would be a floor written to match the answer.
const BAND_LADDER_8ACE: Band = Band {
    seed: 0x8ACE,
    policy: BotPolicy::Spray,
    lives: &LIFE_CAPS_LADDER_8ACE,
    floors: LADDER_FLOORS_8ACE,
    phase: true,
    budget_lever: BudgetLever::EmptyUntilCeiling,
};

/// 【measured then pinned · P133a】Two lives are enough to walk the ladder twice: 1,286 / 1,158
/// frames on 0x8ACE and 1,146 / 1,014 on 0x291B. A life that stops dying on schedule (or outlives
/// its shape) goes red instead of riding on with a different world under it.
const LIFE_CAPS_LADDER_8ACE: [(u32, u32); 2] = [(12_000, 1_250), (12_000, 1_120)];
/// 【measured then pinned · P133a】Only the three branches whose gates need neither a live bomb nor
/// a live bomber are claimed here: the band spends its first 405 boundaries in a world the lever
/// keeps empty, and the ≈1,100 boundaries left are the only ones the world gets to itself.
const LADDER_FLOORS_8ACE: [(usize, u32); N_TARGETS] =
    spray_floors([(4, 1_300), (5, 210), (8, 650)]);
/// 【P133a】The same ladder on the second world.
const BAND_LADDER_291B: Band = Band {
    seed: 0x291B,
    policy: BotPolicy::Spray,
    lives: &LIFE_CAPS_LADDER_291B,
    floors: LADDER_FLOORS_291B,
    phase: true,
    budget_lever: BudgetLever::EmptyUntilCeiling,
};
/// 【measured then pinned · P133a】see [`LIFE_CAPS_LADDER_8ACE`].
const LIFE_CAPS_LADDER_291B: [(u32, u32); 2] = [(12_000, 1_110), (12_000, 970)];
/// 【measured then pinned · P133a】see [`LADDER_FLOORS_8ACE`].
const LADDER_FLOORS_291B: [(usize, u32); N_TARGETS] =
    spray_floors([(4, 1_120), (5, 180), (8, 550)]);

/// ★【measured · P133a】The boundary at which each difficulty level first appeared — **the same six
/// numbers on both seeds**. Level 0 is the ride's own opening, level 1 arrives one warmup plus one
/// boundary in (122, exactly where 【P132a】 pinned its single rise), and every level after it costs
/// exactly [`LADDER_LEVEL_STEP`] boundaries.
const LADDER_FIRST_BOUNDARIES: [Option<u32>; 6] = [
    Some(0),
    Some(122),
    Some(223),
    Some(324),
    Some(425),
    Some(526),
];
/// 【measured · P133a】One difficulty level costs the reset's own delay re-arm: `LDA #$64` is 100
/// frames for `$42D9` to count down before `$40B4` lets the next reset through, plus the boundary
/// that spends it. Only the first step (0 → 1) is longer, and only because of [`WARMUP_FRAMES`].
const LADDER_LEVEL_STEP: u32 = 101;
/// 【measured · P133a】Boundaries carrying the reset's conjunction on a ladder ride: **10 = two
/// lives × five levels**. Every permitted reset is accounted for by a level first appearing and
/// every level by a permitted reset — the law 【P131a】 wrote down but had never seen exercised.
const LADDER_PERMITTED_RESETS: u32 = 10;
/// 【measured · P133a】Boundaries where the lever itself held the empty budget. Counted, never
/// inferred, and kept apart from every number it is supposed to explain.
const LADDER_LEVER_BOUNDARIES: u32 = 810;
/// 【measured · P133a】Boundaries ridden at each difficulty level on 0x8ACE. Levels 1..=4 are
/// **202 on both seeds** (101 boundaries twice, once per life); only the level-5 tail knows which
/// world it is in, because that is the part of the ride where the lever has let go.
const LADDER_HIST_8ACE: [u32; 6] = [244, 202, 202, 202, 202, 1_394];
/// 【measured · P133a】see [`LADDER_HIST_8ACE`].
const LADDER_HIST_291B: [u32; 6] = [244, 202, 202, 202, 202, 1_110];
/// 【measured · P133a】frames / lives / census / parked-pair shape of the two ladder rides.
const LADDER_FRAMES_8ACE: u32 = 2_447;
/// 【measured · P133a】see [`LADDER_FRAMES_8ACE`].
const LADDER_LIFE_FRAMES_8ACE: [u32; 2] = [1_286, 1_158];
/// 【measured · P133a】see [`LADDER_FRAMES_8ACE`].
const LADDER_HITS_8ACE: [u32; N_TARGETS] = [0, 0, 0, 0, 1_325, 221, 0, 0, 660, 0];
/// 【measured · P133a】see [`LADDER_FRAMES_8ACE`].
const LADDER_SHAPE_8ACE: (u32, u32, u32) = (2_206, 1_069, 1_135);
/// 【measured · P133a】see [`LADDER_FRAMES_8ACE`].
const LADDER_FRAMES_291B: u32 = 2_163;
/// 【measured · P133a】see [`LADDER_FRAMES_8ACE`].
const LADDER_LIFE_FRAMES_291B: [u32; 2] = [1_146, 1_014];
/// 【measured · P133a】see [`LADDER_FRAMES_8ACE`].
const LADDER_HITS_291B: [u32; N_TARGETS] = [0, 0, 0, 0, 1_156, 192, 0, 0, 574, 0];
/// 【measured · P133a】see [`LADDER_FRAMES_8ACE`].
const LADDER_SHAPE_291B: (u32, u32, u32) = (1_922, 933, 987);

/// 【P132a】The band that asks the reset to run: the phase lever **and** an empty drop budget,
/// both handed to both sides only while the game is still at difficulty 0. Lives and floors are
/// deliberately wide here — this band's shape is what the batch goes on to measure, and a floor
/// written before the measurement would be a floor written to match the answer.
const BAND_RELEASE_8ACE: Band = Band {
    seed: 0x8ACE,
    policy: BotPolicy::Cadenced,
    lives: &LIFE_CAPS_RELEASE_8ACE,
    floors: RIDE_FLOORS_RELEASE_8ACE,
    phase: true,
    budget_lever: BudgetLever::EmptyUntilFirstRise,
};

/// 【measured · P132a】The census this ride actually fired: 0 / 0 / 0 / 0 / 6,106 / 1,018 /
/// 0 / 0 / 3,054 / 0 — only the four branches whose gates need a busy world's absence. That is
/// not a regression but the point: once the reset has fired the world has no bomber in it again
/// inside a life (see [`an_empty_drop_budget_opens_the_bomber_reset_on_the_board`]), so the seven
/// progress-door branches the phase band opens stay shut here. Floors are the measured shape minus
/// a margin, so a ride that stops covering the quiet branches goes red.
const RIDE_FLOORS_RELEASE_8ACE: [(usize, u32); N_TARGETS] =
    spray_floors([(4, 6_000), (5, 1_000), (8, 3_000)]);

/// 【measured · P132a】Three lives of **3,568 / 3,531 / 3,436** frames. The floors sit a little
/// under each; the caps are the file's usual "this life has to end" bound.
const LIFE_CAPS_RELEASE_8ACE: [(u32, u32); 3] = [(12_000, 3_400), (60_000, 3_400), (60_000, 3_300)];

/// 【measured then pinned】Life lengths under a forced wave: 430 / 1,207 / 574 / 1,035 /
/// 553 / 511 / 364 / 868 on 0x8ACE, 1,099 / 427 / 532 / 385 / 280 / 427 / 553 / 703 on
/// 0x291B. No life outlives 1,207 frames — a bomber wave kills the shipped player ~2x
/// faster than a quiet world does.
const LIFE_CAPS_BOMBER_8ACE: [(u32, u32); 8] = [
    (2_000, 400),
    (2_000, 1_150),
    (2_000, 540),
    (2_000, 990),
    (2_000, 520),
    (2_000, 480),
    (2_000, 330),
    (2_000, 830),
];
const LIFE_CAPS_BOMBER_291B: [(u32, u32); 8] = [
    (2_000, 1_050),
    (2_000, 400),
    (2_000, 500),
    (2_000, 360),
    (2_000, 250),
    (2_000, 400),
    (2_000, 520),
    (2_000, 670),
];

/// 【measured then pinned】All ten branches on both worlds. The four the quieter rides
/// managed 6-8 times reach 93-97 here; `the-re-arm-sounds-row-9` goes 347 → 2,315 and
/// `a-re-arm-on-the-last-step` 41 → 290 on 0x8ACE.
const RIDE_FLOORS_BOMBER_8ACE: [(usize, u32); N_TARGETS] = [
    (0, 96),
    (1, 96),
    (2, 97),
    (3, 93),
    (4, 454),
    (5, 70),
    (6, 2_315),
    (7, 290),
    (8, 514),
    (9, 565),
];
const RIDE_FLOORS_BOMBER_291B: [(usize, u32); N_TARGETS] = [
    (0, 77),
    (1, 77),
    (2, 77),
    (3, 76),
    (4, 386),
    (5, 61),
    (6, 1_647),
    (7, 207),
    (8, 398),
    (9, 448),
];

/// 【measured】The 0x8ACE phase band: 5,563 frames over 8 lives, 4,590 parked boundaries
/// (1,148 still holding the pair, 3,434 taken over), 4,582 boundaries where the lever was
/// handed to both sides, and — measured from the game's own gate bytes, which the harness
/// never writes — 3,828 boundaries with a live bomber on screen (peak 4) and 947 with a
/// falling bomb (peak 2).
const FRAMES_BOMBER_8ACE: u32 = 5_563;
const HITS_BOMBER_8ACE: [u32; N_TARGETS] = [96, 96, 97, 93, 454, 70, 2_315, 290, 514, 565];
const SHAPE_BOMBER_8ACE: (u32, u32, u32) = (4_590, 1_148, 3_434);
const GATES_BOMBER_8ACE: (u32, u32, u32, u8, u8) = (4_582, 3_828, 947, 4, 2);

/// 【measured】The same on 0x291B: 4,427 frames / 8 lives / 3,454 parked (915 / 2,531),
/// 3,446 lever boundaries, 2,814 with a live bomber (peak 4), 755 with a falling bomb
/// (peak 2).
const FRAMES_BOMBER_291B: u32 = 4_427;
const HITS_BOMBER_291B: [u32; N_TARGETS] = [77, 77, 77, 76, 386, 61, 1_647, 207, 398, 448];
const SHAPE_BOMBER_291B: (u32, u32, u32) = (3_454, 915, 2_531);
const GATES_BOMBER_291B: (u32, u32, u32, u8, u8) = (3_446, 2_814, 755, 4, 2);

/// 【measured】Boundaries whose **whole page** the ride compared while a bomber or a bomb
/// was live — the part of the contract that says the drawers kept up and not just the latch.
/// Not derivable from the two gate counters: on 0x8ACE 14 of these 3,842 boundaries had a
/// falling bomb with no bomber left on screen, and on 0x291B the falling-bomb boundaries were
/// a subset of the bomber ones, so its busy count equals its bomber count exactly.
/// 【P129a】The highest difficulty `$42E0` each **forced** band ever saw: **zero on both**.
/// The only writer that raises it is the late entry at `$40DD`, and that is reachable only by
/// falling through the bomber reset at `$40C9` — so this zero is the shadow of a path that
/// never ran, read off a byte the per-frame diff already compares. Together with
/// `difficulty_max` on the two quiet shapes it says the reset chain has never fired on any of
/// the four bands this file rides, quiet or forced: **the whole corpus is one difficulty**.
const DIFFICULTY_MAX_BOMBER_8ACE: u8 = 0;
/// 【P129a】The same reading on the second world — see [`DIFFICULTY_MAX_BOMBER_8ACE`].
const DIFFICULTY_MAX_BOMBER_291B: u8 = 0;
const BUSY_PAGES_BOMBER_8ACE: u32 = 3_842;
const BUSY_PAGES_BOMBER_291B: u32 = 2_814;

/// 【measured · P131a】The budget every life restart armed the wave with, on every restart of
/// every band: `$34`, i.e. exactly what the domain's own paddle normalisation returns for a
/// paddle line that reads discharged on the first sample (`read_paddle_value(0)`). Named instead
/// of written inline because the question this batch answers is **who** wrote that byte.
const NEUTRAL_PADDLE_BUDGET: u8 = 52;

/// 【P131a】What the two release gates looked like on the four bands this file rides, folded off
/// the same trajectories the frame-count pins above already fix — `frames` *is* one of those
/// pinned counts, not a fifth ride.
///
/// All four agree, and the agreement is the batch:
///
/// - **the delay is not the blocker.** Between 98.5% (quiet) and 99.8% (forced) of boundaries
///   had an empty delay `$42D9`, so the frame head fell through `$40B4` and reached the bomber
///   gate almost every frame;
/// - **the budget is the blocker.** Across 33,869 ridden boundaries — the four bands added —
///   `$42DB` was empty **zero** times, so `$40C9` was never permitted, `gate_permitted` is 0 and
///   `difficulty_max` is 0 exactly as the reset shadow says it must be;
/// - **the armer is the restart tail, not the wave flip.** Every one of the ride's 18 life
///   crossings opened the next life with `$34` in the budget, while the wave flip arms the same
///   byte with `(difficulty + 1) * 4` = 4 at difficulty 0 — which is still what a *first* life
///   latches at (both quiet shapes say `budget_at_latch: 4`).
const GATE_QUIET_8ACE: ReleaseGate = ReleaseGate {
    frames: FRAMES_8ACE,
    delay_zero: 11_961,
    budget_zero: 0,
    budget_max: NEUTRAL_PADDLE_BUDGET,
    gate_permitted: 0,
    difficulty_max: 0,
    budget_at_restart: Some(NEUTRAL_PADDLE_BUDGET),
    restarts_read: 2,
};
/// 【P131a】The second world, same shape: see [`GATE_QUIET_8ACE`].
const GATE_QUIET_291B: ReleaseGate = ReleaseGate {
    frames: FRAMES_291B,
    delay_zero: 11_556,
    budget_zero: 0,
    budget_max: NEUTRAL_PADDLE_BUDGET,
    gate_permitted: 0,
    difficulty_max: 0,
    budget_at_restart: Some(NEUTRAL_PADDLE_BUDGET),
    restarts_read: 2,
};
/// 【P131a】The lever bands, where the harness hands the phase byte to both sides — and the gate
/// still never opens, because the harness never touches the budget. See [`GATE_QUIET_8ACE`].
const GATE_FORCED_8ACE: ReleaseGate = ReleaseGate {
    frames: FRAMES_BOMBER_8ACE,
    delay_zero: 5_550,
    budget_zero: 0,
    budget_max: NEUTRAL_PADDLE_BUDGET,
    gate_permitted: 0,
    difficulty_max: DIFFICULTY_MAX_BOMBER_8ACE,
    budget_at_restart: Some(NEUTRAL_PADDLE_BUDGET),
    restarts_read: 7,
};
/// 【P131a】See [`GATE_FORCED_8ACE`].
const GATE_FORCED_291B: ReleaseGate = ReleaseGate {
    frames: FRAMES_BOMBER_291B,
    delay_zero: 4_414,
    budget_zero: 0,
    budget_max: NEUTRAL_PADDLE_BUDGET,
    gate_permitted: 0,
    difficulty_max: DIFFICULTY_MAX_BOMBER_291B,
    budget_at_restart: Some(NEUTRAL_PADDLE_BUDGET),
    restarts_read: 7,
};

/// Widen the three reached branches into the ten-slot floor table the band contract wants.
const fn spray_floors(reached: [(usize, u32); 3]) -> [(usize, u32); N_TARGETS] {
    let mut out = [(0usize, 0u32); N_TARGETS];
    let mut i = 0;
    while i < 3 {
        let (target, floor) = reached[i];
        out[target] = (target, floor);
        i += 1;
    }
    out
}

/// 【measured then pinned】The spray lives: 938 / 834 / 1,092 / 1,191 / 1,367 / 926 / 992 /
/// 653 frames on 0x8ACE and 921 / 952 / 1,214 / 1,007 / 932 / 1,053 / 866 / 1,125 on 0x291B.
/// Eight lives rather than three because the worse player dies ~2.6x sooner; the floors sit
/// a little under each measured life so a life that stops dying on schedule (or outlives its
/// shape) goes red instead of quietly becoming a different ride.
const LIFE_CAPS_SPRAY_8ACE: [(u32, u32); 8] = [
    (12_000, 900),
    (12_000, 800),
    (12_000, 1_050),
    (12_000, 1_150),
    (12_000, 1_330),
    (12_000, 900),
    (12_000, 950),
    (12_000, 620),
];
const LIFE_CAPS_SPRAY_291B: [(u32, u32); 8] = [
    (12_000, 890),
    (12_000, 920),
    (12_000, 1_180),
    (12_000, 980),
    (12_000, 900),
    (12_000, 1_020),
    (12_000, 830),
    (12_000, 1_090),
];

/// Per-target floors for the two spray bands: only the three branches whose gates need
/// **neither a live bomb nor a live bomber** are claimed here. The other seven floors are
/// deliberately zero — this band does not cover them, and that is the finding, so the zeros
/// are claimed where they can be seen: by the equality pins below, not by a silent floor.
const SPRAY_FLOORS_REACHED: [(usize, u32); 3] = [(4, 4_200), (5, 690), (8, 2_100)];

/// 【measured】The spray census on 0x8ACE: 8,014 frames over 8 lives, 7,041 parked
/// boundaries (3,446 still holding the pair at the frame end, 3,587 taken over by a writer
/// of the game), and **three** targets reached — 4,228 / 702 / 2,111 on
/// `an-idle-pair-refuses-to-arm` / `the-idle-class-is-bit7-not-the-literal-ff` /
/// `the-step-counter-is-masked-to-its-low-nibble`. Every one of the other seven is a hard
/// zero on **both** spray bands.
const FRAMES_8ACE_SPRAY: u32 = 8_014;
const HITS_8ACE_SPRAY: [u32; N_TARGETS] = [0, 0, 0, 0, 4_228, 702, 0, 0, 2_111, 0];
const SHAPE_8ACE_SPRAY: (u32, u32, u32) = (7_041, 3_446, 3_587);

/// 【measured】Same on the second world: 8,091 frames / 8 lives / 7,118 parked /
/// 3,475 survived / 3,635 taken over, same three branches, same seven zeros.
const FRAMES_291B_SPRAY: u32 = 8_091;
const HITS_291B_SPRAY: [u32; N_TARGETS] = [0, 0, 0, 0, 4_273, 709, 0, 0, 2_136, 0];
const SHAPE_291B_SPRAY: (u32, u32, u32) = (7_118, 3_475, 3_635);

/// Ride three lives on `seed`, parking a qualifying target's pair on both sides at
/// every boundary after the warmup. `mispark` is the teeth switch: the model gets a
/// pair the machine was **not** given, which is the one difference the ride has to
/// catch.
fn perturbed_pair_ride(band: &Band, mispark: bool) -> PerturbedRide {
    let seed = band.seed;
    let (mut m, mut game, mut latch, mut history, mut state) = start_a_bot_ride(seed);
    state.policy = band.policy;
    let mut tap = NoTap;
    let mut out = PerturbedRide::default();
    let mut frame = 0u32;
    for (life, &(cap, floor)) in band.lives.iter().enumerate() {
        frame = perturb_one_life(
            &mut m,
            &mut game,
            &mut latch,
            &mut history,
            &mut state,
            &mut tap,
            seed,
            band.phase,
            band.budget_lever,
            mispark,
            frame,
            cap,
            floor,
            &mut out,
        );
        if life + 1 < band.lives.len() {
            frame = cross_the_boundary(
                &mut m, &mut game, &mut latch, &mut state, frame, seed, &mut tap,
            );
            // 【P131a】The budget as the new life opens — before it spends a bomb.
            let at_restart = m.peek(BOMB_DROP_BUDGET);
            out.budget_at_restart_min = match out.budget_at_restart_min {
                None => Some(at_restart),
                Some(low) => Some(low.min(at_restart)),
            };
            out.budget_at_restart_max = out.budget_at_restart_max.max(at_restart);
            out.restarts_read += 1;
        }
    }
    out.targets_seen = out.fired.iter().filter(|&&hits| hits > 0).count();
    out
}

/// One life of the perturbed ride. Returns the frame the life ended on (the frame
/// whose machine half ran out of `MAIN` into the key loop).
#[allow(clippy::too_many_arguments)]
fn perturb_one_life(
    m: &mut SemanticMachine,
    game: &mut Game,
    latch: &mut Latch,
    history: &mut BotHistory,
    state: &mut RideState,
    tap: &mut dyn RideTap,
    seed: u16,
    phase: bool,
    lever: BudgetLever,
    mispark: bool,
    mut frame: u32,
    cap: u32,
    floor: u32,
    out: &mut PerturbedRide,
) -> u32 {
    let opened = frame;
    // 【P128a】Length of the self-earned phase run in progress; per life, so a run a death
    // interrupts is never claimed as a wave length.
    let mut run = 0u32;
    let mut run_min = 0xFFu8;
    // 【P132a】Whether the previous boundary was a phase-poked one (see the clear counter).
    let mut poked_before = false;
    loop {
        assert!(
            frame - opened < cap,
            "seed {seed:#06x}: the ride never died within {cap} frames of the boundary at \
             {opened}"
        );
        let forcing = phase && frame - opened > WARMUP_FRAMES;
        // 【P132a】The self-terminating half of the budget lever: every poke this boundary would make
        // is gated on the game's own `$42E0`, so the level the lever stops at is a property of the
        // band ([`BudgetLever`]) rather than of this loop. The rest of the ride is unforced.
        let difficulty = m.peek(DIFFICULTY_BYTE);
        let poked = forcing && lever_hands_phase(lever, difficulty);
        if poked {
            // The one byte the game's own wave dispatch writes at `$4118-$411D`. Both sides
            // get it at the same boundary; the two gate bytes stay untouched (they are what
            // the ride is measuring).
            m.poke(BOMBER_PHASE, 1);
            game.park_bomber_phase(1);
            out.phases_poked += 1;
        }
        if forcing && lever_hands_budget(lever, difficulty) {
            // 【P132a】The empty quota: the byte the bomber gate reads before it will fall through
            // to the reset. Both sides get it, so the reset — if it comes — comes because the
            // gate let the frame through, not because one side was left holding a different byte.
            m.poke(BOMB_DROP_BUDGET, 0);
            game.park_bomb_drop_budget(0);
            out.budgets_poked += 1;
        }
        let gate = gates(m);
        out.difficulty_max = out.difficulty_max.max(difficulty);
        // ★【P133a】The ladder as a shape, read at every boundary on both sides (the difficulty byte
        // rides `diff_fields`, so a model that climbed differently would fail the frame contract
        // before reaching any assert below). The ceiling is asserted rather than counted because
        // `$40D9`'s guard is the thing being ridden: a ride that saw 6 would mean both sides of the
        // pair disagree with the listing, not that the histogram needs a wider array.
        assert!(
            difficulty <= DIFFICULTY_CEILING,
            "seed {seed:#06x} at frame {frame}: `$42E0` read {difficulty}, past the ceiling              {DIFFICULTY_CEILING} — `$40D9` guards that line, and every level pin in this file              would have to be re-read"
        );
        out.difficulty_hist[difficulty as usize] += 1;
        if out.first_frame_at_difficulty[difficulty as usize].is_none() {
            out.first_frame_at_difficulty[difficulty as usize] = Some(frame);
            out.thresholds_at_difficulty[difficulty as usize] =
                Some((m.peek(PARA_DROP_THRESHOLD), m.peek(FLIER_CREATE_THRESHOLD)));
        }
        // 【P128a】The wave cycle, read at the boundary and only where the harness kept its
        // hands off the byte: start, run length, and — the part no ride has ever watched —
        // the game clearing its own phase byte.
        let phase_byte = m.peek(BOMBER_PHASE);
        // 【P131a】Both release-gate inputs, sampled unconditionally — the forced bands included.
        // On a forced band `phase_byte` is the byte the harness itself just armed, which is
        // exactly what that band's frame head is about to read, so the conjunction below is a
        // prediction about the next frame rather than a report about the last one.
        let delay = m.peek(DELAY_COUNTER);
        let budget = m.peek(BOMB_DROP_BUDGET);
        out.budget_max_overall = out.budget_max_overall.max(budget);
        if delay == 0 {
            out.delay_zero_boundaries += 1;
        }
        if budget == 0 {
            out.budget_zero_boundaries += 1;
        }
        if delay == 0 && budget == 0 && phase_byte != 0 {
            out.release_gate_boundaries += 1;
        }
        // 【P132a】The two readings the release band exists to produce. The clear is keyed on the
        // *previous* boundary having been poked: this ride's latch is the harness's, so the run
        // tracking below cannot see it end, and the only writer of that zero inside a frame is
        // the bomber reset.
        if poked_before && phase_byte == 0 {
            out.forced_phase_cleared += 1;
            if out.first_clear_frame == 0 {
                out.first_clear_frame = frame;
            }
        }
        poked_before = poked;
        if m.peek(DIFFICULTY_BYTE) != 0 && out.first_rise_frame == 0 {
            out.first_rise_frame = frame;
            out.thresholds_at_rise =
                Some((m.peek(PARA_DROP_THRESHOLD), m.peek(FLIER_CREATE_THRESHOLD)));
        }
        if !poked {
            if phase_byte != 0 {
                out.natural_phase += 1;
                out.natural_phase_peak = out.natural_phase_peak.max(phase_byte);
                let budget = m.peek(BOMB_DROP_BUDGET);
                if run == 0 {
                    out.waves_started += 1;
                    out.budget_at_latch = budget;
                    out.latch_frame = frame;
                    run_min = budget;
                } else {
                    run_min = run_min.min(budget);
                }
                if budget == 0 {
                    out.budget_zero_while_latched += 1;
                }
                out.budget_min_while_latched = match out.budget_min_while_latched {
                    None => Some(run_min),
                    Some(best) => Some(best.min(run_min)),
                };
                run += 1;
                // Recorded as it grows, not when it ends: the measurement that came back
                // 【P128a】 is a run that **never** ended, and a longest-run that only counts
                // closed runs would report that as 0 — a zero that means "never finalised"
                // is exactly the kind of number a later batch misreads.
                out.longest_phase_run = out.longest_phase_run.max(run);
            } else if run > 0 {
                out.phase_clears += 1;
                run = 0;
            }
        }
        if gate.idle_arm != 0 {
            out.bomber_frames += 1;
            out.max_bombers = out.max_bombers.max(gate.idle_arm);
        }
        if gate.mute != 0 {
            out.bomb_frames += 1;
            out.max_bombs = out.max_bombs.max(gate.mute);
        }
        if gate.mute != 0 || gate.idle_arm != 0 {
            out.busy_pages_compared += 1;
        }
        let start = (frame as usize).max(1) % N_TARGETS;
        let pick = if frame - opened >= WARMUP_FRAMES {
            (0..N_TARGETS)
                .map(|step| (start + step) % N_TARGETS)
                .find(|&i| holds(TARGETS[i].need, gate))
        } else {
            None
        };
        if let Some(i) = pick {
            m.poke(SOUND_EFFECT, TARGETS[i].poke[0]);
            m.poke(SOUND_STEP, TARGETS[i].poke[1]);
            // The teeth switch parks a swapped pair in the model only.
            let parked = if mispark {
                [TARGETS[i].poke[1], TARGETS[i].poke[0]]
            } else {
                TARGETS[i].poke
            };
            game.park_sound_pair(parked);
            assert_eq!(
                pair(m),
                TARGETS[i].poke,
                "frame {frame}: the poke did not reach $6CD5:$6CD6 as parked"
            );
            out.fired[i] += 1;
            out.pokes += 1;
        }
        let parked = pick.map(|i| TARGETS[i].poke);
        if let Some(pc) = bot_ride_frame(m, game, latch, history, state, frame, tap) {
            assert_eq!(
                pc, KEYLOOP,
                "seed {seed:#06x} frame {frame}: the ride left MAIN to {pc:#06X}, not the key loop"
            );
            assert!(
                frame - opened >= floor,
                "seed {seed:#06x}: the life ended at frame {frame}, {floor} frames short of \
                 the floor — the world this band needs never had time to appear"
            );
            if parked.is_some() {
                out.ended_early += 1;
            }
            break;
        }
        if let Some(poked) = parked {
            let ram = pair(m);
            assert_eq!(
                ram,
                game.snapshot().sound_pair,
                "frame {frame}: one frame after parking {poked:02x?} the machine holds \
                 {ram:02x?} while the model holds {:02x?} — the latch evolved away",
                game.snapshot().sound_pair,
            );
            if ram == poked {
                out.survived += 1;
            } else {
                out.clobbered += 1;
            }
        }
        out.frames = frame + 1;
        frame += 1;
    }
    out.lives_ridden += 1;
    out.life_frames.push(frame - opened);
    frame
}

/// The debt was about wiring, so the headline is the number of frames that ran
/// **perturbed and unadopted**: each one went through the ride's whole per-frame
/// contract afterwards, page included, with the game's own writers free to take the
/// latch over.
/// The census every band ride has to answer for, whatever trajectory it rode: each
/// target still reached at least as often as that band's floors, no perturbed frame
/// lost from the tally, no more early exits than deaths, and at least one parked pair
/// **taken over** by a writer of the game (the difference between testing the poke and
/// testing the evolution).
fn assert_band_census(band: &Band, ride: &PerturbedRide) {
    for (target, floor) in band.floors {
        assert!(
            ride.fired[target] >= floor,
            "target {} fired {} times in {} frames, below the floor {floor} — the gates it \
             waits for stopped showing up, so this band no longer covers that branch",
            TARGETS[target].name,
            ride.fired[target],
            ride.frames,
        );
    }
    assert_eq!(
        ride.survived + ride.clobbered + ride.ended_early,
        ride.pokes,
        "the census lost a perturbed frame: {} survived + {} clobbered + {} ended early != \
         {} pokes",
        ride.survived,
        ride.clobbered,
        ride.ended_early,
        ride.pokes,
    );
    assert!(
        ride.ended_early <= ride.lives_ridden,
        "{} perturbed frames left MAIN early, more than the {} deaths the ride rode",
        ride.ended_early,
        ride.lives_ridden,
    );
    assert!(
        ride.clobbered > 0,
        "not one of the {} parked pairs was taken over by a writer of the game: the ride only \
         ever read the parked value back, which tests the poke and not the evolution",
        ride.pokes,
    );
    let report: Vec<String> = TARGETS
        .iter()
        .zip(ride.fired.iter())
        .map(|(target, hits)| format!("{}={hits}", target.name))
        .collect();
    println!(
        "[sound-ride] seed {seed:#06x}: {} frames over {} lives, {} boundaries parked on both \
         sides, {} of them ending the frame still holding the parked pair and {} taken over \
         by a writer of the game; {} perturbed frames died half-run out of `MAIN` and claim \
         no frame end), {} distinct targets, no exemption wired and none needed (per-life {life:?}); {phase} boundaries forced the bomber phase on both sides, {busy} compared the whole page with a bomber or a bomb live ({bombers} with a live bomber, peak {peak_b}), {bombs} with a falling bomb, peak \
         {peak_m}): {report:?}",
        ride.frames,
        ride.lives_ridden,
        ride.pokes,
        ride.survived,
        ride.clobbered,
        ride.ended_early,
        ride.targets_seen,
        seed = band.seed,
        life = ride.life_frames,
        phase = ride.phases_poked,
        busy = ride.busy_pages_compared,
        bombers = ride.bomber_frames,
        bombs = ride.bomb_frames,
        peak_b = ride.max_bombers,
        peak_m = ride.max_bombs,
    );
}

#[test]
fn the_perturbed_pair_rides_the_full_frame_contract() {
    let ride = perturbed_pair_ride(&BAND_8ACE, false);
    assert_band_census(&BAND_8ACE, &ride);
    assert_eq!(
        ride.frames, FRAMES_8ACE,
        "the 0x8ACE band rode {} frames, not the pinned {FRAMES_8ACE}: a death moved, so the \
         trajectory the wave shares are divided by is not the one that was measured",
        ride.frames
    );
    // The P119a census, kept as data so the second trajectory has something to be
    // different from and a reader can see by how much.
    assert_eq!(
        ride.fired, HITS_8ACE_P119A,
        "the 0x8ACE band's own census moved; the floors are one-sided, this is not"
    );
    // 【P125a】The latch shape joins the census: parked / survived / taken over, for the
    // first time as an equality pin rather than as prose.
    assert_eq!(
        (ride.pokes, ride.survived, ride.clobbered),
        SHAPE_8ACE_P119A,
        "the 0x8ACE latch shape moved: {} parked / {} survived a frame / {} taken over, pinned {SHAPE_8ACE_P119A:?}",
        ride.pokes,
        ride.survived,
        ride.clobbered,
    );
    // 【P127a】The wave shape joins the two pins as an equality. This band pokes nothing, so
    // every number here is a wave the player earned — which is what P126a said was impossible.
    assert_eq!(
        ride.wave_shape(),
        QUIET_WAVE_8ACE,
        "the quiet 0x8ACE band's wave shape moved; pinned {QUIET_WAVE_8ACE:?}. A peak of 0x64 means the game's own wave-progress block at          `$4118-$411D` ran without any help from the harness, so a change here is a change in when the game starts a wave."
    );

    // 【P131a】The release gate joins the pins. This ride is the evidence that the *delay* is not
    // what keeps the bomber reset closed: it stood open on 11,961 of these 12,142 boundaries and
    // the reset still was never permitted, because the drop budget never emptied.
    assert_eq!(
        ride.release_gate(),
        GATE_QUIET_8ACE,
        "the quiet 0x8ACE release gate moved; pinned {GATE_QUIET_8ACE:?}. A nonzero budget_zero or gate_permitted here would be a bomber reset that finally fired, and every difficulty-0 reading in this file would need re-measuring."
    );
}

/// 【P124a】The same band on a **second trajectory**: seed 0x291B, a different set of RNG
/// draws, a different bomber schedule, different frames where the gun explodes in the
/// player's hand. Nothing in the ride changed except the seed and the life table — same
/// ten targets, same warmup, same per-frame contract, no exemption wired.
///
/// Why this is the debt's remaining dimension: 【P119a】closed the perturbed pair **on the
/// full frame contract** and 【P121a】put a second *policy* on the byte-level replay
/// contract, but every number this band printed still came from one world. A gate that
/// reads "the latch survived 5,861 frames" off one seed cannot tell "the rule needs this"
/// from "this seed happened to leave the pair alone". Two censuses can: where they agree
/// the shape is not a coincidence of the draw, and where they disagree §5-A has a number
/// for how much of the band's coverage was luck.
#[test]
fn a_second_trajectory_rides_the_perturbed_pair_too() {
    let ride = perturbed_pair_ride(&BAND_291B, false);
    assert_band_census(&BAND_291B, &ride);
    assert_eq!(
        ride.frames, FRAMES_291B,
        "the 0x291B band rode {} frames, not the pinned {FRAMES_291B} — a death moved, so \
         the trajectory this band measured is not the one the ledger rides",
        ride.frames
    );
    assert_eq!(
        ride.fired, HITS_291B,
        "the 0x291B census moved (pinned {HITS_291B:?}) — these are equality pins, so a \
         target being reached more often is as much a finding as being reached less"
    );
    assert_eq!(
        (ride.pokes, ride.survived, ride.clobbered),
        (POKES_291B, SURVIVED_291B, CLOBBERED_291B),
        "the 0x291B latch shape moved: {} parked / {} survived a frame / {} taken over, \
         pinned {POKES_291B} / {SURVIVED_291B} / {CLOBBERED_291B}",
        ride.pokes,
        ride.survived,
        ride.clobbered
    );
    // 【P127a】Same shape claim on the second trajectory: a wave earned without the lever,
    // and a smaller one than 0x8ACE's — the quiet wave is not a constant of the seed family.
    assert_eq!(
        ride.wave_shape(),
        QUIET_WAVE_291B,
        "the quiet 0x291B band's wave shape moved; pinned {QUIET_WAVE_291B:?}"
    );
    // The point of the batch in one line: this is not the same world counted twice.
    assert_ne!(
        ride.fired, HITS_8ACE_P119A,
        "the second trajectory produced the 0x8ACE census exactly — either the seed stopped \
         reaching the world or one of the two censuses was copied"
    );

    // 【P131a】The gate on the second world: same verdict, different trajectory — 11,556 open
    // delay boundaries, zero permitted resets, and the next life armed with the paddle reading.
    assert_eq!(
        ride.release_gate(),
        GATE_QUIET_291B,
        "the quiet 0x291B release gate moved; pinned {GATE_QUIET_291B:?}"
    );
}

/// The band has to be able to fail. Parking a **different** pair in the model than
/// the machine was given — one poke, bytes swapped — must break the ride, and break
/// it on an axis that carries the latch rather than going unnoticed.
#[test]
fn the_ride_notices_a_latch_the_model_parked_wrong() {
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let caught = std::panic::catch_unwind(|| perturbed_pair_ride(&BAND_8ACE, true));
    std::panic::set_hook(previous_hook);
    let message = caught
        .err()
        .and_then(|payload| payload.downcast_ref::<String>().cloned())
        .expect("a model parked against a different pair rode on as if nothing happened");
    assert!(
        message.contains("sound_pair") || message.contains("speaker") || message.contains("latch"),
        "the ride did catch the misparked latch, but not on an axis that carries it: {message}"
    );
    println!("the perturbed ride bites: a swapped park broke the frame contract");
}

/// 【P125a】The cross product's empty cell: **the same two worlds played by a different
/// player**. 【P124a】rode a second seed with the same policy and found the four gate-order
/// branches still at 6-8 hits, which it read as "rarity is how the bot plays, not the draw"
/// — a claim about the player, tested with the player dimension welded shut. This band opens
/// that cell: [`BotPolicy::Spray`] (tuning-ledger row 0 — cadence only, no steering, the
/// barrel left wherever the game put it), same seeds, same ten targets, same per-frame
/// contract, nothing added to the harness.
///
/// ★It goes the other way than "more frames of the same player", and the reading is sharper
/// for that: spray reaches **exactly three** of the ten branches, the same three on both
/// seeds, and the other seven are hard zeros. The three it reaches are precisely the targets
/// whose [`GateNeed`] asks for nothing beyond the pair being quiet (`Quiet` / `BothShut`);
/// the seven it loses are precisely the ones whose gates need a busy world — `$6CD7 != 0`,
/// the live-bomb count recomputed every frame, or `$42D5 != 0`, the live-bomber count. A
/// player that dies every ~650-1,400 frames never sees a bomber wave. So the 6-8 hits on the
/// cadenced bands are **progress-gated**: neither a third seed nor a third policy forces them,
/// and the seam that does already exists — the bomber-phase poke 【P109a】's directed band
/// rides, where these same targets hit hundreds to thousands of times.
///
/// The second reading is about the latch rather than the branches. The share of parked
/// boundaries still holding the parked pair at the frame end is 49.7% / 52.8% for the two
/// cadenced bands and 48.9% / 48.8% for these two: about half of all parked pairs live a
/// whole frame of the player whoever plays, so that number describes the pair's three
/// writers, not the bot.
#[test]
fn a_worse_player_rides_the_same_two_worlds() {
    let spray = perturbed_pair_ride(&BAND_8ACE_SPRAY, false);
    assert_band_census(&BAND_8ACE_SPRAY, &spray);
    assert_eq!(
        spray.frames, FRAMES_8ACE_SPRAY,
        "the 0x8ACE spray band rode {} frames over {:?}, not the pinned {FRAMES_8ACE_SPRAY} — \
         the lives this band measured are no longer the lives the ledger prints",
        spray.frames, spray.life_frames,
    );
    assert_eq!(
        spray.fired, HITS_8ACE_SPRAY,
        "the 0x8ACE spray census moved (pinned {HITS_8ACE_SPRAY:?}); the zeros are part of the \
         pin, so a branch appearing here is as much a finding as one disappearing"
    );
    assert_eq!(
        (spray.pokes, spray.survived, spray.clobbered),
        SHAPE_8ACE_SPRAY,
        "the 0x8ACE spray latch shape moved: {} parked / {} survived / {} taken over, pinned \
         {SHAPE_8ACE_SPRAY:?}",
        spray.pokes,
        spray.survived,
        spray.clobbered,
    );

    let other = perturbed_pair_ride(&BAND_291B_SPRAY, false);
    assert_band_census(&BAND_291B_SPRAY, &other);
    assert_eq!(
        other.frames, FRAMES_291B_SPRAY,
        "the 0x291B spray band rode {} frames over {:?}, not the pinned {FRAMES_291B_SPRAY}",
        other.frames, other.life_frames,
    );
    assert_eq!(
        other.fired, HITS_291B_SPRAY,
        "the 0x291B spray census moved (pinned {HITS_291B_SPRAY:?})"
    );
    assert_eq!(
        (other.pokes, other.survived, other.clobbered),
        SHAPE_291B_SPRAY,
        "the 0x291B spray latch shape moved: {} parked / {} survived / {} taken over, pinned \
         {SHAPE_291B_SPRAY:?}",
        other.pokes,
        other.survived,
        other.clobbered,
    );

    // ★The rule the two spray bands agree on, stated against the table rather than against a
    // remembered list: the worse player reaches a branch **iff** its honest gate needs nothing
    // but the pair being quiet.
    for (index, target) in TARGETS.iter().enumerate() {
        let needs_a_busy_world = !matches!(target.need, GateNeed::Quiet | GateNeed::BothShut);
        assert_eq!(
            (
                HITS_8ACE_SPRAY[index] > 0,
                HITS_291B_SPRAY[index] > 0,
                !needs_a_busy_world
            ),
            (
                !needs_a_busy_world,
                !needs_a_busy_world,
                !needs_a_busy_world
            ),
            "target {} ({:?}) broke the rule: the spray player reaches exactly the branches \
             whose gates need neither a live bomb nor a live bomber, and the two worlds agreed \
             on that set",
            target.name,
            target.need,
        );
        // And nothing is lost the other way round: whatever the worse player reaches, the
        // shipped player reached too, on both seeds.
        if HITS_8ACE_SPRAY[index] > 0 {
            assert!(
                HITS_8ACE_P119A[index] > 0 && HITS_291B[index] > 0,
                "target {} shows up for the worse player but not for the shipped one — the \
                 cadenced census would have to be re-read, not this band",
                target.name,
            );
        }
    }

    // The latch reading, computed from the four pinned shapes rather than from a fifth ride.
    let shares = [
        (
            SHAPE_8ACE_P119A.1 * 1_000 / SHAPE_8ACE_P119A.0,
            "0x8ACE cadenced",
        ),
        (SURVIVED_291B * 1_000 / POKES_291B, "0x291B cadenced"),
        (
            SHAPE_8ACE_SPRAY.1 * 1_000 / SHAPE_8ACE_SPRAY.0,
            "0x8ACE spray",
        ),
        (
            SHAPE_291B_SPRAY.1 * 1_000 / SHAPE_291B_SPRAY.0,
            "0x291B spray",
        ),
    ];
    let lowest = *shares.iter().map(|(share, _)| share).min().unwrap();
    let highest = *shares.iter().map(|(share, _)| share).max().unwrap();
    assert!(
        highest - lowest <= 60,
        "the share of parked boundaries whose pair survives a whole frame is no longer \
         player-independent: {shares:?} spans {} per mille, pinned inside 60",
        highest - lowest,
    );
    println!(
        "[sound-ride] parked-pair survival share (per mille): {:?}",
        shares
            .iter()
            .map(|(share, band)| format!("{band}={share}"))
            .collect::<Vec<_>>()
    );
}

/// 【P126a】The seam is a **parking place**, not a licence: parking the phase moves exactly
/// one field of the snapshot and paints nothing. Same discipline as
/// [`sabotage_domain::Game::park_sound_pair`]'s witnesses — if a park reached more than the
/// byte it names, the band below would be able to smuggle a change into a frame.
#[test]
fn parking_the_bomber_phase_moves_exactly_one_field() {
    let parked = domain_opening_seeded(Bcd16::new(0x34, 0x12), 0x8ACE);
    let control = domain_opening_seeded(Bcd16::new(0x34, 0x12), 0x8ACE);
    assert_eq!(
        diff_fields(parked.snapshot(), control.snapshot()),
        Vec::<String>::new(),
        "two openings on one seed must start identical, or the diff below proves nothing"
    );
    let mut parked = parked;
    parked.park_bomber_phase(1);
    let diffs = diff_fields(parked.snapshot(), control.snapshot());
    assert_eq!(
        diffs.len(),
        1,
        "parking $42DA moved {diffs:?} — it is supposed to move one field"
    );
    assert!(
        diffs[0].starts_with("bomber_mode"),
        "the one field a phase park moved should be bomber_mode: {diffs:?}"
    );
    assert_eq!(
        parked.page().page(),
        control.page().page(),
        "handing a session the phase byte painted a page it had not drawn"
    );
}

/// ★The seam reaches the game's **own** gate writers, and nothing else does. Two domain
/// sessions on one seed, no board anywhere: one is handed `$42DA = 1` at every boundary, the
/// other is left alone. The parked one gets a live bomber at frame 29 and a falling bomb at
/// frame 50 — `$42D5` and `$6CD7` filled in by `$62B7` and `$6A12`, which this test never
/// writes — peaks at 3 bombers / 2 bombs, and dies of the wave at frame 283. The control
/// stays at 0 / 0 to the same frame, and structurally cannot move: `update_bomb_drop` returns
/// the moment `bomber_mode` is zero. This is 【P109a】's argument re-run on the model alone,
/// and it is why 【P125a】's seven missing branches were never a probability problem.
#[test]
fn a_parked_phase_lets_the_game_open_both_gates_itself() {
    let mut parked = domain_opening_seeded(Bcd16::new(0x34, 0x12), 0x8ACE);
    let mut control = domain_opening_seeded(Bcd16::new(0x34, 0x12), 0x8ACE);
    parked.warm_init();
    control.warm_init();
    let mut first_bomber = None;
    let mut first_bomb = None;
    let mut control_peaks = (0u8, 0u8);
    let mut parked_peaks = (0u8, 0u8);
    let mut death = None;
    for frame in 0..900u32 {
        parked.park_bomber_phase(1);
        parked.tick(0, [false, false]);
        control.tick(0, [false, false]);
        let p = parked.snapshot();
        let c = control.snapshot();
        if first_bomber.is_none() && p.active_bomber_count > 0 {
            first_bomber = Some(frame);
        }
        if first_bomb.is_none() && p.active_bomb_count > 0 {
            first_bomb = Some(frame);
        }
        control_peaks = (
            control_peaks.0.max(c.active_bomber_count),
            control_peaks.1.max(c.active_bomb_count),
        );
        parked_peaks = (
            parked_peaks.0.max(p.active_bomber_count),
            parked_peaks.1.max(p.active_bomb_count),
        );
        if p.restart_pending {
            death = Some((frame, c.restart_pending));
            break;
        }
    }
    assert_eq!(
        (first_bomber, first_bomb, parked_peaks),
        (Some(29), Some(50), (3, 2)),
        "the parked session's wave moved: first bomber {first_bomber:?}, first bomb \
         {first_bomb:?}, peaks {parked_peaks:?}"
    );
    assert_eq!(
        control_peaks,
        (0, 0),
        "the untouched session produced a bomber or a bomb ({control_peaks:?}) — then bombs \
         do not need the phase byte and this whole band argues about nothing"
    );
    assert_eq!(
        death,
        Some((283, false)),
        "the wave's lethal shape moved: {death:?} — the parked session should die at 283 \
         while the control is still playing"
    );
}

/// 【P126a】The band 【P125a】 asked for. That batch localised the seven branches no bot
/// reaches to one door — a gate that only a busy world opens — and said plainly that neither
/// a third seed nor a third policy would force them. This is the lever instead: hand both
/// sides the byte the game's own wave dispatch writes (`$42DA`, at every boundary), and let
/// the game fill **both gates** through its real writers. What the ride then asserts is the
/// full frame contract, unchanged: whole-page byte equality, the text axis, the `$C030`
/// budget, every exported field, no exemption wired.
///
/// ★Both worlds open all ten branches, and the shape of the census is the same world's shape
/// twice: the four gate-order targets that managed 6-8 hits on the quiet bands sit at 93-97
/// here (0x8ACE: 96 / 96 / 97 / 93; 0x291B: 77 / 77 / 77 / 76), `the-re-arm-sounds-row-9`
/// goes 347 → 2,315 and `a-re-arm-on-the-last-step` 41 → 290. The measured gate traffic says
/// the world really was busy — 3,828 boundaries with a live bomber (peak 4) and 947 with a
/// falling bomb (peak 2) on 0x8ACE — and every one of those boundaries compared a whole page
/// while it was.
///
/// ★【P127a 勘正】That last sentence used to end "…which is the first time a ride has carried
/// a bomber wave through the page axis at all", and the same batch also claimed the game's own
/// `$4118-$411D` writer path had never been reached by a ride. Both were false about the
/// **quiet** bands, and the counter-evidence was already in this file: with no poke anywhere,
/// the shipped player earns a live `$42DA` at **663 / 432** boundaries — peaking at exactly
/// `0x64`, the value `$4118-$411D` stores — and compares a whole page inside a live wave
/// **502 / 279** times ([`QUIET_WAVE_8ACE`] / [`QUIET_WAVE_291B`], now equality pins in the
/// two quiet-band tests). So this band is judged for what it changes: **concentration**, not
/// access. The busy-page share goes 41‰ → 690‰ on 0x8ACE and 23‰ → 635‰ on 0x291B (asserted
/// below from the pinned consts, never off a fresh ride), and the four door-order branches go
/// from 6-8 hits to 93-97. The lever concentrates a wave the player already earns; it does
/// not invent one.
///
/// ★The latch reading gets a correction from it too. 【P125a】 found the share of parked
/// boundaries whose pair survives a whole frame to be player-independent (48.8%-52.8%). Under
/// a live wave that share falls to 25.0% / 26.5%: the pair is not being left alone more
/// often by a worse player, it is being **taken over** by the game's own writers twice as
/// often because there is finally something happening to sound. So the honest phrasing is
/// two-tier — in a quiet world the share does not depend on who plays; in a busy one it
/// depends on how busy the world is, and the busy case is where "testing the evolution rather
/// than the poke" actually has teeth.
///
/// What the lever does *not* buy: the phase byte itself is given to both sides, so nothing on
/// that byte is judged on a poked boundary — everything downstream is (both gate bytes, the
/// bomb and flier records, the page, the sound pair, the score). And a band that pokes every
/// boundary never lets a wave end on its own terms: the game's `$40C9` bomber reset still
/// runs, and the next boundary hands the byte back. The wave is forced; the gates are not.
#[test]
fn the_bomber_phase_opens_the_branches_no_bot_reaches() {
    let eight = perturbed_pair_ride(&BAND_BOMBER_8ACE, false);
    assert_band_census(&BAND_BOMBER_8ACE, &eight);
    assert_eq!(
        eight.frames, FRAMES_BOMBER_8ACE,
        "the 0x8ACE wave band rode {} frames over {:?}, not the pinned {FRAMES_BOMBER_8ACE}",
        eight.frames, eight.life_frames,
    );
    assert_eq!(
        eight.fired, HITS_BOMBER_8ACE,
        "the 0x8ACE wave census moved (pinned {HITS_BOMBER_8ACE:?})"
    );
    assert_eq!(
        (eight.pokes, eight.survived, eight.clobbered),
        SHAPE_BOMBER_8ACE,
        "the 0x8ACE wave latch shape moved: {} parked / {} survived / {} taken over, pinned \
         {SHAPE_BOMBER_8ACE:?}",
        eight.pokes,
        eight.survived,
        eight.clobbered,
    );
    assert_eq!(
        (
            eight.phases_poked,
            eight.bomber_frames,
            eight.bomb_frames,
            eight.max_bombers,
            eight.max_bombs
        ),
        GATES_BOMBER_8ACE,
        "the wave this band forced changed shape on 0x8ACE: {} lever boundaries, {} with a \
         live bomber, {} with a falling bomb, peaks {}/{} (pinned {GATES_BOMBER_8ACE:?})",
        eight.phases_poked,
        eight.bomber_frames,
        eight.bomb_frames,
        eight.max_bombers,
        eight.max_bombs,
    );
    // 【P129a】The shadow of the bomber reset. Forcing the phase byte at every boundary hands
    // the frame head exactly the shape that reaches `$40C9` — a nonzero `$42DA` over an unarmed
    // `$42DB` — and yet the byte that reset is the only writer of stays at 0 on both worlds. So
    // "nobody has watched the phase fall back to zero" is not an artefact of only sampling that
    // byte at boundaries: there is no reset shadow anywhere either.
    assert_eq!(
        eight.difficulty_max, DIFFICULTY_MAX_BOMBER_8ACE,
        "the forced 0x8ACE band raised the difficulty to {} — that means the late entry at \
         `$40DD` ran, i.e. the bomber reset finally fired, and every difficulty-0 reading in \
         this file (the censuses, the latch shapes, the wave shares) needs re-measuring",
        eight.difficulty_max
    );
    assert_eq!(
        eight.busy_pages_compared, BUSY_PAGES_BOMBER_8ACE,
        "the number of whole-page comparisons made with a bomber or a bomb live moved: {} \
         (pinned {BUSY_PAGES_BOMBER_8ACE})",
        eight.busy_pages_compared,
    );

    // 【P131a】On the lever band the harness hands out the phase byte and never touches the
    // budget, and the gate stays shut for exactly the same reason: 5,550 open delay boundaries,
    // zero boundaries with an empty budget, zero permitted resets.
    assert_eq!(
        eight.release_gate(),
        GATE_FORCED_8ACE,
        "the forced 0x8ACE release gate moved; pinned {GATE_FORCED_8ACE:?}. A permitted reset here would mean forcing the phase byte was enough after all, and P129a's budget verdict was the wrong half of the story."
    );
    assert!(
        eight.targets_seen == N_TARGETS,
        "the lever was supposed to open every branch; {} of {N_TARGETS} were reached",
        eight.targets_seen,
    );

    let other = perturbed_pair_ride(&BAND_BOMBER_291B, false);
    assert_band_census(&BAND_BOMBER_291B, &other);
    assert_eq!(
        other.frames, FRAMES_BOMBER_291B,
        "the 0x291B wave band rode {} frames over {:?}, not the pinned {FRAMES_BOMBER_291B}",
        other.frames, other.life_frames,
    );
    assert_eq!(
        other.fired, HITS_BOMBER_291B,
        "the 0x291B wave census moved (pinned {HITS_BOMBER_291B:?})"
    );
    assert_eq!(
        (other.pokes, other.survived, other.clobbered),
        SHAPE_BOMBER_291B,
        "the 0x291B wave latch shape moved: {} parked / {} survived / {} taken over",
        other.pokes,
        other.survived,
        other.clobbered,
    );
    assert_eq!(
        (
            other.phases_poked,
            other.bomber_frames,
            other.bomb_frames,
            other.max_bombers,
            other.max_bombs
        ),
        GATES_BOMBER_291B,
        "the wave this band forced changed shape on 0x291B: {} / {} / {} with peaks {}/{}",
        other.phases_poked,
        other.bomber_frames,
        other.bomb_frames,
        other.max_bombers,
        other.max_bombs,
    );
    assert_eq!(
        other.difficulty_max, DIFFICULTY_MAX_BOMBER_291B,
        "the forced 0x291B band raised the difficulty to {} — it was pinned at the same zero as \
         0x8ACE, and a second world reaching the reset would break the whole-corpus-is-\
         difficulty-0 claim",
        other.difficulty_max
    );
    assert_eq!(
        other.busy_pages_compared, BUSY_PAGES_BOMBER_291B,
        "the busy-page count moved on 0x291B: {} (pinned {BUSY_PAGES_BOMBER_291B})",
        other.busy_pages_compared,
    );

    // 【P131a】And on its second world.
    assert_eq!(
        other.release_gate(),
        GATE_FORCED_291B,
        "the forced 0x291B release gate moved; pinned {GATE_FORCED_291B:?}"
    );
    assert_eq!(
        other.targets_seen, N_TARGETS,
        "0x291B reached {} of {N_TARGETS} branches under the lever",
        other.targets_seen,
    );

    // ★The batch in one loop: every branch 【P125a】's worse player never reached is reached
    // here, on both worlds, and reached hundreds of times rather than 6-8.
    for (index, target) in TARGETS.iter().enumerate() {
        if HITS_8ACE_SPRAY[index] == 0 {
            assert!(
                eight.fired[index] > 0 && other.fired[index] > 0,
                "target {} is still unreached with a live wave ({} / {}) — the progress-door \
                 story from P125a would need re-reading",
                target.name,
                eight.fired[index],
                other.fired[index],
            );
        }
    }

    // The two-tier latch reading: player-independent in a quiet world, world-dependent here.
    let quiet = [
        SHAPE_8ACE_P119A.1 * 1_000 / SHAPE_8ACE_P119A.0,
        SURVIVED_291B * 1_000 / POKES_291B,
        SHAPE_8ACE_SPRAY.1 * 1_000 / SHAPE_8ACE_SPRAY.0,
        SHAPE_291B_SPRAY.1 * 1_000 / SHAPE_291B_SPRAY.0,
    ];
    let busy = [
        SHAPE_BOMBER_8ACE.1 * 1_000 / SHAPE_BOMBER_8ACE.0,
        SHAPE_BOMBER_291B.1 * 1_000 / SHAPE_BOMBER_291B.0,
    ];
    assert!(
        quiet.into_iter().min().unwrap() >= 450,
        "the quiet-world survival share fell below the pinned 48.8%-52.8% band: {quiet:?}"
    );
    assert!(
        busy.into_iter().max().unwrap() <= 300,
        "under a forced wave the parked pair survived more of its frames than the measurement \
         said it would: {busy:?}"
    );
    println!("[sound-ride] survival share per mille — quiet {quiet:?}, busy {busy:?}");

    // ★【P127a 勘正】What the lever is actually worth, stated as a ratio instead of as a
    // discovery. P126a presented this band as the first ride to carry a wave through the page
    // axis; the quiet bands had already done that 502 / 279 times. The honest claim is how
    // much of a ride sits **inside** a live wave. Both sides come from pinned consts, so the
    // claim cannot drift away from the numbers it quotes and costs no extra ride.
    let quiet_share = [
        QUIET_WAVE_8ACE.busy_pages * 1_000 / FRAMES_8ACE,
        QUIET_WAVE_291B.busy_pages * 1_000 / FRAMES_291B,
    ];
    let lever_share = [
        BUSY_PAGES_BOMBER_8ACE * 1_000 / FRAMES_BOMBER_8ACE,
        BUSY_PAGES_BOMBER_291B * 1_000 / FRAMES_BOMBER_291B,
    ];
    for row in [
        ("0x8ACE", quiet_share[0], lever_share[0]),
        ("0x291B", quiet_share[1], lever_share[1]),
    ] {
        let (label, quiet, lever) = row;
        assert!(
            lever >= quiet * 10,
            "the lever was supposed to concentrate a state the player already earns, not top a \
             quiet world up a little: {} busy-page share {} per mille is not an order of \
             magnitude over the quiet band's {}",
            label,
            lever,
            quiet
        );
    }
    // The earned wave tops out at the byte the game's own writer stores — on both worlds, and
    // it has to be earned at all, or the wave-progress block is unreachable again.
    for row in [("0x8ACE", QUIET_WAVE_8ACE), ("0x291B", QUIET_WAVE_291B)] {
        let (label, quiet) = row;
        assert!(
            quiet.natural_phase > 0,
            "{label} earned no wave at all on a band that pokes nothing — the wave-progress \
             block at `$4118-$411D` is unreachable again"
        );
        assert_eq!(
            quiet.natural_phase_peak, 0x64,
            "{label} saw ${:02X} in the phase byte with no poke anywhere; `$4118-$411D` stores \
             $64, so either that block changed or something else owns the byte",
            quiet.natural_phase_peak
        );
    }
    println!(
        "[sound-ride] busy-page share per mille — quiet {quiet_share:?}, lever {lever_share:?}"
    );
}

/// 【P128a】The wave **cycle**, read off the two pinned quiet shapes: no ride, no fresh
/// measurement, so the claim cannot drift from the numbers it argues about.
///
/// P127a settled that the quiet bands earn a phase without help, but a boundary count says
/// nothing about *what kind of thing* was earned. It is not a wave in any periodic sense. On
/// 0x8ACE 663 boundaries carry a nonzero `$42DA` — and they are **one** run of 663, inside one
/// life, that never ended; 0x291B is the same shape at 432. The game latches the byte once,
/// never releases it, and in neither of the two later lives of either ride does the byte come
/// back. ★So the "let a wave end on its own terms" debt is now stated more sharply than
/// P127a left it: across 23,879 boundaries ridden without ever touching `$42DA`, nobody has
/// watched that byte **fall back to zero** — including on bands that assert every frame that
/// the game's own clear at `$40C9` still runs.
#[test]
fn a_self_earned_phase_is_a_latch_that_never_releases() {
    for row in [("0x8ACE", QUIET_WAVE_8ACE), ("0x291B", QUIET_WAVE_291B)] {
        let (label, quiet) = row;
        assert_eq!(
            quiet.waves_started, 1,
            "{label} saw {} phase latches on a band that pokes nothing; the pinned reading is \
             exactly one per ride, so a second latch means the wave became periodic and every \
             busy-world number in this file needs re-reading",
            quiet.waves_started
        );
        assert_eq!(
            quiet.phase_clears, 0,
            "{label} watched a self-earned phase fall back to zero {} times — that is the game \
             releasing the latch, which no ride has ever observed; the debt wording has to \
             change before this number is allowed to stay",
            quiet.phase_clears
        );
        assert_eq!(
            quiet.longest_phase_run, quiet.natural_phase,
            "{label}'s phase surface ({}) is no longer one contiguous run (longest {}): the \
             latch broke into cycles, so the one-latch-per-ride reading is dead",
            quiet.natural_phase, quiet.longest_phase_run
        );
        // 【P129a】And the reason: the release at `$40C9` is gated on the wave's drop budget
        // running out, and it never ran out.
        assert_eq!(
            quiet.budget_zero_while_latched, 0,
            "{label} let its whole drop budget run out {} times inside a self-earned latch — \
             the bomber reset at `$40C9` became *permitted*, which no boundary of this ledger \
             has ever seen; find out what emptied `$42DB` before this number is allowed to stay",
            quiet.budget_zero_while_latched
        );
        assert!(
            quiet.budget_min_while_latched.unwrap() < quiet.budget_at_latch,
            "{label}'s budget floor ({:?}) is not under its arming value ({}): the wave armed \
             and never spent a bomb, so the drop path is not what holds the latch open",
            quiet.budget_min_while_latched,
            quiet.budget_at_latch
        );
        assert_eq!(
            quiet.difficulty_max, 0,
            "{label} rode up to difficulty {} — the late entry at `$40DD` ran, and with it dies \
             the claim that this ledger's whole corpus sits at difficulty 0",
            quiet.difficulty_max
        );
    }
    // The whole-file reading in one expression: the four bands ride 33,869 boundaries between
    // them and not one of them ever reached the bomber reset.
    assert_eq!(
        QUIET_WAVE_8ACE.difficulty_max
            + QUIET_WAVE_291B.difficulty_max
            + DIFFICULTY_MAX_BOMBER_8ACE
            + DIFFICULTY_MAX_BOMBER_291B,
        0,
        "some band in this file finally reached the bomber reset — re-read the difficulty-0 \
         corpus claim in the §5-A debt list before trusting any pinned census"
    );
}

/// 【P131a】The const-only witness: the bomber reset is locked by the **drop budget**, and the
/// delay standing in front of it is innocent.
///
/// Read the four gate shapes as one claim. Before the frame head will run the bomber reset it asks
/// two questions — is the delay empty, and is the drop budget empty — and 【P129a】could only
/// answer "the budget never empties", leaving the first question unasked. Both are answered here on
/// all four bands: the delay was empty on at least 98% of every band's boundaries, the budget was
/// empty on none of the 33,869 boundaries ridden, and the conjunction the reset needs never held.
///
/// The second half is where the mechanism is. The byte keeping the lock is not a difficulty number:
/// it is the **paddle reading** the restart tail stores into the budget — the last `read_paddle`
/// result of the restart's calibration, `$34` for a paddle line that reads discharged — while the
/// wave flip arms the same byte with `(difficulty + 1) * 4`, which is 4 at difficulty 0 and is still
/// what a *first* life latches at. So how many bombs a life must drop before its wave may end is
/// set by the input model rather than by the difficulty curve. That is a faithful copy of the
/// machine, and it is also the honest reason this whole corpus contains exactly one difficulty.
///
/// What this does **not** prove: that a real Apple II hands the game the same value. The emulator's
/// paddle line reads discharged on the first sample and the domain inherits whatever its input model
/// says; nothing here was measured against hardware. And no band in this file has ever *opened* the
/// gate — the difficulty law at the end of the loop is written for the first ride that does, and is
/// right now unexercised **on these four bands**.
///
/// 【P132a 补充】It has since been put to a ride: the release band handed both sides an empty
/// budget, three boundaries carried the conjunction, and the difficulty rose to 1 — see
/// `an_empty_drop_budget_opens_the_bomber_reset_on_the_board`. So the law is no longer unexercised,
/// and the masking exception (a reset landing in a life's last frame) still is.
#[test]
fn the_bomber_reset_is_locked_by_the_drop_budget_not_by_the_delay() {
    /// What the wave flip arms the budget with at difficulty 0: `(difficulty + 1) * 4`.
    const WAVE_FLIP_ARMING: u8 = 4;
    // The pinned literal above is the domain's own normalisation, not a number this file invented.
    assert_eq!(
        NEUTRAL_PADDLE_BUDGET,
        read_paddle_value(0),
        "the budget the restarts armed is no longer what read_paddle returns for a discharged \
         paddle line — either the normalisation moved or the restart tail stopped storing the \
         paddle reading, and the attribution this test is named after is void either way"
    );
    for (label, gate) in [
        ("quiet 0x8ACE", GATE_QUIET_8ACE),
        ("quiet 0x291B", GATE_QUIET_291B),
        ("forced 0x8ACE", GATE_FORCED_8ACE),
        ("forced 0x291B", GATE_FORCED_291B),
    ] {
        // 1 · The delay gate stands open nearly all the time, so it cannot be the blocker.
        assert!(
            gate.delay_zero * 10 >= gate.frames * 9,
            "{label}: only {} of {} boundaries had an empty delay — the reset would be blocked \
             upstream of the budget, and the attribution in this test's name is void",
            gate.delay_zero,
            gate.frames
        );
        // 2 · The budget is what blocks it: never empty anywhere in the corpus.
        assert_eq!(
            gate.budget_zero, 0,
            "{label}: the drop budget emptied on {} boundaries — that is a permitted bomber \
             reset, so P128a's latch-never-releases finding and every difficulty-0 reading in \
             this file need re-measuring",
            gate.budget_zero
        );
        // 3 · And the conjunction the reset actually reads never held either.
        assert_eq!(
            gate.gate_permitted, 0,
            "{label}: {} boundaries carried empty delay, empty budget and a live phase byte — the \
             frame head should have run the reset on each of them, so the difficulty law at the \
             end of this loop has something to say about it",
            gate.gate_permitted
        );
        // 4 · Who armed the budget the life then rode.
        let armed = gate.budget_at_restart.expect(
            "every band in this file rides more than one life, so a ride that read no restart \
             boundary has stopped crossing lives and can say nothing about who arms the budget",
        );
        assert_ne!(
            armed, WAVE_FLIP_ARMING,
            "{label}: the next life opened on the wave flip's own arming value, so the paddle \
             store at the end of the restart tail is no longer the writer that wins"
        );
        assert_eq!(
            armed, NEUTRAL_PADDLE_BUDGET,
            "{label}: the next life opened with {armed} in the budget instead of the neutral \
             paddle reading {NEUTRAL_PADDLE_BUDGET} — a third writer of that byte has appeared"
        );
        // 5 · Nothing in the ride outgrew the arming it was handed.
        assert_eq!(
            gate.budget_max, NEUTRAL_PADDLE_BUDGET,
            "{label}: the budget peaked at {}, outside both known armers ({WAVE_FLIP_ARMING} from \
             the wave flip at difficulty 0, {NEUTRAL_PADDLE_BUDGET} from the restart's paddle \
             store) — difficulty_max is {} and a nonzero there would explain a larger arming",
            gate.budget_max, gate.difficulty_max
        );
        // 6 · The law: a permitted reset raises the difficulty, because the reset falls through
        // into the late entry and nothing else writes that byte. One masking case exists — the
        // restart itself zeroes the difficulty — so a gate landing in a life's final frame loses
        // its rise along with the life, which is what `restarts_read` licenses here.
        if gate.gate_permitted != 0 {
            assert!(
                gate.difficulty_max != 0 || gate.restarts_read != 0,
                "{label}: {} boundaries permitted the bomber reset, yet the difficulty never left \
                 0 and the ride never restarted — the model's reset-to-late-entry chain is not \
                 the machine's chain",
                gate.gate_permitted
            );
        }
    }
}

/// 【P132a】The budget seam is a parking place too: handing a session an empty drop quota moves
/// exactly one field of the snapshot and paints nothing. Same discipline as
/// [`sabotage_domain::Game::park_bomber_phase`]'s and [`sabotage_domain::Game::park_sound_pair`]'s
/// witnesses — if a park reached past the byte it names, the band below could smuggle a change
/// into a frame and the reset finding would be about the seam rather than about the game.
#[test]
fn parking_the_drop_budget_moves_exactly_one_field() {
    let parked = domain_opening_seeded(Bcd16::new(0x34, 0x12), 0x8ACE);
    let control = domain_opening_seeded(Bcd16::new(0x34, 0x12), 0x8ACE);
    assert_eq!(
        diff_fields(parked.snapshot(), control.snapshot()),
        Vec::<String>::new(),
        "two openings on one seed must start identical, or the diff below proves nothing"
    );
    let mut parked = parked;
    parked.park_bomb_drop_budget(0);
    let diffs = diff_fields(parked.snapshot(), control.snapshot());
    assert_eq!(
        diffs.len(),
        1,
        "parking $42DB moved {diffs:?} — it is supposed to move one field"
    );
    assert!(
        diffs[0].starts_with("bomb_drop_counter"),
        "the one field a budget park moved should be bomb_drop_counter: {diffs:?}"
    );
    assert_eq!(
        parked.page().page(),
        control.page().page(),
        "handing a session a drop quota painted a page it had not drawn"
    );
}

/// ★The release chain exists in the model alone — no board, no bot, nothing but the frame head
/// and a byte handed to it. Two domain sessions on one seed, both handed `$42DA = 1` at every
/// boundary; only one is also handed an **empty** drop budget `$42DB` (while it still sits at
/// difficulty 0, the same self-terminating rule the board band uses).
///
/// The parked one has its phase byte taken back **in the first frame body** — there is no
/// half-frame of an armed wave at all — and the same frame body leaves difficulty 1 and both
/// threshold bytes at table entry 1. The control never has its byte taken back and never leaves
/// difficulty 0, and it structurally cannot: the bomber gate at `$40BF` falls through to the reset
/// only when the budget reads zero.
///
/// Why this needs to be said without a board: 【P131a】 could only report that the gate was never
/// *permitted*. This is the other half — given permission, the domain runs the same reset the
/// listing describes, and the two numbers it leaves behind are the ROM tables' entry 1, which
/// until this batch no ride had ever asked the machine to load.
#[test]
fn a_parked_budget_lets_the_game_clear_its_own_wave() {
    let mut parked = domain_opening_seeded(Bcd16::new(0x34, 0x12), 0x8ACE);
    let mut control = domain_opening_seeded(Bcd16::new(0x34, 0x12), 0x8ACE);
    parked.warm_init();
    control.warm_init();
    let mut clear = None;
    let mut rise = None;
    let mut control_clear = None;
    let mut control_difficulty = 0u8;
    let mut ticks = 0u32;
    let mut deaths = (false, false);
    for frame in 0..400u32 {
        if parked.snapshot().restart_pending || control.snapshot().restart_pending {
            deaths = (
                parked.snapshot().restart_pending,
                control.snapshot().restart_pending,
            );
            break;
        }
        let at_zero = parked.snapshot().difficulty == 0;
        parked.park_bomber_phase(1);
        control.park_bomber_phase(1);
        if at_zero {
            parked.park_bomb_drop_budget(0);
        }
        parked.tick(0, [false, false]);
        control.tick(0, [false, false]);
        ticks += 1;
        let p = parked.snapshot();
        if p.bomber_mode == 0 && clear.is_none() {
            clear = Some(frame);
            rise = Some((
                p.difficulty,
                p.para_drop_threshold,
                p.flier_create_threshold,
            ));
        }
        let c = control.snapshot();
        if c.bomber_mode == 0 && control_clear.is_none() {
            control_clear = Some(frame);
        }
        control_difficulty = control_difficulty.max(c.difficulty);
    }
    assert_eq!(
        (clear, rise),
        (Some(0), Some((1, PARA_THRESHOLDS_1, FLIER_THRESHOLDS_1)),),
        "the parked session's reset moved: byte taken back at {clear:?}, and the frame body left \
         (difficulty, thresholds) at {rise:?} — pinned difficulty 1 with both thresholds at table \
         entry 1 ({PARA_THRESHOLDS_1} / {FLIER_THRESHOLDS_1})"
    );
    assert_eq!(
        (control_clear, control_difficulty),
        (None, 0),
        "the session that kept its budget had its wave taken back at {control_clear:?} or read a \
         difficulty of {control_difficulty} — then the budget is not what holds the reset, and the \
         whole of P129a/P131a's attribution is wrong"
    );
    // ★Which session ran out of life says the reset did more than move three bytes: the one that
    // **kept** its budget is the one that reached the key loop, because its wave was allowed to
    // build — the same lethal wave 【P126a】 measured at 283. The parked session was still playing
    // when the window closed: its wave was taken back on the first frame and never came again.
    assert_eq!(
        (deaths, ticks),
        (DEATHS_AT_WINDOW_END, RELEASE_WINDOW_TICKS),
        "the model-only window closed on {deaths:?} after {ticks} ticks instead of \
         {DEATHS_AT_WINDOW_END:?} after {RELEASE_WINDOW_TICKS} — the shape of the wave the seam \
         invited changed, so the frames pinned above are no longer the same world's"
    );
}

/// ★The board's answer to the question 【P131a】 left open: it proved the bomber reset was never
/// *permitted* on any of four bands (33,869 boundaries, not one with an empty drop budget) and
/// stated the law "a permitted reset raises the difficulty" as a rule no band had exercised. This
/// band hands the empty budget and the law fires on its first boundary.
///
/// ★What the machine did, boundary by boundary: the harness poked `$42DB` ← 0 and `$42DA` ← 1 on
/// the first boundary after the warmup (**one boundary per life — three lives, three pokes**,
/// because the poke is gated on the game still sitting at difficulty 0); at the very next boundary
/// the phase byte read **zero** and the difficulty read **1**. Both halves are the game's own
/// writes — inside a frame only the bomber reset clears `$42DA`, and only the late entry it falls
/// through writes `$42E0` — and the two threshold bytes the same frame body loaded are
/// `$440D[1]`/`$4413[1]`, which no ride in this ledger had ever asked the board to fetch. Every
/// boundary of this ride ran the unchanged full-frame contract, so the reset path was compared
/// byte for byte (`difficulty`, `delay_counter`, `bomber_mode`, `bomb_drop_counter`,
/// `para_drop_threshold`, `flier_create_threshold`, `wave_counter` all ride `diff_fields`): the
/// transcription of `$40C9` → `$40DD` matches the board.
///
/// ★What it costs is the other half of the finding. After the reset the wave never comes back
/// inside a life: zero boundaries with a live bomber, zero self-earned phase, zero wave starts,
/// across 10,541 frames. The frame head zeroes the wave counter on the way through `$40C9`, and the
/// mode counters need three wraps of 256 frames per wave step — six steps is ≈4,608 frames before
/// the wave flip can arm another bomber, longer than any life here (3,568 / 3,531 / 3,436). The same
/// arithmetic predicts 【P129a】's quiet latch independently: that one appeared 4,640 frames after
/// its life opened. So arming a wave empty does not just end it, it ends bomber traffic for the
/// rest of the life — which is why this band's census has none of the seven progress-door branches.
#[test]
fn an_empty_drop_budget_opens_the_bomber_reset_on_the_board() {
    let ride = perturbed_pair_ride(&BAND_RELEASE_8ACE, false);
    assert_band_census(&BAND_RELEASE_8ACE, &ride);
    assert_eq!(
        (ride.frames, ride.lives_ridden, ride.life_frames.as_slice()),
        (
            RELEASE_FRAMES,
            RELEASE_LIVES,
            RELEASE_LIFE_FRAMES.as_slice()
        ),
        "the release band's trajectory moved: {} frames over {} lives {:?}, pinned {} over {} \
         lives {:?}",
        ride.frames,
        ride.lives_ridden,
        ride.life_frames,
        RELEASE_FRAMES,
        RELEASE_LIVES,
        RELEASE_LIFE_FRAMES,
    );
    // The lever, counted separately from everything it explains: one poke per life, because the
    // game leaves difficulty 0 on the very frame it is handed the empty quota.
    assert_eq!(
        (
            ride.budgets_poked,
            ride.phases_poked,
            ride.release_gate_boundaries
        ),
        (3, 3, 3),
        "the lever's own count moved: {} budget boundaries, {} phase boundaries, {} boundaries \
         carrying the reset's conjunction — pinned 3 / 3 / 3, one poke per life",
        ride.budgets_poked,
        ride.phases_poked,
        ride.release_gate_boundaries
    );
    assert_eq!(
        (ride.forced_phase_cleared, ride.first_clear_frame),
        (3, 122),
        "the game's own clear of a forced wave moved: {} clears, first at frame {} (pinned 3 at \
         122) — a clear that stops happening means `$40C9` stopped running, and a clear that \
         starts happening without the lever means P131a's budget verdict was wrong",
        ride.forced_phase_cleared,
        ride.first_clear_frame,
    );
    assert_eq!(
        (ride.first_rise_frame, ride.difficulty_max),
        (122, 1),
        "the difficulty reading moved: first rise at frame {}, highest value {} (pinned 122 / 1) \
         — this is the corpus's only difficulty-above-zero coverage, and every other pinned shape \
         in this file is still difficulty 0",
        ride.first_rise_frame,
        ride.difficulty_max,
    );
    assert_eq!(
        ride.first_clear_frame, ride.first_rise_frame,
        "the clear and the rise landed on different boundaries ({}/{}), so the reset no longer \
         falls through to the late entry in one frame body",
        ride.first_clear_frame, ride.first_rise_frame
    );
    // ★The tables' other five entries get their first board witness here.
    assert_eq!(
        ride.thresholds_at_rise,
        Some((PARA_THRESHOLDS_1, FLIER_THRESHOLDS_1)),
        "the two threshold bytes the reset's late entry loaded were {:?}, not table entry 1 \
         ({PARA_THRESHOLDS_1} / {FLIER_THRESHOLDS_1}) — either the tables are wrong or the index \
         the late entry used was not the new difficulty",
        ride.thresholds_at_rise,
    );
    // ★The cost: a life that has spent its wave gets no bomber back.
    assert_eq!(
        (
            ride.natural_phase,
            ride.waves_started,
            ride.bomber_frames,
            ride.bomb_frames
        ),
        (0, 0, 0, 0),
        "the world after the reset is no longer empty of bombers: {} boundaries with a self-earned \
         phase, {} wave starts, {} with a live bomber, {} with a falling bomb (pinned all zero) — \
         the ≈4,608-frame reading of the mode counters would need re-deriving",
        ride.natural_phase,
        ride.waves_started,
        ride.bomber_frames,
        ride.bomb_frames,
    );
    // ★P131a's law, exercised for the first time: gate permitted ⇒ difficulty rose. Before this
    // band the law had never been put to a ride at all.
    assert!(
        ride.release_gate_boundaries > 0 && ride.difficulty_max > 0,
        "the law broke: {} boundaries carried the reset's conjunction and the difficulty stayed at \
         {} — the model's reset-to-late-entry chain is not the board's",
        ride.release_gate_boundaries,
        ride.difficulty_max,
    );
}

/// 【P132a】`$440D[1]` / `$4413[1]` — the second entry of the two difficulty tables, i.e. what a
/// difficulty of 1 loads. Taken through the domain's own tables rather than retyped, so the band
/// above pins the **table** against the board and not a number this file remembered.
const PARA_THRESHOLDS_1: u8 = sabotage_domain::rules::PARA_THRESHOLDS[1];
/// 【P132a】See [`PARA_THRESHOLDS_1`].
const FLIER_THRESHOLDS_1: u8 = sabotage_domain::rules::FLIER_THRESHOLDS[1];

/// 【measured · P132a】The release band's whole ride: 10,541 frames over 3 lives.
const RELEASE_FRAMES: u32 = 10_541;
/// 【measured · P132a】See [`RELEASE_FRAMES`].
const RELEASE_LIVES: u32 = 3;
/// 【measured · P132a】See [`RELEASE_FRAMES`].
const RELEASE_LIFE_FRAMES: [u32; 3] = [3_568, 3_531, 3_436];
/// 【measured · P132a】Which session had reached the key loop when the model-only window closed:
/// **the control** — the one that kept its budget and so let its wave build — while the parked
/// session was still playing. The order is the finding, not bookkeeping.
const DEATHS_AT_WINDOW_END: (bool, bool) = (false, true);
/// 【measured · P132a】How many ticks that window ran before the control died (【P126a】's
/// wave-kills-the-player frame, seen one boundary later as the pending flag).
const RELEASE_WINDOW_TICKS: u32 = 284;

/// ★The difficulty ladder, walked on the board rather than read out of a listing.
///
/// 【P132a】 got one reset: it handed the world an empty drop budget until the game left difficulty
/// 0, and let go. This band holds the same empty budget until the game reaches the ceiling
/// [`DIFFICULTY_CEILING`], which means the reset is permitted again after every `LDA #$64` delay
/// re-arm — so the same `$40C9` → `$40DD` fall-through runs five times in one life instead of once.
///
/// ★What the board returned, and what none of this ledger had before: all six entries of both ROM
/// threshold tables. `$440D`/`$4413` read (80, 64), (120, 100), (160, 144), (200, 174), (230, 214),
/// (254, 254) as the ride passed levels 0 through 5 — decimal, i.e. `PARA_THRESHOLDS`/
/// `FLIER_THRESHOLDS` entry by entry. Entry 0 was known from init and entry 1 from 【P132a】;
/// entries 2..=5 existed in this repository only as transcribed bytes with no ride ever having
/// loaded them. Now every one of them has been read off both worlds, on a boundary where the
/// difficulty byte sitting next to it named the index, with the whole frame contract comparing
/// `difficulty`, `para_drop_threshold` and `flier_create_threshold` byte for byte.
///
/// ★The geometry is the second finding, and it is seed-independent: level k first appears at
/// [`LADDER_FIRST_BOUNDARIES[k]`] on **both** 0x8ACE and 0x291B, so each step costs exactly
/// [`LADDER_LEVEL_STEP`] = 101 boundaries, which is `LDA #$64` plus the boundary that spends it.
/// Neither side was told that number; it is what the delay counter does to a reset that keeps being
/// permitted.
///
/// ★And 【P131a】's unexercised law is exercised: it said a permitted reset must raise the
/// difficulty, having never seen one permitted. Here the conjunction holds [`LADDER_PERMITTED_RESETS`]
/// = 10 times over two lives, and the ladder has exactly five levels to give per life — ten gates,
/// ten rises, none left over.
#[test]
fn the_difficulty_ladder_walks_to_its_ceiling_on_the_board() {
    let ride = perturbed_pair_ride(&BAND_LADDER_8ACE, false);
    assert_band_census(&BAND_LADDER_8ACE, &ride);
    assert_eq!(
        (ride.frames, ride.lives_ridden, ride.life_frames.as_slice()),
        (
            LADDER_FRAMES_8ACE,
            LADDER_LIFE_FRAMES_8ACE.len() as u32,
            LADDER_LIFE_FRAMES_8ACE.as_slice()
        ),
        "the ladder band's trajectory moved: {} frames over {} lives {:?}, pinned {} over {} \
         lives {:?}",
        ride.frames,
        ride.lives_ridden,
        ride.life_frames,
        LADDER_FRAMES_8ACE,
        LADDER_LIFE_FRAMES_8ACE.len() as u32,
        LADDER_LIFE_FRAMES_8ACE,
    );
    assert_eq!(
        (ride.fired, (ride.pokes, ride.survived, ride.clobbered)),
        (LADDER_HITS_8ACE, LADDER_SHAPE_8ACE),
        "the ladder band's census moved: {:?} hits in the shape {:?}, pinned {:?} in {:?} — this \
         ride's world is no longer the one the ladder was climbed in",
        ride.fired,
        (ride.pokes, ride.survived, ride.clobbered),
        LADDER_HITS_8ACE,
        LADDER_SHAPE_8ACE,
    );
    assert_eq!(
        ride.difficulty_max, DIFFICULTY_CEILING,
        "the ride topped out at difficulty {}, not the ceiling {DIFFICULTY_CEILING} that `$40D9` \
         guards — either the ladder stopped short or the ceiling moved",
        ride.difficulty_max
    );
    assert_eq!(
        ride.first_frame_at_difficulty, LADDER_FIRST_BOUNDARIES,
        "the ladder's own geometry moved: levels first appeared at {:?}, pinned {:?} — these six \
         numbers are identical on both worlds, so a change here is a change in the frame head, not \
         in this seed's luck",
        ride.first_frame_at_difficulty, LADDER_FIRST_BOUNDARIES,
    );
    assert_eq!(
        ride.difficulty_hist, LADDER_HIST_8ACE,
        "the ride spent its boundaries differently per level: {:?}, pinned {:?}",
        ride.difficulty_hist, LADDER_HIST_8ACE
    );
    // The step: one permitted reset per level, one level per delay re-arm. Level 0 → 1 is the
    // exception the warmup writes, so the claim is about the five boundaries a ride can only reach
    // by being permitted four more times.
    for level in 2..=DIFFICULTY_CEILING as usize {
        let before = ride.first_frame_at_difficulty[level - 1]
            .expect("a ride that reached a level reached the one below it");
        let here = ride.first_frame_at_difficulty[level]
            .expect("the pinned ladder reached every level below the ceiling");
        assert_eq!(
            here - before,
            LADDER_LEVEL_STEP,
            "difficulty {level} first appeared {} boundaries after difficulty {}, pinned \
             {LADDER_LEVEL_STEP} — that pin is `LDA #$64` being re-armed by the reset itself, so \
             either the delay re-arm moved or the reset stopped being permitted on schedule",
            here - before,
            level - 1
        );
    }
    // ★The tables, entry by entry, including the four this ledger had never loaded.
    for (level, loaded) in ride.thresholds_at_difficulty.iter().enumerate() {
        assert_eq!(
            *loaded,
            Some((
                sabotage_domain::rules::PARA_THRESHOLDS[level],
                sabotage_domain::rules::FLIER_THRESHOLDS[level]
            )),
            "at difficulty {level} the board held ({}, {}) in `$440D`/`$4413`, not table entry \
             {level} ({}, {}) — the late entry indexes the two tables by the difficulty it just \
             stored, and until P133a only entries 0 and 1 had ever been witnessed loading",
            loaded.map_or(0, |t| t.0),
            loaded.map_or(0, |t| t.1),
            sabotage_domain::rules::PARA_THRESHOLDS[level],
            sabotage_domain::rules::FLIER_THRESHOLDS[level],
        );
    }
    // The lever, counted apart from what it explains, and the law it was there to exercise.
    assert_eq!(
        (
            ride.budgets_poked,
            ride.phases_poked,
            ride.release_gate_boundaries
        ),
        (
            LADDER_LEVER_BOUNDARIES,
            LADDER_LEVER_BOUNDARIES,
            LADDER_PERMITTED_RESETS
        ),
        "the lever's own count moved: {} budget boundaries and {} phase boundaries handing \
         {:?}, {} boundaries carrying the reset's conjunction (pinned {} / {} / {}) — ten gates is \
         two lives times the five levels the ladder has to give, and it is the ten rises the array \
         above accounts for",
        ride.budgets_poked,
        ride.phases_poked,
        ride.thresholds_at_difficulty,
        ride.release_gate_boundaries,
        LADDER_LEVER_BOUNDARIES,
        LADDER_LEVER_BOUNDARIES,
        LADDER_PERMITTED_RESETS
    );
}

/// The same ladder on the second world, because the geometry claim is "the frame head does this",
/// not "0x8ACE happens to do this". The two rides differ in exactly one place: how long the
/// unforced life at the ceiling runs (1,394 boundaries against 1,110), which is the player's
/// business and not the reset's.
#[test]
fn a_second_world_climbs_the_same_ladder_at_the_same_rate() {
    let ride = perturbed_pair_ride(&BAND_LADDER_291B, false);
    assert_band_census(&BAND_LADDER_291B, &ride);
    assert_eq!(
        (
            ride.frames,
            ride.life_frames.as_slice(),
            (ride.pokes, ride.survived, ride.clobbered)
        ),
        (
            LADDER_FRAMES_291B,
            LADDER_LIFE_FRAMES_291B.as_slice(),
            LADDER_SHAPE_291B
        ),
        "the second ladder ride moved: {} frames, lives {:?}, shape {:?} (pinned {}, {:?}, {:?})",
        ride.frames,
        ride.life_frames,
        (ride.pokes, ride.survived, ride.clobbered),
        LADDER_FRAMES_291B,
        LADDER_LIFE_FRAMES_291B,
        LADDER_SHAPE_291B,
    );
    assert_eq!(
        ride.fired, LADDER_HITS_291B,
        "the second ladder ride's census moved: {:?}",
        ride.fired
    );
    assert_eq!(
        (
            ride.difficulty_max,
            ride.first_frame_at_difficulty,
            ride.release_gate_boundaries
        ),
        (
            DIFFICULTY_CEILING,
            LADDER_FIRST_BOUNDARIES,
            LADDER_PERMITTED_RESETS
        ),
        "this world climbed differently: max {}, levels at {:?}, {} permitted resets (pinned {}, \
         the same {:?} as 0x8ACE, {}) — the ladder's timing is the frame head's, not the seed's",
        ride.difficulty_max,
        ride.first_frame_at_difficulty,
        ride.release_gate_boundaries,
        DIFFICULTY_CEILING,
        LADDER_FIRST_BOUNDARIES,
        LADDER_PERMITTED_RESETS
    );
    assert_eq!(
        ride.difficulty_hist, LADDER_HIST_291B,
        "this world spent its boundaries differently per level: {:?}, pinned {:?} — only the last \
         entry is allowed to differ from 0x8ACE, and only because the unforced life is a different \
         length",
        ride.difficulty_hist, LADDER_HIST_291B
    );
    for (level, loaded) in ride.thresholds_at_difficulty.iter().enumerate() {
        assert_eq!(
            *loaded,
            Some((
                sabotage_domain::rules::PARA_THRESHOLDS[level],
                sabotage_domain::rules::FLIER_THRESHOLDS[level]
            )),
            "on the second world at difficulty {level} the tables loaded {loaded:?} instead of \
             ({}, {})",
            sabotage_domain::rules::PARA_THRESHOLDS[level],
            sabotage_domain::rules::FLIER_THRESHOLDS[level],
        );
    }
}

/// ★`$40D9` — the guard that makes the ceiling a ceiling — ridden for [`LADDER_MODEL_TICKS`] frames
/// without a board, a bot, or a page reader.
///
/// The band cannot answer this one, and the reason is worth keeping straight: the band **lets go**
/// of the budget at the ceiling on purpose, so on the board the reset is never permitted up there
/// and the guard is never asked. This ride does the opposite. It hands an armed wave and an empty
/// quota forever, past the ceiling, so the frame head is permitted to reset roughly every 101
/// boundaries for the whole window — and every one of those permissions lands on the branch that
/// reads the difficulty, sees the ceiling, and returns before the increment.
///
/// What the window shows: the ladder is climbed once — levels 1..=5 first read at ticks 1, 102,
/// 203, 304, 405, so every rung costs [`LADDER_LEVEL_STEP`] just as it does on the board, and
/// difficulty 0 is never read at a boundary at all because the first frame body already resets — and
/// the wave is then taken back
/// [`LADDER_MODEL_CLEARS_AT_CEILING`] more times with the difficulty **not moving**. The wave coming
/// back zero matters: inside a frame body the only writer of that zero is the bomber reset, so
/// those 492 are 492 resets that ran to completion at the ceiling and declined to make the ceiling
/// six. A model that ignored `$40D9` would be reading difficulty 6 within a second of gameplay.
#[test]
fn the_difficulty_ceiling_holds_while_the_reset_keeps_running() {
    for seed in [0x8ACE_u16, 0x291B] {
        let mut game = domain_opening_seeded(Bcd16::new(0x34, 0x12), seed);
        game.warm_init();
        let mut hist = [0u32; 6];
        let mut first_at = [0u32; 6];
        let mut clears = [0u32; 6];
        let mut rises = 0u8;
        let mut seen = 0u8;
        let mut ticks = 0u32;
        for tick in 1..=LADDER_MODEL_TICKS {
            assert!(
                !game.snapshot().restart_pending,
                "seed {seed:#06x}: the ceiling world killed the player at tick {tick}, so the \
                 window below is not the one that was measured"
            );
            game.park_bomber_phase(1);
            game.park_bomb_drop_budget(0);
            game.tick(0, [false, false]);
            ticks += 1;
            let snap = game.snapshot();
            assert!(
                snap.difficulty <= DIFFICULTY_CEILING,
                "seed {seed:#06x} at tick {tick}: difficulty read {} past the ceiling \
                 {DIFFICULTY_CEILING} — `$40D9` guards that line",
                snap.difficulty
            );
            let level = snap.difficulty as usize;
            hist[level] += 1;
            if first_at[level] == 0 {
                first_at[level] = tick;
            }
            if snap.bomber_mode == 0 {
                clears[level] += 1;
            }
            if snap.difficulty > seen {
                rises += 1;
                seen = snap.difficulty;
            }
        }
        assert_eq!(
            (ticks, rises, seen),
            (LADDER_MODEL_TICKS, DIFFICULTY_CEILING, DIFFICULTY_CEILING),
            "seed {seed:#06x}: {} ticks produced {} rises to difficulty {} (pinned \
             {LADDER_MODEL_TICKS} ticks and {DIFFICULTY_CEILING} rises to the ceiling) — the ladder \
             has exactly one rung per level, so a sixth rise means the guard stopped being asked",
            ticks,
            rises,
            seen
        );
        assert_eq!(
            (hist, first_at),
            (LADDER_MODEL_HIST, LADDER_MODEL_FIRST_LEVELS),
            "seed {seed:#06x}: the model spent its window differently — {hist:?} first seen at \
             {first_at:?} (pinned {:?} first seen at {:?}; the leading 0 means level 0 is never \
             observed at a boundary, because the first frame body already resets)",
            LADDER_MODEL_HIST,
            LADDER_MODEL_FIRST_LEVELS
        );
        assert_eq!(
            clears, LADDER_MODEL_CLEARS,
            "seed {seed:#06x}: the wave came back zero {clears:?} times by level (pinned \
             {LADDER_MODEL_CLEARS:?}) — the last entry is the count of completed resets **at** the \
             ceiling, and a ceiling that clears less often while the difficulty stays put means \
             `$40D9` now returns before the wave is taken back, which is a different game",
        );
        // Level 0 is **never** observed at a boundary here, so the first rung has no lower rung to
        // be measured against: the very first frame body already resets, which is why the board
        // bands' first step (122) is not this ride's (1). Pinned as a zero with its meaning.
        assert_eq!(
            first_at[0], 0,
            "seed {seed:#06x}: difficulty 0 was first read at tick {}, but this ride should never \
             read it at a boundary — the very first frame body already runs the reset",
            first_at[0]
        );
        for level in 2..=usize::from(DIFFICULTY_CEILING) {
            assert_eq!(
                first_at[level] - first_at[level - 1],
                LADDER_LEVEL_STEP,
                "seed {seed:#06x}: in the model too, level {level} came {} ticks after level {} \
                 (pinned {LADDER_LEVEL_STEP})",
                first_at[level] - first_at[level - 1],
                level - 1
            );
        }
        assert_eq!(
            (
                game.snapshot().para_drop_threshold,
                game.snapshot().flier_create_threshold
            ),
            (
                sabotage_domain::rules::PARA_THRESHOLDS[DIFFICULTY_CEILING as usize],
                sabotage_domain::rules::FLIER_THRESHOLDS[DIFFICULTY_CEILING as usize]
            ),
            "seed {seed:#06x}: after {LADDER_MODEL_TICKS} ticks at the ceiling the two threshold \
             bytes no longer sit at the ceiling's table entry ({} / {}) — the guard that stops the \
             difficulty also stops the late entry from indexing past the last entry, and those two \
             claims ride together",
            sabotage_domain::rules::PARA_THRESHOLDS[DIFFICULTY_CEILING as usize],
            sabotage_domain::rules::FLIER_THRESHOLDS[DIFFICULTY_CEILING as usize]
        );
    }
}

/// 【measured · P133a】The model-only ladder: 50,000 ticks of "hand the wave, hand the empty quota,
/// tick". `first_at[0]` stays 0 because level 0 is never observed at a boundary — the very first
/// frame body already resets. The board bands read level 1 at boundary 122 for the same reason plus
/// the 120 warmup frames they pay. See
/// [`the_difficulty_ceiling_holds_while_the_reset_keeps_running`].
const LADDER_MODEL_TICKS: u32 = 50_000;
/// 【measured · P133a】see [`LADDER_MODEL_TICKS`].
const LADDER_MODEL_HIST: [u32; 6] = [0, 101, 101, 101, 101, 49_596];
/// 【measured · P133a】see [`LADDER_MODEL_TICKS`].
const LADDER_MODEL_FIRST_LEVELS: [u32; 6] = [0, 1, 102, 203, 304, 405];
/// 【measured · P133a】One clear per level on the way up, then 492 at the ceiling: the guard firing
/// without ever stopping the reset. See [`LADDER_MODEL_TICKS`].
const LADDER_MODEL_CLEARS: [u32; 6] = [0, 1, 1, 1, 1, 492];
