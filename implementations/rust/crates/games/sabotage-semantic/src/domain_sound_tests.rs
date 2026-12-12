//! D4 differential: the sound player `$6C5C` (P69a) against `advance_sound`.
//!
//! **Oracle.** `$6C5C` is a registered semantic idiom
//! (`semantic_routines.rs`: `0x6c5c => make_sounds`), so [`run_routine`] here
//! runs the *semantic* implementation, not ROM bytes — it is not an
//! independent witness on its own. The shell-vs-reference-machine equivalence
//! is [`routine_equiv_tests`](crate::routine_equiv_tests)' job and it is
//! already discharged there for all four branches the player has, by name:
//! `no-force-advance` (mute closed, sounding effect → step), `no-force-play`
//! (idle, bomber gate closed → freeze), `no-force-set9` (idle, bomber gate
//! open → re-arm), `force-play` (mute open, effect `0` → freeze with the
//! `$05` buzz), `force-advance6` (mute open, effect `6` → step) and `random0`,
//! with `spkr` *and* `spkr_toggles` compared per instruction alongside full
//! RAM equality. What that leaves open — and what this file closes — is the
//! **state dimension**: the step counter, all ten effect rows, the voice
//! bytes themselves, and the `$C030` read-count formula
//! `reads = 9 · (voice != 0)` that the branch table has to predict.
//!
//! So each cell below asserts four things at once:
//!
//! 1. the exit `[$6CD5, $6CD6]` pair equals `advance_sound`'s;
//! 2. `$79` (the voice byte the speaker loop ran with) equals the predicted
//!    row byte, and `$76` equals the delay it reloaded;
//! 3. `bus.spkr` moved by exactly `tick.spkr_reads()` — the independent
//!    witness that the branch was the one the model names, since a frozen
//!    frame behind an open mute gate reads `$C030` nine times while an
//!    unfrozen silent frame reads it never. **Nine, not ten**: `$6CB8` is
//!    `A2 09` and the loop closes on `DEX`/`BNE` (`$6CCB`/`$6CCC`), which
//!    tests the counter after the decrement, so X runs `9..=1`. The P69
//!    spec's listing note says ten; the machine measures nine (every armed
//!    cell moves `spkr` by 9), and `spkr_reads` follows the machine. Same
//!    shape as the inner delay loop, `$6CC1 ldy $76` + `DEY`/`BPL`, which
//!    likewise runs its body before testing.
//! 5. nothing else moved, and the routine gave **all** of its registers back.
//!
//! Item 5 is stronger than hygiene. `$6C5C` pushes four bytes — `php`, `pha`,
//! `txa`/`pha`, `tya`/`pha` — and unwinds at `$6CCE` with `68 A8` / `68 AA` /
//! `68 28`: `pla`/`tay`, `pla`/`tax`, `pla` (restoring **A**) and `plp`, which
//! on this CPU takes the flags from the stack, not from A. So A, X, Y and the
//! flags all come back as they went in and `SP` comes back two bytes higher
//! only because `RTS` popped the return address. Every cell asserts that,
//! which is what licenses P69b to splice the same transition into a frame
//! model: the call is a closed transaction on registers and on RAM alike.
//!
//! The two gates are inputs, not state owned by the player: `$6CD7` is the
//! active-bomb count `$69D6` recounts (`stx` at `$69D8`, `inc $6CD7` at
//! `$6A12`) and `$42D5` the bomber count `$628A` recounts (`stx` at `$628F`,
//! `inc $42D5` at `$62B7`). Both are therefore naturally nonzero in play —
//! the positive controls below poke them to pin the *branch*, not to
//! resurrect dead code — and the natural band at the bottom reads them per
//! call rather than assuming `$00`.
//!
//! Effects `>= $0A` have no row: `$6CA6`'s `ASL A` has no range check, so the
//! pointer fetch walks off the ten-entry table at `$6D78` into erased code
//! RAM, which no machine in this repo models as anything but the `$FF` the
//! compiler erased it to. Those cells pin the pointer arithmetic and the
//! read-count formula, and deliberately not the byte behind the pointer (see
//! [`sabotage_domain::sound_tone`]).

use crate::domain_gate_forensics_tests::{apply, make_tape};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use sabotage_domain::{
    advance_sound, sound_tone, SoundGate, SoundTick, SOUND_BOMBER_ROAR, SOUND_IDLE,
    SOUND_STEP_TABLE,
};

