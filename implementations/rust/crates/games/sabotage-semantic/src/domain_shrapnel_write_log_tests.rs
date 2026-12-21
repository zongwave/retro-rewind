//! P287c: **Plan B foundation — a per-write log of the shrapnel record block.**
//!
//! The ① line's two residual blind spots are both limits of *diff-shaped*
//! observation, not of the machine: a same-speed rewrite stores a byte its own
//! previous value, so a before/after diff never sees it move, and a frame that
//! lands two adds on one slot shows one net footprint, not two strokes. 【P286a】
//! named the first ("写指纹是物理指纹…同速重写对指纹不可见"), 【P286b】 measured
//! the second's shape (13 event-only writes, "只见 vel 未变不见 add 笔数"), and
//! 【P286d】 put the fingerprint chain's same-frame blind spot on the record.
//!
//! This module changes the instrument, not the claim. It rides the board the
//! census rides — instruction by instruction, fused layer defused — and watches
//! the twenty-six record stores — nineteen `STA $58xx,X` and seven RMW
//! (`ASL`/`INC`/`DEC`) — that `add_shrapnel` and `update_shrapnel` own (extracted
//! line-for-line from `DISASSEMBLY.md`). Before
//! each watched store it reads the byte, steps, and reads it again, so **every
//! store execution lands in the log with its own before/after**, whether or not
//! the value moved. A same-speed rewrite is no longer invisible: it is a logged
//! entry with `before == after`. Two adds in one frame are two logged strokes,
//! each carrying the pc that ran it.
//!
//! The site table carries the census's own completeness discipline: at every
//! frame boundary the block is diffed, and **every byte that moved must have been
//! written by a watched site during that frame**. A store the table forgot shows
//! up as an unclaimed change and fails the ride, so the table cannot quietly
//! under-count the way a diff silently under-counts a same-speed rewrite.
//!
//! ## What this does not yet prove
//!
//! Not yet the ① world's own readings — the thirteen rewrites' add counts and
//! the f10,132 double-add attribution live in the 【P285g】/【P286b】 ride, and
//! reproducing them here is the next batch (P287d). This batch stands the
//! instrument up on natural play and shows it counts strokes, not changes.

use crate::domain_opening_tests::{booted_machine_seeded, domain_opening_seeded};
use crate::domain_survival_bot_tests::{decide, BotHistory, BotView, Latch, RIDE_HIGH_SCORE};
use crate::domain_tick_frame_tests::tick_on_record;
use crate::{SemanticMachine, KEYLOOP, MAIN};
use std::collections::HashSet;

/// One watched record store: the `STA $58xx,X` site, its field base, and the
/// routine that owns it. `abs,X` with X = the fragment slot, so the target is
/// `abs + X` — structure-of-arrays, each field a fourteen-byte run.
pub(crate) struct ShrapnelSite {
    pub(crate) pc: u16,
    pub(crate) abs: u16,
    pub(crate) field: &'static str,
    pub(crate) routine: &'static str,
}

const fn site(pc: u16, abs: u16, field: &'static str, routine: &'static str) -> ShrapnelSite {
    ShrapnelSite {
        pc,
        abs,
        field,
        routine,
    }
}

/// `add_shrapnel` ($510E-$526B) and `update_shrapnel` ($52EE-$541F): every
/// `STA $58xx,X` record store either routine runs, in address order. `init_game`'s
/// boot-time clear ($5D21+) is deliberately absent — the blind spots are runtime
/// strokes, and a cold clear is measured by the census's init sites, not here.
pub(crate) const SITES: &[ShrapnelSite] = &[
    // add_shrapnel ($510E-$526B): every record store, STA and RMW alike.
    site(0x51A0, 0x5896, "status", "add"),
    site(0x51AA, 0x586C, "xvel", "add"),
    site(0x51BB, 0x5888, "yvel", "add"),
    site(0x51C5, 0x5888, "yvel", "add"),
    site(0x51C8, 0x586C, "xvel", "add"),
    site(0x51CE, 0x585E, "xhi", "add"),
    site(0x51EB, 0x586C, "xvel", "add"),
    site(0x51F8, 0x585E, "xhi", "add"),
    site(0x5202, 0x5850, "xlo", "add"),
    site(0x521E, 0x5888, "yvel", "add"),
    site(0x5226, 0x587A, "y", "add"),
    site(0x5230, 0x586C, "xvel", "add"),
    site(0x523A, 0x5888, "yvel", "add"),
    site(0x5257, 0x58A4, "color", "add"),
    // update_shrapnel ($52EE-$541F): the per-frame move/erase pass, STA and RMW alike.
    site(0x5378, 0x58EA, "old_color", "update"),
    site(0x537E, 0x58B2, "old_xlo", "update"),
    site(0x5384, 0x58C0, "old_xhi", "update"),
    site(0x538A, 0x58CE, "old_y", "update"),
    site(0x5390, 0x58DC, "old_status", "update"),
    site(0x53A1, 0x585E, "xhi", "update"),
    site(0x53AD, 0x585E, "xhi", "update"),
    site(0x53B0, 0x5850, "xlo", "update"),
    site(0x53C6, 0x5888, "yvel", "update"),
    site(0x53C9, 0x5888, "yvel", "update"),
    site(0x53DD, 0x587A, "y", "update"),
    site(0x53F6, 0x5896, "status", "update"),
];

