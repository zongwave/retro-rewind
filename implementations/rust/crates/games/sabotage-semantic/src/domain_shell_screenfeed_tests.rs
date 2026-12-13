//! P68a: the `$5EAC` shell-probe screen-gate forensic family — natural-play
//! witnesses.
//!
//! `UpdateShells` (`$5EAC`) walks every live shell along its step budget
//! (`$84` = 8 or 12, from `$60AD`), and at every step pixel runs a HIRES
//! probe (`$5F5D-$5F72`): the row base `hires_addr[y_hi]` goes into `$76/$77`,
//! the column byte comes from `$4EDE,x`, the nose mask from `$4FF6,x` (X =
//! the shell's integer x, `$7D`/`$42F6`), and `AND ($76),Y` either skips the
//! step (Z) or opens the gate. Only when the gate is lit do the three
//! retirement rules run in ROM order — para (`$6018`), bomb (`$5FCF`), flier
//! (`$688A`) — and any one of them returning with **carry clear** is a
//! clash: `BCC $5FBB` writes `$42F5,Y = 0`, the shell retires immediately,
//! and the remaining legs of that step are dead code (pinned per scenario by
//! `domain_shell_chain_tests`).
//!
//! This module instruments the semantic `update_shells` (the hooks live next
//! to the probe/`jsr_to` lines in `semantic_routines.rs`, test-only, off by
//! default — with the hooks off the routine is behaviour-identical, verified
//! by the 238-test lib suite diffing equal before and after the hook landed)
//! and logs every probe call of natural tape play together with the C flag
//! each of the three rules returns. The probe is recorded even when it
//! misses, so "gate lit, nobody hit" and "gate never lit" are separable
//! readings, and a non-zero raw screen byte with a zero AND separates
//! "flight path over bright pixels, wrong bit" from "flight path over dust".
//!
//! Each event carries: frame, shell slot, probe `(x, y)`, the HIRES column,
//! the raw screen byte `($76),Y`, the nose bit `$4FF6,x`, the AND result, the
//! ran/hit pair of each rule, whether a live para/bomb/flier sat on the
//! board at gate time (non-vacuity witness), and the retirement implied by
//! the C flags (a clash retires the shell — asserted on the live `$42F5`
//! record in every positive control).
//!
//! The tape, boot and injection discipline are the P65a forensic ones
//! verbatim (`domain_gate_forensics_tests::make_tape` — its btn0/btn1 flips
//! are what fire the turret), and the positive controls replicate the P64
//! chain fixtures of `domain_shell_chain_tests`, so a hook that missed a
//! natural hit would also miss those.
//!
//! The verdict the sweep pins (eight seeds × {baseline, forcedrops} × 2000
//! frames, 32,000 frames total):
//!
//! - **662,891 probe calls**, 7,895 of them over a bright screen byte,
//!   **2,353 gate openings** — the gate is a live path in natural play;
//! - every opening runs the para leg (2,353); **258 clash** (carry clear).
//!   The other 2,095 openings run the bomb leg; **0 clash** — and 0 of all
//!   662,891 probe calls saw a live bomb candidate on the board, so the
//!   bomb zero is not "window never matched" but "no bomb ever coexisted
//!   with a shell in flight on these tapes". The 2,095 surviving openings
//!   run the flier leg; **118 clash**. Total 376 natural shell retirements
//!   through the screen gate, all para or flier;
//! - 2,084 of the 2,353 openings had a live family on the board (1,799
//!   para-candidate / 1,615 flier-candidate) — the misses are not vacuous;
//!   - seed 987654, the P65a zero-hit line for the shrapnel gate, is **not**
//!     a zero-hit line here: 157 openings → 13 para + 8 flier retirements
//!     (baseline), 75 → 31 + 11 (forcedrops).
//!
//! The lit-screen bytes repeat the P65a pattern: the gate opens on the
//! target's own drawn sprite pixels (chute `1c/3e/7f/41/5d` for paras, rows
//! `04-0d` for fliers) and the rule then finds the record inside its window
//! — screen and record are two views of the same entity here too.

use crate::domain_gate_forensics_tests::{apply, make_tape};
use crate::{SemanticMachine, KEYLOOP, MAIN};
use apple2_machine::bus::Bus;
use apple2_machine::cpu::Cpu;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

/// One `$5F70` probe-gate call of one shell step.
#[derive(Clone, Copy)]
pub struct ShellProbeEvent {
    /// Frame index the probe ran in (stamped at each `MAIN` boundary).
    pub frame: u64,
    /// Shell slot 0..8 (the `$78` record offset / 9).
    pub slot: u8,
    /// Probe point integer x (`$7D`, the `$42F6` field).
    pub x: u8,
    /// Probe point integer y (`$7F`, the `$42F8` field) — HIRES row.
    pub row: u8,
    /// HIRES byte column, `$4EDE,x` (also `$86`).
    pub col: u8,
    /// The screen byte the AND read: `($76),Y`.
    pub screen: u8,
    /// The nose bit `$4FF6,x`.
    pub nose: u8,
    /// `nose & screen` — the AND result byte (== `A` after `$5F70`).
    pub and_result: u8,
    /// The gate opened (`BEQ $5F97` not taken).
    pub lit: bool,
    pub para_ran: bool,
    pub para_hit: bool,
    pub bomb_ran: bool,
    pub bomb_hit: bool,
    pub flier_ran: bool,
    pub flier_hit: bool,
    /// A live para (status != 0) sat on the board when the gate fired.
    pub para_live: bool,
    /// A live bomb (status != 0) sat on the board when the gate fired.
    pub bomb_live: bool,
    /// A live flier (status != 0) sat on the board when the gate fired.
    pub flier_live: bool,
}

impl ShellProbeEvent {
    /// A rule clash retires the shell immediately (`BCC $5FBB` →
    /// `LDA #$00 / STA $42F5,Y`), asserted on the live record in every
    /// positive control.
    pub fn retired(&self) -> bool {
        self.para_hit || self.bomb_hit || self.flier_hit
    }
}

thread_local! {
    pub static LOG: RefCell<Vec<ShellProbeEvent>> = const { RefCell::new(Vec::new()) };
}