const SENTINEL: u16 = 0x02ff;
/// `make_sounds` — the player.
const PLAYER: u16 = 0x6c5c;
const SOUND_NUM: u16 = 0x6cd5;
const SOUND_CTR: u16 = 0x6cd6;
/// `$6CD7`: active-bomb count (mute gate).
const MUTE_GATE: u16 = 0x6cd7;
/// `$42D5`: bomber count (idle re-arm gate).
const BOMBER_GATE: u16 = 0x42d5;
/// The voice byte / delay byte / zero-page pointer the player writes.
const VOICE: u16 = 0x79;
const DELAY: u16 = 0x76;
const PTR_LO: u16 = 0x77;
const PTR_HI: u16 = 0x78;
/// `$6CD8`: the voice rows; `$6D78`: their ten pointer pairs.
const STEP_TABLE: u16 = 0x6cd8;
const PTR_TABLE: u16 = 0x6d78;
/// Cells the player must leave alone: the pair's neighbours, both gates'
/// neighbours, the table's ends, and the bytes either side of the voice byte.
const WATCH: [u16; 9] = [
    0x6cd3, 0x6cd4, 0x6cd8, 0x6d77, 0x6d8b, 0x42d4, 0x42d6, 0x0075, 0x007a,
];

fn run_routine(m: &mut SemanticMachine, entry: u16) {
    m.cpu.sp = 0xfd;
    m.bus.ram[0x01fe] = (SENTINEL & 0xff) as u8;
    m.bus.ram[0x01ff] = (SENTINEL >> 8) as u8;
    m.cpu.pc = entry;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    let mut steps = 0u64;
    while m.cpu.pc != SENTINEL + 1 {
        m.step();
        steps += 1;
        assert!(steps < 2_000_000, "routine ${entry:04X} stuck");
    }
}

/// The effect row the voice byte was looked up from, i.e. the value `$6C93`
/// loaded — which is the re-armed `9` on the re-arm leg, and undefined when
/// the lookup never ran.
fn looked_up_effect(tick: &SoundTick) -> Option<u8> {
    match tick {
        SoundTick::Frozen { .. } => None,
        SoundTick::Stepped { effect, .. } => Some(*effect),
        SoundTick::Rearmed { .. } => Some(SOUND_BOMBER_ROAR),
    }
}