/// The twelve record fields, base address first, each a fourteen-byte run. The
/// block is `$5850..=$58F7`; a changed byte's address keys back to `(slot, field)`
/// through this table.
const FIELD_BASES: &[(u16, &str)] = &[
    (0x5850, "xlo"),
    (0x585E, "xhi"),
    (0x586C, "xvel"),
    (0x587A, "y"),
    (0x5888, "yvel"),
    (0x5896, "status"),
    (0x58A4, "color"),
    (0x58B2, "old_xlo"),
    (0x58C0, "old_xhi"),
    (0x58CE, "old_y"),
    (0x58DC, "old_status"),
    (0x58EA, "old_color"),
];

const SHR_LO: u16 = 0x5850;
const SHR_HI: u16 = 0x58F8;

/// `pc -> site index`, one array read per instruction (the census's shape).
pub(crate) fn site_table() -> Vec<i16> {
    let mut table = vec![-1i16; 0x10000];
    for (i, s) in SITES.iter().enumerate() {
        table[s.pc as usize] = i as i16;
    }
    table
}

/// One logged store execution. `before == after` is the same-speed rewrite a diff
/// cannot see; `pc` is the instruction that ran the store, so two adds in one
/// frame stay two entries with two pcs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ShrapnelWrite {
    pub(crate) frame: u32,
    pub(crate) step: u64,
    pub(crate) pc: u16,
    pub(crate) field: &'static str,
    pub(crate) routine: &'static str,
    pub(crate) slot: usize,
    pub(crate) target: u16,
    pub(crate) before: u8,
    pub(crate) after: u8,
}

/// The record block as it stands, for the frame-boundary diff.
fn block_of(m: &SemanticMachine) -> Vec<u8> {
    m.ram()[SHR_LO as usize..SHR_HI as usize].to_vec()
}

/// Step one instruction at a time until `stop`, logging every watched store.
/// Returns the stopping pc. `before`/`after` are read across the step, so a
/// store that lands its own previous value is still an entry.
fn step_logged(
    m: &mut SemanticMachine,
    table: &[i16],
    log: &mut Vec<ShrapnelWrite>,
    frame: u32,
    stop: impl Fn(u16, u64) -> bool,
) -> u16 {
    let mut steps = 0u64;
    let pc = loop {
        let pc = m.cpu.pc;
        if stop(pc, steps) {
            break pc;
        }
        let idx = table[pc as usize];
        if idx >= 0 {
            let s = &SITES[idx as usize];
            let slot = m.cpu.x as usize;
            let target = s.abs.wrapping_add(m.cpu.x as u16);
            let before = m.ram()[target as usize];
            m.step();
            let after = m.ram()[target as usize];
            log.push(ShrapnelWrite {
                frame,
                step: steps,
                pc,
                field: s.field,
                routine: s.routine,
                slot,
                target,
                before,
                after,
            });
        } else {
            m.step();
        }
        steps += 1;
        assert!(
            steps < 4_000_000,
            "frame {frame}: no frame boundary in 4M steps"
        );
    };
    pc
}

/// What one natural-play ride's write log saw.
struct WriteLog {
    writes: Vec<ShrapnelWrite>,
    frames: u32,
    /// Bytes that moved at a frame boundary with no watched store claiming them —
    /// must stay zero, or the site table under-counts.
    unclaimed: usize,
}