thread_local! {
    /// The hooks are **off by default**: `probe_gate` adds bus reads that
    /// the routine-equivalence stream diff (`routine_equiv_tests`) and any
    /// byte-exact witness must not see. Only the forensic tests in this
    /// module call [`enable`], on their own test threads.
    static ENABLED: Cell<bool> = const { Cell::new(false) };
    /// Frame counter maintained by the forensic runner at `MAIN`.
    static FRAME: Cell<u64> = const { Cell::new(0) };
}

thread_local! {
    /// P72b: re-derive the probe **address** from the domain's own screen model
    /// and assert it against the live bus on every call. Off by default — like
    /// [`enable`], this adds bus reads and must never enter the
    /// routine-equivalence stream diff or any byte-exact witness.
    static DOMAIN_CHECK: Cell<bool> = const { Cell::new(false) };
    /// Probe calls whose row sits inside the [`sabotage_domain::HIRES_ROWS`]-entry
    /// line table, i.e. the calls [`check_domain_address_law`] actually asserted
    /// on. Since P73a that is **every** natural call.
    static DOMAIN_CHECKED: Cell<u64> = const { Cell::new(0) };
    /// What the calls on the deep rows 160..191 did — see [`DeepRows`]. Tallied
    /// alongside the check, never instead of it.
    static DEEP_ROWS: RefCell<DeepRows> = RefCell::new(DeepRows::default());
    /// What a call past the table did — see [`OffTableRows`]. Zero in natural
    /// play; pinned at zero by P73a.
    static OFF_TABLE: RefCell<OffTableRows> = RefCell::new(OffTableRows::default());
}

/// The first deep row. Rows at/above this sit inside the line table but below the
/// 192-line field the visible screen uses, so P72b mistook them for an overrun.
pub const DEEP_ROW_FLOOR: u8 = 160;

/// The 160-row **deep-row** traffic, as observed rather than as designed.
///
/// P72b published this as "the 160-row overrun": it took the line table for
/// 160 entries, so calls at rows 160-163 looked like `$4D5E + row` and
/// `$4E1E + row` had left both tables and were reinterpreting whatever bytes
/// follow them. **P73a refutes that.** `$4D5E..$4E1D` is immediately followed by
/// `$4E1E..$4EDD`, which is immediately followed by the column table at `$4EDE`:
/// both row tables hold 192 entries, and rows 160-163 are ordinary rows of them
/// (`$2250`/`$2650`/`$2A50`/`$2E50` are exactly `hires_line(160..164)`).
///
/// The numbers therefore stand unchanged; only their meaning moved. These calls
/// are still worth tallying separately from the checked total: a shell flying
/// that low retires on a page byte 160+ rows down, which is gameplay-visible and
/// worth pinning.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeepRows {
    /// Calls at rows `[DEEP_ROW_FLOOR, HIRES_ROWS)`.
    pub calls: u64,
    /// Of those, calls whose raw byte was non-zero (the AND's input was bright).
    pub byte_nonzero: u64,
    /// Of those, calls where `AND ($76),Y` opened the gate. Deep traffic really
    /// does open the gate, so this is not a hypothetical.
    pub gate_lit: u64,
    /// `row -> (the single base that row used, calls)`. One base per row is
    /// itself a witness: the deep rows are a table lookup, not noise.
    pub by_row: BTreeMap<u8, (u16, u64)>,
}

/// Calls whose row sits past the line table entirely.
///
/// [`sabotage_domain::Screen`] refuses to model such a row — past `$4EDD` the two
/// indexes would read the column table and whatever follows it as an address — so
/// the check tallies these instead of asserting on them. The routine cannot reach
/// one: it retires the shell at `y_hi >= $BE` (190) first, two rows inside the
/// table. Natural play is pinned at zero calls.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OffTableRows {
    /// Calls at rows at/above `sabotage_domain::HIRES_ROWS`.
    pub calls: u64,
    /// Of those, calls whose raw byte was non-zero (the AND's input was bright).
    pub byte_nonzero: u64,
    /// Of those, calls where `AND ($76),Y` opened the gate.
    pub gate_lit: u64,
    /// `row -> (the single base that row used, calls)`.
    pub by_row: BTreeMap<u8, (u16, u64)>,
}

/// Turn on the P72b domain-side cross-check for the current test thread.
/// Independent of [`enable`] so a test can log without checking or check a
/// stream it also logs.
pub fn enable_domain_check() {
    DOMAIN_CHECK.with(|d| d.set(true));
}

/// The cross-check tally since [`clear`]: the calls the domain-side assertions
/// covered, what the deep rows (160..191) did, and how many calls sat past the
/// table altogether.
pub fn domain_check_counts() -> (u64, DeepRows, u64) {
    (
        DOMAIN_CHECKED.with(|c| c.get()),
        DEEP_ROWS.with(|o| o.borrow().clone()),
        OFF_TABLE.with(|o| o.borrow().calls),
    )
}

/// Turn the forensic hooks on for the current test thread.
pub fn enable() {
    ENABLED.with(|e| e.set(true));
}

pub fn clear() {
    LOG.with(|l| l.borrow_mut().clear());
    FRAME.with(|f| f.set(0));
    DOMAIN_CHECKED.with(|c| c.set(0));
    OFF_TABLE.with(|o| *o.borrow_mut() = OffTableRows::default());
    DEEP_ROWS.with(|o| *o.borrow_mut() = DeepRows::default());
}

