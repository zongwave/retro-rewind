//! P71: the `$5EAC` hit tails run **inside** the domain frame — the tails are
//! predicted, not tolerated.
//!
//! P68 put the four hit tails into the domain (`ShellTails`,
//! `update_shells_with_tails`) and `domain_shell_tails_tests` proved the frame
//! on hand-built scenarios whose screens never changed underneath. P68a then
//! proved the *gate* is a live path in natural play (662,891 probe calls,
//! 2,353 openings, 376 shell retirements) and P72b pinned the probe's
//! **address** law call by call. What was still missing is the middle: nobody
//! had run the tail-bearing frame on natural traffic. The frame harness
//! (`domain_tick_frame_tests`) can only register a hit frame as a divergence
//! family, because its domain side keeps the tick on the motion-only
//! `update_shells`.
//!
//! This module feeds the tails' frame the screen the machine itself read. Like
//! P67 it captures at the **gate**, not at the routine's entry: the frame
//! paints the page itself (`$5ECA` erases each live shell's entry pixel before
//! its own step loop, `$5F9B` draws a survivor's exit pixel after it), so an
//! entry-time page snapshot is the routine's *output* mixed into its input.
//! The capture is the byte `AND ($76),Y` actually consumed, plus the machine's
//! own zero-page pointer, plus — for the freshness census P73a asked for — the
//! byte the **same cell held when the call began**.
//!
//! The cell-witness rule of P68 was handed to this batch as a prohibition
//! ("a probe cell may not be that shell's own `$5ECA` erase cell, nor a
//! surviving earlier slot's `$5F9B` draw cell"). **The machine's own traffic
//! refutes the first half**: `$5F58` steps the record and only then probes, so
//! whenever one step leaves both integer bytes where they were (the per-step
//! delta's high byte is 0, i.e. sub-pixel motion on that axis), the probe
//! re-reads the very byte the slot's own erase leg just toggled. First case:
//! `seed0/baseline` call 106, frame 105, slot 2, `x 103 row 0x87`, cell
//! `$3c5f`. Both overlaps are therefore **counted, sampled and reported**
//! here (`own_erase_overlap`/`earlier_draw_overlap`) rather than asserted
//! away, and the ruling on whether the prohibition survives in a narrowed
//! form is the coordinator's, not this file's — nothing is whitelisted and
//! nothing is filtered. What the batch *does* assert is what actually keeps
//! the feed honest:
//!
//! - every fed byte is the byte the `AND` consumed (`and_result == nose &
//!   screen`, one assert per probe, 662,891 of them);
//! - every probed byte that moved before the call ended is attributable to a
//!   named paint leg in program order, and every byte that was already stale
//!   at the read is attributable to an erase or an earlier slot's draw —
//!   `stale_unexplained == 0`;
//! - the freshness census the coordinator asked for: how many probes read a
//!   byte their entry snapshot no longer agrees with, bucketed by which leg
//!   made it stale, and how many of those flips would have changed the gate
//!   answer for a domain fed the entry page instead (`stale_gate_flipped`).
//!
//! With the gate answer fed rather than computed, the adjudication is exact
//! equality on **every** call: eight shell records, the three target boards,
//! the fourteen-slot shrapnel pool the bursts scatter into, the RNG pair, the
//! packed-BCD score pair, the `$52E5` scan cursor and the `$6CD5/$6CD6` sound
//! pair. The sound pair is the point of the batch — the shrapnel family never
//! writes it and the tick has no model for the hit frames, so until now the
//! armings `3/0` (para chute), `4/0` (para body), `6/0` (bomb) and `8/0`
//! (flier) were only ever *registered* as frame-level divergence. Here they
//! are derived a second way, from the tail the machine's own carry flags say
//! ran (last event kind → `ShellTailKind::sound`), and required equal to the
//! machine's bytes.
//!
//! Two more witnesses keep the fed answer honest rather than circular:
//!
//! - probe pairing is by **sequence** (shell slot ascending, step ascending —
//!   the machine's own walking order), and each pairing asserts the domain's
//!   `(x_hi, y_hi)`, its recomputed cell and its nose byte against the capture,
//!   so the domain cannot answer a question the machine never asked;
//! - the tails the domain ran are reconciled against the machine's rule flags:
//!   the hit-probe list (carry clear on the para/bomb/flier leg) must have the
//!   same length, the same shell slots in the same order, and the same family,
//!   with the chute/body split read back off the status byte the machine wrote.
//!
//! The traffic P72b measured at rows 160-163 (15,294 probes, 986 of them on a
//! lit byte, 43 opening the gate) is *inside* this model, not screened out of
//! it: the row base is read off the bus with the same byte-register index
//! `$5F5E/$5F63` uses — captured for all 256 index values — so those rows
//! resolve to the same byte the machine read, and the retirement they cause is
//! predicted like any other. Nothing is filtered and no sample is dropped.
//! P73a corrected P72b's name for it: `$4D5E..$4E1D` runs into
//! `$4E1E..$4EDD`, so the line tables are 192 entries and these are ordinary
//! **deep rows**, not off-table reads. This file takes a position on neither
//! depth: it asserts the captured table equals `sabotage_domain::hires_line`
//! wherever the domain's table claims a row (`row < HIRES_ROWS`, whatever that
//! constant currently is) and keeps the `row >= 160` count as the P72b census
//! reading only. That is also why this frame is fed through the P67 closure
//! entry rather than through `update_shells_with_screen`.
//!
//! P74a/P74b added a second freshness question: a bomb slot runs the merge leg
//! `$6A87` twice — `$69F4` erase pass, `$6A0F` draw pass, `$7F` the pass flag,
//! `$81` raised by the draw pass alone — so between the passes the page holds no
//! bomb at all. Two more test-only hooks on that leg ([`merge_enter`] for the
//! pass and [`merge_write`] for each of its eight XOR stores) fill a cross-call
//! ledger. What it asserts is that the window never reaches this frame: no merge
//! store lands while a `$5EAC` call is in flight, and no `$5EAC` entry ever
//! finds the pair mid-flight (last merge store was an erase, its draw pass still
//! missing), which is the same thing as saying the entry page this file measures
//! against is always a settled page. What it reports and pins without claiming —
//! because both cases are legitimate traffic, not violations — is P74a's "the
//! same eight bytes" count (draw-pass cells that are also this slot's
//! just-darkened cells), the new-bomb case (a draw pass with no erase pass
//! before it, `skip_erase` at `$69ED`) and the abort case (a pass cut short by
//! `check_bomb_coll`, whose old position stays erased on purpose).
//!
//! What this deliberately does **not** claim: no pixel model (the shell's XOR
//! erase/draw, the bursts' sprites and `IncreaseScore`'s `$5C12` digit redraws
//! stay out, so the tick remains on motion-only `update_shells`); the bomb
//! leg's *natural* reachability stays unproven — P68a measured `bomb_hits = 0`
//! and `bomb_live_probes = 0` because no bomb ever coexisted with a shell in
//! flight on these tapes, so the bomb tail rides on positive controls only;
//! and the frame-level byte (the machine's pair one player-step later) is
//! reported as a reading with its residual granularity, not adjudicated here —
//! `domain_tick_frame_tests`' registry is not this file's to edit.

use crate::domain_gate_forensics_tests::{apply, make_tape};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use apple2_machine::bus::Bus;
use apple2_machine::cpu::Cpu;
use sabotage_domain::{
    add_score, advance_sound, hires_line, update_shells_with_tails, Bcd16, Bomb, Fixed8x8, Flier,
    Para, Shell, ShellCollisionWorld, ShellTailEvent, ShellTailKind, ShellTailReport, ShellTails,
    Shrapnel, SoundGate, BOMB_SLOTS, FLIER_SLOTS, FLIER_SUB_IMAGE, HIRES_PAGE_BASE,
    HIRES_PAGE_SIZE, HIRES_ROWS, PARA_SLOTS, SHELL_SLOTS, SHRAPNEL_SLOTS,
};
use std::cell::{Cell, RefCell};

const SHELL_BASE: u16 = 0x42f5;
const SHELL_STRIDE: u16 = 9;
const IS_STEERABLE: u16 = 0x60ad;
const GUN_ANGLE: u16 = 0x42ea;
const PARA_BASE: u16 = 0x436d;
const BOMB_BASE: u16 = 0x6b49;
const FLIER_BASE: u16 = 0x4345;
const SHRAP_ARRAYS: [u16; 12] = [
    0x5850, 0x585e, 0x586c, 0x587a, 0x5888, 0x5896, 0x58a4, 0x58b2, 0x58c0, 0x58ce, 0x58dc, 0x58ea,
];
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;
const SCORE_LO: u16 = 0x42eb;
const SCORE_HI: u16 = 0x42ec;
const SOUND_NUM: u16 = 0x6cd5;
const SOUND_CTR: u16 = 0x6cd6;
const SHRAP_CURSOR: u16 = 0x52e5;
/// `$6CD7` / `$42D5` — the two bytes the sound player `advance_sound` reads
/// but the pair does not carry. Captured so the frame-level sound reading has
/// the gate it used next to the pair it produced.
const MUTE_GATE: u16 = 0x6cd7;
const IDLE_ARM_GATE: u16 = 0x42d5;
const HIRES_ROW_HI: u16 = 0x4d5e;
const HIRES_ROW_LO: u16 = 0x4e1e;
const XC_TO_BYTE: u16 = 0x4ede;
const XC_TO_PIXEL: u16 = 0x4ff6;
const FLIER_ADDRS: u16 = 0x641f;
const FLIER_BMP_OFF: u16 = 0x6418;
/// P72b's census floor. P73a retired the "off table" reading of it — the
/// line tables reach 192 — so what is counted here is simply the rows at or
/// past 160, kept so this sweep can be reconciled against P72b's published
/// 15,294 / 986 / 43. It is an observation threshold, never a filter, and it
/// is deliberately **not** `HIRES_ROWS`: the reading has to survive whatever
/// depth that constant ends up at.
const DEEP_ROW_FLOOR: u8 = 160;
/// The 256 row-index values `$5F5E/$5F63` can reach with a byte register.
const ROW_INDEX_SPACE: usize = 256;

// ---- the capture hooks (test-only, off by default) ----

/// One `$5F70` probe exactly as the machine consumed it: the pointer it
/// formed, the byte that pointer held, the nose bit, the AND result — plus
/// the C flags the three retirement legs handed back for this probe and the
/// byte the same cell held again when the call ended.
#[derive(Clone, Copy)]
pub struct ProbeFeed {
    /// Frame index the probe ran in (stamped at each `MAIN` boundary).
    pub frame: u64,
    /// Shell slot 0..8 (`$78 / 9`).
    pub slot: u8,
    /// Probe point integer x (`$7D`).
    pub x: u8,
    /// Probe point integer y (`$7F`) — the row index into `$4D5E/$4E1E`.
    pub row: u8,
    /// HIRES byte column, `$4EDE,x` (the Y register `AND ($76),Y` used).
    pub col: u8,
    /// The machine's own pointer: `($77:$76) + Y`.
    pub cell: u16,
    /// The screen byte the AND read.
    pub screen: u8,
    /// The nose bit `$4FF6,x`.
    pub nose: u8,
    /// `nose & screen` — the byte in A after `$5F70`.
    pub and_result: u8,
    pub para_ran: bool,
    pub para_hit: bool,
    pub bomb_ran: bool,
    pub bomb_hit: bool,
    pub flier_ran: bool,
    pub flier_hit: bool,
    /// The same cell at `routine_exit`, for the mid-call rewrite census.
    pub exit_byte: u8,
    /// The same cell in the **entry** page snapshot, i.e. what a domain handed
    /// the whole page at `$5EAC`'s entry would have answered. `None` when the
    /// cell sits outside the `$2000..=$3FFF` window, which the in-contract
    /// traffic never reaches. The freshness census is
    /// `entry_byte != Some(screen)`.
    pub entry_byte: Option<u8>,
}

impl ProbeFeed {
    /// The gate opened (`BEQ @NoColl` not taken).
    pub fn lit(self) -> bool {
        self.and_result != 0
    }

    /// One of the three legs returned carry clear, which retires the shell.
    pub fn retired(self) -> bool {
        self.para_hit || self.bomb_hit || self.flier_hit
    }
}

/// The entry half of one `$5EAC` call: the boards the frame reads and writes,
/// the state its tails own, and the address-law tables it walks.
///
/// The three tables are captured for **all 256** byte-register index values,
/// which is what `$5F5E`/`$5F63` do: `LDA $4D5E,X` with `X = y_hi` reads
/// whatever byte sits at `$4D5E + y_hi`, whether or not that is a row the page
/// intends. The pair is only a snapshot; the per-probe assert in
/// [`probe_post`] re-derives the machine's pointer from it, so a table that
/// moved inside the call cannot hide.
#[derive(Clone)]
struct EntryHalf {
    shells: [Shell; SHELL_SLOTS],
    paras: [Para; PARA_SLOTS],
    bombs: [Bomb; BOMB_SLOTS],
    fliers: [Flier; FLIER_SLOTS],
    pool: [Shrapnel; SHRAPNEL_SLOTS],
    rng: u16,
    score: u16,
    sound: [u8; 2],
    cursor: u8,
    steerable: u8,
    gun_angle: u8,
    flier_windows: [[u8; FLIER_SUB_IMAGE]; FLIER_SLOTS],
    row_base: [u16; ROW_INDEX_SPACE],
    xc_byte: [u8; ROW_INDEX_SPACE],
    xc_mask: [u8; ROW_INDEX_SPACE],
    /// `$5ECA` for every slot live at entry: the cell this call erases before
    /// that slot's own first probe. `None` for an inactive slot.
    erase_cells: [Option<u16>; SHELL_SLOTS],
}

