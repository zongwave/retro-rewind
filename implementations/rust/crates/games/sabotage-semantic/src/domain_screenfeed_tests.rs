//! P65b: screen-fed frame-level lockstep of the full `$52EE` chain.
//!
//! P65a proved the `$5460` gate is alive in natural play (17 paras + 1
//! flier retired across an eight-seed sweep) and that the rules only
//! reach the screen through that gate. The P64 chain composition fed the
//! domain a caller-resolved probe over a *pre-run* screen snapshot —
//! sound at unit level, but natural frames update the HIRES page inside
//! the routine (the pass-1 erase, then each slot's draw), so a stale
//! snapshot cannot adjudicate them.
//!
//! This module feeds the probe from the *gate-time* screen bytes the
//! machine itself reads. The hooks (next to the P65a forensic hooks in
//! `semantic_routines.rs`, test-only, off by default) record, per
//! `$52EE` call: the entry boards, the resolved fragment windows and
//! flier sprite windows, one `GateFeed` per `$5460` call with the exact
//! ten screen bytes (row-table overflow included — the table is 192
//! entries but a low fragment reads past it and the row-table overflow
//! bytes are real RAM), and the exit boards.
//!
//! Per recorded call the test then:
//!
//! 1. re-derives the gate answer from the captured bytes with the OR
//!    formula `any(bitmap[k] & $7F & screen[k])` and asserts it against
//!    the machine's carry — the `$5460` formula pinned on every natural
//!    gate call, not just fixtures;
//! 2. runs [`update_shrapnel_with_collisions`] on the entry boards with
//!    a probe that consumes those captured gates in slot order (the
//!    n-th probe must be the n-th rule gate of the frame, and its row,
//!    column and bitmap are asserted against the machine's), so the
//!    domain sees exactly what the machine saw. One registered exception,
//!    counted as `gate_rewritten`: when a burst fragment arrived in a slot
//!    *before* that slot's own gate call, the machine ran the parity rules
//!    on the burst's body, so the gate's geometry is not the entry record's.
//!    The queue pairing keeps its meaning (slot n answers probe n) and the
//!    carry stays that slot's screen verdict, but the geometry is the
//!    burst's — witnessed in the slot diff, never waved through; and
//! 3. diffs the predicted boards against the exit boards. A slot the domain
//!    keeps empty tolerates a burst landing; a body the machine *replaced*
//!    is admitted only by a named class with its own witness — (O) a write
//!    after this slot's `$5373` mirror (the mirror still carries the entry
//!    record), (F) the motion's random self-check reaching a different
//!    verdict, and the two classes P65b found: (P) a fragment that landed
//!    before the slot's own pass, and (Q) a hit tail that landed back in
//!    the very slot it came from, between that slot's gate call and its
//!    mirror. Both are witnessed by the slot's own `$5460` record in the
//!    gate log plus a replay of the production motion leg
//!    ([`motion_step_reproduces`]). The burst count is measured from the
//!    frame's RNG excess (one `$CF7B` per AddShrapnel iteration), so the
//!    RNG diffs on **every** frame instead of being skipped, score
//!    attribution is pinned as a packed-BCD add through [`add_score`]
//!    (chute `$00`, para body `+2`, flier `+5`), and the sound pair never
//!    moves.
//!
//! The verdicts it pins:
//!
//! - seed 987654 (baseline and forced drops): **every** routine call is a
//!   strict frame — zero bursts, the full boards and the RNG diff exactly,
//!   no retirement predicted or observed;
//! - the eight-seed sweep: 18 hit tails, one per burst frame, and every
//!   burst frame shows the gate that opened for it. 16 of them retire a
//!   target on the boards (15 paras + 1 flier) and the domain predicts
//!   every one; the other 2 are the chute-strip leg firing on a para that
//!   was already in free fall, i.e. a hit that rewrote the byte it
//!   replaced (`silent_burst_frames`). That reconciles with P65a's 17 para
//!   hits + 1 flier hit exactly — 17 = 15 board-visible + 2 silent — and
//!   the reconciliation is pinned as an equation, not a comment. Zero
//!   burst-mediated target events, zero formula disagreements.
//!
//! Two counters exist so that a widened judgement can never go quiet:
//! `gate_rewritten` above, and `score_xor_frames` — IncreaseScore
//! (`$5BB8`) is out of the domain contract and it XORs the delta's low
//! byte into `$42E4`, so a frame that scored widens the RNG excess window
//! by exactly `2 × machine bodies + 5 × machine fliers` (read off the
//! machine's boards) and by nothing else.

use crate::domain_gate_forensics_tests::{apply, make_tape};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use apple2_machine::bus::Bus;
use apple2_machine::cpu::Cpu;
use sabotage_domain::{
    add_score, update_shrapnel, update_shrapnel_with_collisions, Bcd16, Flier, Para, Shrapnel,
    ShrapnelCollisionWorld, FLIER_BMP_WINDOW, FLIER_SLOTS, PARA_SLOTS, SHRAPNEL_RNG_STEP,
    SHRAPNEL_SLOTS,
};
use std::cell::{Cell, RefCell};

// ---- the RAM geometry (the same pinned layout the chain tests use) ----

const SHR_XPIX8: u16 = 0x5850;
const SHR_XCOL: u16 = 0x585e;
const SHR_XVEL: u16 = 0x586c;
const SHR_Y: u16 = 0x587a;
const SHR_YVEL: u16 = 0x5888;
const SHR_STATUS: u16 = 0x5896;
const SHR_COLOR: u16 = 0x58a4;
const SHR_OLD_XPIX8: u16 = 0x58b2;
const SHR_OLD_XCOL: u16 = 0x58c0;
const SHR_OLD_Y: u16 = 0x58ce;
const SHR_OLD_STATUS: u16 = 0x58dc;
const SHR_OLD_COLOR: u16 = 0x58ea;
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;

/// One AddShrapnel (`$5112`) RNG advance: `$5162` runs `LDA $42E4 / ADC
/// #$7B` then `LDA $42E5 / ADC #$CF`, i.e. `$42E4:$42E5 += $CF7B`, once per
/// burst and before the slot scan (so an aborted scan still burns it).
/// `$52EE` touches the RNG nowhere else, which makes the burst count
/// recoverable from the frame's RNG excess.
const BURST_RNG_STEP: u16 = 0xcf7b;
const GUN_TIMER: u16 = 0x42e8;
const SCORE_LO: u16 = 0x42eb;
const SCORE_HI: u16 = 0x42ec;
const SOUND_NUM: u16 = 0x6cd5;
const SOUND_CTR: u16 = 0x6cd6;
const PARA_BASE: u16 = 0x436d;
const FLIER_BASE: u16 = 0x4345;
const SHRAP_ADDRS: u16 = 0x5658;
const SHRAP_OFFSETS: u16 = 0x5651;
const FLIER_ADDRS: u16 = 0x641f;
const FLIER_BMP_OFF: u16 = 0x6418;
const HIRES_ROW_HI: u16 = 0x4d5e;
const HIRES_ROW_LO: u16 = 0x4e1e;

// ---- the capture hooks (test-only, off by default) ----