/// P72b: the domain's own address law for this probe, checked against the byte
/// the machine is reading. Two independent claims:
///
/// - `hires_line(row) + x_pixel_to_column(x) == ($77:$76) + Y` — the domain
///   reaches the **same page byte** the zero-page pointer pair reaches, from the
///   row table and the column table it models itself;
/// - `page[that byte] & x_pixel_mask(x) == A` — and the bit it models as the nose
///   bit is the bit the `AND ($76),Y` just used.
///
/// Together they mean a caller handing the domain a `sabotage_domain::Screen` owes
/// it no pre-resolved answer: for a row the line table covers, the routine's only
/// screen dependency is the page. Since P73a the table covers every row the
/// routine can reach, so the check is total. Two side tallies ride along:
/// [`DeepRows`] for the deep rows (160..191, checked *and* tallied), and
/// [`OffTableRows`] for rows past the table, which the check cannot answer and
/// which natural play does not produce.
fn check_domain_address_law<B: Bus>(
    row: u8,
    x: u8,
    base: u16,
    col: u8,
    and_result: u8,
    bus: &mut B,
) {
    if !DOMAIN_CHECK.with(|d| d.get()) {
        return;
    }
    if usize::from(row) >= sabotage_domain::HIRES_ROWS {
        OFF_TABLE.with(|o| {
            let mut o = o.borrow_mut();
            o.calls += 1;
            let byte = bus.read(base + u16::from(col));
            o.byte_nonzero += u64::from(byte != 0);
            o.gate_lit += u64::from(and_result != 0);
            let entry = o.by_row.entry(row).or_insert((base, 0));
            assert_eq!(entry.0, base, "row {row} used two different line bases");
            entry.1 += 1;
        });
        return;
    }
    let addr = sabotage_domain::Screen::pixel_addr(row, u16::from(x));
    assert_eq!(
        addr,
        base + u16::from(col),
        "P72b: the domain's address law disagrees with ($77:$76),Y at row {row} x {x}"
    );
    let byte = bus.read(addr);
    assert_eq!(
        byte & sabotage_domain::rules::x_pixel_mask(u16::from(x)),
        and_result,
        "P72b: the domain's page byte + nose mask disagree with A after $5F70 \
         (row {row} x {x} addr {addr:#06x})"
    );
    DOMAIN_CHECKED.with(|c| c.set(c.get() + 1));
    if row >= DEEP_ROW_FLOOR {
        DEEP_ROWS.with(|d| {
            let mut d = d.borrow_mut();
            d.calls += 1;
            d.byte_nonzero += u64::from(byte != 0);
            d.gate_lit += u64::from(and_result != 0);
            let entry = d.by_row.entry(row).or_insert((base, 0));
            assert_eq!(
                entry.0, base,
                "deep row {row} used two different line bases"
            );
            entry.1 += 1;
        });
    }
}

/// Stamp the frame index for subsequent probe events.
pub fn set_frame(f: u64) {
    FRAME.with(|c| c.set(f));
}

/// Log one `$5F70` probe call. Runs **after** `AND ($76),Y`, so `A` is the
/// AND result and `Z` the gate flag; `X` is the probe x and `Y` the column,
/// exactly as `$5F68-$5F6A` left them.
pub fn probe_gate<B: Bus>(c: &Cpu, bus: &mut B) {
    if !ENABLED.with(|e| e.get()) {
        return;
    }
    let off = bus.read(0x78);
    debug_assert_eq!(off % 9, 0, "$78 must be a 9-byte shell record offset");
    let base = (u16::from(bus.read(0x77)) << 8) | u16::from(bus.read(0x76));
    let screen = bus.read(base + u16::from(c.y));
    let nose = bus.read(0x4FF6 + u16::from(c.x));
    // Hook fidelity: the accumulator the CPU holds must equal nose & screen.
    assert_eq!(
        c.a,
        nose & screen,
        "probe hook: A != nose & screen — the hook sits on the wrong instruction"
    );
    check_domain_address_law(bus.read(0x7f), c.x, base, c.y, c.a, bus);
    // Live = the rule's own candidate test at gate time: para scans on
    // old_status `$436E` ($6021), bomb on `$6B49 | $6B51` ($5FD1), flier
    // needs both `$4345` and `$4349` ($6895/$68A2).
    let para_live = (0..8u16).any(|i| bus.read(0x436D + i * 5 + 1) != 0);
    let bomb_live = (0..2u16).any(|i| bus.read(0x6B49 + i) | bus.read(0x6B51 + i) != 0);
    let flier_live =
        (0..4u16).any(|i| bus.read(0x4345 + i * 10) != 0 && bus.read(0x4345 + i * 10 + 4) != 0);
    LOG.with(|l| {
        l.borrow_mut().push(ShellProbeEvent {
            frame: FRAME.with(|f| f.get()),
            slot: off / 9,
            x: c.x,
            row: bus.read(0x7F),
            col: c.y,
            screen,
            nose,
            and_result: c.a,
            lit: c.a != 0,
            para_ran: false,
            para_hit: false,
            bomb_ran: false,
            bomb_hit: false,
            flier_ran: false,
            flier_hit: false,
            para_live,
            bomb_live,
            flier_live,
        })
    });
}

/// Record the para rule outcome (carry clear = clash) onto the last event.
pub fn note_para(c: &Cpu) {
    if !ENABLED.with(|e| e.get()) {
        return;
    }
    LOG.with(|l| {
        if let Some(ev) = l.borrow_mut().last_mut() {
            ev.para_ran = true;
            ev.para_hit = !c.c;
        }
    });
}

/// Record the bomb rule outcome (carry clear = clash) onto the last event.
pub fn note_bomb(c: &Cpu) {
    if !ENABLED.with(|e| e.get()) {
        return;
    }
    LOG.with(|l| {
        if let Some(ev) = l.borrow_mut().last_mut() {
            ev.bomb_ran = true;
            ev.bomb_hit = !c.c;
        }
    });
}

/// Record the flier rule outcome (carry clear = clash) onto the last event.
pub fn note_flier(c: &Cpu) {
    if !ENABLED.with(|e| e.get()) {
        return;
    }
    LOG.with(|l| {
        if let Some(ev) = l.borrow_mut().last_mut() {
            ev.flier_ran = true;
            ev.flier_hit = !c.c;
        }
    });
}

// ---- the forensic run ----

use std::collections::HashMap;

const FRAMES: u64 = 2_000;