/// One full `$5EAC` call: entry half, the probe log, exit halves.
pub struct FeedFrame {
    frame: u64,
    entry: EntryHalf,
    probes: Vec<ProbeFeed>,
    exit_shells: [Shell; SHELL_SLOTS],
    exit_paras: [Para; PARA_SLOTS],
    exit_bombs: [Bomb; BOMB_SLOTS],
    exit_fliers: [Flier; FLIER_SLOTS],
    exit_pool: [Shrapnel; SHRAPNEL_SLOTS],
    exit_rng: u16,
    exit_score: u16,
    exit_sound: [u8; 2],
    exit_cursor: u8,
    exit_gate: SoundGate,
}

thread_local! {
    /// Off by default — the hooks add bus reads the routine-equivalence
    /// stream diff (`routine_equiv_tests`) and any byte-exact witness must
    /// not see. Only this module's tests enable them, on their own threads.
    static ENABLED: Cell<bool> = const { Cell::new(false) };
    /// The frame stamp, entry half and probe log of the call in flight.
    static PENDING: RefCell<Option<(u64, EntryHalf, Vec<ProbeFeed>)>> =
        const { RefCell::new(None) };
    static FRAMES: RefCell<Vec<FeedFrame>> = const { RefCell::new(Vec::new()) };
    /// Entries whose exit never came (a call that left through an early
    /// return). Pinned at zero by [`take_frames`].
    static DANGLING: Cell<u64> = const { Cell::new(0) };
    /// Probe logs that arrived with no entry in flight. Also pinned at zero.
    static ORPHAN: Cell<u64> = const { Cell::new(0) };
    /// Frame index, stamped by the replay runner at `MAIN`.
    static FRAME: Cell<u64> = const { Cell::new(0) };
    /// The page as it stood at the current call's entry, `$2000..=$3FFF`.
    /// Held only for the duration of one call and looked up per probe, so the
    /// freshness census costs one byte per probe rather than a page per frame.
    static PAGE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Turn the chain-feed hooks on for the current test thread.
pub fn enable() {
    ENABLED.with(|e| e.set(true));
}

/// Turn them off again — the hooks-off leg of the invariance witness.
pub fn disable() {
    ENABLED.with(|e| e.set(false));
}

pub fn clear() {
    FRAMES.with(|f| f.borrow_mut().clear());
    PENDING.with(|p| p.borrow_mut().take());
    DANGLING.with(|d| d.set(0));
    ORPHAN.with(|o| o.set(0));
    FRAME.with(|f| f.set(0));
    PAGE.with(|pg| pg.borrow_mut().clear());
    MERGE.with(|m| *m.borrow_mut() = MergeCensus::new());
}

fn enabled() -> bool {
    ENABLED.with(|e| e.get())
}

/// Stamp the frame index for the calls that follow.
pub fn set_frame(f: u64) {
    FRAME.with(|c| c.set(f));
}

pub fn take_frames() -> Vec<FeedFrame> {
    let dangling = DANGLING.with(|d| d.get());
    let orphan = ORPHAN.with(|o| o.get());
    let pending = PENDING.with(|p| p.borrow().is_some());
    assert_eq!(dangling, 0, "a $5EAC entry never exited in this run");
    assert_eq!(
        orphan, 0,
        "a $5F70 probe was logged with no entry in flight"
    );
    assert!(!pending, "the last $5EAC call never exited");
    FRAMES.with(|f| std::mem::take(&mut *f.borrow_mut()))
}

/// The cell `$5ECA`/`$5F9B` paint, or `$5F70` read: the machine's own
/// row-base plus column-byte addition, 16-bit wrap included.
fn cell_of(
    row_base: &[u16; ROW_INDEX_SPACE],
    xc_byte: &[u8; ROW_INDEX_SPACE],
    x: u8,
    y: u8,
) -> u16 {
    row_base[usize::from(y)].wrapping_add(u16::from(xc_byte[usize::from(x)]))
}

/// `$5EAC` entry: snapshot the boards, the tails' state and the address-law
/// tables, and derive each live slot's `$5ECA` erase cell.
pub fn routine_entry<B: Bus>(bus: &mut B) {
    if !enabled() {
        return;
    }
    if PENDING.with(|p| p.borrow().is_some()) {
        DANGLING.with(|d| d.set(d.get() + 1));
    }
    // Is this call's entry page a merge leg's dark window? The page this file's
    // freshness census measures against has to be a settled page, so the sweep
    // pins the answer at zero cells.
    MERGE.with(|m| {
        let mut m = m.borrow_mut();
        if m.pair_open {
            m.entries_with_pair_open();
        }
    });
    let row_base: [u16; ROW_INDEX_SPACE] = std::array::from_fn(|row| {
        (u16::from(bus.read(HIRES_ROW_HI + row as u16)) << 8)
            | u16::from(bus.read(HIRES_ROW_LO + row as u16))
    });
    let xc_byte: [u8; ROW_INDEX_SPACE] = std::array::from_fn(|x| bus.read(XC_TO_BYTE + x as u16));
    let xc_mask: [u8; ROW_INDEX_SPACE] = std::array::from_fn(|x| bus.read(XC_TO_PIXEL + x as u16));
    let shells = read_shells(bus);
    let erase_cells: [Option<u16>; SHELL_SLOTS] = std::array::from_fn(|slot| {
        let shell = shells[slot];
        if shell.is_active() {
            Some(cell_of(&row_base, &xc_byte, shell.x.hi, shell.y.hi))
        } else {
            None
        }
    });
    // The page as this call sees it. Captured here — not handed to the domain,
    // which is fed the per-probe byte below — purely so each probe can compare
    // the byte it consumed against the byte an entry-time page would have
    // offered. P73a's freshness question, measured rather than assumed away.
    let page: Vec<u8> = (0..HIRES_PAGE_SIZE)
        .map(|i| bus.read(HIRES_PAGE_BASE.wrapping_add(i as u16)))
        .collect();
    PAGE.with(|pg| *pg.borrow_mut() = page);
    // The captured row table must agree with the domain's own line law wherever
    // the domain claims a row. Deep rows past `HIRES_ROWS` are deliberately
    // outside this witness: how deep the machine's table really goes is P73's
    // account, and this file must not inherit an answer by construction.
    for (row, base) in row_base.iter().enumerate().take(HIRES_ROWS) {
        assert_eq!(
            *base,
            hires_line(row as u8),
            "$5EAC entry: the machine's line table disagrees with hires_line at row {row}"
        );
    }
    let fliers = read_fliers(bus);
    let mut flier_windows = [[0u8; FLIER_SUB_IMAGE]; FLIER_SLOTS];
    for (slot, rec) in fliers.iter().enumerate() {
        if rec.status == 0 || rec.old_status == 0 {
            continue;
        }
        // `$68C2-$68D8`: the sprite window is `flier_addrs[old_status]` plus
        // `flier_bmp_off[old_x_pixel]`, resolved off the live bus before the
        // run, exactly as the routine's own flier test does.
        let status = u16::from(rec.old_status);
        let ptr = (u16::from(bus.read(FLIER_ADDRS + status))
            | (u16::from(bus.read(FLIER_ADDRS + 1 + status)) << 8))
            .wrapping_add(u16::from(
                bus.read(FLIER_BMP_OFF + u16::from(rec.old_x_pixel)),
            ));
        for (i, byte) in flier_windows[slot].iter_mut().enumerate() {
            *byte = bus.read(ptr.wrapping_add(i as u16));
        }
    }
    let entry = EntryHalf {
        shells,
        paras: read_paras(bus),
        bombs: read_bombs(bus),
        fliers,
        pool: read_pool(bus),
        rng: rd(bus, RNG_HI, RNG_LO),
        score: rd(bus, SCORE_HI, SCORE_LO),
        sound: [bus.read(SOUND_NUM), bus.read(SOUND_CTR)],
        cursor: bus.read(SHRAP_CURSOR),
        steerable: bus.read(IS_STEERABLE),
        gun_angle: bus.read(GUN_ANGLE),
        flier_windows,
        row_base,
        xc_byte,
        xc_mask,
        erase_cells,
    };
    let frame = FRAME.with(|f| f.get());
    PENDING.with(|p| *p.borrow_mut() = Some((frame, entry, Vec::new())));
}

/// After `AND ($76),Y` at `$5F70`: capture the byte the AND consumed and the
/// pointer it used. This is the routine's **input at its own moment**, not an
/// entry-time page snapshot — which is why P67's closure entry is fed rather
/// than a page handed over.
pub fn probe_post<B: Bus>(c: &Cpu, bus: &mut B) {
    if !enabled() {
        return;
    }
    let off = bus.read(0x78);
    debug_assert_eq!(
        u16::from(off) % SHELL_STRIDE,
        0,
        "$78 must be a shell record offset"
    );
    let row = bus.read(0x7F);
    let cell =
        ((u16::from(bus.read(0x77)) << 8) | u16::from(bus.read(0x76))).wrapping_add(u16::from(c.y));
    let screen = bus.read(cell);
    MERGE.with(|m| {
        let mut m = m.borrow_mut();
        if m.pair_open && m.open.contains(&cell) {
            m.dark_probe_read();
        }
    });
    let nose = bus.read(XC_TO_PIXEL + u16::from(c.x));
    let entry_byte = (cell >= HIRES_PAGE_BASE)
        .then(|| cell - HIRES_PAGE_BASE)
        .and_then(|off| PAGE.with(|pg| pg.borrow().get(usize::from(off)).copied()));
    // Hook fidelity: the accumulator the CPU holds must be nose & screen, so
    // this hook really sits on the probe's consumer.
    assert_eq!(
        c.a,
        nose & screen,
        "chain-feed hook: A != nose & screen — the hook sits on the wrong instruction"
    );
    PENDING.with(|p| {
        let mut slot_guard = p.borrow_mut();
        let Some((frame, entry, probes)) = &mut *slot_guard else {
            ORPHAN.with(|o| o.set(o.get() + 1));
            return;
        };
        // Domain-side address law, recomputed from the **entry** tables and
        // required to land on the byte the machine is reading. It holds for the
        // deep rows too, because the capture covers the whole byte-register
        // index space; a table that moved mid-call would go red here rather
        // than feed the domain a stale line.
        let domain_cell = cell_of(&entry.row_base, &entry.xc_byte, c.x, row);
        assert_eq!(
            domain_cell, cell,
            "P71: the entry-captured row/column tables disagree with ($77:$76),Y \
             (row {row:#04x} x {:#04x})",
            c.x
        );
        assert_eq!(
            entry.xc_mask[usize::from(c.x)],
            nose,
            "P71: the entry-captured nose table disagrees with $4FF6,x (x {:#04x})",
            c.x
        );
        probes.push(ProbeFeed {
            frame: *frame,
            slot: (u16::from(off) / SHELL_STRIDE) as u8,
            x: c.x,
            row,
            col: c.y,
            cell,
            screen,
            nose,
            and_result: c.a,
            para_ran: false,
            para_hit: false,
            bomb_ran: false,
            bomb_hit: false,
            flier_ran: false,
            flier_hit: false,
            exit_byte: 0,
            entry_byte,
        });
    });
}

/// The three legs' carry flags, stamped onto the probe that opened the gate.
/// Carry clear means a clash (`BCC @DisableShell`), which retires the shell.
pub fn note_para(c: &Cpu) {
    stamp(c, Rule::Para);
}

/// See [`note_para`].
pub fn note_bomb(c: &Cpu) {
    stamp(c, Rule::Bomb);
}

/// See [`note_para`].
pub fn note_flier(c: &Cpu) {
    stamp(c, Rule::Flier);
}

#[derive(Clone, Copy)]
enum Rule {
    Para,
    Bomb,
    Flier,
}

fn stamp(c: &Cpu, rule: Rule) {
    if !enabled() {
        return;
    }
    PENDING.with(|p| {
        if let Some((_, _, probes)) = &mut *p.borrow_mut() {
            let Some(last) = probes.last_mut() else {
                ORPHAN.with(|o| o.set(o.get() + 1));
                return;
            };
            match rule {
                Rule::Para => {
                    last.para_ran = true;
                    last.para_hit = !c.c;
                }
                Rule::Bomb => {
                    last.bomb_ran = true;
                    last.bomb_hit = !c.c;
                }
                Rule::Flier => {
                    last.flier_ran = true;
                    last.flier_hit = !c.c;
                }
            }
        }
    });
}

/// `$5EAC` exit: re-read every probed cell, pair with the entry snapshot and
/// bank the call.
pub fn routine_exit<B: Bus>(bus: &mut B) {
    if !enabled() {
        return;
    }
    let Some((frame, entry, mut probes)) = PENDING.with(|p| p.borrow_mut().take()) else {
        return;
    };
    for probe in &mut probes {
        probe.exit_byte = bus.read(probe.cell);
    }
    // The entry page belongs to this call only.
    PAGE.with(|pg| pg.borrow_mut().clear());
    FRAMES.with(|f| {
        f.borrow_mut().push(FeedFrame {
            frame,
            entry,
            probes,
            exit_shells: read_shells(bus),
            exit_paras: read_paras(bus),
            exit_bombs: read_bombs(bus),
            exit_fliers: read_fliers(bus),
            exit_pool: read_pool(bus),
            exit_rng: rd(bus, RNG_HI, RNG_LO),
            exit_score: rd(bus, SCORE_HI, SCORE_LO),
            exit_sound: [bus.read(SOUND_NUM), bus.read(SOUND_CTR)],
            exit_cursor: bus.read(SHRAP_CURSOR),
            exit_gate: SoundGate {
                mute: bus.read(MUTE_GATE),
                idle_arm: bus.read(IDLE_ARM_GATE),
            },
        })
    });
}

// ---- RAM readers ----

fn rd<B: Bus>(bus: &mut B, hi: u16, lo: u16) -> u16 {
    (u16::from(bus.read(hi)) << 8) | u16::from(bus.read(lo))
}

fn read_shells<B: Bus>(bus: &mut B) -> [Shell; SHELL_SLOTS] {
    std::array::from_fn(|slot| {
        let base = SHELL_BASE + slot as u16 * SHELL_STRIDE;
        Shell {
            active: bus.read(base),
            x: Fixed8x8::new(bus.read(base + 1), bus.read(base + 2)),
            y: Fixed8x8::new(bus.read(base + 3), bus.read(base + 4)),
            dx: Fixed8x8::new(bus.read(base + 5), bus.read(base + 6)),
            dy: Fixed8x8::new(bus.read(base + 7), bus.read(base + 8)),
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

/// The `$6B49` parallel arrays: slot stride `$01`, field stride `$02`.
fn read_bombs<B: Bus>(bus: &mut B) -> [Bomb; BOMB_SLOTS] {
    std::array::from_fn(|slot| {
        let base = BOMB_BASE + slot as u16;
        Bomb {
            old_status: bus.read(base),
            old_x_lo: bus.read(base + 2),
            old_x_hi: bus.read(base + 4),
            old_y: bus.read(base + 6),
            status: bus.read(base + 8),
            x_lo: bus.read(base + 10),
            x_hi: bus.read(base + 12),
            y: bus.read(base + 14),
            velocity_index: bus.read(base + 16),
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

fn read_pool<B: Bus>(bus: &mut B) -> [Shrapnel; SHRAPNEL_SLOTS] {
    std::array::from_fn(|slot| Shrapnel {
        x_pixel_x8: bus.read(SHRAP_ARRAYS[0] + slot as u16),
        x_column: bus.read(SHRAP_ARRAYS[1] + slot as u16),
        x_velocity: bus.read(SHRAP_ARRAYS[2] + slot as u16),
        y: bus.read(SHRAP_ARRAYS[3] + slot as u16),
        y_velocity: bus.read(SHRAP_ARRAYS[4] + slot as u16),
        status: bus.read(SHRAP_ARRAYS[5] + slot as u16),
        color: bus.read(SHRAP_ARRAYS[6] + slot as u16),
        old_x_pixel_x8: bus.read(SHRAP_ARRAYS[7] + slot as u16),
        old_x_column: bus.read(SHRAP_ARRAYS[8] + slot as u16),
        old_y: bus.read(SHRAP_ARRAYS[9] + slot as u16),
        old_status: bus.read(SHRAP_ARRAYS[10] + slot as u16),
        old_color: bus.read(SHRAP_ARRAYS[11] + slot as u16),
    })
}

// ---- the natural-play replay ----

const TAPE_FRAMES: u64 = 2_000;

/// The pair and its two gate bytes, read at one `MAIN` boundary.
type MainSound = (u64, [u8; 2], SoundGate);

/// What one replay pass leaves behind.
struct ReplayRun {
    /// The adjudicable calls — empty when the hooks were off, which is how
    /// the invariance witness knows it really ran the hooks-off leg.
    frames: Vec<FeedFrame>,
    /// The sound pair and its gates at every `MAIN`.
    main_sound: Vec<MainSound>,
    /// A digest of the whole machine at every `MAIN`.
    digests: Vec<u64>,
}

/// A digest over everything the frame can leave behind: all 48 KB of RAM
/// (the HIRES page and the score text pages included), the CPU registers and
/// every pending-flag. Two passes that digest equal frame by frame left the
/// machine nowhere else, whatever else they differed in.
fn state_digest(m: &SemanticMachine) -> u64 {
    let cpu_bytes = [
        m.cpu.a,
        m.cpu.x,
        m.cpu.y,
        m.cpu.sp,
        m.cpu.pc as u8,
        (m.cpu.pc >> 8) as u8,
    ];
    let flags = [
        m.cpu.c,
        m.cpu.z,
        m.cpu.i,
        m.cpu.d,
        m.cpu.v,
        m.cpu.n,
        m.cpu.b,
        m.cpu.crashed,
        m.cpu.reset_pending,
        m.cpu.pending_nmi,
        m.cpu.pending_irq,
    ];
    let flag_bytes = flags.map(u8::from);
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &byte in m
        .bus
        .ram
        .iter()
        .chain(cpu_bytes.iter())
        .chain(flag_bytes.iter())
    {
        h ^= u64::from(byte);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// One natural-play replay. The tape, boot and injection discipline are the
/// P65a/P68a ones verbatim
/// ([`domain_gate_forensics_tests::make_tape`] — its btn0/btn1 flips are what
/// fire the turret), so the probe traffic this pass logs must reproduce P68a's
/// published sweep exactly. Whether the chain-feed hooks are on is whatever
/// [`enable`]/[`disable`] last said, which is what lets the invariance witness
/// run both legs through this one function.
///
/// `main_sound` exists for [`sound_residual`]: the `$5EAC` call is atomic
/// inside the frame, so the pair the tails leave behind is the pair the rest
/// of the frame inherits.
fn replay_core(seed: u32, force_drops: bool) -> ReplayRun {
    let tape = make_tape(TAPE_FRAMES, seed);
    let mut m = SemanticMachine::new();
    m.boot_to_title(None);
    let mut injected = false;
    let mut restart_key = false;
    let mut frame = 0u64;
    let mut steps = 0u64;
    let mut main_sound: Vec<MainSound> = Vec::new();
    let mut digests: Vec<u64> = Vec::new();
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
            set_frame(frame);
            main_sound.push((
                frame,
                [m.peek(SOUND_NUM), m.peek(SOUND_CTR)],
                SoundGate {
                    mute: m.peek(MUTE_GATE),
                    idle_arm: m.peek(IDLE_ARM_GATE),
                },
            ));
            digests.push(state_digest(&m));
            frame += 1;
            if frame > TAPE_FRAMES {
                break;
            }
        }
        m.step();
        steps += 1;
    }
    ReplayRun {
        frames: take_frames(),
        main_sound,
        digests,
    }
}

/// [`replay_core`] with the chain-feed hooks on.
fn replay(seed: u32, force_drops: bool) -> ReplayRun {
    clear();
    enable();
    replay_core(seed, force_drops)
}

// ---- per-call adjudication ----

fn count(b: bool) -> u64 {
    u64::from(u8::from(b))
}

/// Frame counts over one replay. Everything [`adjudicate`] decides is an
/// equality or a panic; what is left here is either a **witness** of the
/// machine's own log (`probes`, `gate_lits`, the three rule pairs) or a
/// **verdict reading** (`exact_calls`, `tails`, `sound_armed`). The three
/// overlap counters that the cell-witness rule forbids
/// (`own_erase_overlap`/`earlier_draw_overlap` are asserted away, so they
/// never appear here at all) are kept as readings only where the rule allows
/// them: `probe_on_any_erase` is the global form P71 was asked to **measure**
/// before promoting, and `later_paint_overlap`/`exit_rewritten_*` are paints
/// that land after the read, which the rule permits and the pixel model does
/// not claim.
#[derive(Default)]
struct Tally {
    /// `$5EAC` calls adjudicated.
    calls: u64,
    /// ... of which survived all nine exact equalities.
    exact_calls: u64,
    probes: u64,
    gate_lits: u64,
    /// The P72b census floor, as an observation only.
    deep_probes: u64,
    deep_screen_nonzero: u64,
    deep_gate_lits: u64,
    para_ran: u64,
    para_hits: u64,
    bomb_ran: u64,
    bomb_hits: u64,
    flier_ran: u64,
    flier_hits: u64,
    /// Retirements through the screen gate (a carry-clear leg) ...
    gate_retirements: u64,
    /// ... and through the two motion boundaries (`x_hi == 0`, `y_hi >= $BE`).
    boundary_retirements: u64,
    tail_calls: u64,
    multi_tail_calls: u64,
    /// `tails - tail_calls`: the retirements that shared a call. Equal to
    /// `multi_tail_calls` unless one call carried three or more.
    tail_excess: u64,
    tails: u64,
    /// Tail calls whose exit pair is the last event's arming (asserted).
    sound_armed: u64,
    para_chute: u64,
    para_body: u64,
    bomb_tails: u64,
    flier_tails: u64,
    /// Tails that left no board trace (a chute already stripped, a record
    /// whose status byte already held the kill value).
    silent_tails: u64,
    frag_attempts: u64,
    frags: u64,
    frags_overwritten: u64,
    /// The two overlaps P68's cell-witness rule forbade. **Counted and
    /// sampled, not asserted away** — the machine's own step puts a probe back
    /// on the byte its `$5ECA` leg just erased whenever the step leaves both
    /// integer bytes where they were. The ruling on the narrowed form is the
    /// coordinator's; see the module header.
    own_erase_overlap: u64,
    earlier_draw_overlap: u64,
    probe_on_any_erase: u64,
    probe_on_any_draw: u64,
    later_paint_overlap: u64,
    /// --- the page-freshness census (P73a's question) ---
    /// Probes whose byte had already moved by the time the `AND` read it.
    probes_stale: u64,
    /// ... attributed to this slot's own `$5ECA` leg running first.
    stale_own_erase: u64,
    /// ... attributed to an earlier slot's `$5ECA` leg.
    stale_earlier_erase: u64,
    /// ... attributed to an earlier slot's `$5F9B` draw leg.
    stale_earlier_draw: u64,
    /// ... attributable to neither. Asserted to 0: inside `$5EAC` the only
    /// writers to the page are those two legs.
    stale_unexplained: u64,
    /// ... of the stale probes, the ones where `nose & entry_byte` disagrees
    /// with `nose & screen` about whether the gate opens — i.e. how often a
    /// domain handed the **entry page** would have answered the question
    /// wrongly. A reading: this file feeds the live byte, so it is not what
    /// keeps this harness honest.
    stale_gate_flipped: u64,
    /// Probes on a cell outside the captured page window (expected 0).
    entry_byte_unknown: u64,
    exit_rewritten: u64,
    exit_rewritten_own_draw: u64,
    exit_rewritten_later_paint: u64,
    duplicate_probe_cells: u64,
    survivor_last_probe_witness: u64,
    /// The first few cases of each counted-but-not-yet-adjudicated overlap,
    /// with the attribution the census gave it.
    samples: Vec<String>,
}

/// How many samples a census keeps per band — enough for the coordinator to
/// re-check a case by hand, small enough to print.
const SAMPLE_CAP: usize = 6;

/// The domain's probe answers, paired to the capture by **sequence**: the
/// machine walks shell slots ascending and steps ascending, and so does
/// `shell_frame`, so the n-th domain probe must answer the n-th captured one.
/// A domain that asked a different question — a different count, a different
/// `(x_hi, y_hi)` — cannot get this far.
struct Pairing<'a> {
    ctx: &'a str,
    probes: &'a [ProbeFeed],
    issued: Cell<usize>,
}

impl Pairing<'_> {
    fn answer(&self, x: u8, y: u8) -> bool {
        let i = self.issued.get();
        assert!(
            i < self.probes.len(),
            "{}: the domain probed step #{i} at ({x}, {y}) but the machine asked for only {} probes",
            self.ctx,
            self.probes.len()
        );
        let p = self.probes[i];
        assert_eq!(
            (p.x, p.row),
            (x, y),
            "{}: probe #{i} — the domain asked ({x}, {y}) where the machine probed ({}, {})",
            self.ctx,
            p.x,
            p.row
        );
        self.issued.set(i + 1);
        p.and_result != 0
    }
}

/// Adjudicate one recorded `$5EAC` call: feed the machine's own gate answers
/// to the domain's tail frame, then require exact equality on everything the
/// frame can reach, and reconcile the tails against what the machine's log and
/// boards independently show.
fn adjudicate(tag: &str, call: usize, rec: &FeedFrame, t: &mut Tally) {
    let ctx = format!("{tag} call {call} (frame {})", rec.frame);
    let e = &rec.entry;
    t.calls += 1;

    // ---- (1) the probe log: shape, fidelity, the deep-row reading ----
    for pair in rec.probes.windows(2) {
        assert!(
            pair[0].slot <= pair[1].slot,
            "{}: the probe log left slot order ({} then {})",
            ctx,
            pair[0].slot,
            pair[1].slot
        );
        if pair[0].slot == pair[1].slot && pair[0].cell == pair[1].cell {
            t.duplicate_probe_cells += 1;
        }
    }
    t.probes += rec.probes.len() as u64;
    for p in &rec.probes {
        assert!(
            usize::from(p.slot) < SHELL_SLOTS,
            "{ctx}: a probe claims shell slot {}",
            p.slot
        );
        assert_eq!(
            p.and_result,
            p.nose & p.screen,
            "{ctx}: the captured AND disagrees with nose & screen \
             (cell {:#06x} nose {:#04x} screen {:#04x})",
            p.cell,
            p.nose,
            p.screen
        );
        assert!(
            e.erase_cells[usize::from(p.slot)].is_some(),
            "{}: slot {} probed but was not live at entry, so its own $5ECA \
             erase never ran",
            ctx,
            p.slot
        );
        t.gate_lits += count(p.lit());
        t.para_ran += count(p.para_ran);
        t.para_hits += count(p.para_hit);
        t.bomb_ran += count(p.bomb_ran);
        t.bomb_hits += count(p.bomb_hit);
        t.flier_ran += count(p.flier_ran);
        t.flier_hits += count(p.flier_hit);
        if p.row >= DEEP_ROW_FLOOR {
            t.deep_probes += 1;
            t.deep_screen_nonzero += count(p.screen != 0);
            t.deep_gate_lits += count(p.lit());
        }
    }

    // ---- (2) the cell-witness rule ----
    // The `$5F9B` draw cells of the survivors. Each one lands after that
    // slot's own last probe, which is what makes it the only overlap the rule
    // allows — and the assert below pins "after" structurally rather than by
    // trusting the ROM listing.
    let draw_cells: [Option<u16>; SHELL_SLOTS] = std::array::from_fn(|slot| {
        let shell = rec.exit_shells[slot];
        if shell.is_active() {
            Some(cell_of(&e.row_base, &e.xc_byte, shell.x.hi, shell.y.hi))
        } else {
            None
        }
    });
    for (idx, p) in rec.probes.iter().enumerate() {
        let mine = usize::from(p.slot);
        // ---- P68's two prohibitions, measured (ruling pending) ----
        let own_erase = e.erase_cells[mine] == Some(p.cell);
        let earlier_erase: Vec<usize> = (0..mine)
            .filter(|&j| e.erase_cells[j] == Some(p.cell))
            .collect();
        let earlier_draw: Vec<usize> = (0..mine)
            .filter(|&j| draw_cells[j] == Some(p.cell))
            .collect();
        if own_erase {
            t.own_erase_overlap += 1;
            if t.samples.len() < SAMPLE_CAP {
                t.samples.push(format!(
                    "own-erase-overlap {ctx} probe #{idx} slot {mine} f{} x {} row {:#04x} \
                     col {} cell {:#06x} entry_byte {:#04x} read {:#04x} nose {:#04x} \
                     gate {} (the step before this probe did not move the cell, so \
                     $5ECA's XOR is in the byte the machine consumed)",
                    p.frame,
                    p.x,
                    p.row,
                    p.col,
                    p.cell,
                    p.entry_byte.unwrap_or(p.screen),
                    p.screen,
                    p.nose,
                    if p.lit() { "open" } else { "shut" },
                ));
            }
        }
        if !earlier_draw.is_empty() {
            t.earlier_draw_overlap += 1;
            if t.samples.len() < 2 * SAMPLE_CAP {
                t.samples.push(format!(
                    "earlier-draw-overlap {ctx} probe #{idx} slot {mine} cell {:#06x} \
                     painted by surviving slot(s) {earlier_draw:?} before this read",
                    p.cell
                ));
            }
        }
        // ---- the freshness census: entry page vs the byte the AND read ----
        match p.entry_byte {
            None => t.entry_byte_unknown += 1,
            Some(entry_byte) if entry_byte != p.screen => {
                t.probes_stale += 1;
                t.stale_own_erase += count(own_erase);
                t.stale_earlier_erase += count(!earlier_erase.is_empty());
                t.stale_earlier_draw += count(!earlier_draw.is_empty());
                t.stale_gate_flipped += count((entry_byte & p.nose != 0) != p.lit());
                if !own_erase && earlier_erase.is_empty() && earlier_draw.is_empty() {
                    panic!(
                        "{ctx}: probe #{idx} cell {:#06x} (slot {mine}, x {}, row {:#04x}) \
                         read {:#04x} where the call's entry page held {:#04x}, and \
                         neither this slot's $5ECA leg nor an earlier slot's \
                         $5ECA/$5F9B leg reaches that cell — some writer inside $5EAC \
                         escaped the model",
                        p.cell, p.x, p.row, p.screen, entry_byte
                    );
                }
            }
            Some(_) => {}
        }
        // Readings the rule permits but does not require.
        t.probe_on_any_erase += count(e.erase_cells.contains(&Some(p.cell)));
        t.probe_on_any_draw += count(draw_cells.contains(&Some(p.cell)));
        t.later_paint_overlap += count(
            (mine + 1..SHELL_SLOTS)
                .any(|j| e.erase_cells[j] == Some(p.cell) || draw_cells[j] == Some(p.cell)),
        );
        // A probed byte that moved before the call ended can only have moved
        // because a later paint in program order reached it.
        if p.exit_byte != p.screen {
            t.exit_rewritten += 1;
            let later = (mine + 1..SHELL_SLOTS)
                .any(|j| e.erase_cells[j] == Some(p.cell) || draw_cells[j] == Some(p.cell));
            if draw_cells[mine] == Some(p.cell) {
                t.exit_rewritten_own_draw += 1;
            } else if later {
                t.exit_rewritten_later_paint += 1;
            } else {
                panic!(
                    "{ctx}: probe #{idx} cell {:#06x} (slot {mine}, x {}, row {:#04x}) \
                     was rewritten between the probe and the call's exit by neither \
                     the shell's own draw nor a later slot's erase/draw",
                    p.cell, p.x, p.row
                );
            }
        }
    }
    for (slot, drawn) in draw_cells.iter().enumerate() {
        let run: Vec<&ProbeFeed> = rec
            .probes
            .iter()
            .filter(|p| usize::from(p.slot) == slot)
            .collect();
        let Some(draw) = drawn else {
            continue;
        };
        let Some(last) = run.last() else {
            continue;
        };
        assert_eq!(
            last.cell, *draw,
            "{ctx}: slot {slot} survived but its last probe {:#06x} is not its \
             $5F9B draw cell {draw:#06x}",
            last.cell
        );
        t.survivor_last_probe_witness += 1;
    }

    // ---- (3) the domain frame, fed ----
    assert!(
        e.steerable <= 1,
        "{ctx}: $60AD held {:#04x}, outside the steerable 0..=1 contract",
        e.steerable
    );
    let mut shells = e.shells;
    let mut paras = e.paras;
    let mut bombs = e.bombs;
    let mut fliers = e.fliers;
    let mut pool = e.pool;
    let mut rng = e.rng;
    let mut score = Bcd16::new(e.score as u8, (e.score >> 8) as u8);
    let mut sound = e.sound;
    let mut cursor = e.cursor;
    let report: ShellTailReport;
    let issued;
    {
        let pairing = Pairing {
            ctx: &ctx,
            probes: &rec.probes,
            issued: Cell::new(0),
        };
        let mut tails = ShellTails {
            shrapnel: &mut pool,
            rng: &mut rng,
            score: &mut score,
            sound: &mut sound,
            shrapnel_cursor: &mut cursor,
            report: ShellTailReport::default(),
        };
        update_shells_with_tails(
            &mut shells,
            e.steerable,
            e.gun_angle,
            &mut ShellCollisionWorld {
                paras: &mut paras,
                bombs: &mut bombs,
                fliers: &mut fliers,
                flier_bitmaps: &e.flier_windows,
            },
            &mut tails,
            |x, y| pairing.answer(x, y),
        );
        report = tails.report;
        issued = pairing.issued.get();
    }
    assert_eq!(
        issued,
        rec.probes.len(),
        "{ctx}: the domain ran {} probes against the machine's {}",
        issued,
        rec.probes.len()
    );

    // ---- (4) exact equality on everything the frame reaches ----
    assert_eq!(shells, rec.exit_shells, "{ctx}: shell records");
    assert_eq!(paras, rec.exit_paras, "{ctx}: para records");
    assert_eq!(bombs, rec.exit_bombs, "{ctx}: bomb records");
    assert_eq!(fliers, rec.exit_fliers, "{ctx}: flier records");
    assert_eq!(
        pool, rec.exit_pool,
        "{ctx}: shrapnel pool (all twelve arrays)"
    );
    assert_eq!(rng, rec.exit_rng, "{ctx}: RNG pair $42E5:$42E4");
    assert_eq!(cursor, rec.exit_cursor, "{ctx}: $52E5 scan cursor");
    assert_eq!(
        (score.lo, score.hi),
        (rec.exit_score as u8, (rec.exit_score >> 8) as u8),
        "{ctx}: packed-BCD score pair $42EB/$42EC"
    );
    assert_eq!(sound, rec.exit_sound, "{ctx}: sound pair $6CD5/$6CD6");
    t.exact_calls += 1;

    // ---- (5) the report against the machine's own pool diff ----
    let mut machine_frags = 0u16;
    let mut machine_overwritten = 0u16;
    for slot in 0..SHRAPNEL_SLOTS {
        let before = &e.pool[slot];
        let after = &rec.exit_pool[slot];
        assert_eq!(
            (
                before.old_x_pixel_x8,
                before.old_x_column,
                before.old_y,
                before.old_status,
                before.old_color
            ),
            (
                after.old_x_pixel_x8,
                after.old_x_column,
                after.old_y,
                after.old_status,
                after.old_color
            ),
            "{ctx}: pool slot {slot} old_* mirrors moved (machine side)"
        );
        let moved = before.x_pixel_x8 != after.x_pixel_x8
            || before.x_column != after.x_column
            || before.x_velocity != after.x_velocity
            || before.y != after.y
            || before.y_velocity != after.y_velocity
            || before.status != after.status
            || before.color != after.color;
        if moved {
            machine_frags += 1;
            if before.status != 0 {
                machine_overwritten += 1;
            }
        }
    }
    assert_eq!(
        report.frags_distinct(),
        machine_frags,
        "{ctx}: report.frags_distinct vs the machine's own pool diff"
    );
    if report.hit_tails <= 1 {
        assert_eq!(
            report.frags, machine_frags,
            "{ctx}: a single burst's write count vs the pool diff"
        );
        assert_eq!(
            report.frags_overwritten, machine_overwritten,
            "{ctx}: report.frags_overwritten vs the machine's own pool diff"
        );
    } else {
        assert!(
            report.frags >= machine_frags,
            "{ctx}: write counts cannot be below distinct slots"
        );
    }

    // ---- (6) the tails against the machine's carry flags ----
    let events: Vec<ShellTailEvent> = report.events.iter().copied().flatten().collect();
    let hits: Vec<&ProbeFeed> = rec.probes.iter().filter(|p| p.retired()).collect();
    assert_eq!(
        events.len(),
        hits.len(),
        "{ctx}: the domain ran {} tails against {} carry-clear legs",
        events.len(),
        hits.len()
    );
    for (ev, p) in events.iter().zip(hits.iter()) {
        assert_eq!(
            ev.shell_slot, p.slot,
            "{ctx}: tail sequence disagrees about which shell hit"
        );
        let family = if p.para_hit {
            "para"
        } else if p.bomb_hit {
            "bomb"
        } else {
            "flier"
        };
        let modelled = match ev.kind {
            ShellTailKind::ParaChute | ShellTailKind::ParaBody => "para",
            ShellTailKind::Bomb => "bomb",
            ShellTailKind::Flier => "flier",
        };
        assert_eq!(
            modelled, family,
            "{ctx}: the machine's carry flags say {family}, the domain ran {:?}",
            ev.kind
        );
        // The chute/body split, read back off the byte the machine wrote.
        let target = usize::from(ev.target_slot);
        match ev.kind {
            ShellTailKind::ParaChute => assert_eq!(
                rec.exit_paras[target].status, 0xff,
                "{ctx}: a chute strip must leave status $FF on para {target}"
            ),
            ShellTailKind::ParaBody => assert_eq!(
                rec.exit_paras[target].status, 0,
                "{ctx}: a body kill must leave status $00 on para {target}"
            ),
            ShellTailKind::Bomb => assert_eq!(
                rec.exit_bombs[target].status, 0,
                "{ctx}: a bomb clash must clear bomb {target}"
            ),
            ShellTailKind::Flier => assert_eq!(
                rec.exit_fliers[target].status, 0,
                "{ctx}: a flier clash must clear flier {target}"
            ),
        }
        // `$5FBB` disables the shell and the `$5FA2` write-back is skipped.
        let mut kept = e.shells[usize::from(ev.shell_slot)];
        kept.active = 0;
        assert_eq!(
            rec.exit_shells[usize::from(ev.shell_slot)],
            kept,
            "{ctx}: shell {} retired on a tail but did not keep its entry position",
            ev.shell_slot
        );
    }

    // ---- (7) the two independent predictions ----
    // Sound: the last tail's arming, derived from the family the machine's own
    // carry flags named — never read off the pair itself.
    let mut pred_sound = e.sound;
    for ev in &events {
        pred_sound = ev.kind.sound();
    }
    assert_eq!(
        pred_sound, sound,
        "{ctx}: the tail sequence's sound prediction vs the domain's own pair"
    );
    assert_eq!(
        pred_sound, rec.exit_sound,
        "{ctx}: the tail sequence's sound prediction vs the machine's pair"
    );
    // Score: the same fold, one packed-BCD add per scoring tail, in run order.
    let mut pred_score = Bcd16::new(e.score as u8, (e.score >> 8) as u8);
    for ev in &events {
        pred_score = add_score(pred_score, Bcd16::new(ev.kind.score_delta(), 0));
    }
    assert_eq!(
        pred_score, score,
        "{ctx}: the tail sequence's score prediction vs the domain's own pair"
    );
    assert_eq!(
        (pred_score.lo, pred_score.hi),
        (rec.exit_score as u8, (rec.exit_score >> 8) as u8),
        "{ctx}: the tail sequence's score prediction vs the machine's pair"
    );

    // ---- (8) counters, board trace, retirement census ----
    t.tails += u64::from(report.hit_tails);
    t.para_chute += u64::from(report.para_chute);
    t.para_body += u64::from(report.para_body);
    t.bomb_tails += u64::from(report.bomb);
    t.flier_tails += u64::from(report.flier);
    t.frag_attempts += u64::from(report.frag_attempts);
    t.frags += u64::from(report.frags);
    t.frags_overwritten += u64::from(report.frags_overwritten);
    t.gate_retirements += hits.len() as u64;
    if !events.is_empty() {
        t.tail_calls += 1;
        t.multi_tail_calls += count(events.len() > 1);
        t.tail_excess += events.len() as u64 - 1;
        t.sound_armed += 1;
    }
    let mut visible_chute = 0u64;
    let mut visible_body = 0u64;
    for slot in 0..PARA_SLOTS {
        let before = e.paras[slot].status;
        let after = rec.exit_paras[slot].status;
        visible_chute += count(before != 0xff && after == 0xff);
        visible_body += count(before != 0 && after == 0);
    }
    // The event list has to be reconciled against the boards **in run order**,
    // not against the entry snapshot: one call can run two tails that name the
    // same target (two shells landing on the same para in the same frame), and
    // only the first of them moves the byte the board can show. Replaying the
    // sequence over a running copy of each status byte is the strict mirror of
    // the board — an event that repeats a kill the target already holds is
    // counted silent here, and the two books still have to agree.
    let mut run_para: Vec<u8> = e.paras.iter().map(|rec| rec.status).collect();
    let mut run_bomb: Vec<u8> = e.bombs.iter().map(|rec| rec.status).collect();
    let mut run_flier: Vec<u8> = e.fliers.iter().map(|rec| rec.status).collect();
    let mut traced_chute = 0u64;
    let mut traced_body = 0u64;
    let mut traced_bombs = 0u64;
    let mut traced_fliers = 0u64;
    let mut silent = 0u64;
    let mut silent_chute = 0u64;
    let mut silent_body = 0u64;
    let mut silent_bombs = 0u64;
    let mut silent_fliers = 0u64;
    for ev in &events {
        let target = usize::from(ev.target_slot);
        let kill: u8 = if ev.kind == ShellTailKind::ParaChute {
            0xff
        } else {
            0
        };
        let moved = match ev.kind {
            ShellTailKind::ParaChute | ShellTailKind::ParaBody => {
                let moved = run_para[target] != kill;
                run_para[target] = kill;
                moved
            }
            ShellTailKind::Bomb => {
                let moved = run_bomb[target] != kill;
                run_bomb[target] = kill;
                moved
            }
            ShellTailKind::Flier => {
                let moved = run_flier[target] != kill;
                run_flier[target] = kill;
                moved
            }
        };
        let (moved_count, silent_count) = if moved { (1u64, 0u64) } else { (0u64, 1u64) };
        match ev.kind {
            ShellTailKind::ParaChute => {
                traced_chute += moved_count;
                silent_chute += silent_count;
            }
            ShellTailKind::ParaBody => {
                traced_body += moved_count;
                silent_body += silent_count;
            }
            ShellTailKind::Bomb => {
                traced_bombs += moved_count;
                silent_bombs += silent_count;
            }
            ShellTailKind::Flier => {
                traced_fliers += moved_count;
                silent_fliers += silent_count;
            }
        }
        silent += silent_count;
    }
    t.silent_tails += silent;
    let board_trace = || {
        let mut out = String::from(" events=[");
        for ev in &events {
            out.push_str(&format!("{:?}>{} ", ev.kind, usize::from(ev.target_slot)));
        }
        out.push_str("] para=");
        for (before, after) in e.paras.iter().zip(&rec.exit_paras) {
            out.push_str(&format!("{:#04x}>{:#04x} ", before.status, after.status));
        }
        out
    };
    assert_eq!(
        visible_chute,
        traced_chute,
        "{ctx}: {visible_chute} board-visible chute strips vs {traced_chute} predicted; {}",
        board_trace()
    );
    assert_eq!(
        visible_body,
        traced_body,
        "{ctx}: {visible_body} board-visible para kills vs {traced_body} predicted; {}",
        board_trace()
    );
    let visible_bombs = (0..BOMB_SLOTS)
        .filter(|&slot| e.bombs[slot].status != 0 && rec.exit_bombs[slot].status == 0)
        .count() as u64;
    let visible_fliers = (0..FLIER_SLOTS)
        .filter(|&slot| e.fliers[slot].status != 0 && rec.exit_fliers[slot].status == 0)
        .count() as u64;
    assert_eq!(
        visible_bombs, traced_bombs,
        "{ctx}: {visible_bombs} board-visible bomb kills vs {traced_bombs} predicted"
    );
    assert_eq!(
        visible_fliers, traced_fliers,
        "{ctx}: {visible_fliers} board-visible flier kills vs {traced_fliers} predicted"
    );
    // The report counts **events**, the board shows **moves**; the difference
    // is exactly the repeat targets, family by family. Four books, no slack.
    assert_eq!(
        u64::from(report.para_chute),
        traced_chute + silent_chute,
        "{ctx}: report.para_chute {traced_chute} traced + {silent_chute} silent"
    );
    assert_eq!(
        u64::from(report.para_body),
        traced_body + silent_body,
        "{ctx}: report.para_body {traced_body} traced + {silent_body} silent"
    );
    assert_eq!(
        u64::from(report.bomb),
        traced_bombs + silent_bombs,
        "{ctx}: report.bomb {traced_bombs} traced + {silent_bombs} silent"
    );
    assert_eq!(
        u64::from(report.flier),
        traced_fliers + silent_fliers,
        "{ctx}: report.flier {traced_fliers} traced + {silent_fliers} silent"
    );
    for slot in 0..SHELL_SLOTS {
        let retired_here = events.iter().any(|ev| usize::from(ev.shell_slot) == slot);
        if e.shells[slot].is_active() && !rec.exit_shells[slot].is_active() && !retired_here {
            t.boundary_retirements += 1;
        }
    }
}

// ---- the frame-level sound reading (read-only; the registry is not ours) ----

/// What the machine's `$6CD5:$6CD6` did between one tail-bearing `$5EAC` call
/// and the next `MAIN`. This is a **reading**, not a criterion: the pair
/// leaves the call in a state the tail sequence predicts, and between there
/// and the next `MAIN` the frame runs the sound player twice more (once
/// before `$5EAC`, whose answer the tail overwrites, and once after it) plus
/// any other writer in `do_updates`. Which of those the tick owes is
/// `domain_tick_frame_tests`' registry, not this file's to edit — so the
/// buckets below report **at which granularity** the prediction survives.
#[derive(Default)]
struct SoundTally {
    /// Tail-bearing calls.
    tail_calls: u64,
    /// ... with no following `MAIN` in this replay's window.
    no_next: u64,
    /// The next `MAIN` still holds exactly the pair the tail wrote.
    next_frozen: u64,
    /// ... or one step of the player over it, with this call's exit gates.
    next_step_exit_gate: u64,
    /// ... or one step with the gate bytes read at that `MAIN`.
    next_step_main_gate: u64,
    /// Neither — the residue this file cannot account for.
    next_other: u64,
    /// The effect byte survived to the next `MAIN` with the counter up by one
    /// (`[k, 0] -> [k, 1]`, the shape the registered f197 family reports).
    next_arming_counts: u64,
    samples: Vec<String>,
}

fn sound_residual(tag: &str, frames: &[FeedFrame], main_sound: &[MainSound], s: &mut SoundTally) {
    for rec in frames
        .iter()
        .filter(|r| r.probes.iter().any(|p| p.retired()))
    {
        s.tail_calls += 1;
        let Some((next_frame, next, gate_next)) = main_sound.get(rec.frame as usize + 1).copied()
        else {
            s.no_next += 1;
            continue;
        };
        assert_eq!(
            next_frame,
            rec.frame + 1,
            "{tag}: the `MAIN` sound log skipped a frame after {}",
            rec.frame
        );
        s.next_arming_counts +=
            count(next[0] == rec.exit_sound[0] && next[1] == rec.exit_sound[1].wrapping_add(1));
        let mut step_exit = rec.exit_sound;
        advance_sound(&mut step_exit, rec.exit_gate);
        let mut step_main = rec.exit_sound;
        advance_sound(&mut step_main, gate_next);
        if next == rec.exit_sound {
            s.next_frozen += 1;
        } else if next == step_exit {
            s.next_step_exit_gate += 1;
        } else if next == step_main {
            s.next_step_main_gate += 1;
        } else {
            s.next_other += 1;
            if s.samples.len() < 12 {
                s.samples.push(format!(
                    "{tag} f{} wrote {:02x}/{:02x} exit_gate {:02x}/{:02x} \
                     next_main {:02x}/{:02x} main_gate {:02x}/{:02x} \
                     (one step gives {:02x}/{:02x} and {:02x}/{:02x})",
                    rec.frame,
                    rec.exit_sound[0],
                    rec.exit_sound[1],
                    rec.exit_gate.mute,
                    rec.exit_gate.idle_arm,
                    next[0],
                    next[1],
                    gate_next.mute,
                    gate_next.idle_arm,
                    step_exit[0],
                    step_exit[1],
                    step_main[0],
                    step_main[1],
                ));
            }
        }
    }
}

// ---- the eight-seed sweep ----

fn line(tag: &str, t: &Tally, s: &SoundTally) -> String {
    format!(
        "[{tag}] calls={} exact={} probes={} gate_lits={} \
         para={}/{} bomb={}/{} flier={}/{} \
         retire=gate{}+bound{} | tails={} tail_calls={} multi={} sound_armed={} \
         chute{}+body{}+bomb{}+flier{} silent={} frags={}/{} ovw={} \
         deep={}/lit{} | exit_rewritten={}/{}+{} | erase_overlap={} draw_overlap={} later={} \
         dup_cells={} last_probe={} \
         ovl_own={} ovl_draw={} \
         fresh=stale{}/probes{} own{}+er{}+dr{} unexp{} flip{} unk{} \
         sound_next=frozen{} step{}+{} other{} arm{} no_next{}",
        t.calls,
        t.exact_calls,
        t.probes,
        t.gate_lits,
        t.para_ran,
        t.para_hits,
        t.bomb_ran,
        t.bomb_hits,
        t.flier_ran,
        t.flier_hits,
        t.gate_retirements,
        t.boundary_retirements,
        t.tails,
        t.tail_calls,
        t.multi_tail_calls,
        t.sound_armed,
        t.para_chute,
        t.para_body,
        t.bomb_tails,
        t.flier_tails,
        t.silent_tails,
        t.frags,
        t.frag_attempts,
        t.frags_overwritten,
        t.deep_probes,
        t.deep_gate_lits,
        t.exit_rewritten,
        t.exit_rewritten_own_draw,
        t.exit_rewritten_later_paint,
        t.probe_on_any_erase,
        t.probe_on_any_draw,
        t.later_paint_overlap,
        t.duplicate_probe_cells,
        t.survivor_last_probe_witness,
        t.own_erase_overlap,
        t.earlier_draw_overlap,
        t.probes_stale,
        t.probes,
        t.stale_own_erase,
        t.stale_earlier_erase,
        t.stale_earlier_draw,
        t.stale_unexplained,
        t.stale_gate_flipped,
        t.entry_byte_unknown,
        s.next_frozen,
        s.next_step_exit_gate,
        s.next_step_main_gate,
        s.next_other,
        s.next_arming_counts,
        s.no_next,
    )
}

/// The P71 verdict scan: the same 16 tapes P68a pinned (eight seeds ×
/// `{baseline, forcedrops}` × 2000 frames), now adjudicated call by call with
/// the machine's own gate answers fed to `update_shells_with_tails`.
///
/// Every pinned number below is either P68a's/P72b's published reading this
/// replay has to reproduce (probe traffic, gate openings, the three rule
/// pairs, the 376 gate retirements, the deep-row census) or the new witness:
/// `exact_calls == calls` — every one of the ~32,000 calls reproduced exactly
/// — and `sound_armed == tail_calls`, i.e. the hit tail's arming of
/// `$6CD5:$6CD6` was *derived*, not read off the pair.
#[test]
fn chain_feed_lockstep_predicts_every_natural_hit_tail() {
    let mut agg = Tally::default();
    let mut sound = SoundTally::default();
    let mut merge = MergeCensus::new();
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
            let ReplayRun {
                frames, main_sound, ..
            } = replay(seed, force_drops);
            let band = take_merge();
            merge.absorb(&band);
            let mut t = Tally::default();
            for (call, rec) in frames.iter().enumerate() {
                adjudicate(&tag, call, rec, &mut t);
            }
            let mut s = SoundTally::default();
            sound_residual(&tag, &frames, &main_sound, &mut s);
            println!("{}", line(&tag, &t, &s));
            for sample in &s.samples {
                println!("  [sound-residual] {sample}");
            }
            for sample in &t.samples {
                println!("  [cell-census] {sample}");
            }
            assert_eq!(
                t.exact_calls, t.calls,
                "{tag}: a call left the exact-equality net"
            );
            assert_eq!(
                t.tails, t.gate_retirements,
                "{tag}: a gate retirement ran no tail, or a tail ran without one"
            );
            assert_eq!(
                t.sound_armed, t.tail_calls,
                "{tag}: a tail call left its pair unarming"
            );
            // The freshness census. The attribution is a criterion — inside
            // `$5EAC` the only writers to the page are the `$5ECA` erase legs
            // and the `$5F9B` draw legs — so an unattributed stale byte is a
            // real hole in the model and goes red here. The overlap counts
            // that P68's rule would have forbidden are reported, not asserted.
            assert_eq!(
                t.stale_unexplained, 0,
                "{tag}: a stale probe byte escaped the erase/draw attribution"
            );
            assert_eq!(
                t.entry_byte_unknown, 0,
                "{tag}: a probe read outside the captured page window"
            );
            agg.calls += t.calls;
            agg.exact_calls += t.exact_calls;
            agg.probes += t.probes;
            agg.gate_lits += t.gate_lits;
            agg.deep_probes += t.deep_probes;
            agg.deep_screen_nonzero += t.deep_screen_nonzero;
            agg.deep_gate_lits += t.deep_gate_lits;
            agg.para_ran += t.para_ran;
            agg.para_hits += t.para_hits;
            agg.bomb_ran += t.bomb_ran;
            agg.bomb_hits += t.bomb_hits;
            agg.flier_ran += t.flier_ran;
            agg.flier_hits += t.flier_hits;
            agg.gate_retirements += t.gate_retirements;
            agg.boundary_retirements += t.boundary_retirements;
            agg.tail_calls += t.tail_calls;
            agg.tail_excess += t.tail_excess;
            agg.multi_tail_calls += t.multi_tail_calls;
            agg.tails += t.tails;
            agg.sound_armed += t.sound_armed;
            agg.para_chute += t.para_chute;
            agg.para_body += t.para_body;
            agg.bomb_tails += t.bomb_tails;
            agg.flier_tails += t.flier_tails;
            agg.silent_tails += t.silent_tails;
            agg.frag_attempts += t.frag_attempts;
            agg.frags += t.frags;
            agg.frags_overwritten += t.frags_overwritten;
            agg.own_erase_overlap += t.own_erase_overlap;
            agg.earlier_draw_overlap += t.earlier_draw_overlap;
            agg.probes_stale += t.probes_stale;
            agg.stale_own_erase += t.stale_own_erase;
            agg.stale_earlier_erase += t.stale_earlier_erase;
            agg.stale_earlier_draw += t.stale_earlier_draw;
            agg.stale_gate_flipped += t.stale_gate_flipped;
            agg.stale_unexplained += t.stale_unexplained;
            agg.entry_byte_unknown += t.entry_byte_unknown;
            agg.probe_on_any_erase += t.probe_on_any_erase;
            agg.probe_on_any_draw += t.probe_on_any_draw;
            agg.later_paint_overlap += t.later_paint_overlap;
            agg.exit_rewritten += t.exit_rewritten;
            agg.exit_rewritten_own_draw += t.exit_rewritten_own_draw;
            agg.exit_rewritten_later_paint += t.exit_rewritten_later_paint;
            agg.duplicate_probe_cells += t.duplicate_probe_cells;
            agg.survivor_last_probe_witness += t.survivor_last_probe_witness;
            sound.tail_calls += s.tail_calls;
            sound.no_next += s.no_next;
            sound.next_frozen += s.next_frozen;
            sound.next_step_exit_gate += s.next_step_exit_gate;
            sound.next_step_main_gate += s.next_step_main_gate;
            sound.next_other += s.next_other;
            sound.next_arming_counts += s.next_arming_counts;
        }
    }
    println!("{}", line("sweep/chain-feed", &agg, &sound));
    println!(
        "[merge/6a87] passes={} erase={} draw={} writes={} during_5eac={} | \
         entries_with_pair_open={} dark_cells_at_entry={} dark_probe_reads={} \
         open_peak={} | shared_cells={} draws_without_erase={} aborted_pairs={}",
        merge.passes,
        merge.erase_passes,
        merge.draw_passes,
        merge.writes,
        merge.writes_during_5eac,
        merge.entries_with_pair_open,
        merge.dark_cells_at_entry,
        merge.dark_probe_reads,
        merge.open_peak,
        merge.shared_cells,
        merge.draws_without_erase,
        merge.aborted_pairs,
    );
    // The cross-call freshness criterion (P73a's question, P74b's window): the
    // merge leg never writes while $5EAC is in flight, and $5EAC never starts
    // inside a slot's erase->draw pair. Either one would mean this file's entry
    // page is a page the machine had already erased and not yet redrawn.
    assert_eq!(
        merge.writes_during_5eac, 0,
        "a $6A87 store landed while a $5EAC call was in flight"
    );
    assert_eq!(
        merge.entries_with_pair_open, 0,
        "$5EAC took its entry page between a slot's erase pass and its draw pass"
    );
    assert_eq!(
        merge.dark_cells_at_entry, 0,
        "the entry page held cells the open erase pass had darkened"
    );
    assert_eq!(
        merge.dark_probe_reads, 0,
        "a probe consumed a cell the open erase pass had darkened"
    );
    // ---- the merge leg is absent from this traffic, and that is a finding ----
    // $4141 gates the bomb update on the bomber mode, which stays 0 on these
    // eight tapes (domain_tick_frame_tests records the same), so no bomb is ever
    // alive, `skip_erase` at $69ED is never even reached and the leg never runs.
    // The cross-call window therefore cannot open here: this pin is what makes
    // that visible instead of leaving the four asserts above vacuously true. If
    // anyone wires the bomber mode in, this goes red and the window gets
    // measured for real — the control below shows the census has teeth meanwhile.
    assert_eq!(
        merge.passes, 0,
        "the merge leg started running in natural traffic: the dark-window \
         census below has to be re-measured, not re-pinned"
    );
    // ---- P68a's published sweep, reproduced through a different hook ----
    assert_eq!(
        agg.probes, 662_891,
        "the probe traffic moved — compare with the P68a sweep"
    );
    assert_eq!(agg.gate_lits, 2_353, "the gate openings moved");
    assert_eq!(agg.para_ran, 2_353, "every opening runs the para leg");
    assert_eq!(agg.para_hits, 258);
    assert_eq!(agg.bomb_ran, 2_095);
    assert_eq!(agg.bomb_hits, 0, "the bomb leg's natural zero moved");
    assert_eq!(agg.flier_ran, 2_095);
    assert_eq!(agg.flier_hits, 118);
    assert_eq!(agg.gate_retirements, 376, "the gate retirements moved");
    // ---- P72b's deep-row census, counted not filtered ----
    assert_eq!(agg.deep_probes, 15_294, "the deep-row traffic moved");
    assert_eq!(agg.deep_screen_nonzero, 986);
    assert_eq!(agg.deep_gate_lits, 43, "the deep-row gate openings moved");
    // ---- the new witness ----
    assert_eq!(
        agg.exact_calls, agg.calls,
        "not every call reproduced exactly"
    );
    assert_eq!(agg.tails, 376, "the tail count left the retirement count");
    assert_eq!(agg.para_chute + agg.para_body, 258);
    assert_eq!(agg.flier_tails, 118);
    assert_eq!(agg.bomb_tails, 0, "the bomb tail never ran naturally");
    assert!(agg.tail_calls <= agg.tails);
    assert_eq!(agg.sound_armed, agg.tail_calls);
    // The books P67 reconciled backwards and P71 now reads forwards.
    assert!(agg.frags > 0, "the natural bursts placed nothing");
    assert!(agg.frag_attempts >= agg.frags);
    // The cell-witness rule had witnesses, not just vacuity.
    assert!(
        agg.probe_on_any_draw > 0,
        "no probe ever landed on a draw cell — the own-draw case was never exercised"
    );
    assert!(agg.exit_rewritten > 0, "no probed cell ever moved mid-call");
    assert_eq!(
        agg.exit_rewritten,
        agg.exit_rewritten_own_draw + agg.exit_rewritten_later_paint,
        "a rewritten cell escaped the classification"
    );
    // ---- the tail books, read forward ----
    // 376 gate retirements, 13 of the calls carrying two of them: the repeat
    // targets among those are the five silent tails, which the board cannot
    // show twice. Pinned so a change in the multi-target traffic is visible.
    assert_eq!(
        agg.tail_calls, 362,
        "the number of tail-bearing calls moved"
    );
    assert_eq!(
        agg.multi_tail_calls, 13,
        "the double-retirement calls moved"
    );
    assert_eq!(
        agg.tails,
        agg.tail_calls + agg.tail_excess,
        "the tail books do not close"
    );
    assert_eq!(
        agg.tail_excess,
        agg.multi_tail_calls + 1,
        "one call carried three retirements; a plain excess would be equal"
    );
    assert_eq!(agg.silent_tails, 5, "the repeat-target tails moved");
    // ---- the page-freshness census (P73a's question, measured) ----
    // 40,649 of the 662,891 probes read a byte their call's own entry page no
    // longer held, every one attributable to a paint leg that ran first, and
    // 6,126 of them would have answered the gate **differently** for a domain
    // handed the entry page. That is the answer to "can the page carry the
    // tick": not through one frame — the routine's own `$5ECA` leg is what
    // changes 91% of those bytes.
    assert_eq!(agg.probes_stale, 40_649, "the stale-probe census moved");
    assert_eq!(
        agg.stale_own_erase + agg.stale_earlier_erase + agg.stale_earlier_draw,
        36_976 + 1_472 + 2_217,
        "the stale attribution moved"
    );
    assert_eq!(
        agg.stale_gate_flipped, 6_126,
        "the entry-page gate flips moved"
    );
    assert_eq!(agg.stale_unexplained, 0, "an unattributed stale byte");
    assert_eq!(agg.entry_byte_unknown, 0, "a probe outside the page window");
    // The two prohibitions P68 handed, counted rather than asserted. Both are
    // nonzero by a wide margin: this is the evidence for the ruling the
    // coordinator owes on the narrowed form, not a whitelist.
    assert_eq!(
        agg.own_erase_overlap, 37_669,
        "the own-erase overlap census moved"
    );
    assert_eq!(
        agg.earlier_draw_overlap, 2_239,
        "the earlier-slot draw overlap census moved"
    );
    assert!(
        agg.probe_on_any_erase >= agg.own_erase_overlap,
        "a probe on its own slot's erase cell is a probe on some erase cell"
    );
    assert_eq!(
        agg.duplicate_probe_cells, 175_488,
        "the repeated-cell census moved: sub-pixel steps re-probe one cell"
    );
    assert_eq!(
        agg.survivor_last_probe_witness, 81_088,
        "the survivor last-probe/draw witness count moved"
    );
}

// ---- the positive controls ----
//
// The P68a/P64 fixtures (the chain tests' helpers are private to their own
// files, so they are duplicated here rather than reached into), now run
// through **this** file's adjudication: the machine supplies the gate answer,
// the domain must reproduce the tail's whole write set, and the arming of
// `$6CD5:$6CD6` must come out of the tail sequence rather than off the pair.
//
// The bomb control is here because natural play cannot supply it: P68a
// measured `bomb_hits = 0` and `bomb_live_probes = 0` over the same 16 tapes
// — no bomb ever coexisted with a shell in flight — so the `6/0` arming rides
// on this control and nothing else.

const BOMB_FIELD_STRIDE: u16 = 2;

fn run_update_shells(m: &mut SemanticMachine) {
    m.cpu.sp = 0xfd;
    m.bus.ram[0x01fe] = 0xff;
    m.bus.ram[0x01ff] = 0x02;
    m.cpu.pc = 0x5eac;
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    let mut steps = 0u64;
    while m.cpu.pc != 0x0300 {
        m.step();
        steps += 1;
        assert!(steps < 2_000_000, "routine stuck at ${:04X}", m.cpu.pc);
    }
}

/// Slot 0 rising from (16, 0x30) with the stored vector dx=0 / dy=$0100:
/// step k ends at x_hi 16, y_hi 0x30 - k (column 3, mask bit 4).
fn seed_rising_shell_slot0(m: &mut SemanticMachine) {
    for addr in SHELL_BASE..SHELL_BASE + 8 * SHELL_STRIDE {
        m.poke(addr, 0);
    }
    for (field, value) in [1u8, 0x10, 0x00, 0x30, 0x00, 0x00, 0x00, 0x01, 0x00]
        .iter()
        .enumerate()
    {
        m.poke(SHELL_BASE + field as u16, *value);
    }
}

/// Clear the three target boards, the pool and every register a tail touches.
/// The sound pair gets the `0xAA`/`0xBB` sentinel a quiet frame must not
/// disturb.
fn seed_boards_and_registers(m: &mut SemanticMachine) {
    for addr in PARA_BASE..PARA_BASE + 8 * 5 {
        m.poke(addr, 0);
    }
    for addr in FLIER_BASE..FLIER_BASE + 4 * 10 {
        m.poke(addr, 0);
    }
    for addr in BOMB_BASE..BOMB_BASE + 18 {
        m.poke(addr, 0);
    }
    for &array in &SHRAP_ARRAYS {
        for addr in array..array + SHRAPNEL_SLOTS as u16 {
            m.poke(addr, 0);
        }
    }
    m.poke(IS_STEERABLE, 0);
    m.poke(GUN_ANGLE, 0);
    m.poke(SCORE_LO, 0);
    m.poke(SCORE_HI, 0);
    m.poke(RNG_LO, 0);
    m.poke(RNG_HI, 0);
    m.poke(SOUND_NUM, 0xaa);
    m.poke(SOUND_CTR, 0xbb);
    m.poke(SHRAP_CURSOR, 0);
}

fn seed_para(m: &mut SemanticMachine, slot: u16, status: u8, x: u8, old_y: u8) {
    let base = PARA_BASE + slot * 5;
    m.poke(base, status);
    m.poke(base + 1, status);
    m.poke(base + 2, x);
    m.poke(base + 3, old_y);
    m.poke(base + 4, old_y);
}

fn seed_bomb(m: &mut SemanticMachine, slot: u16, status: u8, x_lo: u8, x_hi: u8, old_y: u8) {
    let base = BOMB_BASE + slot;
    for (field, value) in [status, x_lo, x_hi, old_y, status, x_lo, x_hi, old_y]
        .iter()
        .enumerate()
    {
        m.poke(base + field as u16 * BOMB_FIELD_STRIDE, *value);
    }
}

fn seed_flier(m: &mut SemanticMachine, slot: u16, old_status: u8, old_y: u8, col: u8, status: u8) {
    let base = FLIER_BASE + slot * 10;
    m.poke(base, old_status);
    m.poke(base + 1, old_y);
    m.poke(base + 2, col);
    m.poke(base + 3, col % 7);
    m.poke(base + 4, status);
}

/// Resolve a flier's `$688A` sprite window through the machine's own tables
/// and poke one byte of it.
fn poke_flier_window(
    m: &mut SemanticMachine,
    old_status: u8,
    old_x_pixel: u8,
    offset: u16,
    value: u8,
) {
    let ptr = (u16::from(m.peek(FLIER_ADDRS + u16::from(old_status)))
        | (u16::from(m.peek(FLIER_ADDRS + 1 + u16::from(old_status))) << 8))
        + u16::from(m.peek(FLIER_BMP_OFF + u16::from(old_x_pixel)));
    m.poke(ptr + offset, value);
}

/// Light one HIRES pixel through the machine's own tables.
fn light_pixel(m: &mut SemanticMachine, x: u8, y: u8) {
    let base = (u16::from(m.peek(HIRES_ROW_HI + u16::from(y))) << 8)
        | u16::from(m.peek(HIRES_ROW_LO + u16::from(y)));
    let addr = base + u16::from(m.peek(XC_TO_BYTE + u16::from(x)));
    let mask = m.peek(XC_TO_PIXEL + u16::from(x));
    m.poke(addr, m.peek(addr) | mask);
}

/// All three families clash at step 4 (y $2c).
fn seed_trio_at_step_four(m: &mut SemanticMachine) {
    seed_para(m, 0, 1, 3, 0x2a);
    seed_bomb(m, 0, 1, 0, 3, 0x2b);
    seed_flier(m, 0, 4, 0x2a, 3, 4);
    // old_x_pixel = old_x_column % 7 = 3, the chain fixture's flier().
    poke_flier_window(m, 4, 3, 8, 4);
}

/// Run one scenario through the machine with the hooks on and adjudicate the
/// single call it produced.
fn run_one(tag: &str, seed: impl FnOnce(&mut SemanticMachine)) -> (SemanticMachine, Tally) {
    clear();
    enable();
    let mut m = SemanticMachine::new();
    seed(&mut m);
    run_update_shells(&mut m);
    let frames = take_frames();
    assert_eq!(frames.len(), 1, "{tag}: expected exactly one $5EAC call");
    let mut t = Tally::default();
    adjudicate(tag, 0, &frames[0], &mut t);
    (m, t)
}

#[test]
fn positive_control_para_chute_tail_is_predicted() {
    let (m, t) = run_one("control/para-chute", |m| {
        seed_rising_shell_slot0(m);
        seed_boards_and_registers(m);
        seed_trio_at_step_four(m);
        light_pixel(m, 16, 0x2c);
    });
    // Machine side: the ROM's own answers.
    assert_eq!(m.peek(SHELL_BASE), 0, "the shell retires on a para clash");
    assert_eq!(m.peek(SHELL_BASE + 3), 0x30, "write-back skipped");
    assert_eq!(m.peek(PARA_BASE), 0xff, "the chute is stripped");
    assert_eq!(m.peek(BOMB_BASE + 8), 1, "the bomb is never tested");
    assert_eq!(m.peek(FLIER_BASE + 4), 4, "the flier is never tested");
    assert_eq!(
        (m.peek(SCORE_LO), m.peek(SCORE_HI)),
        (0, 0),
        "a strip scores nothing"
    );
    assert_eq!((m.peek(SOUND_NUM), m.peek(SOUND_CTR)), (3, 0), "3/0");
    // Domain side, all through adjudicate.
    assert_eq!(t.calls, 1);
    assert_eq!(t.exact_calls, 1);
    assert_eq!(t.probes, 4, "steps 1-3 probe dark rows, step 4 lights");
    assert_eq!(t.gate_lits, 1);
    assert_eq!(t.para_hits, 1);
    assert_eq!(t.bomb_ran, 0, "the bomb leg is dead code after a para hit");
    assert_eq!(t.flier_ran, 0);
    assert_eq!(t.tails, 1);
    assert_eq!(t.para_chute, 1);
    assert_eq!(t.para_body, 0);
    assert_eq!(
        t.sound_armed, 1,
        "the 3/0 arming came out of the tail sequence"
    );
    assert_eq!(t.gate_retirements, 1);
    assert_eq!(t.boundary_retirements, 0);
    assert!(t.frags > 0, "a type-1 burst places fragments");
    println!(
        "[control/para-chute] probes={} tails={} sound_armed={} frags={}/{}",
        t.probes, t.tails, t.sound_armed, t.frags, t.frag_attempts
    );
}

#[test]
fn positive_control_para_body_tail_is_predicted() {
    // Same column, old_y $26: the row offset is 6, a body row — kind 0,
    // sound 4/0, +2, status written unconditionally.
    let (m, t) = run_one("control/para-body", |m| {
        seed_rising_shell_slot0(m);
        seed_boards_and_registers(m);
        seed_para(m, 0, 1, 3, 0x26);
        light_pixel(m, 16, 0x2c);
    });
    assert_eq!(m.peek(PARA_BASE), 0, "the para dies");
    assert_eq!((m.peek(SOUND_NUM), m.peek(SOUND_CTR)), (4, 0), "4/0");
    assert_eq!(m.peek(SCORE_LO), 2, "the body tail scores +2");
    assert_eq!(t.tails, 1);
    assert_eq!(t.para_body, 1);
    assert_eq!(t.para_chute, 0);
    assert_eq!(t.silent_tails, 0);
    assert_eq!(t.sound_armed, 1);
    assert_eq!(t.exact_calls, 1);
    println!(
        "[control/para-body] probes={} tails={} sound_armed={} frags={}/{}",
        t.probes, t.tails, t.sound_armed, t.frags, t.frag_attempts
    );
}

#[test]
fn positive_control_bomb_tail_is_predicted() {
    // The chain fixture's fall-through: the para's column gate misses
    // (column 5), the bomb (dy 1) then clashes. Natural play never reaches
    // this — see the module header — so this control is the whole case for
    // the 6/0 arming.
    let (m, t) = run_one("control/bomb", |m| {
        seed_rising_shell_slot0(m);
        seed_boards_and_registers(m);
        seed_trio_at_step_four(m);
        m.poke(PARA_BASE + 2, 5);
        light_pixel(m, 16, 0x2c);
    });
    assert_eq!(m.peek(SHELL_BASE), 0);
    assert_eq!(m.peek(PARA_BASE), 1, "the para missed and stays live");
    assert_eq!(m.peek(BOMB_BASE + 8), 0, "the bomb retired");
    assert_eq!(
        m.peek(BOMB_BASE),
        1,
        "the mirror stays, so the slot stays testable"
    );
    assert_eq!(m.peek(FLIER_BASE + 4), 4);
    assert_eq!(
        m.peek(SCORE_LO),
        0x19,
        "IncreaseScore adds #$19 as packed BCD under SED: nineteen, not twenty-five"
    );
    assert_eq!((m.peek(SOUND_NUM), m.peek(SOUND_CTR)), (6, 0), "6/0");
    assert_eq!(t.para_ran, 1);
    assert_eq!(t.para_hits, 0, "the para leg ran and missed");
    assert_eq!(t.bomb_ran, 1);
    assert_eq!(t.bomb_hits, 1);
    assert_eq!(t.flier_ran, 0);
    assert_eq!(t.bomb_tails, 1);
    assert_eq!(t.sound_armed, 1);
    assert_eq!(t.exact_calls, 1);
    println!(
        "[control/bomb] probes={} tails={} sound_armed={} frags={}/{}",
        t.probes, t.tails, t.sound_armed, t.frags, t.frag_attempts
    );
}

#[test]
fn positive_control_flier_tail_is_predicted() {
    // The second fall-through: empty para board, the bomb twelve rows down
    // (outside its window), the clash living in the sprite-window poke.
    let (m, t) = run_one("control/flier", |m| {
        seed_rising_shell_slot0(m);
        seed_boards_and_registers(m);
        seed_bomb(m, 0, 1, 0, 3, 0x20);
        seed_flier(m, 0, 4, 0x2a, 3, 4);
        poke_flier_window(m, 4, 3, 8, 4);
        light_pixel(m, 16, 0x2c);
    });
    assert_eq!(m.peek(SHELL_BASE), 0);
    assert_eq!(m.peek(BOMB_BASE + 8), 1, "the bomb survived its miss");
    assert_eq!(m.peek(FLIER_BASE + 4), 0, "the flier retired");
    assert_eq!(m.peek(SCORE_LO), 5, "the flier tail adds 5");
    assert_eq!((m.peek(SOUND_NUM), m.peek(SOUND_CTR)), (8, 0), "8/0");
    assert_eq!(t.para_hits, 0);
    assert_eq!(t.bomb_hits, 0);
    assert_eq!(t.flier_ran, 1);
    assert_eq!(t.flier_hits, 1);
    assert_eq!(t.flier_tails, 1);
    assert_eq!(t.sound_armed, 1);
    assert_eq!(t.exact_calls, 1);
    println!(
        "[control/flier] probes={} tails={} sound_armed={} frags={}/{}",
        t.probes, t.tails, t.sound_armed, t.frags, t.frag_attempts
    );
}

#[test]
fn positive_control_lit_gate_without_targets_writes_no_tail() {
    // Two lit rows, empty target boards: the gate opens twice, all three legs
    // run and miss, the shell flies its full budget and writes back. This is
    // the state a natural zero has to be told apart from "the gate never
    // lit", and the frame's pair must come out untouched.
    let (m, t) = run_one("control/lit-no-targets", |m| {
        seed_rising_shell_slot0(m);
        seed_boards_and_registers(m);
        light_pixel(m, 16, 0x2c);
        light_pixel(m, 16, 0x2b);
    });
    assert_eq!(t.probes, 12, "the full 12-step budget probes");
    assert_eq!(t.gate_lits, 2);
    assert_eq!(t.para_ran, 2);
    assert_eq!(t.bomb_ran, 2);
    assert_eq!(t.flier_ran, 2);
    assert_eq!(t.para_hits + t.bomb_hits + t.flier_hits, 0);
    assert_eq!(t.tails, 0, "a lit gate with nobody home runs no tail");
    assert_eq!(t.sound_armed, 0);
    assert_eq!(t.gate_retirements, 0);
    assert_eq!(t.boundary_retirements, 0);
    assert_eq!(
        (m.peek(SOUND_NUM), m.peek(SOUND_CTR)),
        (0xaa, 0xbb),
        "a frame with no tail leaves the pair alone"
    );
    assert_eq!(m.peek(SHELL_BASE), 1, "the shell survives");
    assert_eq!(m.peek(SHELL_BASE + 3), 0x24, "and writes back at row 24");
    assert_eq!(t.exact_calls, 1);
    // Its last probe cell is the cell the `$5F9B` draw then rewrote, so the
    // mid-call rewrite census must show exactly one own-draw here.
    assert_eq!(
        t.exit_rewritten_own_draw, 1,
        "the survivor's own draw landed on its last probe"
    );
    println!(
        "[control/lit-no-targets] probes={} lit={} tails={} exit_rewritten_own_draw={}",
        t.probes, t.gate_lits, t.tails, t.exit_rewritten_own_draw
    );
}

// ---- the hooks-off invariance witness ----

/// The four hooks in `semantic_routines.rs` sit on a hot instruction
/// (`$5F70`'s consumer) and read the bus, so the byte-exact witnesses of the
/// rest of the suite — `routine_equiv_tests`' stream diff above all — must be
/// provably untouched by them. Both legs run the *same* replay function with
/// the *same* tape; the only difference is the thread-local switch. Equal
/// digests at every one of 2,001 `MAIN` boundaries is the witness that with
/// the switch off the hooks add nothing the machine can see.
///
/// `forcedrops` on the seed P65a pinned as its zero-hit line, because that is
/// the busiest shell traffic of the seed set and the leg with the most to
/// disturb.
#[test]
fn turning_the_hooks_off_leaves_the_machine_byte_identical() {
    let on = replay(987_654, true);
    assert!(
        !on.frames.is_empty(),
        "the hooks-on leg produced nothing — the witness would be vacuous"
    );
    disable();
    let off = replay_core(987_654, true);
    assert!(
        off.frames.is_empty(),
        "the hooks-off leg still captured — the switch is not off"
    );
    assert_eq!(
        on.digests.len(),
        off.digests.len(),
        "the two legs saw a different number of MAIN boundaries"
    );
    assert!(
        on.digests.len() > 2_000,
        "the replay lost frames: {}",
        on.digests.len()
    );
    for (frame, (a, b)) in on.digests.iter().zip(&off.digests).enumerate() {
        assert_eq!(
            a, b,
            "frame {frame}: the machine diverged once the capture hooks were turned on"
        );
    }
    // The pair the sweep's frame-level reading reports on is machine state
    // too, so it has to agree frame by frame as well.
    for (frame, (a, b)) in on.main_sound.iter().zip(&off.main_sound).enumerate() {
        assert_eq!(a.1, b.1, "frame {frame}: the sound pair diverged");
        assert_eq!(a.2, b.2, "frame {frame}: the sound gates diverged");
    }
    println!(
        "[hooks-off] {} MAIN digests identical; hooks-on leg adjudicated {} calls",
        on.digests.len(),
        on.frames.len()
    );
    enable();
}

// ---- P71b: the merge leg's erase/draw window, measured across calls ----

/// `$6A87` stores through `($7D),Y` — the same row-base table `$5EAC` reads —
/// and `$7F` is its caller's pass flag: `0` for the `$69F4` erase pass, `1` for
/// the `$6A0F` draw pass (P74a pinned the pass loop, P74b the `$81` flag the
/// draw pass raises alone).
/// Stores per pass: two byte columns over four sprite rows (P74a's
/// `SPRITE_ROWS = 4`), which is what closes the window.
const MERGE_STORES_PER_PASS: usize = 8;
const MERGE_ROW_LO: u16 = 0x7d;
const MERGE_ROW_HI: u16 = 0x7e;
const MERGE_PASS_FLAG: u16 = 0x7f;

/// The merge leg's cross-call ledger: the cells the open erase pass has
/// darkened, and the counters the sweep asserts or pins.
pub struct MergeCensus {
    /// Entries of `$6A87`, over the whole replay.
    pub passes: u64,
    /// ... with `$7F == 0`: the `$69F4` erase pass.
    pub erase_passes: u64,
    /// ... with `$7F != 0`: the `$6A0F` draw pass.
    pub draw_passes: u64,
    /// XOR stores landed.
    pub writes: u64,
    /// ... of those, the ones that landed while a `$5EAC` call was in flight.
    pub writes_during_5eac: u64,
    /// `$5EAC` entries that found a slot's erase->draw pair mid-flight.
    pub entries_with_pair_open: u64,
    /// ... cells dark at those entries.
    pub dark_cells_at_entry: u64,
    /// Probes that read a cell of the open erase pass.
    pub dark_probe_reads: u64,
    /// Longest the darkened-cell set ever got.
    pub open_peak: usize,
    /// P74a's reading: draw-pass cells that this slot's erase pass also darkened.
    pub shared_cells: u64,
    /// Draw passes with no erase pass before them (`skip_erase` at `$69ED`):
    /// a bomb created this frame has nothing to erase.
    pub draws_without_erase: u64,
    /// Erase passes cut short by `check_bomb_coll`, whose draw pass never ran.
    pub aborted_pairs: u64,
    /// Cells the open erase pass darkened and its draw pass has not repainted.
    open: Vec<u16>,
    /// Stores the current pass has landed (a pass is eight: two byte columns
    /// over four rows, P74a's `SPRITE_ROWS`).
    pass_writes: usize,
    /// A slot's erase pass has run and its draw pass has not painted its last
    /// byte yet.
    pair_open: bool,
}

impl MergeCensus {
    const fn new() -> Self {
        Self {
            passes: 0,
            erase_passes: 0,
            draw_passes: 0,
            writes: 0,
            writes_during_5eac: 0,
            entries_with_pair_open: 0,
            dark_cells_at_entry: 0,
            dark_probe_reads: 0,
            open_peak: 0,
            shared_cells: 0,
            draws_without_erase: 0,
            aborted_pairs: 0,
            open: Vec::new(),
            pass_writes: 0,
            pair_open: false,
        }
    }

    /// Fold one band's ledger into the sweep's aggregate.
    pub fn absorb(&mut self, other: &Self) {
        self.passes += other.passes;
        self.erase_passes += other.erase_passes;
        self.draw_passes += other.draw_passes;
        self.writes += other.writes;
        self.writes_during_5eac += other.writes_during_5eac;
        self.entries_with_pair_open += other.entries_with_pair_open;
        self.dark_cells_at_entry += other.dark_cells_at_entry;
        self.dark_probe_reads += other.dark_probe_reads;
        self.open_peak = self.open_peak.max(other.open_peak);
        self.shared_cells += other.shared_cells;
        self.draws_without_erase += other.draws_without_erase;
        self.aborted_pairs += other.aborted_pairs;
    }

    fn entries_with_pair_open(&mut self) {
        self.entries_with_pair_open += 1;
        self.dark_cells_at_entry += self.open.len() as u64;
    }

    fn dark_probe_read(&mut self) {
        self.dark_probe_reads += 1;
    }
}

thread_local! {
    static MERGE: RefCell<MergeCensus> = const { RefCell::new(MergeCensus::new()) };
}

/// Take (and reset) the merge ledger: one band's worth.
pub fn take_merge() -> MergeCensus {
    MERGE.with(|m| std::mem::replace(&mut *m.borrow_mut(), MergeCensus::new()))
}

/// `$6A87` entered; the pass comes off `$7F` rather than off an assumption.
pub fn merge_enter<B: Bus>(bus: &mut B) {
    if !enabled() {
        return;
    }
    let erase = bus.read(MERGE_PASS_FLAG) == 0;
    MERGE.with(|m| {
        let mut m = m.borrow_mut();
        m.passes += 1;
        if erase {
            m.erase_passes += 1;
            if m.pair_open {
                // The previous slot's erase never met its draw pass: the leg
                // left through check_bomb_coll. Its old position stays erased,
                // on purpose, so this is traffic rather than a violation.
                m.aborted_pairs += 1;
            }
            m.open.clear();
            m.pass_writes = 0;
            m.pair_open = true;
        } else {
            m.draw_passes += 1;
            if !m.pair_open {
                m.draws_without_erase += 1;
            }
            // A half-painted sprite is just as unsettled as an erased one, so
            // the window stays open through the draw pass too.
            m.pass_writes = 0;
            m.pair_open = true;
        }
    });
}

/// One of the leg's eight XOR stores, immediately before it lands: `A` is the
/// byte, `($7D),Y` the cell.
pub fn merge_write<B: Bus>(c: &Cpu, bus: &mut B) {
    if !enabled() {
        return;
    }
    let base = (u16::from(bus.read(MERGE_ROW_HI)) << 8) | u16::from(bus.read(MERGE_ROW_LO));
    let cell = base.wrapping_add(u16::from(c.y));
    let erase = bus.read(MERGE_PASS_FLAG) == 0;
    MERGE.with(|m| {
        let mut m = m.borrow_mut();
        m.writes += 1;
        if PENDING.with(|p| p.borrow().is_some()) {
            m.writes_during_5eac += 1;
        }
        m.pass_writes += 1;
        if erase {
            m.open.push(cell);
            m.open_peak = m.open_peak.max(m.open.len());
        } else {
            if let Some(i) = m.open.iter().position(|&c0| c0 == cell) {
                m.shared_cells += 1;
                m.open.remove(i);
            }
        }
        if !erase && m.pass_writes >= MERGE_STORES_PER_PASS {
            // The pair's last byte landed: the page is settled again, and
            // whatever is still dark is the bomb's old position, dark by design.
            m.pair_open = false;
        }
    });
}

/// Drive the merge leg once the way `$69F4`/`$6A0F` call it: pass flag in `$7F`
/// (P74a's erase/draw), sprite seed in `X`, left byte column in `Y`, top row in
/// `$77`. The natural tapes never reach this leg (the bomber mode gates it at
/// `$4141`), so the pair is driven by hand here, exactly as P74a/P74b drive it.
fn run_merge_leg(m: &mut SemanticMachine, row: u8, col: u8, erase: bool) {
    m.cpu.crashed = false;
    m.cpu.reset_pending = false;
    m.cpu.pending_nmi = false;
    m.cpu.pending_irq = false;
    m.poke(0x77, row);
    m.poke(0x7f, u8::from(!erase));
    // $69E1 clears the contact flag once per slot, before each pass.
    m.poke(0x81, 0);
    m.cpu.x = 0;
    m.cpu.y = col;
    m.cpu.sp = 0xfd;
    m.poke(0x01fe, 0xff);
    m.poke(0x01ff, 0x02);
    m.cpu.pc = 0x6a87;
    let mut steps = 0u64;
    while m.cpu.pc != 0x0300 {
        m.step();
        steps += 1;
        assert!(steps < 8000, "the merge leg stuck at ${:04X}", m.cpu.pc);
    }
}

/// The pair, driven by hand, is the only thing that can hand `$5EAC` an entry
/// page that is not settled: run the erase pass and enter the probe frame
/// straight away and the ledger says so — the entry page held eight cells the
/// erase pass had just darkened, and the shell's probes land on them. Run the
/// draw pass in between and the same frame reports a settled page. This is the
/// teeth of the cross-call criterion, which natural traffic cannot test because
/// the bomber mode keeps the leg out of these eight tapes.
#[test]
fn the_erase_draw_pair_is_the_only_way_to_hand_5eac_a_dark_page() {
    // The rising shell probes column xc_byte(16) at rows 0x2f..0x24; a leg whose
    // top row is 0x2d darkens rows 0x2d..=0x30, so three of its probes land on
    // cells this slot's own erase pass just touched.
    const TOP_ROW: u8 = 0x2d;
    const SHELL_X: u8 = 16;

    let dark_page = {
        clear();
        enable();
        let mut m = SemanticMachine::new();
        for addr in 0x2000..0x4000u16 {
            m.poke(addr, 0);
        }
        seed_rising_shell_slot0(&mut m);
        seed_boards_and_registers(&mut m);
        let col = m.peek(XC_TO_BYTE + u16::from(SHELL_X));
        // One pass, then straight into the probe frame: the ledger is not
        // touched in between, because taking it would also close the window.
        run_merge_leg(&mut m, TOP_ROW, col, true);
        run_update_shells(&mut m);
        let c = take_merge();
        assert_eq!(c.passes, 1, "one pass ran");
        assert_eq!(c.erase_passes, 1, "$7F = 0 reads as the erase pass");
        assert_eq!(c.writes, 8, "two byte columns over four rows");
        assert_eq!(c.open_peak, 8, "the window holds eight cells");
        assert!(
            c.pair_open,
            "an erase pass with no draw pass yet is exactly the window"
        );
        assert_eq!(
            c.entries_with_pair_open, 1,
            "$5EAC entered inside the erase->draw window and the ledger missed it"
        );
        assert_eq!(
            c.dark_cells_at_entry, 8,
            "the entry page held eight cells the erase pass had darkened"
        );
        assert_eq!(
            c.dark_probe_reads, 3,
            "the shell probes that landed on the darkened cells moved"
        );
        c
    };
    let settled = {
        clear();
        enable();
        let mut m = SemanticMachine::new();
        for addr in 0x2000..0x4000u16 {
            m.poke(addr, 0);
        }
        seed_rising_shell_slot0(&mut m);
        seed_boards_and_registers(&mut m);
        let col = m.peek(XC_TO_BYTE + u16::from(SHELL_X));
        run_merge_leg(&mut m, TOP_ROW, col, true);
        run_merge_leg(&mut m, TOP_ROW, col, false);
        run_update_shells(&mut m);
        let c = take_merge();
        assert_eq!(c.passes, 2);
        assert_eq!(c.erase_passes, 1);
        assert_eq!(c.draw_passes, 1);
        assert_eq!(c.writes, 16);
        assert_eq!(
            c.shared_cells, 8,
            "P74a's case: the draw pass repainted every cell the erase pass darkened"
        );
        assert_eq!(c.aborted_pairs, 0);
        assert_eq!(c.draws_without_erase, 0);
        assert!(!c.pair_open, "the pair closed with its last byte");
        assert_eq!(
            c.entries_with_pair_open, 0,
            "a settled page is not a window"
        );
        assert_eq!(c.dark_cells_at_entry, 0);
        assert_eq!(c.dark_probe_reads, 0);
        c
    };
    println!(
        "[control/merge-window] dark: entries={} cells={} probes={} | settled: entries={} cells={} probes={}",
        dark_page.entries_with_pair_open,
        dark_page.dark_cells_at_entry,
        dark_page.dark_probe_reads,
        settled.entries_with_pair_open,
        settled.dark_cells_at_entry,
        settled.dark_probe_reads,
    );
}