/// Seed one entry cell, run the player once, and check the exit against
/// `advance_sound`. Every assertion here is per cell, by design: a sweep that
/// only collected counters could not tell a wrong branch from a wrong row.
fn drive(m: &mut SemanticMachine, effect: u8, counter: u8, gate: SoundGate) -> SoundTick {
    let label = format!(
        "effect={effect:#04x} counter={counter:#04x} gate=({:#04x},{:#04x})",
        gate.mute, gate.idle_arm
    );
    m.poke(SOUND_NUM, effect);
    m.poke(SOUND_CTR, counter);
    m.poke(MUTE_GATE, gate.mute);
    m.poke(BOMBER_GATE, gate.idle_arm);
    // Sentinels: the pointer pair must be untouched on a frozen call and
    // rewritten on a stepping one; the voice/delay bytes must be rewritten on
    // every call.
    m.poke(PTR_LO, 0x11);
    m.poke(PTR_HI, 0x22);
    m.poke(VOICE, 0x5a);
    m.poke(DELAY, 0x5a);
    // Registers the routine is obliged to hand back, poisoned so a silent
    // clobber cannot pass by coincidence.
    m.cpu.a = 0x3c;
    m.cpu.x = 0x5c;
    m.cpu.y = 0x9a;
    m.cpu.sp = 0xfd;

    let before: Vec<u8> = WATCH.iter().map(|&a| m.peek(a)).collect();
    let (mute_gate, bomber_gate) = (m.peek(MUTE_GATE), m.peek(BOMBER_GATE));
    let (a, x, y, status, sp) = (m.cpu.a, m.cpu.x, m.cpu.y, m.cpu.status() & !0x10, m.cpu.sp);
    let spkr = m.bus.spkr;

    run_routine(m, PLAYER);
    let mut model = [effect, counter];
    let tick = advance_sound(&mut model, gate);

    let pair = [m.peek(SOUND_NUM), m.peek(SOUND_CTR)];
    assert_eq!(pair, model, "{label}: exit pair");
    assert_eq!(
        [m.peek(MUTE_GATE), m.peek(BOMBER_GATE)],
        [mute_gate, bomber_gate],
        "{label}: the player reads both gates and never writes them"
    );

    let voice = m.peek(VOICE);
    let reads = m.bus.spkr - spkr;
    match looked_up_effect(&tick) {
        None => {
            assert_eq!(voice, tick.tone(), "{label}: frozen voice byte");
            assert_eq!(
                [m.peek(PTR_LO), m.peek(PTR_HI)],
                [0x11, 0x22],
                "{label}: a frozen call must not reach the pointer fetch"
            );
        }
        Some(row) if row < 10 => {
            assert_eq!(
                voice,
                SOUND_STEP_TABLE[usize::from(row)][usize::from(tick_step(tick))],
                "{label}: voice byte"
            );
            assert_eq!(voice, tick.tone(), "{label}: model voice byte");
        }
        Some(_) => {}
    }
    if let Some(row) = looked_up_effect(&tick) {
        // $6CA6-$6CAF: ASL A -> X, then the two pointer fetches. Pinning the
        // pointer is what ties SOUND_STEP_TABLE's row layout to the machine:
        // for a real row the pointer must *be* the row's first byte.
        let ptr = m.peek(PTR_LO) as u16 | u16::from(m.peek(PTR_HI)) << 8;
        let fetch = PTR_TABLE.wrapping_add(u16::from(row) * 2);
        if row < 10 {
            assert_eq!(
                ptr,
                STEP_TABLE + u16::from(row) * 16,
                "{label}: $6D78 + 2*{row} points at the row's first byte"
            );
        } else {
            // Past the table there is no row to name, but the arithmetic is
            // still machine fact: the pair came from $6D78 + 2*effect.
            let lo = u16::from(m.peek(fetch));
            let hi = u16::from(m.peek(fetch.wrapping_add(1)));
            assert_eq!(ptr, lo | hi << 8, "{label}: the pair read at ${fetch:04X}");
        }
        let step = u16::from(tick_step(tick));
        if ptr.wrapping_add(step) < 0xc000 {
            assert_eq!(
                voice,
                m.peek(ptr.wrapping_add(step)),
                "{label}: LDA ($77),Y over row {row}"
            );
        }
    }
    // The read-count witness, in the machine's own terms so the unmodelled
    // rows cannot weaken it: ten periods, one `$C030` read each, none while
    // the delay byte is zero.
    assert_eq!(
        reads,
        if voice == 0 { 0 } else { 9 },
        "{label}: $C030 reads"
    );
    if looked_up_effect(&tick).is_none_or(|row| row < 10) {
        assert_eq!(
            reads,
            tick.spkr_reads(),
            "{label}: $C030 reads vs the model"
        );
    }
    assert_eq!(
        m.peek(DELAY),
        if matches!(tick, SoundTick::Frozen { tone: 0 }) {
            8
        } else {
            voice
        },
        "{label}: the $76 delay byte is the voice byte, except on the silent freeze"
    );
    assert_eq!(m.cpu.a, a, "{label}: A came back on the third PLA");
    assert_eq!(m.cpu.x, x, "{label}: X survived php/pha..pla/tax");
    assert_eq!(m.cpu.y, y, "{label}: Y survived php/pha..pla/tya");
    assert_eq!(
        m.cpu.status() & !0x10,
        status,
        "{label}: flags survived php..plp"
    );
    assert_eq!(
        m.cpu.sp,
        sp.wrapping_add(2),
        "{label}: four pushes and four pulls; only the RTS return address was consumed"
    );
    for (&addr, &value) in WATCH.iter().zip(&before) {
        assert_eq!(m.peek(addr), value, "{label}: ${addr:04X} collateral");
    }
    tick
}

fn tick_step(tick: SoundTick) -> u8 {
    match tick {
        SoundTick::Frozen { .. } => 0,
        SoundTick::Stepped { step, .. } | SoundTick::Rearmed { step, .. } => step,
    }
}