/// The aggregate of one natural-play forensic run.
#[derive(Default)]
struct RunStats {
    frames: u64,
    /// `$5F70` probe calls (the gate itself, hit or miss).
    probe_calls: u64,
    /// Probes over a non-zero raw screen byte (the AND input was bright).
    screen_nonzero: u64,
    /// Probes whose AND result was non-zero — the gate opened.
    gate_lits: u64,
    para_ran: u64,
    para_hits: u64,
    bomb_ran: u64,
    bomb_hits: u64,
    flier_ran: u64,
    flier_hits: u64,
    /// Gate-lit events with a live target family on the board — the
    /// non-vacuity witness (the rules had targets they could find).
    lit_with_live_target: u64,
    /// Lit events split by which family was live (rule-candidate test) —
    /// the family weighting the ShellTails domain decision needs.
    lit_para_live: u64,
    lit_bomb_live: u64,
    lit_flier_live: u64,
    /// Probe calls (lit or not) with a live bomb on the board — separates
    /// "no live bomb while the gate lit" from "no live bomb ever".
    bomb_live_probes: u64,
}

/// One natural-play forensic run. `force_drops`: poke `$42D6` = 1 at every
/// frame boundary (max drop cadence — para/bomb pressure).
fn run_forensics(seed: u32, force_drops: bool) -> RunStats {
    clear();
    enable();
    let tape: HashMap<u64, _> = make_tape(FRAMES, seed);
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
            set_frame(frame);
            frame += 1;
            if frame > FRAMES {
                break;
            }
        }
        m.step();
        steps += 1;
    }
    let _ = steps;
    let log = LOG.with(|l| l.borrow().clone());
    RunStats {
        frames: frame.saturating_sub(1),
        probe_calls: log.len() as u64,
        screen_nonzero: log.iter().filter(|e| e.screen != 0).count() as u64,
        gate_lits: log.iter().filter(|e| e.lit).count() as u64,
        para_ran: log.iter().filter(|e| e.para_ran).count() as u64,
        para_hits: log.iter().filter(|e| e.para_hit).count() as u64,
        bomb_ran: log.iter().filter(|e| e.bomb_ran).count() as u64,
        bomb_hits: log.iter().filter(|e| e.bomb_hit).count() as u64,
        flier_ran: log.iter().filter(|e| e.flier_ran).count() as u64,
        flier_hits: log.iter().filter(|e| e.flier_hit).count() as u64,
        lit_with_live_target: log
            .iter()
            .filter(|e| e.lit && (e.para_live || e.bomb_live || e.flier_live))
            .count() as u64,
        lit_para_live: log.iter().filter(|e| e.lit && e.para_live).count() as u64,
        lit_bomb_live: log.iter().filter(|e| e.lit && e.bomb_live).count() as u64,
        lit_flier_live: log.iter().filter(|e| e.lit && e.flier_live).count() as u64,
        bomb_live_probes: log.iter().filter(|e| e.bomb_live).count() as u64,
    }
}

fn report(tag: &str, stats: &RunStats) {
    let log = LOG.with(|l| l.borrow().clone());
    assert_eq!(log.len() as u64, stats.probe_calls, "{tag}: log/call count");
    println!(
        "[{tag}] frames={} probe_calls={} screen_nonzero={} gate_lits={} para_ran={} para_hits={} bomb_ran={} bomb_hits={} flier_ran={} flier_hits={} lit_with_live_target={} lit_para_live={} lit_bomb_live={} lit_flier_live={} bomb_live_probes={}",
        stats.frames,
        stats.probe_calls,
        stats.screen_nonzero,
        stats.gate_lits,
        stats.para_ran,
        stats.para_hits,
        stats.bomb_ran,
        stats.bomb_hits,
        stats.flier_ran,
        stats.flier_hits,
        stats.lit_with_live_target,
        stats.lit_para_live,
        stats.lit_bomb_live,
        stats.lit_flier_live,
        stats.bomb_live_probes,
    );
    let lit_total = log.iter().filter(|e| e.lit).count();
    println!("[{tag}] lit_gate_total={lit_total} (dumping up to 200)");
    for (i, e) in log.iter().filter(|e| e.lit).take(200).enumerate() {
        println!(
            "[{tag}] LIT #{i}: frame={} slot={} x={} y={:#04x} col={:#04x} screen={:#04x} nose={:#04x} and={:#04x} para=({},{}) bomb=({},{}) flier=({},{}) live=({},{},{}) retired={}",
            e.frame,
            e.slot,
            e.x,
            e.row,
            e.col,
            e.screen,
            e.nose,
            e.and_result,
            e.para_ran,
            e.para_hit,
            e.bomb_ran,
            e.bomb_hit,
            e.flier_ran,
            e.flier_hit,
            e.para_live,
            e.bomb_live,
            e.flier_live,
            e.retired(),
        );
    }
    // Slot census of the probe traffic.
    let mut by_slot = [0u32; 8];
    for e in &log {
        by_slot[e.slot as usize] += 1;
    }
    let census: Vec<String> = by_slot
        .iter()
        .enumerate()
        .filter(|(_, c)| **c > 0)
        .map(|(s, c)| format!("slot{s}: {c}"))
        .collect();
    println!("[{tag}] probe slot census: {}", census.join(", "));
}

/// Seed 987654 baseline tape — the seed P65a pinned as the shrapnel gate's
/// zero-hit line. The shell readings (pinned by assertion below) show what
/// the `$5EAC` gate sees on the same line.
#[test]
fn natural_tape_probe_baseline() {
    let stats = run_forensics(987_654, false);
    report("baseline", &stats);
    assert!(
        stats.probe_calls > 0,
        "seed 987654 baseline: the probe never ran — the turret never fired"
    );
}

/// Seed 987654 with forced drop pressure (`$42D6` = 1 every frame).
#[test]
fn natural_tape_probe_forced_drops() {
    let stats = run_forensics(987_654, true);
    report("forcedrops", &stats);
    assert!(
        stats.probe_calls > 0,
        "seed 987654 forcedrops: the probe never ran — the turret never fired"
    );
}

