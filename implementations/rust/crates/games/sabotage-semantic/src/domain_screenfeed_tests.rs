//! P67: the `$52EE` hit tails run **inside** the domain frame — bursts are
//! predicted, not tolerated.
//!
//! P65b fed the probe the screen bytes the machine itself read, which made the
//! gate a per-call formula witness, but it still adjudicated the burst as an
//! **exogenous** event: `AddShrapnel` (`$510E`) and `IncreaseScore` (`$5BB8`)
//! were out of the domain, so a frame that hit something could only be checked
//! through a measured RNG excess plus five named tolerance classes for the
//! slots a burst could touch. That left the interesting frames — the 18 hit
//! tails of the eight-seed sweep — the least checked ones.
//!
//! This module runs [`update_shrapnel_with_tails`], which models both writers:
//! the fragment loop (count, the per-fragment `$CF7B` advance **ahead of** the
//! slot scan, the 15-candidate scan from `$52E5 + 1`, velocities, colour) and
//! the score add with its `$42E4 ^= delta_lo` side effect, in the tails' real
//! order (para body scores before its burst, the flier after). The scan cursor
//! `$52E5` is captured at entry and exit and threaded through, and the
//! fragment windows come from the **gate-time** capture, because a burst that
//! lands before a slot's own pass makes `$5402` reload `$76` for the new body.
//!
//! With those two writers in the model the adjudication is exact equality on
//! every call — fourteen shrapnel records, both target boards, the RNG pair,
//! the score pair, the sound pair and the scan cursor — and the tolerance
//! machinery is gone with it: the measured excess, the (L)/(O)/(F)/(P)/(Q)
//! classes, the 256×2 motion replay that used to vouch for a body the domain
//! had not produced, and the score-XOR window. What stays hard:
//!
//! - the `$5460` formula witness in [`gate_post`] (unchanged, and unchanged in
//!   force: `any(bitmap[k] & $7F & screen[k])` == the machine's carry, asserted
//!   on every natural gate call — 448,602 of them in the sweep);
//! - probe pairing by **slot order**, now against the gate's own captured
//!   (row, column) instead of the entry record's, so the geometry the domain
//!   tested is the geometry the machine tested, burst body included;
//! - an independent cross-check of the arrivals the domain put into slots the
//!   loop had not reached yet: the gate log says, per slot, whether the machine
//!   ran its gate on the entry record, and that count has to equal the
//!   domain's own `frags_ahead`;
//! - score attribution as a packed-BCD add (P65b's lesson: the pair is BCD,
//!   and the raw subtraction that was the first attempt convicted an innocent
//!   burst), and the sound pair never moving.
//!
//! The verdicts it pins:
//!
//! - seed 987654 (both tape modes): zero hit tails, and every call exact;
//! - the eight-seed sweep: 18 hit tails burning **129** scheduled fragment
//!   steps — the same number P65b had to measure backwards out of the RNG
//!   excess, now predicted forward from the bursts' entry RNG — of which the
//!   15-probe scan gives up on **12** without placing, leaving **117**
//!   fragments actually landed (the excess alone could not tell the two
//!   apart; the exact per-call board diff can) — with every
//!   one of those frames still exact,
//!   15 paras + 1 flier of board-visible retirement all predicted, 2 silent
//!   chute strips (the `$FF` rewrite of an already-free-falling para), and the
//!   P65a reconciliation intact at 17 = 15 + 2;
//! - the seeded positive control: a chute strip whose burst the domain places
//!   slot for slot.
//!
//! What this deliberately does **not** claim: no pixel model. The gate answer,
//! the per-slot fragment window and the flier sprite windows are still the
//! machine's own captured bytes — the screen stays a caller-resolved
//! dependency, so the tick remains on the motion-only [`update_shrapnel`].
//! The burst's XOR draw and the score-digit redraw also stay out; they are the
//! reason later gates in the same frame can differ, which is exactly why the
//! probe is fed rather than computed.