/// The sweep the branch table is judged on: ten effect bytes (the natural arm
/// values `0`/`1`/`5`/`6`/`8`/`9`, the two unmodelled rows `$0A`/`$7F`, and
/// the idle class at both ends `$80`/`$FF`) x seven counter bytes (both sides
/// of a rollover, plus the values whose low nibble rolls while the byte
/// itself does not) x the four gate combinations = 280 cells, each checked as
/// described above.
#[test]
fn the_player_branch_table_matches_the_model() {
    let mut m = SemanticMachine::new();
    let gates = [
        SoundGate {
            mute: 0,
            idle_arm: 0,
        },
        SoundGate {
            mute: 0,
            idle_arm: 1,
        },
        SoundGate {
            mute: 0xff,
            idle_arm: 0,
        },
        SoundGate {
            mute: 0xff,
            idle_arm: 1,
        },
    ];
    let mut counts = [0u64; 3];
    for &effect in &[0u8, 1, 5, 6, 8, 9, 0x0a, 0x7f, 0x80, SOUND_IDLE] {
        for &counter in &[0u8, 1, 14, 15, 16, 31, 0xff] {
            for gate in gates {
                let tick = drive(&mut m, effect, counter, gate);
                match tick {
                    SoundTick::Frozen { .. } => counts[0] += 1,
                    SoundTick::Stepped { .. } => counts[1] += 1,
                    SoundTick::Rearmed { .. } => counts[2] += 1,
                }
            }
        }
    }
    let [frozen, stepped, rearmed] = counts;
    println!("[sound] sweep cells=280 frozen={frozen} stepped={stepped} rearmed={rearmed}");
    assert_eq!(frozen + stepped + rearmed, 280);
    assert!(rearmed > 0, "the re-arm leg must be exercised");
    assert!(frozen > 0 && stepped > 0);
}

/// `SOUND_STEP_TABLE` is a copy of machine RAM, so it has to be diffed with
/// machine RAM: every row byte at `$6CD8..$6D77`, the ten pointer pairs at
/// `$6D78..$6D8B` that make those rows addressable, and the pair's boot
/// values.
#[test]
fn the_voice_rows_and_their_pointers_are_ram() {
    let m = SemanticMachine::new();
    for (row, bytes) in SOUND_STEP_TABLE.iter().enumerate() {
        for (step, &value) in bytes.iter().enumerate() {
            let addr = STEP_TABLE + row as u16 * 16 + step as u16;
            assert_eq!(m.peek(addr), value, "${addr:04X} = row {row}[{step}]");
        }
        let lo = m.peek(PTR_TABLE + row as u16 * 2) as u16;
        let hi = m.peek(PTR_TABLE + row as u16 * 2 + 1) as u16;
        assert_eq!(
            lo | hi << 8,
            STEP_TABLE + row as u16 * 16,
            "row {row} pointer"
        );
    }
    assert_eq!(
        m.peek(PTR_TABLE + 20),
        0xff,
        "$6D8C is already erased print_title code: the table has exactly ten entries"
    );
    assert_eq!(m.peek(SOUND_NUM), SOUND_IDLE, "$6CD5 boots idle");
    assert_eq!(m.peek(SOUND_CTR), 0, "$6CD6 boots at step 0");
    assert_eq!(m.peek(MUTE_GATE), 0, "$6CD7 boots with no bombs");
    assert_eq!(m.peek(BOMBER_GATE), 0, "$42D5 boots with no bombers");
}

/// Positive control for the mute gate: with a bomb on screen (`$6CD7 != 0`)
/// the pair must freeze **and** the speaker must still buzz, and only effect
/// `6` — the detonation the gate exists to let through — may still step. The
/// closed-gate leg of each cell shows the freeze is the poke and not the
/// entry values.
#[test]
fn the_mute_gate_buzzes_without_moving_the_pair() {
    let mut m = SemanticMachine::new();
    let open = SoundGate {
        mute: 0xff,
        idle_arm: 0,
    };
    let closed = SoundGate {
        mute: 0,
        idle_arm: 0,
    };

    let tick = drive(&mut m, 5, 3, open);
    assert_eq!(tick, SoundTick::Frozen { tone: 5 });
    assert_eq!([m.peek(SOUND_NUM), m.peek(SOUND_CTR)], [5, 3]);
    assert_eq!(tick.spkr_reads(), 9, "the buzz is nine $C030 reads");

    let tick = drive(&mut m, 5, 3, closed);
    assert_eq!(
        tick,
        SoundTick::Stepped {
            effect: 5,
            step: 3,
            tone: 0x02
        },
        "the same cell steps the moment the gate closes"
    );
    assert_eq!([m.peek(SOUND_NUM), m.peek(SOUND_CTR)], [5, 4]);

    let tick = drive(&mut m, 6, 3, open);
    assert_eq!(
        tick,
        SoundTick::Stepped {
            effect: 6,
            step: 3,
            tone: 0x04
        },
        "effect 6 is the detonation the gate mutes for"
    );
    assert_eq!([m.peek(SOUND_NUM), m.peek(SOUND_CTR)], [6, 4]);
}