/// The P68a verdict scan: eight natural-play seeds (2000 frames each, both
/// tape modes — the seeds P65a pinned) through the `$5F70` probe gate.
/// The pinned aggregate counts below ARE the verdict: if they move, either
/// the tape/machine RNG lines moved or the probe-gate semantics changed.
#[test]
fn the_shell_probe_gate_across_an_eight_seed_sweep() {
    let mut agg = RunStats::default();
    for seed in 0..8u32 {
        for force_drops in [false, true] {
            let stats = run_forensics(seed, force_drops);
            let mode = if force_drops {
                "forcedrops"
            } else {
                "baseline"
            };
            println!(
                "[sweep-seed] seed={seed} mode={mode} frames={} probe_calls={} screen_nonzero={} gate_lits={} para_ran={} para_hits={} bomb_ran={} bomb_hits={} flier_ran={} flier_hits={} lit_with_live_target={} lit_para_live={} lit_bomb_live={} lit_flier_live={} bomb_live_probes={}",
                stats.frames,
                stats.probe_calls,
                stats.screen_nonzero,
                stats.gate_lits,
                stats.para_ran,
                stats.para_hits,
                stats.bomb_ran,
                stats.bomb_hits,
                stats.flier_ran,
                stats.flier_hits,
                stats.lit_with_live_target,
                stats.lit_para_live,
                stats.lit_bomb_live,
                stats.lit_flier_live,
                stats.bomb_live_probes,
            );
            let log = LOG.with(|l| l.borrow().clone());
            for (i, e) in log.iter().enumerate() {
                if e.retired() {
                    println!(
                        "[sweep-hit] seed={seed} mode={mode} event#{i} frame={} slot={} x={} y={:#04x} col={:#04x} screen={:#04x} nose={:#04x} para=({},{}) bomb=({},{}) flier=({},{}) live=({},{},{})",
                        e.frame,
                        e.slot,
                        e.x,
                        e.row,
                        e.col,
                        e.screen,
                        e.nose,
                        e.para_ran,
                        e.para_hit,
                        e.bomb_ran,
                        e.bomb_hit,
                        e.flier_ran,
                        e.flier_hit,
                        e.para_live,
                        e.bomb_live,
                        e.flier_live,
                    );
                }
            }
            assert!(
                stats.probe_calls > 0,
                "seed {seed} {mode}: the probe never ran — the turret never fired, vacuous sweep"
            );
            assert!(
                stats.gate_lits > 0,
                "seed {seed} {mode}: the gate never opened — vacuous sweep"
            );
            assert!(
                stats.para_hits + stats.flier_hits > 0,
                "seed {seed} {mode}: no retirement at all — the sweep lost its subject"
            );
            agg.frames += stats.frames;
            agg.probe_calls += stats.probe_calls;
            agg.screen_nonzero += stats.screen_nonzero;
            agg.gate_lits += stats.gate_lits;
            agg.para_ran += stats.para_ran;
            agg.para_hits += stats.para_hits;
            agg.bomb_ran += stats.bomb_ran;
            agg.bomb_hits += stats.bomb_hits;
            agg.flier_ran += stats.flier_ran;
            agg.flier_hits += stats.flier_hits;
            agg.lit_with_live_target += stats.lit_with_live_target;
            agg.lit_para_live += stats.lit_para_live;
            agg.lit_bomb_live += stats.lit_bomb_live;
            agg.lit_flier_live += stats.lit_flier_live;
            agg.bomb_live_probes += stats.bomb_live_probes;
        }
    }
    println!(
        "[sweep/8-seeds] frames={} probe_calls={} screen_nonzero={} gate_lits={} para_ran={} para_hits={} bomb_ran={} bomb_hits={} flier_ran={} flier_hits={} lit_with_live_target={} lit_para_live={} lit_bomb_live={} lit_flier_live={} bomb_live_probes={}",
        agg.frames,
        agg.probe_calls,
        agg.screen_nonzero,
        agg.gate_lits,
        agg.para_ran,
        agg.para_hits,
        agg.bomb_ran,
        agg.bomb_hits,
        agg.flier_ran,
        agg.flier_hits,
        agg.lit_with_live_target,
        agg.lit_para_live,
        agg.lit_bomb_live,
        agg.lit_flier_live,
        agg.bomb_live_probes,
    );
    // P68a verdict — the pinned aggregate of the sixteen 2000-frame runs.
    // These numbers ARE the reachability claim: the `$5F70` gate opens in
    // natural play and the retirement tails run through it. If they move,
    // the tape/machine RNG lines moved or the gate semantics changed.
    assert_eq!(agg.probe_calls, 662_891, "total probe (gate) calls");
    assert_eq!(
        agg.screen_nonzero, 7_895,
        "probes over a bright screen byte"
    );
    assert_eq!(agg.gate_lits, 2_353, "gate-lit probe calls");
    assert_eq!(
        agg.lit_with_live_target, 2_084,
        "lit gates with a live family"
    );
    assert_eq!(
        agg.lit_para_live, 1_799,
        "lit gates with a live para candidate"
    );
    assert_eq!(
        agg.lit_flier_live, 1_615,
        "lit gates with a live flier candidate"
    );
    assert_eq!(agg.para_ran, 2_353, "para leg runs once per lit gate");
    assert_eq!(agg.para_hits, 258, "natural para clashes");
    assert_eq!(agg.bomb_ran, 2_095, "bomb leg runs after a para miss");
    assert_eq!(
        agg.bomb_hits, 0,
        "natural bomb clashes — the zero IS the finding"
    );
    assert_eq!(agg.flier_ran, 2_095, "flier leg runs after a bomb miss");
    assert_eq!(agg.flier_hits, 118, "natural flier clashes");
    assert_eq!(
        agg.lit_bomb_live, 0,
        "a bomb sat live at a lit gate — the bomb-family zero needs re-attribution"
    );
    assert_eq!(
        agg.bomb_live_probes, 0,
        "a bomb was live at all during shell flight — the bomb zero moves"
    );
}