/// One `$5460` gate call as the machine evaluated it: the slot register,
/// the X/Y at call time, the `$76` window, the ten screen bytes read
/// through the live row tables (exact, overflow included) and the
/// machine's own carry.
#[derive(Clone)]
pub struct GateFeed {
    pub slot: u8,
    pub row: u8,
    pub col: u8,
    pub status: u8,
    pub bitmap: [u8; 10],
    pub screen: [u8; 10],
    pub lit: bool,
    pub collided: bool,
}

/// The entry half of one `$52EE` call: boards, RNG, gun timer, score,
/// sound pair and the two caller-resolved window families.
#[derive(Clone)]
struct EntryHalf {
    slots: [Shrapnel; SHRAPNEL_SLOTS],
    rng: u16,
    gun_timer: u8,
    score: u16,
    sound: [u8; 2],
    paras: [Para; PARA_SLOTS],
    fliers: [Flier; FLIER_SLOTS],
    frag_bitmaps: [[u8; 10]; SHRAPNEL_SLOTS],
    flier_windows: [[u8; FLIER_BMP_WINDOW]; FLIER_SLOTS],
}

/// One full `$52EE` call: entry half, the gate log, exit boards.
pub struct FeedFrame {
    entry: EntryHalf,
    gates: Vec<GateFeed>,
    exit_slots: [Shrapnel; SHRAPNEL_SLOTS],
    exit_rng: u16,
    exit_score: u16,
    exit_sound: [u8; 2],
    exit_paras: [Para; PARA_SLOTS],
    exit_fliers: [Flier; FLIER_SLOTS],
}

thread_local! {
    /// Off by default — `routine_entry`/`gate_*` add bus reads the
    /// routine-equivalence stream diff must not see. Only the tests in
    /// this module enable, on their own test threads.
    static ENABLED: Cell<bool> = const { Cell::new(false) };
    static PENDING: RefCell<Option<(EntryHalf, Vec<GateFeed>)>> =
        const { RefCell::new(None) };
    static FRAMES: RefCell<Vec<FeedFrame>> = const { RefCell::new(Vec::new()) };
    /// Entries whose exit never came (a routine that left through an
    /// early-return path). The tests pin this at zero.
    static DANGLING: Cell<u64> = const { Cell::new(0) };
}

/// Turn the screen-feed hooks on for the current test thread.
pub fn enable() {
    ENABLED.with(|e| e.set(true));
}

pub fn clear() {
    FRAMES.with(|f| f.borrow_mut().clear());
    PENDING.with(|p| p.borrow_mut().take());
    DANGLING.with(|d| d.set(0));
}

fn enabled() -> bool {
    ENABLED.with(|e| e.get())
}

fn take_frames() -> Vec<FeedFrame> {
    let dangling = DANGLING.with(|d| d.get());
    let pending = PENDING.with(|p| p.borrow().is_some());
    assert_eq!(dangling, 0, "a $52EE entry never exited in this run");
    assert!(!pending, "the last $52EE call never exited");
    FRAMES.with(|f| std::mem::take(&mut *f.borrow_mut()))
}

/// `$52EE` entry: snapshot the boards and resolve both window families
/// exactly as the routine's helpers do.
pub fn routine_entry<B: Bus>(bus: &mut B) {
    if !enabled() {
        return;
    }
    if PENDING.with(|p| p.borrow().is_some()) {
        DANGLING.with(|d| d.set(d.get() + 1));
    }
    let slots = read_slots(bus);
    let paras = read_paras(bus);
    let fliers = read_fliers(bus);
    let frag_bitmaps: [[u8; 10]; SHRAPNEL_SLOTS] = std::array::from_fn(|slot| {
        resolve_frag_bitmap(bus, slots[slot].status, slots[slot].x_pixel_x8)
    });
    let mut flier_windows = [[0u8; FLIER_BMP_WINDOW]; FLIER_SLOTS];
    for (slot, rec) in fliers.iter().enumerate() {
        if rec.status == 0 || rec.old_status == 0 {
            continue;
        }
        let ptr = (u16::from(bus.read(FLIER_ADDRS + u16::from(rec.old_status)))
            | (u16::from(bus.read(FLIER_ADDRS + 1 + u16::from(rec.old_status))) << 8))
            .wrapping_add(u16::from(
                bus.read(FLIER_BMP_OFF + u16::from(rec.old_x_pixel)),
            ));
        for (i, byte) in flier_windows[slot].iter_mut().enumerate() {
            *byte = bus.read(ptr.wrapping_add(i as u16));
        }
    }
    let entry = EntryHalf {
        slots,
        rng: rd(bus, RNG_HI, RNG_LO),
        gun_timer: bus.read(GUN_TIMER),
        score: rd(bus, SCORE_HI, SCORE_LO),
        sound: [bus.read(SOUND_NUM), bus.read(SOUND_CTR)],
        paras,
        fliers,
        frag_bitmaps,
        flier_windows,
    };
    PENDING.with(|p| *p.borrow_mut() = Some((entry, Vec::new())));
}

pub fn gate_pre<B: Bus>(c: &Cpu, bus: &mut B) -> (u8, u8, u8) {
    if !enabled() {
        return (0, 0, 0);
    }
    (bus.read(0x85), c.x, c.y)
}

/// After the `$534D` jsr: capture the exact ten screen bytes the gate
/// just walked and cross-check the OR formula against the machine's
/// carry — every enabled gate call is a `$5460` formula witness.
pub fn gate_post<B: Bus>(c: &Cpu, bus: &mut B, pre: (u8, u8, u8)) {
    if !enabled() {
        return;
    }
    let (slot, row, col) = pre;
    let bitmap: [u8; 10] = std::array::from_fn(|k| bus.read(0x76 + k as u16));
    let screen: [u8; 10] = std::array::from_fn(|k| {
        let r = row.wrapping_add((k / 2) as u8);
        let base = (u16::from(bus.read(HIRES_ROW_HI + u16::from(r))) << 8)
            | u16::from(bus.read(HIRES_ROW_LO + u16::from(r)));
        // The column is the **8-bit Y register** (`and ($80),Y` with
        // `iny`/`dey` walking c and c+1), so the addition happens on the
        // byte index: a column of $FF wraps the second byte back to
        // `base + 0`, it does *not* reach base + 256. A transient $FF
        // x_column is legal (the same frame's motion leg rejects it).
        let y = (u16::from(col) + (k % 2) as u16) & 0xff;
        bus.read(base.wrapping_add(y))
    });
    let status = bus.read(SHR_STATUS + u16::from(slot));
    let lit = (0..10).any(|k| (bitmap[k] & 0x7f) & screen[k] != 0);
    let collided = !c.c;
    assert_eq!(
        lit, collided,
        "P65b: the OR formula disagreed with the machine carry \
         (slot {slot}, row {row}, col {col}, bitmap {bitmap:02x?}, screen {screen:02x?})"
    );
    PENDING.with(|p| {
        if let Some((_, gates)) = &mut *p.borrow_mut() {
            gates.push(GateFeed {
                slot,
                row,
                col,
                status,
                bitmap,
                screen,
                lit,
                collided,
            });
        }
    });
}