/// Positive control for the bomber gate: an idle pair behind an open `$42D5`
/// becomes effect `9` and starts sounding row 9 — and when that step is the
/// row's last, the park to `$FF` wins in RAM while the tone still comes from
/// row 9, which is `LDA $6CD5` running after the re-arm store.
#[test]
fn the_bomber_gate_rearms_an_idle_pair_with_row_nine() {
    let mut m = SemanticMachine::new();
    let open = SoundGate {
        mute: 0,
        idle_arm: 1,
    };
    let closed = SoundGate {
        mute: 0,
        idle_arm: 0,
    };

    let tick = drive(&mut m, SOUND_IDLE, 0, closed);
    assert_eq!(tick, SoundTick::Frozen { tone: 0 }, "idle is silent");
    assert_eq!([m.peek(SOUND_NUM), m.peek(SOUND_CTR)], [SOUND_IDLE, 0]);

    let tick = drive(&mut m, SOUND_IDLE, 0, open);
    assert_eq!(
        tick,
        SoundTick::Rearmed {
            step: 0,
            tone: sound_tone(SOUND_BOMBER_ROAR, 0)
        }
    );
    assert_eq!(
        [m.peek(SOUND_NUM), m.peek(SOUND_CTR)],
        [SOUND_BOMBER_ROAR, 1],
        "the roar replaces the idle byte and the counter starts"
    );
    assert_eq!(m.peek(VOICE), 1, "row 9 step 0 sounds");
    assert_eq!(tick.spkr_reads(), 9);

    // The same cell with the counter on the row's last step: the park
    // overwrites the freshly written 9, but the voice byte still comes from
    // row 9 — and the pair is what separates this from a frozen frame.
    let tick = drive(&mut m, SOUND_IDLE, 0x0f, open);
    assert_eq!(
        tick,
        SoundTick::Rearmed {
            step: 0x0f,
            tone: 0
        }
    );
    assert_eq!([m.peek(SOUND_NUM), m.peek(SOUND_CTR)], [SOUND_IDLE, 0]);
    drive(&mut m, SOUND_IDLE, 0x0f, closed);
    assert_eq!(
        [m.peek(SOUND_NUM), m.peek(SOUND_CTR)],
        [SOUND_IDLE, 0x0f],
        "the closed gate leaves the counter where it was"
    );
}

/// The cells `sound_tone` refuses to answer for: `ASL A` at `$6CA6` is
/// unguarded, so effect `$0A` indexes the pointer table one byte past its
/// last entry and effect `$7F` far past it. The pair still steps exactly as
/// the model says and the read count still follows `$79`; what the machine
/// loads from unmodelled RAM is reported, not asserted.
#[test]
fn an_effect_past_the_table_walks_off_the_pointer_table() {
    let mut m = SemanticMachine::new();
    for effect in [0x0au8, 0x7f] {
        let tick = drive(&mut m, effect, 2, SoundGate::default());
        let row = looked_up_effect(&tick).unwrap();
        assert_eq!(row, effect, "no re-arm happens below $80");
        let ptr = PTR_TABLE.wrapping_add(u16::from(effect) * 2);
        let lo = m.peek(ptr) as u16;
        let hi = m.peek(ptr + 1) as u16;
        let target = (lo | hi << 8).wrapping_add(2);
        println!(
            "[sound] effect={effect:#04x} pointer@${ptr:04X}=${lo:02X},${hi:02X} -> ${target:04X} = {:02X} (model says tone 0)",
            if target < 0xc000 { m.peek(target) } else { 0 }
        );
        assert_eq!([m.peek(SOUND_NUM), m.peek(SOUND_CTR)], [effect, 3]);
    }
    assert_eq!(m.peek(0x6d8c), 0xff, "$6D8C is erased print_title code");
}