/// P72b/P73a: the domain's own screen model, cross-checked against the live
/// machine on **every** `$5F70` call of the P68a sweep — the same sixteen
/// 2000-frame natural-play runs, the same 662,891 probe calls that verdict pins.
///
/// For every call, [`check_domain_address_law`] asserts two things the domain
/// answers by itself from a `sabotage_domain::Screen`:
///
/// 1. `hires_line($7F) + x_pixel_to_column(x) == ($77:$76) + Y` — the row table
///    copied out of RAM plus the column formula the domain models reach the
///    exact byte the machine's zero-page pointer pair reaches;
/// 2. `page[that byte] & x_pixel_mask(x) == A` — the nose bit the domain models
///    is the bit the `AND ($76),Y` just used.
///
/// Neither is a tautology of the hook: the hook reads `$76/$77/$4EDE,x/$4FF6,x`
/// off the bus and the domain recomputes them from its own tables. So for these
/// calls a caller that hands the routine a page owes it no pre-resolved answer,
/// which is what `sabotage_domain::update_shells_with_screen` exists to make
/// callers actually do.
///
/// P73a: P72b stopped at 647,597 and called the remaining 15,294 calls a
/// **160-row overrun** — natural play probing past the end of a 160-entry table.
/// That is refuted here: the table has 192 entries, the law holds on those calls
/// too, and the checked count is the whole 662,891 with nothing left over. The
/// shape P72b pinned survives as a **deep-row** reading (four rows, one fixed
/// in-page base each, 43 gate openings), and gains one more witness: each of
/// those bases *is* [`sabotage_domain::hires_line`] for its row, which is the
/// byte-level proof that they are table rows rather than stray RAM.
#[test]
fn the_domain_address_law_holds_for_every_probe_of_the_sweep() {
    enable_domain_check();
    let mut calls = 0u64;
    let mut checked = 0u64;
    let mut off_table = 0u64;
    let mut deep = DeepRows::default();
    for seed in 0..8u32 {
        for force_drops in [false, true] {
            let stats = run_forensics(seed, force_drops);
            let (run_checked, run_deep, run_off_table) = domain_check_counts();
            println!(
                "[p73a] seed={seed} mode={} probe_calls={} domain_checked={} deep_rows={} deep_lit={} off_table={}",
                if force_drops { "forcedrops" } else { "baseline" },
                stats.probe_calls,
                run_checked,
                run_deep.calls,
                run_deep.gate_lit,
                run_off_table,
            );
            calls += stats.probe_calls;
            checked += run_checked;
            off_table += run_off_table;
            deep.calls += run_deep.calls;
            deep.byte_nonzero += run_deep.byte_nonzero;
            deep.gate_lit += run_deep.gate_lit;
            for (row, (base, n)) in &run_deep.by_row {
                let entry = deep.by_row.entry(*row).or_insert((*base, 0));
                assert_eq!(
                    &entry.0, base,
                    "row {row} disagrees on its deep base across runs"
                );
                entry.1 += n;
            }
        }
    }
    let rows: Vec<u8> = deep.by_row.keys().copied().collect();
    let bases: Vec<String> = deep
        .by_row
        .values()
        .map(|(b, _)| format!("{b:#06x}"))
        .collect();
    println!(
        "[p73a/8-seeds] probe_calls={calls} domain_checked={checked} deep_rows={} deep_byte_nonzero={} deep_gate_lit={} rows={rows:?} bases={bases:?} off_table={off_table}",
        deep.calls, deep.byte_nonzero, deep.gate_lit
    );
    // Pinned: the sweep is the same traffic P68a pinned, and after P73a the
    // domain's address law covers all of it.
    assert_eq!(
        calls, 662_891,
        "same probe traffic as the P68a verdict sweep"
    );
    assert_eq!(
        checked, 662_891,
        "P73a: a 192-entry line table covers every natural probe call; P72b's 647,597 \
         was a shortfall invented by a 160-entry assumption"
    );
    assert_eq!(
        checked + off_table,
        calls,
        "every probe call is either covered by the line table or past it"
    );
    assert_eq!(
        off_table, 0,
        "natural play never indexes past the table, because $5FBB retires the shell at \
         y_hi >= $BE (190) and the table runs to row 191"
    );
    // The deep rows keep the shape P72b pinned — four rows, each with one stable
    // base, every base a line inside the page — under a corrected name.
    assert_eq!(
        rows,
        vec![160u8, 161, 162, 163],
        "which deep rows natural play actually probes"
    );
    assert_eq!(
        bases,
        vec!["0x2250", "0x2650", "0x2a50", "0x2e50"],
        "the base each deep row builds, in row order"
    );
    for (row, (base, _)) in &deep.by_row {
        assert!(
            (0x2000..0x4000).contains(base),
            "row {row} built a base outside the page: {base:#06x}"
        );
        assert_eq!(
            *base,
            sabotage_domain::hires_line(*row),
            "row {row}'s deep base is its own line-table entry, not stray RAM"
        );
    }
    assert_eq!(deep.calls, 15_294, "probe calls on the deep rows");
    assert_eq!(deep.byte_nonzero, 986, "deep probes over a bright byte");
    assert_eq!(
        deep.gate_lit, 43,
        "deep probes that opened the gate — shell retirements caused by a real page line \
         160+ rows down, which is why the visible field alone is not a sufficient feed"
    );
}

// ---- positive controls: the hooks must observe hits ----
//
// The controls replicate the P64 chain fixtures of `domain_shell_chain_tests`
// (`a_lit_probe_with_all_three_targets_retires_the_para_first`,
// `the_para_column_gate_miss_falls_through_to_the_bomb`,
// `the_bomb_window_gate_miss_falls_through_to_the_flier`,
// `a_lit_probe_without_targets_passes_through`) through **these** hooks.
// The fourth pins the separable reading itself: gate lit, all three legs ran
// and missed, shell stays live — the state a natural zero has to be told
// apart from "gate never lit".

const SHELL_BASE: u16 = 0x42f5;
const SHELL_STRIDE: u16 = 9;
const IS_STEERABLE: u16 = 0x60ad;
const GUN_ANGLE: u16 = 0x42ea;
const PARA_BASE: u16 = 0x436d;
const BOMB_BASE: u16 = 0x6b49;
const FLIER_BASE: u16 = 0x4345;
const SCORE_LO: u16 = 0x42eb;
const SCORE_HI: u16 = 0x42ec;
const RNG_HI: u16 = 0x42e4;
const RNG_LO: u16 = 0x42e5;
const SOUND_NUM: u16 = 0x6cd5;
const SOUND_CTR: u16 = 0x6cd6;
const SHRAP_HEAD: u16 = 0x5850;
const SHRAP_CURSOR: u16 = 0x52e5;
const HIRES_ROW_HI: u16 = 0x4d5e;
const HIRES_ROW_LO: u16 = 0x4e1e;
const XC_TO_BYTE: u16 = 0x4ede;
const XC_TO_PIXEL: u16 = 0x4ff6;
const FLIER_ADDRS: u16 = 0x641f;
const FLIER_BMP_OFF: u16 = 0x6418;