/// `$52EE` exit: pair with the entry snapshot and bank the frame.
pub fn routine_exit<B: Bus>(bus: &mut B) {
    if !enabled() {
        return;
    }
    let Some((entry, gates)) = PENDING.with(|p| p.borrow_mut().take()) else {
        return;
    };
    FRAMES.with(|f| {
        f.borrow_mut().push(FeedFrame {
            entry,
            gates,
            exit_slots: read_slots(bus),
            exit_rng: rd(bus, RNG_HI, RNG_LO),
            exit_score: rd(bus, SCORE_HI, SCORE_LO),
            exit_sound: [bus.read(SOUND_NUM), bus.read(SOUND_CTR)],
            exit_paras: read_paras(bus),
            exit_fliers: read_fliers(bus),
        })
    });
}

// ---- RAM readers ----

fn rd<B: Bus>(bus: &mut B, hi: u16, lo: u16) -> u16 {
    (u16::from(bus.read(hi)) << 8) | u16::from(bus.read(lo))
}

fn read_slots<B: Bus>(bus: &mut B) -> [Shrapnel; SHRAPNEL_SLOTS] {
    std::array::from_fn(|slot| {
        let i = slot as u16;
        Shrapnel {
            x_pixel_x8: bus.read(SHR_XPIX8 + i),
            x_column: bus.read(SHR_XCOL + i),
            x_velocity: bus.read(SHR_XVEL + i),
            y: bus.read(SHR_Y + i),
            y_velocity: bus.read(SHR_YVEL + i),
            status: bus.read(SHR_STATUS + i),
            color: bus.read(SHR_COLOR + i),
            old_x_pixel_x8: bus.read(SHR_OLD_XPIX8 + i),
            old_x_column: bus.read(SHR_OLD_XCOL + i),
            old_y: bus.read(SHR_OLD_Y + i),
            old_status: bus.read(SHR_OLD_STATUS + i),
            old_color: bus.read(SHR_OLD_COLOR + i),
        }
    })
}

fn read_paras<B: Bus>(bus: &mut B) -> [Para; PARA_SLOTS] {
    std::array::from_fn(|slot| {
        let base = PARA_BASE + slot as u16 * 5;
        Para {
            status: bus.read(base),
            old_status: bus.read(base + 1),
            x: bus.read(base + 2),
            y: bus.read(base + 3),
            old_y: bus.read(base + 4),
        }
    })
}

fn read_fliers<B: Bus>(bus: &mut B) -> [Flier; FLIER_SLOTS] {
    std::array::from_fn(|slot| {
        let base = FLIER_BASE + slot as u16 * 10;
        Flier {
            old_status: bus.read(base),
            old_y: bus.read(base + 1),
            old_x_column: bus.read(base + 2),
            old_x_pixel: bus.read(base + 3),
            status: bus.read(base + 4),
            y: bus.read(base + 5),
            x_column: bus.read(base + 6),
            x_pixel: bus.read(base + 7),
            x_velocity: bus.read(base + 8),
            y_velocity: bus.read(base + 9),
        }
    })
}

fn resolve_frag_bitmap<B: Bus>(bus: &mut B, status: u8, xpix: u8) -> [u8; 10] {
    let index = u16::from(status) * 2;
    let ptr = u16::from(bus.read(SHRAP_ADDRS + index))
        | (u16::from(bus.read(SHRAP_ADDRS + index + 1)) << 8);
    let offset = bus.read(SHRAP_OFFSETS + u16::from(xpix >> 3));
    std::array::from_fn(|i| {
        bus.read(
            ptr.wrapping_add(u16::from(offset))
                .wrapping_add(i as u16)
                .wrapping_sub(9),
        )
    })
}

// ---- the natural-play replay ----

const TAPE_FRAMES: u64 = 2_000;

/// One natural-play replay with the screen-feed hooks on. The tape and
/// the boot/injection discipline are the P65a forensic ones, verbatim —
/// the 17/1 counts that P65a pinned are the cross-check for this replay.
fn replay(seed: u32, force_drops: bool) -> Vec<FeedFrame> {
    clear();
    enable();
    let tape = make_tape(TAPE_FRAMES, seed);
    let mut m = SemanticMachine::new();
    m.boot_to_title(None);
    let mut injected = false;
    let mut restart_key = false;
    let mut frame = 0u64;
    let mut steps = 0u64;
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
            if force_drops {
                m.poke(0x42d6, 1);
            }
            if let Some(ev) = tape.get(&frame) {
                apply(&mut m, ev);
            }
            frame += 1;
            if frame > TAPE_FRAMES {
                break;
            }
        }
        m.step();
        steps += 1;
    }
    take_frames()
}

// ---- per-call adjudication ----

#[derive(Default)]
struct Tally {
    calls: u64,
    strict: u64,
    burst_frames: u64,
    burst_slots: u64,
    burst_overwrites: u64,
    burst_pre_pass: u64,
    burst_self_back: u64,
    fizzle_divergences: u64,
    burst_frags: u64,
    burst_slack: i64,
    burst_gates: u64,
    small_gates: u64,
    gates: u64,
    gates_lit: u64,
    rule_gates: u64,
    para_chute: u64,
    para_body: u64,
    flier_kill: u64,
    pred_para_chute: u64,
    pred_para_body: u64,
    pred_flier_kill: u64,
    burst_mediated: u64,
    silent_burst_frames: u64,
    burst_score_points: u64,
    score_xor_frames: u64,
    gate_rewritten: u64,
    probes: u64,
}

/// One para transition class between the entry board and a final board.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ParaEvent {
    None,
    Chute,
    Body,
}

fn para_event(entry: &Para, fin: &Para) -> ParaEvent {
    if entry.status != 0xff && fin.status == 0xff {
        ParaEvent::Chute
    } else if entry.status != 0 && fin.status == 0 {
        ParaEvent::Body
    } else {
        ParaEvent::None
    }
}

fn flier_killed(entry: &Flier, fin: &Flier) -> bool {
    entry.status != 0 && fin.status == 0
}

/// Class (P) witness ②: does some legal motion step of the body this slot's
/// own `$5460` call saw reproduce the machine's record?
///
/// Two fields of that body escape every witness: its `y_velocity` at pass
/// time (AddShrapnel wrote it, the same call's gravity then overwrote it) and
/// the outcome of the motion's random self-check. Both are quantified here
/// instead of being waved through — `y_velocity` over all 256 bytes, the
/// self-check over its two outcomes, forced through the rng values that make
/// it certain (low byte $00 against the `$1F` mask) or impossible ($FF) — and
/// everything else has to come out of the production [`update_shrapnel`]
/// byte for byte, mirror included.
fn motion_step_reproduces(rec: &FeedFrame, index: usize, got: &Shrapnel) -> bool {
    // The chain advances the rng once per slot ahead of the motion (`$39CB`,
    // plus the slot-0 carry), so the low byte a slot's self-check reads is
    // the run's start plus a fixed drift. The high byte never reaches that
    // compare, so it stays 0.
    let step = u32::from(SHRAPNEL_RNG_STEP);
    let slot = u32::try_from(index).expect("a slot index fits in u32");
    let drift = (step + 1 + slot * step) as u8;
    for y_velocity in 0..=255u8 {
        for self_check_lo in [0x00u8, 0xff] {
            let mut slots = [Shrapnel::default(); SHRAPNEL_SLOTS];
            slots[index] = Shrapnel {
                x_pixel_x8: got.old_x_pixel_x8,
                x_column: got.old_x_column,
                x_velocity: got.x_velocity,
                y: got.old_y,
                y_velocity,
                status: got.old_status,
                color: got.old_color,
                ..Shrapnel::default()
            };
            let mut rng = u16::from(self_check_lo.wrapping_sub(drift));
            update_shrapnel(&mut slots, &mut rng, rec.entry.gun_timer);
            if slots[index] == *got {
                return true;
            }
        }
    }
    false
}