/// Everything one natural-play band observed.
#[derive(Default)]
struct Band {
    seed: u32,
    frames: u64,
    calls: u64,
    stepped: u64,
    frozen: u64,
    rearmed: u64,
    /// Calls taken behind an open mute gate (`$6CD7 != 0`).
    muted: u64,
    /// …of which actually ran the mute branch (frozen pair, `$05` buzz).
    mute_frozen: u64,
    /// Calls taken with a bomber on screen (`$42D5 != 0`).
    bomber_open: u64,
    pair_mismatch: u64,
    spkr_mismatch: u64,
    voice_mismatch: u64,
    /// Frame boundaries where the pair was not what the player-only model
    /// predicted, i.e. something else armed it during that frame. P69b's
    /// worklist; reported, never asserted.
    armed_elsewhere: u64,
}

impl Band {
    fn report(&self, band: &str) {
        println!(
            "[sound] band={band} seed={} frames={} calls={} stepped={} frozen={} rearmed={} muted={} mute_frozen={} bomber_open={} mismatch={} spkr_mismatch={} voice_mismatch={} armed_elsewhere={}",
            self.seed,
            self.frames,
            self.calls,
            self.stepped,
            self.frozen,
            self.rearmed,
            self.muted,
            self.mute_frozen,
            self.bomber_open,
            self.pair_mismatch,
            self.spkr_mismatch,
            self.voice_mismatch,
            self.armed_elsewhere
        );
    }
}

/// One natural-play band: seed `seed`, `frames` frames. The player is
/// intercepted at its own entry and exit — the one window in which nothing
/// but the player can touch the pair — and every call is diffed against
/// `advance_sound` with both gate bytes read at that instant. **Neither the
/// pair nor either gate byte is ever poked here**, so a match is the model
/// tracking the game's own arming.
///
/// `bomber_phase` is the one concession the band needs, and the scan behind
/// it is worth recording because it is a property of the tape, not of the
/// seeds: bombs exist only inside the bomber phase (`bomb_drop_gate_open`
/// needs `$42DA != 0`), and `$42DA` is written **only** by the wave-progress
/// block that runs when `$42EF` reaches `6`. `make_tape`'s random paddles and
/// keys never complete a wave, so
///
/// * 8 seeds x 4000 frames, pure tape: `$6CD7` and `$42D5` were `$00` at
///   every single player entry — `muted = bomber_open = rearmed = 0`;
/// * 3 seeds x 8000 frames: `max($42DA) = 0`, `max($42D5) = 0`,
///   `max($6CD7) = 0`, wave `$42EF <= 1`, level byte `0`, score `<= 2`.
///
/// Lengthening the band or changing the seed cannot open a gate that needs a
/// completed wave, so the band opens the phase byte instead: writing `$42DA`
/// at the frame boundary writes the byte the wave progression itself writes,
/// and the two gate bytes then fill themselves in through their real writers
/// (`inc $6CD7` at `$6A12` once per falling bomb, `inc $42D5` at `$62B7` once
/// per `status >= 6` flier record). That is the point: the gates open because
/// the game made a bomb fall, not because a test held them open — the pair
/// and both gate bytes stay untouched by the harness in either band.
fn play(seed: u32, frames: u64, bomber_phase: bool) -> Band {
    let tape = make_tape(frames, seed);
    let mut m = SemanticMachine::new();
    m.boot_to_title(None);

    let mut band = Band {
        seed,
        ..Band::default()
    };
    let mut injected = false;
    let mut restart_key = false;
    let mut frame = 0u64;
    let mut steps = 0u64;
    let mut shadow: Option<[u8; 2]> = None;

    while steps < 500_000_000 {
        let pc = m.cpu.pc;
        if pc == KEYLOOP && !injected {
            m.key_down(b'Y');
            injected = true;
        } else if pc == KEYLOOP && !restart_key {
            m.key_down(0xd9);
            restart_key = true;
        }
        if pc == MAIN {
            if restart_key {
                m.key_up();
                restart_key = false;
            }
            if let Some(ev) = tape.get(&frame) {
                apply(&mut m, ev);
            }
            frame += 1;
            if frame > frames {
                break;
            }
            if bomber_phase && frame > 40 {
                m.poke(0x42da, 1);
            }
            let real = [m.peek(SOUND_NUM), m.peek(SOUND_CTR)];
            if shadow.is_some_and(|seen| seen != real) {
                band.armed_elsewhere += 1;
            }
            shadow = Some(real);
        }
        if pc == PLAYER {
            let pre = [m.peek(SOUND_NUM), m.peek(SOUND_CTR)];
            let gate = SoundGate {
                mute: m.peek(MUTE_GATE),
                idle_arm: m.peek(BOMBER_GATE),
            };
            let spkr = m.bus.spkr;
            m.step();
            steps += 1;
            band.calls += 1;
            band.muted += u64::from(gate.mute != 0);
            band.bomber_open += u64::from(gate.idle_arm != 0);
            let mut model = pre;
            let tick = advance_sound(&mut model, gate);
            match tick {
                SoundTick::Frozen { tone } => {
                    band.frozen += 1;
                    band.mute_frozen += u64::from(tone == 5 && gate.mute != 0);
                }
                SoundTick::Stepped { .. } => band.stepped += 1,
                SoundTick::Rearmed { .. } => band.rearmed += 1,
            }
            band.pair_mismatch += u64::from(model != [m.peek(SOUND_NUM), m.peek(SOUND_CTR)]);
            band.spkr_mismatch += u64::from(m.bus.spkr - spkr != tick.spkr_reads());
            let unmodelled = looked_up_effect(&tick).is_some_and(|row| row >= 10);
            band.voice_mismatch += u64::from(!unmodelled && m.peek(VOICE) != tick.tone());
            if let Some(model) = shadow.as_mut() {
                advance_sound(model, gate);
            }
            continue;
        }
        m.step();
        steps += 1;
    }
    band.frames = frame.saturating_sub(1);
    band
}