use crate::domain_gate_forensics_tests::{apply, make_tape};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use apple2_machine::bus::Bus;
use apple2_machine::cpu::Cpu;
use sabotage_domain::{
    add_score, update_shrapnel_with_tails, Bcd16, Flier, Para, Shrapnel, ShrapnelCollisionWorld,
    ShrapnelTailReport, ShrapnelTails, FLIER_BMP_WINDOW, FLIER_SLOTS, PARA_SLOTS, SHRAPNEL_SLOTS,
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

/// `$52E5`: the AddShrapnel slot-scan cursor. Out-of-`$52EE` spawn callers
/// move it too, so it is captured on entry rather than assumed, and the exit
/// value is an assertion target.
const SLOT_CURSOR: u16 = 0x52e5;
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
    cursor: u8,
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
    exit_cursor: u8,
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
        cursor: bus.read(SLOT_CURSOR),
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
            exit_cursor: bus.read(SLOT_CURSOR),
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

/// Frame counts over one replay. The tolerance machinery is retired with
/// the tolerance classes: everything `adjudicate` checks is an equality,
/// so what is left here is either a **witness** (`gates`, `probes`,
/// `gate_rewritten` — readings of the machine's own log) or a **verdict
/// reading** (`hit_tails`, `frags`, the events).
#[derive(Default)]
struct Tally {
    calls: u64,
    /// Calls with no hit tail: the chain ran alone (and of course diffed
    /// exactly — every call diffs exactly).
    strict: u64,
    /// Calls in which at least one hit tail ran.
    burst_frames: u64,
    /// Hit tails that ran — one `AddShrapnel` call each.
    hit_tails: u64,
    /// Scheduled fragment steps (each burns one `$CF7B` RNG advance), and
    /// the slots actually claimed, split by where they landed.
    frag_attempts: u64,
    frags: u64,
    frags_ahead: u64,
    frags_self: u64,
    frags_behind: u64,
    frags_overwritten: u64,
    gates: u64,
    gates_lit: u64,
    rule_gates: u64,
    probes: u64,
    /// Slots whose `$5460` call ran on something other than the entry
    /// record — counted from the **gate log alone**, and reconciled against
    /// the domain's own `frags_ahead` on every call.
    gate_rewritten: u64,
    para_chute: u64,
    para_body: u64,
    flier_kill: u64,
    pred_para_chute: u64,
    pred_para_body: u64,
    pred_flier_kill: u64,
    /// Hit tails that left the target boards untouched (the `$FF` rewrite
    /// of a para already in free fall).
    silent_burst_frames: u64,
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

/// Adjudicate one recorded `$52EE` call: run the domain's tail frame on the
/// gate-time screen feed, then require **exact equality** of everything the
/// frame can reach — fourteen shrapnel records, both target boards, the RNG
/// pair, the packed-BCD score pair and the `$52E5` scan cursor — and
/// reconcile the arrivals the machine's log can independently see.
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
    // The gate log is in slot order — the pairing below, the window array
    // and the rewrite census all index it by slot, so it is asserted, not
    // assumed.
    for (idx, g) in rec.gates.iter().enumerate() {
        assert_eq!(
            g.slot as usize, idx,
            "{}: the gate log left slot order at index {idx} (slot {})",
            ctx, g.slot
        );
    }

    // Each slot's fragment window is what the machine held in `$76` **at
    // that slot's own gate**: `GetShrapnelBitmap` (`$5402`) reloads it from
    // the live record, so for a slot whose body a burst replaced before the
    // loop reached it, the gate-time window is the new body's and the
    // entry-time window is simply wrong.
    let windows: [[u8; 10]; SHRAPNEL_SLOTS] = std::array::from_fn(|i| rec.gates[i].bitmap);

    // Pairing is exact by **slot order**: the machine gates once per slot
    // ascending, and the domain probes exactly the slots whose *live* record
    // is status >= $03 when the loop reaches them, also ascending — so the
    // n-th domain probe answers the n-th rule gate. The rule gates are read
    // from the **gate log** (the machine's own view at gate time), not from
    // the entry board: a pre-pass landing makes a slot rule-bearing that
    // was empty at entry, and the live-model probe list must see the same.
    let big_slots: Vec<usize> = (0..SHRAPNEL_SLOTS)
        .filter(|&i| rec.gates[i].status >= 3)
        .collect();
    let probes = Cell::new(0usize);
    let mut slots = rec.entry.slots;
    let mut rng = rec.entry.rng;
    let mut paras = rec.entry.paras;
    let mut fliers = rec.entry.fliers;
    let mut score = Bcd16::new((rec.entry.score & 0xff) as u8, (rec.entry.score >> 8) as u8);
    let mut cursor = rec.entry.cursor;
    let gates = &rec.gates;
    let mut world = ShrapnelCollisionWorld {
        paras: &mut paras,
        fliers: &mut fliers,
        frag_bitmaps: &windows,
        flier_bitmaps: &rec.entry.flier_windows,
    };
    let mut tails = ShrapnelTails {
        score: &mut score,
        shrapnel_cursor: &mut cursor,
        report: ShrapnelTailReport::default(),
    };
    update_shrapnel_with_tails(
        &mut slots,
        &mut rng,
        rec.entry.gun_timer,
        &mut world,
        &mut tails,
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
            // The geometry the domain tested has to be the geometry the
            // machine tested — the live record's, burst body included.
            assert_eq!(
                (g.slot, g.row, g.col),
                (slot as u8, y, col),
                "{}: domain probe #{n} targets slot {slot} at (row {y:#04x}, col {col:#04x}) \
                 while the machine gate at that slot says (slot {}, row {:#04x}, col {:#04x})",
                ctx,
                g.slot,
                g.row,
                g.col
            );
            assert_eq!(
                bitmap, &g.bitmap,
                "{}: domain probe #{n} at slot {slot} carries a fragment window the machine \
                 never tested at its own gate",
                ctx
            );
            probes.set(n + 1);
            g.lit
        },
    );
    assert_eq!(
        probes.get(),
        big_slots.len(),
        "{}: the domain probed {} of the {} rule gates the machine ran",
        ctx,
        probes.get(),
        big_slots.len()
    );
    t.probes += probes.get() as u64;

    // The tails' bookkeeping, straight off the model's own counters.
    let report = tails.report;
    t.hit_tails += u64::from(report.hit_tails);
    t.frag_attempts += u64::from(report.frag_attempts);
    t.frags += u64::from(report.frags);
    t.frags_ahead += u64::from(report.frags_ahead);
    t.frags_self += u64::from(report.frags_self);
    t.frags_behind += u64::from(report.frags_behind);
    t.frags_overwritten += u64::from(report.frags_overwritten);
    if report.hit_tails == 0 {
        t.strict += 1;
    } else {
        t.burst_frames += 1;
    }

    // The frame is adjudicated by equality on everything it writes.
    assert_eq!(
        slots, rec.exit_slots,
        "{}: shrapnel board diverged (predicted {slots:?} / machine {:?})",
        ctx, rec.exit_slots
    );
    assert_eq!(
        paras, rec.exit_paras,
        "{}: para board diverged (predicted {paras:?} / machine {:?})",
        ctx, rec.exit_paras
    );
    assert_eq!(
        fliers, rec.exit_fliers,
        "{}: flier board diverged (predicted {fliers:?} / machine {:?})",
        ctx, rec.exit_fliers
    );
    assert_eq!(
        rng, rec.exit_rng,
        "{}: RNG pair predicted {rng:#06x}, machine {:06x}",
        ctx, rec.exit_rng
    );
    assert_eq!(
        cursor, rec.exit_cursor,
        "{}: scan cursor $52E5 predicted {cursor:#04x}, machine {:04x}",
        ctx, rec.exit_cursor
    );

    // The score pair, three ways: the tails' own `IncreaseScore` adds (as
    // the model ran them), the packed-BCD add of the events the model
    // predicted, and the machine's bytes. Chute strips score nothing, para
    // bodies `+2` before their burst, fliers `+5` after theirs — and the
    // pair is BCD, not binary (P65b's lesson: the raw subtraction convicted
    // an innocent burst the first time a decade crossed).
    let pred_points = u16::try_from(
        2 * rec_pred_body(&rec.entry.paras, &paras)
            + 5 * rec_pred_fliers(&rec.entry.fliers, &fliers),
    )
    .expect("one $52EE call cannot score that much");
    let entry_score = Bcd16::new((rec.entry.score & 0xff) as u8, (rec.entry.score >> 8) as u8);
    let exit_score = Bcd16::new((rec.exit_score & 0xff) as u8, (rec.exit_score >> 8) as u8);
    assert_eq!(
        score,
        add_score(entry_score, Bcd16::from_value(pred_points)),
        "{}: the tails' own adds left {score:?}, not entry {entry_score:?} plus \
         {pred_points} predicted points",
        ctx
    );
    assert_eq!(
        exit_score, score,
        "{}: score pair {exit_score:?} != predicted {score:?} ({pred_points} points: \
         2 per predicted para body, 5 per predicted flier; a chute strip scores nothing)",
        ctx
    );

    // Independent cross-check of `frags_ahead`: the gate log says, per slot,
    // whether the machine ran its gate on something other than the entry
    // record (status, position or the reloaded `$76` window all differ from
    // what entry resolution computed). Only a landing in a slot the loop had
    // not reached can do that — `frags_self` lands after its slot's gate has
    // run, `frags_behind` after the loop has passed — so the two counts must
    // be equal on **every** call, not just in the sweep total.
    let gate_rewritten = (0..SHRAPNEL_SLOTS)
        .filter(|&i| {
            let g = &rec.gates[i];
            let e = rec.entry.slots[i];
            (g.status, g.row, g.col, g.bitmap)
                != (e.status, e.y, e.x_column, rec.entry.frag_bitmaps[i])
        })
        .count() as u64;
    assert_eq!(
        gate_rewritten,
        u64::from(report.frags_ahead),
        "{}: the gate log says {gate_rewritten} slots ran on a non-entry record but the \
         domain placed {} fragments into slots the loop had not reached",
        ctx,
        report.frags_ahead
    );
    t.gate_rewritten += gate_rewritten;

    // Target events: the boards diffed exactly, so the machine's event list
    // is the model's — counted here both ways for the pinned readings.
    let mut mach_events = 0u64;
    for (slot, pe) in paras.iter().enumerate() {
        let pred = para_event(&rec.entry.paras[slot], pe);
        match pred {
            ParaEvent::Chute => {
                t.pred_para_chute += 1;
                t.para_chute += 1;
                mach_events += 1;
            }
            ParaEvent::Body => {
                t.pred_para_body += 1;
                t.para_body += 1;
                mach_events += 1;
            }
            ParaEvent::None => {}
        }
    }
    for (slot, pf) in fliers.iter().enumerate() {
        let pred = flier_killed(&rec.entry.fliers[slot], pf);
        if pred {
            t.pred_flier_kill += 1;
            t.flier_kill += 1;
            mach_events += 1;
        }
    }
    // A hit tail that changed no board byte is its own class, not a missing
    // event: the chute leg writes `$FF`, a no-op on a para already falling.
    if report.hit_tails > 0 && mach_events == 0 {
        t.silent_burst_frames += 1;
    }

    // The routine never touches the sound pair.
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
/// capture, the exact gate capture, the domain's tail frame and the
/// exact diff. Without this, a sweep of zeros could be a broken pipeline.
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
    // The machine retired the para as a chute strip, the domain predicted
    // the same event, and the type-1 burst that followed is now *placed*
    // slot for slot — not tolerated. The exit cursor moved because the
    // burst scanned: it is pinned by equality inside `adjudicate`, and
    // reading it here says the pin had something to pin.
    assert_eq!(t.para_chute, 1);
    assert_eq!(t.pred_para_chute, 1);
    assert_eq!(
        t.para_body + t.flier_kill + t.pred_para_body + t.pred_flier_kill,
        0
    );
    assert_eq!(t.hit_tails, 1);
    assert_eq!(t.strict, 0);
    assert_eq!(t.burst_frames, 1);
    assert!(t.frags >= 1, "the type-1 burst must place fragments");
    assert!(
        rec.exit_cursor != rec.entry.cursor,
        "the burst's slot scan left $52E5 exactly where it found it"
    );
    println!(
        "[positive/screenfeed] calls={} gates={} lit={} attempts={} frags={} ahead={} self={} \
         behind={} strict={} gate_rewritten={} exit_cursor={:#04x} lit_screen={:02x?}",
        t.calls,
        t.gates,
        t.gates_lit,
        t.frag_attempts,
        t.frags,
        t.frags_ahead,
        t.frags_self,
        t.frags_behind,
        t.strict,
        t.gate_rewritten,
        rec.exit_cursor,
        lit[0].screen
    );
}