/// Adjudicate one recorded `$52EE` call: run the domain composition with
/// the screen-fed probe and diff under the P64 adjudication.
fn adjudicate(tag: &str, call: usize, rec: &FeedFrame, t: &mut Tally) {
    let ctx = format!("{tag} call {call}");
    t.calls += 1;
    t.gates += rec.gates.len() as u64;
    t.gates_lit += rec.gates.iter().filter(|g| g.lit).count() as u64;
    t.rule_gates += rec.gates.iter().filter(|g| g.lit && g.status >= 3).count() as u64;
    assert_eq!(
        rec.gates.len(),
        SHRAPNEL_SLOTS,
        "{}: the gate runs once per slot, saw {}",
        ctx,
        rec.gates.len()
    );

    // Domain run with the screen-fed probe.
    let mut slots = rec.entry.slots;
    let mut rng = rec.entry.rng;
    let mut paras = rec.entry.paras;
    let mut fliers = rec.entry.fliers;
    // Pairing is exact by **slot order**, not by geometry: the machine
    // runs the gate once per slot ascending, and the domain probes
    // exactly the slots whose entry status is >= 3, also ascending. The
    // n-th domain probe therefore has to be the gate of the n-th such
    // slot. Geometry matching (row, col, bitmap) was the first attempt
    // and it is weaker — two slots in one frame can share a key, and
    // then any of them may answer for any other.
    let big_slots: Vec<usize> = (0..SHRAPNEL_SLOTS)
        .filter(|&i| rec.entry.slots[i].status >= 3)
        .collect();
    let probes = Cell::new(0usize);
    let rewritten = Cell::new(0usize);
    {
        let gates = &rec.gates;
        let mut world = ShrapnelCollisionWorld {
            paras: &mut paras,
            fliers: &mut fliers,
            frag_bitmaps: &rec.entry.frag_bitmaps,
            flier_bitmaps: &rec.entry.flier_windows,
        };
        update_shrapnel_with_collisions(
            &mut slots,
            &mut rng,
            rec.entry.gun_timer,
            &mut world,
            |bitmap: &[u8; 10], y: u8, col: u8| -> bool {
                let n = probes.get();
                assert!(
                    n < big_slots.len(),
                    "{}: the domain issued a {}th probe but the machine ran {} rule gates",
                    ctx,
                    n + 1,
                    big_slots.len()
                );
                let slot = big_slots[n];
                let g = &gates[slot];
                let entry = rec.entry.slots[slot];
                if g.status == entry.status && g.row == entry.y && g.col == entry.x_column {
                    assert_eq!(
                        (g.slot, g.row, g.col, &g.bitmap),
                        (slot as u8, y, col, bitmap),
                        "{}: domain probe #{n} targets slot {slot} at (row {y:#04x}, col {col:#04x}) \
                         while the machine gate at that slot says (slot {}, row {:#04x}, col {:#04x})",
                        ctx,
                        g.slot,
                        g.row,
                        g.col
                    );
                } else {
                    // The gate ran on something other than the entry record:
                    // a burst fragment arrived in this slot before the loop
                    // reached it (class (P)), and the machine tested *that*
                    // body — hence the different row/column, and the `$76`
                    // window GetShrapnelBitmap had reloaded for it. The queue
                    // pairing keeps its meaning (this is still slot {slot}'s
                    // gate answering slot {slot}'s probe) and the machine's
                    // carry is still this slot's screen verdict, but the
                    // geometry is the burst's: counted here, and witnessed by
                    // the gate log plus the motion replay in the slot diff.
                    assert_ne!(
                        g.status, 0,
                        "{}: the gate at slot {slot} ran on a dead record while the entry \
                         record was live — no burst class covers this",
                        ctx
                    );
                    rewritten.set(rewritten.get() + 1);
                }
                probes.set(n + 1);
                g.lit
            },
        );
    }
    assert_eq!(
        probes.get(),
        big_slots.len(),
        "{}: the domain probed {} of the {} rule gates the machine ran",
        ctx,
        probes.get(),
        big_slots.len()
    );
    t.probes += probes.get() as u64;
    t.gate_rewritten += rewritten.get() as u64;

    // The gate log is in slot order — that is what makes the queue
    // pairing exact, so it is asserted, not assumed. Gates outside the
    // big-slot queue are slots the domain does not test (small fragments
    // skip the parity rules; burst slots were empty at entry) and fall
    // into the registered buckets.
    for (idx, g) in rec.gates.iter().enumerate() {
        assert_eq!(
            g.slot as usize, idx,
            "{}: the gate log left slot order at index {idx} (slot {})",
            ctx, g.slot
        );
        let entry_status = rec.entry.slots[idx].status;
        if entry_status >= 3 {
            // Witnessed by the probe pairing above.
        } else if entry_status == 0 && g.status != 0 {
            t.burst_gates += 1;
        } else if entry_status != 0 {
            t.small_gates += 1;
        }
    }
    // Burst accounting, measured from the RNG rather than assumed.
    //
    // AddShrapnel (`$510E`) is a **fragment loop**: the pushed type and the
    // rng pick a count `$52E6 = (rng_lo & $03) + $52D0[type]`, and every
    // iteration advances `$42E4:$42E5` by `$CF7B` (`$5164 LDA $42E4 / $5167
    // ADC #$7B / $5169 STA $42E4`, then the hi byte with `ADC #$CF`) *before*
    // it picks a slot — so an iteration whose slot scan aborts still burns
    // its advance. `$52EE` touches the RNG nowhere else, so the frame's
    // excess over the domain's 14-step chain measures the fragment count:
    //
    //     excess = frags × $CF7B + slack
    //
    // The chain's `$5325 ADC #$CB` and the burst's `$5167 ADC #$7B` are both
    // `ADC` without `CLC`, so every advance is really `step + carry_in`, and
    // the strict frames (excess exactly $0000, thousands of them) pin that
    // the chain carries no surplus of its own. That bounds the slack by one
    // per advance, `0 ≤ slack ≤ 14 + frags`; within `frags ≤ 20` the reading
    // is unique (the closest two multiples of `$CF7B` in that range sit
    // `$0D67 apart, far outside the slack window), so `frags` is a measured
    // number rather than a guess.
    //
    // One more out-of-model writer sits on this path, found the hard way:
    // IncreaseScore (`$5BB8`) is the hit tails' score add, and it *writes*
    // the RNG — `$42E4 ^= delta_lo` (`$02` per para body, `$05` per flier)
    // ahead of the BCD add. That is not a per-advance surplus but a bit
    // rewrite at an unknown point of the addition sequence; still, an XOR
    // only rewrites bits of the low byte and every later `ADC` adds the same
    // amount on both sides, so its whole effect on the final difference is
    // bounded by `|δ| ≤ 2 × bodies + 5 × fliers`. Those counts come off the
    // **machine's** boards (entry vs exit), so the bound never leans on the
    // domain's own prediction. Only a frame that actually scored widens the
    // window, and by exactly that much; every other frame keeps the exact
    // one-sided `0 ≤ slack ≤ 14 + frags`.
    let mach_bodies = rec
        .entry
        .paras
        .iter()
        .zip(rec.exit_paras.iter())
        .filter(|(e, f)| para_event(e, f) == ParaEvent::Body)
        .count() as i64;
    let mach_fliers = rec
        .entry
        .fliers
        .iter()
        .zip(rec.exit_fliers.iter())
        .filter(|(e, f)| flier_killed(e, f))
        .count() as i64;
    let score_xor_bound = 2 * mach_bodies + 5 * mach_fliers;
    let excess = rec.exit_rng.wrapping_sub(rng);
    let mut reading: Option<(u64, i64)> = None;
    for f in 0..=20u64 {
        let base = (f * u64::from(BURST_RNG_STEP)) & 0xffff;
        let raw = (u64::from(excess) + 0x1_0000 - base) & 0xffff;
        let slack = if raw >= 0x8000 {
            raw as i64 - 0x1_0000
        } else {
            raw as i64
        };
        if slack <= (14 + f) as i64 && slack >= -score_xor_bound {
            assert!(
                reading.is_none(),
                "{}: rng excess {excess:#06x} fits two fragment counts",
                ctx
            );
            reading = Some((f, slack));
        }
    }
    let (frags, slack) = match reading {
        Some(v) => v,
        None => {
            panic!("{ctx}: rng excess {excess:#06x} is not explainable by 0..=20 burst fragments")
        }
    };
    t.burst_frags += frags;
    t.burst_slack += slack;

    // Slot diffs, classified. Every class below needs a measured burst in
    // the frame first (`frags > 0`): with no fragment added the chain ran
    // alone and the boards must diff exactly — that is what the strict
    // frames of seed 987654 pin thousands of times over.
    //
    // (L) landing: the slot was empty on the entry board (status $00, so
    //     the domain moves nothing there) and the machine holds a fragment
    //     in it. The scan prefers an empty slot, so this is the normal
    //     burst landing — the P64 adjudication, unchanged. Keyed on the
    //     entry board, never on the prediction: a prediction can reach
    //     status $00 on its own through the fizzle leg, and that is class
    //     (F), not a landing.
    // (O) overwrite: the domain keeps a *live* record and the machine holds
    //     a different body there. Legal because `$518D` accepts the first
    //     scan candidate with *status < $03* — a small fragment is a
    //     legitimate victim (only when all $0F candidates are >= $03 does
    //     the write need a big new fragment). The witness is ordering:
    //     AddShrapnel writes from another slot's rule hit, i.e. after this
    //     slot's own `$5373` mirror pass, so the machine's old_* still
    //     mirror the *pre-burst* record while position/velocity/colour are
    //     the new body's.
    // (F) fizzle divergence: the motion's random self-check reads the live
    //     rng, which the burst just perturbed by `frags × $CF7B`, so machine
    //     and domain can disagree about whether a fragment survives the
    //     frame. Shape witness: the same mirror *and* the same x
    //     integration — the check sits after the x leg and before gravity,
    //     so whoever fizzled wrote status $00 and skipped the gravity/y step
    //     and nothing else.
    // (P) pre-pass landing: the fragment landed in a slot the loop had *not*
    //     reached yet, so the pass erased, drew, mirrored and moved the new
    //     body and its old_* mirror the burst, not the entry record. The
    //     witness is the slot's own `$5460` call, which the gate log keeps
    //     independently of the domain: it reports (row, col, status) = the
    //     live record at that moment. Seeing anything but the entry record
    //     says the body was replaced mid-call; seeing the body the machine's
    //     mirror now carries says it was this one; and [`update_shrapnel`]
    //     then has to reproduce the machine's bytes from it — see
    //     [`motion_step_reproduces`].
    //
    // The gate log decides which witness applies, so a slot the pass ran on
    // the entry record cannot hide behind class (P) and vice versa.
    let same_mirror = |got: &Shrapnel, want: &Shrapnel| {
        (
            got.old_x_pixel_x8,
            got.old_x_column,
            got.old_y,
            got.old_status,
            got.old_color,
        ) == (
            want.old_x_pixel_x8,
            want.old_x_column,
            want.old_y,
            want.old_status,
            want.old_color,
        )
    };
    let mut landings = 0u64;
    let mut overwrites = 0u64;
    let mut fizzles = 0u64;
    let mut pre_pass = 0u64;
    let mut self_back = 0u64;
    for (i, want) in slots.iter().enumerate() {
        let got = rec.exit_slots[i];
        if got == *want {
            continue;
        }
        assert!(
            frags > 0,
            "{}: shrapnel slot {i} changed with no burst fragment in the frame: machine \
             {got:?} != predicted {want:?}",
            ctx
        );
        let entry = rec.entry.slots[i];
        let gate = &rec.gates[i];
        // "Did this slot's `$5460` call see the entry record?" — the gate
        // log is the answer, and it reaches further than the three registers:
        // `$76` was reloaded by GetShrapnelBitmap (`$5402`) from the *live*
        // (status, x_pixel_x8), so the captured window says whether the body
        // under the gate was the entry's even when row/col/status coincide.
        let gate_saw_entry = gate.status == entry.status
            && gate.row == entry.y
            && gate.col == entry.x_column
            && gate.bitmap == rec.entry.frag_bitmaps[i];
        if !gate_saw_entry {
            // (P). ① The gate saw a live body at this slot's turn, and the
            // machine's mirror carries exactly that body.
            assert_eq!(
                (gate.status, gate.row, gate.col),
                (got.old_status, got.old_y, got.old_x_column),
                "{}: shrapnel slot {i} was status {}/row {}/col {} at its own $5460 call \
                 but its entry record was status {}/{}/{} and the machine's mirror says \
                 {}/{}/{} — no burst class covers this",
                ctx,
                gate.status,
                gate.row,
                gate.col,
                entry.status,
                entry.y,
                entry.x_column,
                got.old_status,
                got.old_y,
                got.old_x_column
            );
            // ② That body, moved by the production motion leg, *is* the
            // machine's record.
            assert!(
                motion_step_reproduces(rec, i, &got),
                "{}: shrapnel slot {i} holds {got:?}, which no motion step of the body \
                 its own gate saw (status {}/row {}/col {}) can produce",
                ctx,
                gate.status,
                gate.row,
                gate.col
            );
            pre_pass += 1;
            continue;
        }
        if !same_mirror(&got, want) {
            // (Q) self-inflicted back-landing. The gate saw the entry record,
            // yet the mirror carries a different one, so the write landed
            // *between* this slot's `$5460` call and its `$5373` mirror — and
            // the only thing that runs in that window is this slot's own
            // collision leg. Witness ①: the gate opened for a big fragment,
            // i.e. this slot is itself a hitting slot in this frame, and a hit
            // tail calls AddShrapnel. Witness ② (as for (P)): the machine's
            // record is one production motion step of the body its mirror
            // carries.
            assert!(
                gate.lit && gate.status >= 3,
                "{}: shrapnel slot {i} holds a body whose old_* do not mirror the entry \
                 record, yet its gate {} for status {} — no burst source runs between this \
                 slot's $5460 call and its $5373 mirror: machine {got:?}, predicted \
                 {want:?}, entry {entry:?}",
                ctx,
                if gate.lit { "opened" } else { "stayed shut" },
                gate.status
            );
            assert!(
                motion_step_reproduces(rec, i, &got),
                "{}: shrapnel slot {i} holds {got:?}, which no motion step of its own \
                 mirrored body (status {}/row {}/col {}) can produce",
                ctx,
                got.old_status,
                got.old_y,
                got.old_x_column
            );
            self_back += 1;
            continue;
        }
        // The pass ran on the entry record and the mirror survived: that is
        // the witness for every remaining class, landing included — a burst
        // that landed after the mirror rewrote the body, never the mirror.
        if entry.status == 0 {
            landings += 1;
            continue;
        }
        let same_x = got.x_pixel_x8 == want.x_pixel_x8 && got.x_column == want.x_column;
        if same_x && (got.status == 0 || want.status == 0) {
            fizzles += 1;
        } else {
            overwrites += 1;
        }
    }
    assert!(
        landings + overwrites + pre_pass + self_back <= frags,
        "{}: {} slots hold a different body but only {frags} fragments were added \
         (landings {landings}, overwrites {overwrites}, pre-pass {pre_pass}, \
         self-back {self_back}, fizzles {fizzles})",
        ctx,
        landings + overwrites + pre_pass + self_back
    );
    if frags == 0 {
        // Nothing was added, so the chain ran alone and its carry slack is
        // nothing — that is the whole of what "strict" means here. The only
        // licence is the score XOR above, which the frame's own events
        // license by name; a frame that used any of it is counted
        // separately instead of quietly joining the strict total.
        assert!(
            slack.abs() <= score_xor_bound,
            "{}: the chain's carry leaked by {slack} with no burst in the frame              (score-xor bound {score_xor_bound})",
            ctx
        );
        if score_xor_bound == 0 {
            t.strict += 1;
        } else {
            t.score_xor_frames += 1;
        }
    } else {
        t.burst_frames += 1;
        t.burst_slots += landings;
        t.burst_overwrites += overwrites;
        t.burst_pre_pass += pre_pass;
        t.burst_self_back += self_back;
        t.fizzle_divergences += fizzles;
    }

    // Target families: predicted events must equal machine events. A
    // tolerated burst-mediated retirement is not score-free: the machine
    // ran IncreaseScore for it, so it pays its own legal value here and
    // the score pin below stays an exact equation.
    let mut burst_score_points = 0i32;
    let mut mach_events = 0u64;
    for (slot, (pe, me)) in paras.iter().zip(rec.exit_paras.iter()).enumerate() {
        let pred = para_event(&rec.entry.paras[slot], pe);
        let mach = para_event(&rec.entry.paras[slot], me);
        match (pred, mach) {
            (ParaEvent::Chute, ParaEvent::Chute) => {
                t.pred_para_chute += 1;
                t.para_chute += 1;
                mach_events += 1;
            }
            (ParaEvent::Body, ParaEvent::Body) => {
                t.pred_para_body += 1;
                t.para_body += 1;
                mach_events += 1;
            }
            (ParaEvent::None, ParaEvent::None) => {}
            (ParaEvent::None, ParaEvent::Chute) if frags > 0 => {
                t.burst_mediated += 1;
                mach_events += 1;
            }
            (ParaEvent::None, ParaEvent::Body) if frags > 0 => {
                t.burst_mediated += 1;
                mach_events += 1;
                burst_score_points += 2;
            }
            _ => assert_eq!(
                me, pe,
                "{}: para {slot} predicted {pred:?}, machine {mach:?}",
                ctx
            ),
        }
    }
    for (slot, (pf, mf)) in fliers.iter().zip(rec.exit_fliers.iter()).enumerate() {
        let pred = flier_killed(&rec.entry.fliers[slot], pf);
        let mach = flier_killed(&rec.entry.fliers[slot], mf);
        match (pred, mach) {
            (true, true) => {
                t.pred_flier_kill += 1;
                t.flier_kill += 1;
                mach_events += 1;
            }
            (false, false) => {}
            (false, true) if frags > 0 => {
                t.burst_mediated += 1;
                mach_events += 1;
                burst_score_points += 5;
            }
            _ => assert_eq!(
                mf, pf,
                "{}: flier {slot} predicted killed={pred}, machine killed={mach}",
                ctx
            ),
        }
    }

    // Two witnesses over the whole frame. A burst inside `$52EE` has exactly
    // one source — a hit tail calling AddShrapnel — so every frame the burst
    // accounting measured has to show the gate that opened for it
    // (lit && status >= $03, i.e. the parity rules ran). And a hit tail that
    // changed no board byte is a class of its own, not a missing event: the
    // chute-strip leg writes `$FF`, which is a no-op on a para that is
    // already in free fall. Those frames are counted, and the sweep pins the
    // books balance: burst frames == board-visible events + silent ones.
    if frags > 0 {
        assert!(
            rec.gates.iter().any(|g| g.lit && g.status >= 3),
            "{}: the burst measured {frags} fragments but no gate opened for a big \
             fragment — no hit tail ran in this call, so nothing could have added them",
            ctx
        );
        if mach_events == 0 {
            t.silent_burst_frames += 1;
        }
    }

    // Score attribution pinned on every frame — and pinned **as packed
    // BCD**, because that is what the pair is. `$42EB/$42EC` is the BCD16
    // score the routine's hit tails add through IncreaseScore (`$5BB8`)
    // under SED, so the pin replays the add in decimal-adjust arithmetic
    // and compares the two bytes. Chute `$00`, para body `+2`, flier `+5`,
    // plus whatever the tolerated burst-mediated retirements earned.
    //
    // ★ The first version of this pin subtracted the raw u16 pair. That is
    // only the decimal delta while no decade crosses, and it broke the
    // first time a frame carried the score `$08 → $10`: raw difference 8,
    // decimal difference 2 — a false accusation against the burst, when the
    // machine had scored exactly the one predicted para body.
    let pred_points = 2 * rec_pred_body(&rec.entry.paras, &paras)
        + 5 * rec_pred_fliers(&rec.entry.fliers, &fliers)
        + burst_score_points;
    let pred_points = u16::try_from(pred_points).expect("one $52EE call cannot score that much");
    let entry_score = Bcd16::new((rec.entry.score & 0xff) as u8, (rec.entry.score >> 8) as u8);
    let exit_score = Bcd16::new((rec.exit_score & 0xff) as u8, (rec.exit_score >> 8) as u8);
    assert_eq!(
        exit_score,
        add_score(entry_score, Bcd16::from_value(pred_points)),
        "{}: score pair {:02x}/{:02x} != entry {:02x}/{:02x} plus {} points          (2 per predicted para body, 5 per predicted flier, {} burst-mediated;          a chute strip scores nothing)",
        ctx,
        exit_score.lo,
        exit_score.hi,
        entry_score.lo,
        entry_score.hi,
        pred_points,
        burst_score_points
    );
    t.burst_score_points += burst_score_points as u64;

    // The routine never touches the gun timer or the sound pair.
    assert_eq!(
        rec.exit_sound, rec.entry.sound,
        "{}: the shrapnel family wrote the sound pair",
        ctx
    );
}