/// Runs the full `$5EAC` routine to its sentinel — the chain tests'
/// `run_routine` pattern (sentinel `$02FF` at `$01FE`, RTL lands at `$0300`).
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

/// The P64 fixture shell: slot 0 rising (0x10, 0x30), stored vector
/// dx=0 / dy=$0100 — step k ends at x_hi 16, y_hi 0x30 - k (column 3,
/// mask bit 4); slots 1-7 zeroed.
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

/// Clears the three target boards and every register the tails touch.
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
    for addr in SHRAP_HEAD..SHRAP_HEAD + 14 * 12 {
        m.poke(addr, 0);
    }
    m.poke(IS_STEERABLE, 0);
    m.poke(GUN_ANGLE, 0);
    m.poke(SCORE_LO, 0);
    m.poke(SCORE_HI, 0);
    m.poke(RNG_HI, 0);
    m.poke(RNG_LO, 0);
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

/// The chain fixture's `bomb(old_status, old_x_lo, old_x_hi, old_y)`: field
/// stride 2, slot stride 1, current fields mirroring the old ones.
fn seed_bomb(m: &mut SemanticMachine, slot: u16, status: u8, x_lo: u8, x_hi: u8, old_y: u8) {
    let base = BOMB_BASE + slot;
    m.poke(base, status);
    m.poke(base + 2, x_lo);
    m.poke(base + 4, x_hi);
    m.poke(base + 6, old_y);
    m.poke(base + 8, status);
    m.poke(base + 10, x_lo);
    m.poke(base + 12, x_hi);
    m.poke(base + 14, old_y);
}

/// The chain fixture's `flier(old_status, old_y, old_x_column, status)`
/// with `old_x_pixel = old_x_column % 7`.
fn seed_flier(m: &mut SemanticMachine, slot: u16, old_status: u8, old_y: u8, col: u8, status: u8) {
    let base = FLIER_BASE + slot * 10;
    m.poke(base, old_status);
    m.poke(base + 1, old_y);
    m.poke(base + 2, col);
    m.poke(base + 3, col % 7);
    m.poke(base + 4, status);
}

/// The P13 window trick of the chain fixture `flier_pokes: &[(0, 8, 4)]`:
/// resolve slot 0's sprite window from the machine's own tables and poke.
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

/// Lights one HIRES pixel through the machine's own tables — the chain
/// tests' `lit_pixels` convention (x = screen pixel column 0..279).
fn light_pixel(m: &mut SemanticMachine, x: u8, y: u8) {
    let base = (u16::from(m.peek(HIRES_ROW_HI + u16::from(y))) << 8)
        | u16::from(m.peek(HIRES_ROW_LO + u16::from(y)));
    let addr = base + u16::from(m.peek(XC_TO_BYTE + u16::from(x)));
    let mask = m.peek(XC_TO_PIXEL + u16::from(x));
    m.poke(addr, m.peek(addr) | mask);
}

/// The trio the P64 fixtures share: all three clash at step 4 (y $2c).
fn seed_trio_at_step_four(m: &mut SemanticMachine) {
    seed_para(m, 0, 1, 3, 0x2a);
    seed_bomb(m, 0, 1, 0, 3, 0x2b);
    seed_flier(m, 0, 4, 0x2a, 3, 4);
    // old_x_pixel = old_x_column % 7 = 3, the chain fixture's flier().
    poke_flier_window(m, 4, 3, 8, 4);
}

fn assert_probe_shape(e: &ShellProbeEvent, slot: u8, x: u8, row: u8) {
    assert_eq!((e.slot, e.x, e.row), (slot, x, row), "probe geometry");
    assert_ne!(e.and_result, 0, "a recorded hit event must be a lit gate");
    assert_eq!(
        e.and_result,
        e.nose & e.screen,
        "hook AND must equal nose & screen"
    );
    assert_ne!(e.screen, 0, "a lit gate means a bright screen byte");
}

#[test]
fn positive_control_para_hit_is_observed() {
    clear();
    enable();
    let mut m = SemanticMachine::new();
    seed_rising_shell_slot0(&mut m);
    seed_boards_and_registers(&mut m);
    seed_trio_at_step_four(&mut m);
    light_pixel(&mut m, 16, 0x2c);
    run_update_shells(&mut m);

    let log = LOG.with(|l| l.borrow().clone());
    let hit = log
        .iter()
        .find(|e| e.para_hit)
        .expect("positive control: para hit NOT observed — note_para hook broken");
    assert_probe_shape(hit, 0, 16, 0x2c);
    assert!(
        hit.para_ran,
        "para hit recorded without the para leg running"
    );
    assert!(
        !hit.bomb_ran,
        "bomb leg ran after a para hit (ROM BCC $5F7D)"
    );
    assert!(!hit.flier_ran, "flier leg ran after a para hit");
    assert!(hit.retired());
    assert!(
        hit.para_live && hit.bomb_live && hit.flier_live,
        "the trio was live on the board at gate time"
    );
    // Machine witnesses, mirroring the chain fixture: shell retired at its
    // entry position, chute stripped (status $FF), bomb/flier untouched.
    assert_eq!(m.peek(SHELL_BASE), 0, "shell must retire on a para clash");
    assert_eq!(m.peek(SHELL_BASE + 3), 0x30, "write-back skipped");
    assert_eq!(m.peek(PARA_BASE), 0xff);
    assert_eq!(m.peek(PARA_BASE + 1), 1);
    assert_eq!(m.peek(BOMB_BASE + 8), 1);
    assert_eq!(m.peek(FLIER_BASE + 4), 4);
    assert_eq!((m.peek(SCORE_LO), m.peek(SCORE_HI)), (0, 0));
    assert_eq!((m.peek(SOUND_NUM), m.peek(SOUND_CTR)), (3, 0));
    // Steps 1-3 probed dark rows 2f/2e/2d, step 4 lit: four events total.
    assert_eq!(log.len(), 4, "one probe per flight step");
    assert_eq!(log.iter().filter(|e| e.lit).count(), 1);
    println!(
        "[positive-control/para] probe_calls={} lit slot={} x={} y={:#04x} screen={:#04x} nose={:#04x} and={:#04x}",
        log.len(),
        hit.slot,
        hit.x,
        hit.row,
        hit.screen,
        hit.nose,
        hit.and_result
    );
}