/// Seed 987654 (both tape modes): no hit tail ever runs, and every
/// `$52EE` call — boards, RNG, score, cursor included — diffs exactly.
/// Zero bursts, zero retirements predicted or observed: the frame-level
/// strengthening of the P65a zero line, now with nothing tolerated.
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
            "[987654/{tag}] calls={} strict={} gates={} lit={} rule_gates={} probes={} \
             hit_tails={} frags={} retirements={} predicted={} gate_rewritten={}",
            t.calls,
            t.strict,
            t.gates,
            t.gates_lit,
            t.rule_gates,
            t.probes,
            t.hit_tails,
            t.frags,
            t.para_chute + t.para_body + t.flier_kill,
            t.pred_para_chute + t.pred_para_body + t.pred_flier_kill,
            t.gate_rewritten
        );
        assert_eq!(
            t.strict, t.calls,
            "seed 987654 {tag}: a hit tail appeared on the zero line"
        );
        assert_eq!(t.hit_tails, 0);
        assert_eq!(t.frags, 0);
        assert_eq!(t.para_chute + t.para_body + t.flier_kill, 0);
        assert_eq!(t.pred_para_chute + t.pred_para_body + t.pred_flier_kill, 0);
        assert_eq!(t.gate_rewritten, 0);
    }
}