/// Ride natural play (the census's own policy and latch) with the fused layer
/// defused, logging every shrapnel record store. Stops at the key loop (the life
/// ended) or at `cap` frames.
fn write_log_ride(seed: u16, cap: u32) -> WriteLog {
    let mut m = booted_machine_seeded(RIDE_HIGH_SCORE, seed);
    let attract = m.domain_snapshot();
    m.key_down(0xd9);
    assert_eq!(
        m.run_frame(400_000),
        MAIN,
        "seed {seed:#06x}: the steer key should open a game"
    );
    m.key_up();
    let mut game = domain_opening_seeded(attract.high_score, seed);
    let mut latch = Latch::new(0x59);
    let mut history = BotHistory::default();
    let table = site_table();
    let mut writes: Vec<ShrapnelWrite> = Vec::new();
    let mut previous = block_of(&m);
    let mut unclaimed = 0usize;
    let mut frames = 0u32;
    m.defuse_routines(true);
    for frame in 0..cap {
        let domain_view = BotView::from_snapshot(game.snapshot());
        let machine_view = BotView::from_snapshot(&m.domain_snapshot());
        assert_eq!(
            domain_view, machine_view,
            "seed {seed:#06x} frame {frame}: the readers diverged"
        );
        if let Some(key) = decide(&domain_view, &mut history, latch.frame) {
            m.key_down(key);
            latch.issue(key);
        }
        assert_eq!(
            m.device_readings(),
            latch.input(),
            "seed {seed:#06x} frame {frame}: the device ports diverged"
        );
        tick_on_record(&mut game, latch.input());
        latch.advance();
        let mark = writes.len();
        let pc = step_logged(&mut m, &table, &mut writes, frame, |pc, steps| {
            steps > 0 && (pc == MAIN || pc == KEYLOOP)
        });
        frames = frame + 1;
        // Completeness: every byte that moved this frame must be a logged target.
        let now = block_of(&m);
        let mut claimed: HashSet<u16> = HashSet::new();
        for w in &writes[mark..] {
            claimed.insert(w.target);
        }
        for (i, (n, p)) in now.iter().zip(previous.iter()).enumerate() {
            if n != p && !claimed.contains(&(SHR_LO + i as u16)) {
                unclaimed += 1;
                assert!(
                    unclaimed <= 5,
                    "seed {seed:#06x} frame {frame}: ${:04X} moved with no watched site claiming it",
                    SHR_LO + i as u16
                );
            }
        }
        previous = now;
        if pc != MAIN {
            break;
        }
    }
    WriteLog {
        writes,
        frames,
        unclaimed,
    }
}

/// The instrument, on natural play: it counts strokes, not changes. The same-speed
/// rewrite is the headline — entries with `before == after` are exactly the writes
/// a diff-shaped instrument cannot see, and this log holds them.
#[test]
#[ignore = "full defused ride; run with --ignored, ~seconds"]
fn the_write_log_counts_strokes_and_holds_the_same_speed_rewrites_a_diff_cannot_see() {
    let log = write_log_ride(0x1234, 10_500);
    assert_eq!(
        log.unclaimed, 0,
        "every moved record byte must have a named store"
    );
    assert!(
        !log.writes.is_empty(),
        "the ride logged no record stores at all"
    );

    for w in &log.writes {
        assert!(w.slot < 14, "slot {} out of range", w.slot);
        assert!(
            (SHR_LO..SHR_HI).contains(&w.target),
            "target ${:04X} outside the record block",
            w.target
        );
        let base = w.target - w.slot as u16;
        assert!(
            FIELD_BASES.iter().any(|(b, f)| *b == base && *f == w.field),
            "field {} does not sit at base ${:04X}",
            w.field,
            base
        );
    }

    let same_value = log.writes.iter().filter(|w| w.before == w.after).count();
    let moved = log.writes.len() - same_value;
    let add_strokes = log.writes.iter().filter(|w| w.routine == "add").count();
    let update_strokes = log.writes.len() - add_strokes;
    let multi_write_frames = {
        let mut by_frame_slot: HashSet<(u32, usize, &'static str)> = HashSet::new();
        let mut dup = HashSet::new();
        for w in &log.writes {
            if !by_frame_slot.insert((w.frame, w.slot, w.field)) {
                dup.insert(w.frame);
            }
        }
        dup.len()
    };

    println!(
        "P287c 逐写日志（seed 0x1234，natural play，{} 帧）：记录 store {} 笔＝add {}＋update {}；\
         ★同值重写 {} 笔（before==after，差分仪器永远看不见的就是这些）、改动 {} 笔；\n\
         同一帧同槽同字段多写的帧 {} 个（同帧多 add 的原语：一笔一 pc 各留案）；未认领变动 {}",
        log.frames,
        log.writes.len(),
        add_strokes,
        update_strokes,
        same_value,
        moved,
        multi_write_frames,
        log.unclaimed
    );

    // The instrument must hold at least one stroke a diff could not see; on natural
    // play the update pass re-stores status/old_* every active frame, so this is not
    // a knife-edge. If a future seed stops producing them, the claim moves to the
    // ① world's own thirteen (P287d), not away from "strokes, not changes".
    assert!(
        same_value > 0,
        "the ride logged no same-value store — the blind-spot demonstration is empty"
    );
}