fn rec_pred_body(entry: &[Para; PARA_SLOTS], fin: &[Para; PARA_SLOTS]) -> i32 {
    entry
        .iter()
        .zip(fin.iter())
        .filter(|(e, f)| para_event(e, f) == ParaEvent::Body)
        .count() as i32
}

fn rec_pred_fliers(entry: &[Flier; FLIER_SLOTS], fin: &[Flier; FLIER_SLOTS]) -> i32 {
    entry
        .iter()
        .zip(fin.iter())
        .filter(|(e, f)| flier_killed(e, f))
        .count() as i32
}

fn adjudicate_run(tag: &str, frames: &[FeedFrame], t: &mut Tally) {
    for (call, rec) in frames.iter().enumerate() {
        adjudicate(tag, call, rec, t);
    }
}

// ---- the pinned verdicts ----

/// The pipeline witness: a seeded P65a-style hit goes through entry
/// capture, the exact gate capture, the domain composition and the diff.
/// Without this, a sweep of zeros could be a broken pipeline.
#[test]
fn screenfeed_pipeline_observes_a_seeded_chute_strip() {
    clear();
    enable();
    let mut m = SemanticMachine::new();
    // The P65a positive control's geometry: resting status-3 fragment at
    // (column $0A, row $40), chute para at the same position, one lit
    // HIRES byte at (0x0a, 0x41) — gate k=2, sub-image byte 2, mask row 1.
    for addr in 0x5850u16..0x5850 + 14 * 12 {
        m.poke(addr, 0);
    }
    for slot in 0..8u16 {
        for field in 0..5u16 {
            m.poke(PARA_BASE + slot * 5 + field, 0);
        }
    }
    for slot in 0..4u16 {
        for field in 0..10u16 {
            m.poke(FLIER_BASE + slot * 10 + field, 0);
        }
    }
    m.poke(0x42e4, 0);
    m.poke(0x42e5, 0);
    m.poke(0x42e8, 0);
    m.poke(0x42eb, 0);
    m.poke(0x42ec, 0);
    m.poke(0x6cd5, 0xaa);
    m.poke(0x6cd6, 0xbb);
    m.poke(0x52e5, 0);
    m.poke(SHR_XCOL, 0x0a);
    m.poke(SHR_Y, 0x40);
    m.poke(SHR_STATUS, 0x03);
    m.poke(SHR_COLOR, 0x07);
    m.poke(PARA_BASE, 1);
    m.poke(PARA_BASE + 1, 1);
    m.poke(PARA_BASE + 2, 0x0a);
    m.poke(PARA_BASE + 3, 0x40);
    m.poke(PARA_BASE + 4, 0x40);
    let base =
        (u16::from(m.peek(HIRES_ROW_HI + 0x41)) << 8) | u16::from(m.peek(HIRES_ROW_LO + 0x41));
    m.poke(base + 0x0a, m.peek(base + 0x0a) | 0x7f);

    m.cpu.sp = 0xfd;
    m.bus.ram[0x01fe] = 0xff;
    m.bus.ram[0x01ff] = 0x02;
    m.cpu.pc = 0x52ee;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    let mut steps = 0u64;
    while m.cpu.pc != 0x0300 {
        m.step();
        steps += 1;
        assert!(steps < 4_000_000, "routine stuck at ${:04X}", m.cpu.pc);
    }

    let frames = take_frames();
    assert_eq!(frames.len(), 1, "the hooks must capture exactly one call");
    let rec = &frames[0];
    // The lit gate is the status-3 slot's, and it opened on the para's
    // own drawn byte.
    let lit: Vec<&GateFeed> = rec.gates.iter().filter(|g| g.lit).collect();
    assert_eq!(lit.len(), 1, "exactly the seeded gate opens");
    assert_eq!((lit[0].slot, lit[0].row, lit[0].col), (0, 0x40, 0x0a));
    assert!(lit[0].collided && lit[0].lit);

    let mut t = Tally::default();
    adjudicate("positive", 0, rec, &mut t);
    // The machine retired the para as a chute strip, the domain
    // predicted the same event, and the burst that followed is the only
    // tolerated slot.
    assert_eq!(t.para_chute, 1);
    assert_eq!(t.pred_para_chute, 1);
    assert_eq!(
        t.para_body + t.flier_kill + t.pred_para_body + t.pred_flier_kill,
        0
    );
    assert_eq!(t.burst_mediated, 0);
    assert!(
        t.burst_slots + t.burst_pre_pass >= 1,
        "the type-1 burst must land somewhere"
    );
    println!(
        "[positive/screenfeed] calls={} gates={} lit={} burst_slots={} pre_pass={} strict={} \
         scored={} lit_screen={:02x?}",
        t.calls,
        t.gates,
        t.gates_lit,
        t.burst_slots,
        t.burst_pre_pass,
        t.strict,
        t.score_xor_frames,
        lit[0].screen
    );
}