/// The P67 verdict: on the same sixteen natural runs whose gate calls
/// P65a counted (8 seeds × {baseline, forcedrops} × 2000 frames), the
/// screen-fed domain with its **modelled hit tails** reproduces every
/// `$52EE` call exactly — boards, RNG, score pair, scan cursor — and the
/// 18 hit tails allocate **129** fragments forward, the same number P65b
/// had to measure backwards out of the RNG excess. The books still
/// balance at P65a's 17 = 15 + 2: 15 paras + 1 flier of board-visible
/// retirement (all predicted), 2 silent chute strips. The score XOR
/// window, the five tolerance classes and the burst-mediated arm are all
/// gone — there is nothing left to tolerate.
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
                "[{tag}] calls={} strict={} gates={} lit={} rule_gates={} probes={} \
                 hit_tails={} burst_frames={} attempts={} frags={} ahead={} self={} behind={} ovw={} \
                 machine=chute{}+body{}+flier{} predicted={} silent={} gate_rewritten={}",
                t.calls,
                t.strict,
                t.gates,
                t.gates_lit,
                t.rule_gates,
                t.probes,
                t.hit_tails,
                t.burst_frames,
                t.frag_attempts,
                t.frags,
                t.frags_ahead,
                t.frags_self,
                t.frags_behind,
                t.frags_overwritten,
                t.para_chute,
                t.para_body,
                t.flier_kill,
                t.pred_para_chute + t.pred_para_body + t.pred_flier_kill,
                t.silent_burst_frames,
                t.gate_rewritten
            );
            agg.calls += t.calls;
            agg.strict += t.strict;
            agg.gates += t.gates;
            agg.gates_lit += t.gates_lit;
            agg.rule_gates += t.rule_gates;
            agg.probes += t.probes;
            agg.burst_frames += t.burst_frames;
            agg.hit_tails += t.hit_tails;
            agg.frag_attempts += t.frag_attempts;
            agg.frags += t.frags;
            agg.frags_ahead += t.frags_ahead;
            agg.frags_self += t.frags_self;
            agg.frags_behind += t.frags_behind;
            agg.frags_overwritten += t.frags_overwritten;
            agg.gate_rewritten += t.gate_rewritten;
            agg.para_chute += t.para_chute;
            agg.para_body += t.para_body;
            agg.flier_kill += t.flier_kill;
            agg.pred_para_chute += t.pred_para_chute;
            agg.pred_para_body += t.pred_para_body;
            agg.pred_flier_kill += t.pred_flier_kill;
            agg.silent_burst_frames += t.silent_burst_frames;
        }
    }
    println!(
        "[sweep/screenfeed] calls={} strict={} gates={} lit={} rule_gates={} probes={} \
         hit_tails={} burst_frames={} attempts={} frags={} ahead={} self={} behind={} ovw={} \
         machine=chute{}+body{}+flier{} predicted={} silent={} gate_rewritten={}",
        agg.calls,
        agg.strict,
        agg.gates,
        agg.gates_lit,
        agg.rule_gates,
        agg.probes,
        agg.hit_tails,
        agg.burst_frames,
        agg.frag_attempts,
        agg.frags,
        agg.frags_ahead,
        agg.frags_self,
        agg.frags_behind,
        agg.frags_overwritten,
        agg.para_chute,
        agg.para_body,
        agg.flier_kill,
        agg.pred_para_chute + agg.pred_para_body + agg.pred_flier_kill,
        agg.silent_burst_frames,
        agg.gate_rewritten
    );
    // Eighteen hit tails — P65a counted 17 para + 1 flier at the rule
    // level, and every one of them runs its tail exactly once per frame.
    assert_eq!(
        agg.hit_tails, 18,
        "the hit-tail count moved — compare with the P65a sweep (17 para + 1 flier)"
    );
    // ★ The forward reconciliation, now in two parts P65b's excess could not
    // separate. P65b had to *measure* 129 backwards out of the frames' RNG
    // excess — but that excess counts every *scheduled* fragment, whether or
    // not its 15-probe scan found a slot. The model predicts the schedule
    // forward from each burst's entry RNG: **129** steps burned, exactly
    // P65b's number, and **117** slots actually claimed — so 12 scheduled
    // fragments gave their scan up (every one of the 15 candidates already
    // status >= $03 against a small fragment) while still burning their RNG,
    // which is precisely why the excess saw 129 and no more.
    assert_eq!(
        agg.frag_attempts, 129,
        "the modelled bursts no longer burn the 129 scheduled fragment steps \
         P65b measured from the RNG excess"
    );
    assert_eq!(
        agg.frags, 117,
        "the placed-fragment count moved (ahead={} self={} behind={})",
        agg.frags_ahead, agg.frags_self, agg.frags_behind
    );
    assert_eq!(
        agg.frag_attempts - agg.frags,
        12,
        "the census of scans that gave up without placing moved"
    );
    assert_eq!(
        agg.frags,
        agg.frags_ahead + agg.frags_self + agg.frags_behind,
        "the landing classes do not partition the fragments"
    );
    // P65a's hook counts 17 para hits + 1 flier hit at the rule level; the
    // screen feed sees 15 paras + 1 flier of board trace, the difference
    // being 2 chute strips on a para already in free fall (`seed0/forcedrops`
    // call 140, `seed1/baseline` call 1857) — and every burst frame carries
    // exactly one hit tail, so the books still balance at 17 = 15 + 2.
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
        "the count of hit tails that left no board trace moved — P65a's hit \
         total and this sweep's event total only reconcile at 17 = 15 + 2"
    );
    assert_eq!(
        agg.burst_frames,
        agg.para_chute + agg.para_body + agg.flier_kill + agg.silent_burst_frames,
        "burst frames no longer balance one hit tail each against the events they produced"
    );
    assert_eq!(agg.hit_tails, agg.burst_frames, "a frame ran two hit tails");
    // The domain reproduced every one of them — the per-call board
    // equalities already prove it; these pin the counters against drift.
    assert_eq!(agg.pred_para_chute, agg.para_chute);
    assert_eq!(agg.pred_para_body, agg.para_body);
    assert_eq!(agg.pred_flier_kill, agg.flier_kill);
    assert_eq!(agg.strict + agg.burst_frames, agg.calls);
    assert_eq!(
        agg.gate_rewritten, agg.frags_ahead,
        "the gate log's independent pre-pass census left the domain's frags_ahead"
    );
    // The pairing leg had witnesses: the sweep actually fed rule gates.
    assert!(agg.probes > 0, "the probe pairing never had a witness");
    // Every gate call in the sweep was a formula witness (the assert
    // lives in gate_post); reaching here means none disagreed.
    assert!(agg.gates > 400_000, "the sweep lost its gate traffic");
}