/// The eight tapes every band runs on, the spec's seed first.
const SEEDS: [u32; 8] = [987_654, 1, 2, 3, 5, 7, 11, 13];
const BAND_FRAMES: u64 = 1_000;

/// Natural play, two bands, eight tapes each.
///
/// Band `tape` is the input tape alone. Band `bomber` also opens the bomber
/// phase (see [`play`]), because that is the only way the game produces a
/// falling bomb or a bomber record under these inputs.
///
/// What the pair model has to survive in both bands is the frame's other
/// writers: between two player calls a hit tail can arm the pair, so the
/// diff is taken across the player's own entry/exit only. The frame-boundary
/// count of "something else armed it" (`armed_elsewhere`) is printed for
/// P69b, not asserted — a player-only model has no right to predict it.
///
/// The `bomber` band additionally has to prove the two gates are **live
/// branches**, which the controlled sweep cannot: it holds `muted`,
/// `mute_frozen` and `rearmed` above zero, i.e. the mute branch and the
/// re-arm branch both really ran inside natural instruction flow. A zero
/// there is a failure, not an observation — the ROM has counting writers at
/// `$6A12` and `$62B7`, so a band in which no bomb ever fell is a band that
/// never reached the bomber phase.
#[test]
fn natural_play_keeps_the_pair_on_the_model() {
    let mut totals = Band {
        seed: 0,
        ..Band::default()
    };
    for seed in SEEDS {
        let band = play(seed, BAND_FRAMES, false);
        band.report("tape");
        assert_eq!(band.pair_mismatch, 0, "seed {}: pair", band.seed);
        assert_eq!(band.spkr_mismatch, 0, "seed {}: $C030 reads", band.seed);
        assert_eq!(band.voice_mismatch, 0, "seed {}: voice byte", band.seed);
        assert!(
            band.calls > band.frames / 2,
            "seed {}: the player ran",
            band.seed
        );
    }
    for seed in SEEDS {
        let band = play(seed, BAND_FRAMES, true);
        band.report("bomber");
        assert_eq!(band.pair_mismatch, 0, "seed {}: pair", band.seed);
        assert_eq!(band.spkr_mismatch, 0, "seed {}: $C030 reads", band.seed);
        assert_eq!(band.voice_mismatch, 0, "seed {}: voice byte", band.seed);
        totals.muted += band.muted;
        totals.mute_frozen += band.mute_frozen;
        totals.rearmed += band.rearmed;
        totals.bomber_open += band.bomber_open;
        totals.calls += band.calls;
        totals.armed_elsewhere += band.armed_elsewhere;
    }
    totals.report("bomber-total");
    assert!(totals.calls > 4_000, "the bands ran the player");
    assert!(
        totals.muted > 0 && totals.mute_frozen > 0,
        "the mute branch never ran: no bomb fell (muted={}, mute_frozen={})",
        totals.muted,
        totals.mute_frozen
    );
    assert!(
        totals.bomber_open > 0 && totals.rearmed > 0,
        "the re-arm branch never ran: no bomber was ever counted (bomber_open={}, rearmed={})",
        totals.bomber_open,
        totals.rearmed
    );
}