/// Seed 987654 (both tape modes): every `$52EE` call is a strict frame.
/// Zero bursts, zero retirements predicted or observed — and the full
/// boards plus the RNG diff exactly on **every** call, which is the
/// frame-level strengthening of the P65a zero line.
#[test]
fn seed987654_zero_line_is_all_strict_lockstep() {
    for force_drops in [false, true] {
        let tag = if force_drops {
            "forcedrops"
        } else {
            "baseline"
        };
        let frames = replay(987_654, force_drops);
        assert!(
            frames.len() > 1_500,
            "seed 987654 {tag}: too few $52EE calls ({}) — the replay lost the game",
            frames.len()
        );
        let mut t = Tally::default();
        adjudicate_run(&format!("987654/{tag}"), &frames, &mut t);
        println!(
            "[987654/{tag}] calls={} strict={} gates={} lit={} rule_gates={} probes={} small_gates={} \
             burst_frames={} burst_slots={} burst_ovw={} pre_pass={} back={} fizzle={} frags={} slack={} \
             burst_gates={} retirements={} predicted={} gate_rewritten={} scored={}",
            t.calls,
            t.strict,
            t.gates,
            t.gates_lit,
            t.rule_gates,
            t.probes,
            t.small_gates,
            t.burst_frames,
            t.burst_slots,
            t.burst_overwrites,
            t.burst_pre_pass,
            t.burst_self_back,
            t.fizzle_divergences,
            t.burst_frags,
            t.burst_slack,
            t.burst_gates,
            t.para_chute + t.para_body + t.flier_kill,
            t.pred_para_chute + t.pred_para_body + t.pred_flier_kill,
            t.gate_rewritten,
            t.score_xor_frames
        );
        assert_eq!(
            t.strict, t.calls,
            "seed 987654 {tag}: a burst frame appeared on the zero line"
        );
        assert_eq!(t.para_chute + t.para_body + t.flier_kill, 0);
        assert_eq!(t.pred_para_chute + t.pred_para_body + t.pred_flier_kill, 0);
        assert_eq!(t.burst_mediated, 0);
    }
}