#[test]
fn positive_control_bomb_hit_is_observed() {
    clear();
    enable();
    let mut m = SemanticMachine::new();
    seed_rising_shell_slot0(&mut m);
    seed_boards_and_registers(&mut m);
    seed_trio_at_step_four(&mut m);
    // The chain fixture's fall-through: para column 5 misses the $6026
    // column gate, the bomb (dy 1) then clashes.
    m.poke(PARA_BASE + 2, 5);
    light_pixel(&mut m, 16, 0x2c);
    run_update_shells(&mut m);

    let log = LOG.with(|l| l.borrow().clone());
    let hit = log
        .iter()
        .find(|e| e.bomb_hit)
        .expect("positive control: bomb hit NOT observed — note_bomb hook broken");
    assert_probe_shape(hit, 0, 16, 0x2c);
    assert!(
        hit.para_ran && !hit.para_hit,
        "para leg must run and miss first"
    );
    assert!(hit.bomb_ran);
    assert!(
        !hit.flier_ran,
        "flier leg ran after a bomb hit (ROM BCC $5F82)"
    );
    assert!(hit.retired());
    assert_eq!(m.peek(SHELL_BASE), 0, "shell must retire on a bomb clash");
    assert_eq!(m.peek(PARA_BASE), 1, "para missed and stays live");
    assert_eq!(m.peek(BOMB_BASE + 8), 0, "bomb retired");
    assert_eq!(m.peek(FLIER_BASE + 4), 4);
    assert_eq!(
        m.peek(SCORE_LO),
        0x19,
        "bomb tail scores LDA #$19 with SED: BCD +$19 (decimal 19), not +25"
    );
    assert_eq!((m.peek(SOUND_NUM), m.peek(SOUND_CTR)), (6, 0));
    println!(
        "[positive-control/bomb] probe_calls={} lit slot={} para_miss bomb_hit screen={:#04x} nose={:#04x}",
        log.len(),
        hit.slot,
        hit.screen,
        hit.nose
    );
}

#[test]
fn positive_control_flier_hit_is_observed() {
    clear();
    enable();
    let mut m = SemanticMachine::new();
    seed_rising_shell_slot0(&mut m);
    seed_boards_and_registers(&mut m);
    // The chain fixture's second fall-through: empty para board, the bomb
    // 12 rows below the shell (outside the 4-row window), the flier clash
    // lives in the P13 window poke.
    seed_bomb(&mut m, 0, 1, 0, 3, 0x20);
    seed_flier(&mut m, 0, 4, 0x2a, 3, 4);
    poke_flier_window(&mut m, 4, 3, 8, 4);
    light_pixel(&mut m, 16, 0x2c);
    run_update_shells(&mut m);

    let log = LOG.with(|l| l.borrow().clone());
    let hit = log
        .iter()
        .find(|e| e.flier_hit)
        .expect("positive control: flier hit NOT observed — note_flier hook broken");
    assert_probe_shape(hit, 0, 16, 0x2c);
    assert!(hit.para_ran && !hit.para_hit, "para leg ran and missed");
    assert!(hit.bomb_ran && !hit.bomb_hit, "bomb leg ran and missed");
    assert!(hit.flier_ran);
    assert!(hit.retired());
    assert!(!hit.para_live, "para board was empty");
    assert!(
        hit.bomb_live && hit.flier_live,
        "bomb/flier were live at gate time"
    );
    assert_eq!(m.peek(SHELL_BASE), 0, "shell must retire on a flier clash");
    assert_eq!(m.peek(BOMB_BASE + 8), 1);
    assert_eq!(m.peek(FLIER_BASE + 4), 0, "flier retired");
    assert_eq!(m.peek(SCORE_LO), 5, "flier add 5");
    assert_eq!((m.peek(SOUND_NUM), m.peek(SOUND_CTR)), (8, 0));
    println!(
        "[positive-control/flier] probe_calls={} lit slot={} flier_hit screen={:#04x} nose={:#04x}",
        log.len(),
        hit.slot,
        hit.screen,
        hit.nose
    );
}

#[test]
fn positive_control_lit_gate_without_targets_retires_nobody() {
    clear();
    enable();
    let mut m = SemanticMachine::new();
    seed_rising_shell_slot0(&mut m);
    seed_boards_and_registers(&mut m);
    // Two lit rows (steps 4 and 5), empty target boards: the gate opens
    // twice, all three legs run and miss, the shell flies the full 12-step
    // budget and writes back.
    light_pixel(&mut m, 16, 0x2c);
    light_pixel(&mut m, 16, 0x2b);
    run_update_shells(&mut m);

    let log = LOG.with(|l| l.borrow().clone());
    let lits: Vec<&ShellProbeEvent> = log.iter().filter(|e| e.lit).collect();
    assert_eq!(lits.len(), 2, "both lit rows must be observed");
    for e in &lits {
        assert!(
            e.para_ran && e.bomb_ran && e.flier_ran,
            "a lit gate must run all three legs when they miss"
        );
        assert!(!(e.para_hit || e.bomb_hit || e.flier_hit));
        assert!(!e.retired());
        assert!(
            !(e.para_live || e.bomb_live || e.flier_live),
            "the boards were empty — the miss is non-vacuous only vs the gate"
        );
    }
    assert_eq!(lits[0].row, 0x2c);
    assert_eq!(lits[1].row, 0x2b);
    assert_eq!(log.len(), 12, "the full 12-step budget probes");
    // The shell survives: active stays 1, position written back at 0x24.
    assert_eq!(m.peek(SHELL_BASE), 1);
    assert_eq!(m.peek(SHELL_BASE + 3), 0x24);
    println!(
        "[positive-control/lit-no-targets] probe_calls={} lit=2 legs_all_ran legs_hit=0 retired=0",
        log.len()
    );
}