/// The P65b verdict: on the same sixteen natural runs whose gate calls
/// P65a counted (8 seeds × {baseline, forcedrops} × 2000 frames), the
/// screen-fed domain reproduces **every** gate-mediated retirement that
/// leaves a board trace — 15 paras and 1 flier, every one of them
/// predicted from the captured screen bytes — and accounts for the two
/// hits P65a counted beyond that as silent chute strips, so 18 hit tails
/// balance 16 events + 2 silent frames. Zero burst-mediated target
/// events, zero formula disagreements, and score attribution holding as a
/// packed-BCD add on every frame.
#[test]
fn screenfeed_lockstep_reproduces_the_eight_seed_retirements() {
    let mut agg = Tally::default();
    for seed in 0..8u32 {
        for force_drops in [false, true] {
            let tag = format!(
                "seed{seed}/{}",
                if force_drops {
                    "forcedrops"
                } else {
                    "baseline"
                }
            );
            let frames = replay(seed, force_drops);
            let mut t = Tally::default();
            adjudicate_run(&tag, &frames, &mut t);
            println!(
                "[{tag}] calls={} strict={} gates={} lit={} rule_gates={} probes={} small_gates={} \
                 burst_frames={} burst_slots={} burst_ovw={} pre_pass={} back={} fizzle={} frags={} \
                 slack={} burst_gates={} machine=chute{}+body{}+flier{} predicted={} \
                 burst_mediated={} silent={} gate_rewritten={} scored={} score_extra={}",

                t.calls,
                t.strict,
                t.gates,
                t.gates_lit,
                t.rule_gates,
                t.probes,
                t.small_gates,
                t.burst_frames,
                t.burst_slots,
                t.burst_overwrites,
                t.burst_pre_pass,
                t.burst_self_back,
                t.fizzle_divergences,
                t.burst_frags,
                t.burst_slack,
                t.burst_gates,
                t.para_chute,
                t.para_body,
                t.flier_kill,
                t.pred_para_chute + t.pred_para_body + t.pred_flier_kill,
                t.burst_mediated,
                t.silent_burst_frames,
                t.gate_rewritten,
                t.score_xor_frames,
                t.burst_score_points
            );
            agg.calls += t.calls;
            agg.strict += t.strict;
            agg.gates += t.gates;
            agg.gates_lit += t.gates_lit;
            agg.rule_gates += t.rule_gates;
            agg.small_gates += t.small_gates;
            agg.burst_frames += t.burst_frames;
            agg.burst_slots += t.burst_slots;
            agg.burst_overwrites += t.burst_overwrites;
            agg.burst_pre_pass += t.burst_pre_pass;
            agg.burst_self_back += t.burst_self_back;
            agg.gate_rewritten += t.gate_rewritten;
            agg.score_xor_frames += t.score_xor_frames;
            agg.burst_score_points += t.burst_score_points;
            agg.fizzle_divergences += t.fizzle_divergences;
            agg.burst_frags += t.burst_frags;
            agg.burst_slack += t.burst_slack;
            agg.burst_gates += t.burst_gates;
            agg.para_chute += t.para_chute;
            agg.para_body += t.para_body;
            agg.flier_kill += t.flier_kill;
            agg.pred_para_chute += t.pred_para_chute;
            agg.pred_para_body += t.pred_para_body;
            agg.pred_flier_kill += t.pred_flier_kill;
            agg.burst_mediated += t.burst_mediated;
            agg.silent_burst_frames += t.silent_burst_frames;
            agg.probes += t.probes;
        }
    }
    println!(
        "[sweep/screenfeed] calls={} strict={} gates={} lit={} rule_gates={} probes={} small_gates={} \
         burst_frames={} burst_slots={} burst_ovw={} pre_pass={} back={} fizzle={} frags={} slack={} \
         burst_gates={} machine=chute{}+body{}+flier{} predicted={} burst_mediated={} \
         silent={} gate_rewritten={} scored={} score_extra={}",
        agg.calls,
        agg.strict,
        agg.gates,
        agg.gates_lit,
        agg.rule_gates,
        agg.probes,
        agg.small_gates,
        agg.burst_frames,
        agg.burst_slots,
        agg.burst_overwrites,
        agg.burst_pre_pass,
        agg.burst_self_back,
        agg.fizzle_divergences,
        agg.burst_frags,
        agg.burst_slack,
        agg.burst_gates,
        agg.para_chute,
        agg.para_body,
        agg.flier_kill,
        agg.pred_para_chute + agg.pred_para_body + agg.pred_flier_kill,
        agg.burst_mediated,
        agg.silent_burst_frames,
        agg.gate_rewritten,
        agg.score_xor_frames,
        agg.burst_score_points
    );
    // The P65a hook counts 17 para hits + 1 flier hit — 18 rule-level hits.
    // The screen feed sees **15 paras + 1 flier**, and the difference is not
    // a lost event: 2 of P65a's hits were the chute-strip leg firing on a para
    // already in free fall (status $FF), so the write hit the same byte it
    // replaced — a hit with no board trace. `seed0/forcedrops` call 140 and
    // `seed1/baseline` call 1857, one lit rule gate each, both boards holding
    // an $FF para. The books below pin the reconciliation instead of
    // hand-waving it: every burst frame carries one hit tail, and each hit
    // tail either moves a byte (a counted retirement) or is silent.
    assert_eq!(
        agg.para_chute + agg.para_body,
        15,
        "the natural para-retirement count moved — compare with the P65a sweep \
         (17 rule-level hits minus the silent chute strips)"
    );
    assert_eq!(
        agg.flier_kill, 1,
        "the natural flier-retirement count moved"
    );
    assert_eq!(
        agg.silent_burst_frames, 2,
        "the count of burst frames that left no board trace moved — P65a's hit \
         total and this sweep's event total only reconcile at 17 = 15 + 2"
    );
    assert_eq!(
        agg.burst_frames,
        agg.para_chute + agg.para_body + agg.flier_kill + agg.silent_burst_frames,
        "burst frames no longer balance one hit tail each against the events they produced"
    );
    // The domain reproduced every one of them from the screen feed.
    assert_eq!(
        agg.pred_para_chute + agg.pred_para_body,
        agg.para_chute + agg.para_body,
        "predicted para events disagree with the machine"
    );
    assert_eq!(agg.pred_flier_kill, agg.flier_kill);
    // The one tolerance the P64 adjudication has no fixture for: a
    // same-frame burst fragment mediating a target retirement. The
    // natural sweep says it never happens.
    assert_eq!(
        agg.burst_mediated, 0,
        "a burst-mediated target retirement appeared — the P64 tolerance \
         needs a new adjudication entry before this can be pinned"
    );
    // The pairing leg had witnesses: the sweep actually fed rule gates.
    assert!(agg.probes > 0, "the probe pairing never had a witness");
    // Every gate call in the sweep was a formula witness (the assert
    // lives in gate_post); reaching here means none disagreed.
    assert!(agg.gates > 400_000, "the sweep lost its gate traffic");
}
