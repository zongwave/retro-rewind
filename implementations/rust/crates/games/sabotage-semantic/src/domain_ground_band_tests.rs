//! P77m-alpha: naming the writer that animates the ground band.
//!
//! The page-long sweep (`domain_page_long_sweep_tests`) leaves ground-band
//! residuals that the domain never wrote: one byte marching through a fixed
//! cell, one bit at a time (`1C -> 0E -> 07 -> 03 -> 01 -> 00`, then
//! `00 -> 40 -> 60 -> 70 -> 38 -> 1C -> 11`). Those frames show a page the
//! domain has no writer for, so the byte is a **machine-side writer the domain
//! does not model**. This module names it and pins the naming.
//!
//! The verdict, in the order the tests below prove it:
//!
//! - In those frames the **whole** HIRES page changes only through one machine
//!   step, and that step is entered at `$58F8` (`check_sabotage`). Nothing else
//!   on the page moves at all.
//! - The step's page diff is reproduced byte-for-byte by **two calls to
//!   `$5A6B` (`draw_walking_para`)** — one at the walker's old coordinates
//!   (the erase pass), one at its new coordinates (the draw pass). Jumping
//!   straight into `$5A6B` twice, with nothing else running, is sufficient:
//!   that is the writer.
//! - Its geometry is the walker's zero page: rows `$5B2B .. $5B2B+5`, columns
//!   `$5B29` and `$5B29+1` — 6 rows x **2 adjacent page columns** = the 12
//!   `STA ($76),Y` stores of `$5A99..$5B23`, addressed through the ROM's own
//!   `$4D5E`/`$4E1E` row tables.
//! - Its art is the ROM table at `$5B64..$5BBB` (7 twelve-byte frames), reached
//!   through the pointer table `$5B4A + 2 * $5B2A`; `$5B2A` is the animation
//!   index, and it counts **down** while the walker moves left. The "bit
//!   shift" is that table marching across a fixed byte: the only shift the
//!   routine performs is `ASL A` on `$5B2A`, scaling the table index — it
//!   never shifts a pixel, and `$5A6B..$5B25` holds no `LSR`/`ASR` at all.
//! - Frame 0 of that table has `08 3E 5D 1C 14 22` in its left column —
//!   byte-identical to the para body mask of `$4BCB`/`$4C32` — so that
//!   six-byte fingerprint on its own does **not** tell the para drawer and the
//!   walking trooper apart. The second column does.

use crate::domain_tick_frame_tests::{boot_quiet_game, quiet_input};
use crate::{SemanticMachine, MAIN};
use sabotage_domain::{tick_with_screen, DomainSnapshot, PageFrame, Screen};
use std::collections::BTreeMap;

/// HIRES page window.
const PAGE: usize = 0x2000;
const PAGE_LEN: usize = 0x2000;
const RNG_LO: u16 = 0x42e4;
const RNG_HI: u16 = 0x42e5;

/// `$58F8 check_sabotage` — the frame's only ground-band writer, because the
/// drawer is only ever reached through its two `JSR $5A6B` sites (`$59F9`,
/// `$5A67`).
const CHECK_SABOTAGE: u16 = 0x58f8;
/// `$5A6B draw_walking_para` — the drawer itself.
const DRAW_WALKING_PARA: u16 = 0x5a6b;
const PARA_HORIZ_MVMT: u16 = 0x5b26;
const WALK_FLAG: u16 = 0x5b27;
const SABOTAGE_SIDE: u16 = 0x5b28;
const PARWALK_X_HI: u16 = 0x5b29;
const PARWALK_X_LO: u16 = 0x5b2a;
const PARWALK_Y: u16 = 0x5b2b;
const PARA_EXTRA_DROP: u16 = 0x5b2d;
/// The animation pointer table: 7 entries, `$5B64 + 12 * index`.
const PARA_ADDRS: u16 = 0x5b4a;
/// The walking-trooper art: 7 frames x 12 bytes.
const TROOPER_ART: u16 = 0x5b64;
/// The six bytes `$4BCB`/`$4C32` paint down **one** page column.
const PARA_BODY_MASK: [u8; 6] = [0x08, 0x3e, 0x5d, 0x1c, 0x14, 0x22];

/// One page byte change: address, value before, value after.
type Cell = (u16, u8, u8);
/// Page changes of one writing step: its 1-based index in the frame, the pc the
/// step was entered at, and the cells it changed.
type StepWrites = (u64, u16, Vec<Cell>);
/// The drawer's coordinates: `($5B29 x_hi, $5B2B y, $5B2A animation index)`.
type Placement = (u8, u8, u8);

/// One frame's witness: what the machine did, and the two placements that
/// explain it.
pub(crate) struct Witness {
    pub(crate) seed: u32,
    pub(crate) frame: u32,
    /// `$5B26 | $5B2D` at frame entry: non-zero means `check_sabotage` goes
    /// straight to its `$59F9 JSR $5A6B` erase, zero means it reseats the
    /// walker first.
    pub(crate) mover: u8,
    /// Coordinates the machine itself holds when the frame starts.
    pub(crate) entry: Placement,
    pub(crate) erase: Placement,
    pub(crate) draw: Placement,
    /// How many distinct page cells the two bands cover together.
    band_cells: usize,
    /// The frame's entire page diff, in address order.
    diff: Vec<Cell>,
}

/// The seven walking-trooper frames as the ROM holds them at `$5B64..$5BBB`.
fn trooper_frames() -> [[u8; 12]; 7] {
    [
        [
            0x08, 0x00, 0x3e, 0x00, 0x5d, 0x00, 0x1c, 0x00, 0x14, 0x00, 0x22, 0x00,
        ],
        [
            0x10, 0x00, 0x7c, 0x00, 0x3a, 0x01, 0x38, 0x00, 0x28, 0x00, 0x48, 0x00,
        ],
        [
            0x20, 0x00, 0x78, 0x01, 0x74, 0x02, 0x70, 0x00, 0x50, 0x00, 0x48, 0x00,
        ],
        [
            0x40, 0x00, 0x70, 0x03, 0x68, 0x05, 0x60, 0x01, 0x20, 0x01, 0x20, 0x02,
        ],
        [
            0x00, 0x01, 0x60, 0x07, 0x50, 0x0b, 0x40, 0x03, 0x40, 0x02, 0x20, 0x02,
        ],
        [
            0x00, 0x02, 0x40, 0x0f, 0x20, 0x17, 0x00, 0x07, 0x00, 0x05, 0x00, 0x09,
        ],
        [
            0x00, 0x04, 0x00, 0x1f, 0x40, 0x2e, 0x00, 0x0e, 0x00, 0x0a, 0x00, 0x11,
        ],
    ]
}

/// The row base the ROM itself uses: the `$4D5E`/`$4E1E` byte tables, indexed by
/// a byte row register.
fn line(m: &SemanticMachine, row: u8) -> u16 {
    let hi = u16::from(m.peek(0x4d5e + u16::from(row)));
    let lo = u16::from(m.peek(0x4e1e + u16::from(row)));
    (hi << 8) | lo
}

/// Which `(row, column)` a page address belongs to, by the same row tables.
fn decode(m: &SemanticMachine, addr: u16) -> (u16, usize) {
    for row in 0..192u16 {
        let base = line(m, row as u8);
        if addr >= base && addr - base < 40 {
            return (row, usize::from(addr - base));
        }
    }
    (u16::MAX, usize::MAX)
}

/// The 12 art bytes the drawer fetches for one animation index, read through the
/// machine's own `$5B4A` pointer table.
fn art(m: &SemanticMachine, index: u8) -> Vec<u8> {
    let slot = PARA_ADDRS + u16::from(index) * 2;
    let lo = u16::from(m.peek(slot));
    let hi = u16::from(m.peek(slot + 1));
    (0..12).map(|i| m.peek(((hi << 8) | lo) + i)).collect()
}

/// The 12 page addresses one placement draws into: 6 rows x 2 adjacent columns.
fn band(m: &SemanticMachine, p: Placement) -> Vec<u16> {
    (0..6u16)
        .flat_map(|k| {
            let base = usize::from(line(m, p.1.wrapping_add(k as u8)));
            [base, base + 1].map(|c| (c + usize::from(p.0)) as u16)
        })
        .collect()
}

pub(crate) fn page_of(m: &SemanticMachine) -> Vec<u8> {
    m.ram()[PAGE..PAGE + PAGE_LEN].to_vec()
}

fn diff_cells(before: &[u8], now: &[u8]) -> Vec<Cell> {
    now.iter()
        .enumerate()
        .filter(|(i, v)| **v != before[*i])
        .map(|(i, v)| ((PAGE + i) as u16, before[i], *v))
        .collect()
}

fn seed_rng(m: &mut SemanticMachine, seed: u32) {
    m.poke(RNG_LO, seed.wrapping_mul(0x21).wrapping_add(0x13) as u8);
    m.poke(RNG_HI, seed.wrapping_mul(0x5f).wrapping_add(0x7b) as u8);
}

fn domain_frame(_m: &SemanticMachine, snap: &mut DomainSnapshot, page: &mut Screen) {
    // P77s source switch: the flier windows come out of the domain's own ROM
    // copy now (flier_art.rs), records in, bytes out - no `peek` on this path.
    // Frame-after-frame equality against the board supply is pinned by
    // `domain_flier_art_copy_tests::the_records_only_supply_matches_the_board_frame_after_frame`.
    let windows = sabotage_domain::flier_bitmaps(&snap.fliers);
    let legs = sabotage_domain::flier_leg_arts(&snap.fliers);
    let mut frame_page = PageFrame::new(page, &windows, &legs);
    tick_with_screen(snap, &mut frame_page, quiet_input());
}

/// Boot, seed and ride `frames` machine frames with the domain page alongside,
/// exactly as the page-long sweep does. Deterministic: the same call returns the
/// same machine, which is what lets a replay run on a second copy.
pub(crate) fn ride(seed: u32, frames: u32) -> (SemanticMachine, DomainSnapshot, Screen) {
    let mut m = boot_quiet_game(seed);
    seed_rng(&mut m, seed);
    let mut snap = m.domain_snapshot();
    let mut page = Screen::from_page(&page_of(&m)).expect("a page-sized buffer");
    for _ in 0..frames {
        domain_frame(&m, &mut snap, &mut page);
        if m.run_frame(400_000) != MAIN {
            break;
        }
    }
    (m, snap, page)
}

/// One machine frame, step by step: `(steps taken, page writes per step)`, with
/// only the writing steps recorded.
fn run_frame_steps(m: &mut SemanticMachine, budget: u64) -> (u64, Vec<StepWrites>) {
    let mut before = page_of(m);
    let mut out = Vec::new();
    let mut steps = 0u64;
    loop {
        let entered_at = m.cpu.pc;
        m.step();
        steps += 1;
        let now = page_of(m);
        let cells = diff_cells(&before, &now);
        if !cells.is_empty() {
            out.push((steps, entered_at, cells));
            before = now;
        }
        if m.cpu.pc == MAIN || steps >= budget {
            return (steps, out);
        }
    }
}

/// Replay: `n` steps in, then jump into `$5A6B` twice — erase pass at `erase`,
/// draw pass at `draw` — and report the page diff those two calls produce.
fn replay_two_passes(
    m: &mut SemanticMachine,
    steps: u64,
    erase: Placement,
    draw: Placement,
) -> Vec<Cell> {
    for _ in 1..steps {
        m.step();
    }
    assert_eq!(
        m.cpu.pc, CHECK_SABOTAGE,
        "the replay must start at the same step"
    );
    let before = page_of(m);
    for p in [erase, draw] {
        m.poke(PARWALK_X_HI, p.0);
        m.poke(PARWALK_Y, p.1);
        m.poke(PARWALK_X_LO, p.2);
        m.cpu.pc = DRAW_WALKING_PARA;
        m.step();
    }
    diff_cells(&before, &page_of(m))
}

/// Every placement whose 12 art bytes are exactly the given page mask. The
/// search space is the whole drawer: all 40 page columns, every row whose 6-row
/// band stays on the page, all 7 animation indices.
fn placements_explaining(m: &SemanticMachine, mask: &[u8]) -> Vec<Placement> {
    let wanted: Vec<(usize, u8)> = mask
        .iter()
        .enumerate()
        .filter(|(_, v)| **v != 0)
        .map(|(i, v)| (PAGE + i, *v))
        .collect();
    let tables: Vec<Vec<u8>> = (0..7u8).map(|i| art(m, i)).collect();
    let mut out = Vec::new();
    for x_hi in 0..40u8 {
        for y in 0..=186u8 {
            for index in 0..7u8 {
                let stamp: Vec<(usize, u8)> = {
                    let p = (x_hi, y, index);
                    band(m, p)
                        .iter()
                        .enumerate()
                        .filter(|(n, _)| tables[usize::from(index)][*n] != 0)
                        .map(|(n, addr)| (usize::from(*addr), tables[usize::from(index)][n]))
                        .collect()
                };
                if stamp == wanted {
                    out.push((x_hi, y, index));
                }
            }
        }
    }
    out
}

/// The XOR mask a frame's page diff applied (indexed from `$2000`), with one
/// placement's own contribution taken back out again.
fn mask_without(m: &SemanticMachine, diff: &[Cell], without: Placement) -> Vec<u8> {
    let mut mask = vec![0u8; PAGE_LEN];
    for (addr, before, after) in diff {
        mask[usize::from(*addr) - PAGE] = before ^ after;
    }
    let table = art(m, without.2);
    for (n, addr) in band(m, without).iter().enumerate() {
        mask[usize::from(*addr) - PAGE] ^= table[n];
    }
    mask
}

/// The witnesses this module pins. `erase`/`draw` are read off the machine, and
/// `placements_explaining` re-derives `erase` from the diff alone.
fn witnesses() -> Vec<Witness> {
    vec![
        Witness {
            // Straight path: `$5B26 = 1`, so the erase pass uses the coordinates
            // the machine already holds; the walker moves down one row and the
            // animation index from 1 to 0 inside the same page columns.
            seed: 0,
            frame: 652,
            mover: 1,
            entry: (0x16, 0xb2, 1),
            erase: (0x16, 0xb2, 1),
            draw: (0x16, 0xb3, 0),
            band_cells: 14,
            diff: vec![
                (0x23e6, 0x08, 0x2a),
                (0x2b66, 0x10, 0x00),
                (0x2f66, 0x7c, 0x08),
                (0x3366, 0x3a, 0x3e),
                (0x3367, 0x01, 0x00),
                (0x3766, 0x38, 0x5d),
                (0x3b66, 0x28, 0x1c),
                (0x3f66, 0x48, 0x14),
            ],
        },
        Witness {
            // Straight path again, and the page column does not move: all 11
            // bytes sit in columns 24/25, rows 184..189.
            seed: 7,
            frame: 697,
            mover: 5,
            entry: (0x18, 0xb8, 5),
            erase: (0x18, 0xb8, 5),
            draw: (0x18, 0xb8, 4),
            band_cells: 12,
            diff: vec![
                (0x23e9, 0x02, 0x01),
                (0x27e8, 0x40, 0x60),
                (0x27e9, 0x0f, 0x07),
                (0x2be8, 0x20, 0x50),
                (0x2be9, 0x17, 0x0b),
                (0x2fe8, 0x00, 0x40),
                (0x2fe9, 0x07, 0x03),
                (0x33e8, 0x00, 0x40),
                (0x33e9, 0x05, 0x02),
                (0x37e8, 0x00, 0x20),
                (0x37e9, 0x09, 0x02),
            ],
        },
    ]
}

/// Every witness this module pins, straight-path and reseat alike, for the
/// domain-side replay in `domain_walk_draw_tests`.
pub(crate) fn all_witnesses() -> Vec<Witness> {
    witnesses().into_iter().chain(reseat_witnesses()).collect()
}

/// The reseat witnesses: `$5B26 | $5B2D = 0`, so `check_sabotage` recomputes the
/// walker from the ground tables before drawing. The erase band is then **not**
/// the frame-entry coordinates — but it is still one placement of the same ROM
/// table, and the search below finds it uniquely.
fn reseat_witnesses() -> Vec<Witness> {
    vec![
        Witness {
            seed: 7,
            frame: 681,
            mover: 0,
            entry: (0x16, 0xb3, 0),
            erase: (0x18, 0xb8, 0),
            draw: (0x17, 0xb8, 6),
            band_cells: 18,
            diff: vec![
                (0x23e8, 0x08, 0x04),
                (0x27e8, 0x3e, 0x1f),
                (0x2be7, 0x00, 0x40),
                (0x2be8, 0x5d, 0x2e),
                (0x2fe8, 0x1c, 0x0e),
                (0x33e8, 0x14, 0x0a),
                (0x37e8, 0x22, 0x11),
            ],
        },
        Witness {
            seed: 7,
            frame: 688,
            mover: 0,
            entry: (0x17, 0xb8, 0),
            erase: (0x1a, 0xb8, 0),
            draw: (0x19, 0xb8, 6),
            band_cells: 18,
            diff: vec![
                (0x23ea, 0x08, 0x04),
                (0x27ea, 0x3e, 0x1f),
                (0x2be9, 0x00, 0x40),
                (0x2bea, 0x5d, 0x2e),
                (0x2fea, 0x1c, 0x0e),
                (0x33ea, 0x14, 0x0a),
                (0x37ea, 0x22, 0x11),
            ],
        },
    ]
}

/// The pinned ground truth: in each witness frame the page moves **only**
/// through `$58F8`, and two calls to `$5A6B` alone reproduce that movement
/// byte-for-byte, inside a 6x2 band of the walker's own coordinates.
#[test]
fn the_ground_band_writer_is_the_walking_trooper_drawer() {
    for w in witnesses() {
        let tag = format!("seed {} frame {}", w.seed, w.frame);
        let (mut m, _snap, _page) = ride(w.seed, w.frame);
        assert_eq!(m.peek(WALK_FLAG), 1, "{tag}: not walking");
        assert_eq!(
            m.peek(PARA_HORIZ_MVMT) | m.peek(PARA_EXTRA_DROP),
            w.mover,
            "{tag}: which branch check_sabotage takes"
        );
        assert_eq!(
            (
                m.peek(PARWALK_X_HI),
                m.peek(PARWALK_Y),
                m.peek(PARWALK_X_LO)
            ),
            w.entry,
            "{tag}: walker coordinates at frame entry"
        );

        let (steps, writes) = run_frame_steps(&mut m, 400_000);
        assert_eq!(
            writes.len(),
            1,
            "{tag}: {steps} steps, expected exactly one page writer, got {writes:?}"
        );
        let (step_at, entered_at, cells) = &writes[0];
        assert_eq!(*entered_at, CHECK_SABOTAGE, "{tag}: writer pc");
        assert_eq!(*cells, w.diff, "{tag}: the frame's whole page diff");

        // Geometry: the drawer's own band, addressed by the ROM's row tables.
        let mut allowed = band(&m, w.erase);
        allowed.extend(band(&m, w.draw));
        allowed.sort_unstable();
        allowed.dedup();
        assert_eq!(
            allowed.len(),
            w.band_cells,
            "{tag}: two 6x2 bands cover {} cells between them",
            w.band_cells
        );
        for (addr, _, _) in cells {
            assert!(
                allowed.contains(addr),
                "{tag}: ${addr:04X} is outside both bands"
            );
        }

        // Art: the 12 bytes each pass XORs in are one ROM trooper frame.
        let frames = trooper_frames();
        for index in [w.erase.2, w.draw.2] {
            assert_eq!(
                art(&m, index),
                frames[usize::from(index)].to_vec(),
                "{tag}: art[$5B2A = {index}] is not the ROM frame"
            );
        }

        // Sufficiency: nothing but two `$5A6B` calls.
        let (mut r, _snap, _page) = ride(w.seed, w.frame);
        assert_eq!(
            replay_two_passes(&mut r, *step_at, w.erase, w.draw),
            w.diff,
            "{tag}: two calls to $5A6B did not reproduce the frame"
        );

        // And the erase placement is derivable from the diff alone.
        let mask = mask_without(&m, &w.diff, w.draw);
        assert_eq!(
            placements_explaining(&m, &mask),
            vec![w.erase],
            "{tag}: the erase pass is not a unique placement of the trooper table"
        );
    }
}

/// On the reseat frames the walker's coordinates are recomputed before the
/// drawer runs, so the erase band is not the frame-entry coordinates. It is
/// still exactly one placement of the same ROM table, and the pair of
/// placements still reproduces the frame.
#[test]
fn the_reseat_frames_remove_the_erase_band_before_drawing() {
    for w in reseat_witnesses() {
        let tag = format!("seed {} frame {}", w.seed, w.frame);
        let (mut m, _snap, _page) = ride(w.seed, w.frame);
        assert_eq!(w.mover, 0, "{tag}: this witness is the reseat branch");
        assert_ne!(w.erase, w.entry, "{tag}: the reseat moved the walker");

        let (steps, writes) = run_frame_steps(&mut m, 400_000);
        assert_eq!(writes.len(), 1, "{tag}: {steps} steps, writes {writes:?}");
        let (step_at, entered_at, cells) = &writes[0];
        assert_eq!(*entered_at, CHECK_SABOTAGE, "{tag}: writer pc");
        assert_eq!(*cells, w.diff, "{tag}: the frame's whole page diff");
        let mut allowed = band(&m, w.erase);
        allowed.extend(band(&m, w.draw));
        allowed.sort_unstable();
        allowed.dedup();
        assert_eq!(
            allowed.len(),
            w.band_cells,
            "{tag}: two 6x2 bands overlapped"
        );
        for (addr, _, _) in cells {
            assert!(
                allowed.contains(addr),
                "{tag}: ${addr:04X} is outside both bands"
            );
        }

        let mask = mask_without(&m, cells, w.draw);
        assert_eq!(
            placements_explaining(&m, &mask),
            vec![w.erase],
            "{tag}: the erase pass is not a unique placement of the trooper table"
        );

        let (mut r, _snap, _page) = ride(w.seed, w.frame);
        assert_eq!(
            replay_two_passes(&mut r, *step_at, w.erase, w.draw),
            w.diff,
            "{tag}: two calls to $5A6B did not reproduce the frame"
        );
    }
}

/// The cell the long sweep flagged — seed 7, row 187, page column 24. Pinned
/// byte for byte over the ten frames that move it, and each of those bytes is
/// one entry of the ROM trooper table, at the offset the walker's own
/// coordinates of that same frame select. That is what reads as "one bit per
/// frame": the table walks across a fixed byte, `$5B2A` counting down.
#[test]
fn the_flagged_cell_holds_one_byte_of_the_trooper_table() {
    let (row, column) = (187u16, 24usize);
    let pinned: [(u32, u8); 10] = [
        (681, 0x0e),
        (682, 0x07),
        (683, 0x03),
        (684, 0x01),
        (685, 0x00),
        (697, 0x40),
        (698, 0x60),
        (699, 0x70),
        (700, 0x38),
        (701, 0x1c),
    ];
    let (mut m, mut snap, mut page) = ride(7, 680);
    let mut sampled = 0usize;
    for frame in 680..702u32 {
        domain_frame(&m, &mut snap, &mut page);
        assert_eq!(
            m.run_frame(400_000),
            MAIN,
            "seed 7 left play at frame {frame}"
        );
        let Some((_, want)) = pinned.iter().find(|(f, _)| *f == frame) else {
            continue;
        };
        sampled += 1;
        let byte = m.peek(line(&m, row as u8) + column as u16);
        assert_eq!(byte, *want, "seed 7 r{row}c{column} at frame {frame}");

        let x_hi = m.peek(PARWALK_X_HI);
        let y = m.peek(PARWALK_Y);
        let index = m.peek(PARWALK_X_LO);
        let k = usize::from(row as u8).checked_sub(usize::from(y));
        let p = usize::from(column as u8).checked_sub(usize::from(x_hi));
        assert!(
            matches!(k, Some(k) if k < 6) && matches!(p, Some(p) if p < 2),
            "seed 7 f{frame}: r{row}c{column} is outside the band at y={y:02X} x_hi={x_hi:02X}"
        );
        let (k, p) = (k.expect("row offset"), p.expect("column offset"));
        assert_eq!(
            art(&m, index)[2 * k + p],
            byte,
            "seed 7 f{frame}: r{row}c{column} is not trooper art[$5B2A = {index:02X}] row {k}, column offset {p}"
        );
    }
    assert_eq!(sampled, pinned.len(), "frames sampled");
}

/// The art itself: seven 12-byte frames at `$5B64`, reached through `$5B4A`, and
/// why the `$4BCB` six-byte fingerprint alone cannot name a writer.
#[test]
fn the_trooper_mask_is_a_two_column_rom_table_not_the_para_body_mask() {
    let (m, _snap, _page) = ride(7, 1);
    let frames = trooper_frames();
    for index in 0..7u8 {
        let slot = PARA_ADDRS + u16::from(index) * 2;
        let ptr = u16::from(m.peek(slot)) | (u16::from(m.peek(slot + 1)) << 8);
        assert_eq!(
            ptr,
            TROOPER_ART + u16::from(index) * 12,
            "art pointer {index}"
        );
        assert_eq!(
            art(&m, index),
            frames[usize::from(index)].to_vec(),
            "art frame {index} as the running machine holds it"
        );
    }
    let dumped: Vec<u8> = (0..84).map(|i| m.peek(TROOPER_ART + i)).collect();
    assert_eq!(
        dumped,
        frames.iter().flatten().copied().collect::<Vec<u8>>(),
        "$5B64..$5BBB trooper art"
    );

    // Frame 0 is the para body mask padded with an empty right column: the very
    // six bytes `$4BCB`/`$4C32` paint down **one** page column. So a page byte
    // with that fingerprint does not name its writer by itself.
    let want = &frames[0];
    let left: Vec<u8> = (0..6).map(|k| want[2 * k]).collect();
    let right: Vec<u8> = (0..6).map(|k| want[2 * k + 1]).collect();
    assert_eq!(left, PARA_BODY_MASK, "trooper frame 0 left column");
    assert_eq!(right, vec![0u8; 6], "trooper frame 0 right column");
    // Frame 0 is the only frame with an empty right column, so the band's second
    // column is what tells the trooper (2 columns) from a para (1 column).
    let empty_right: Vec<u8> = (0..7u8)
        .map(|i| u8::from((0..6).all(|k| art(&m, i)[2 * k + 1] == 0)))
        .collect();
    assert_eq!(
        empty_right,
        vec![1, 0, 0, 0, 0, 0, 0],
        "trooper frames with an empty right column"
    );

    // The "per-frame shift" is table art, not a shift instruction. Read as six
    // 16-bit little-endian rows, frame n+1 matches a one-pixel left shift of
    // frame n on only 4, 4, 1, 1, 1, 4 of the six rows: the legs break it, so no
    // `LSR`/`ASR` loop is involved anywhere.
    let rows: Vec<[u16; 6]> = (0..7u8)
        .map(|i| {
            std::array::from_fn(|k| {
                u16::from(frames[usize::from(i)][2 * k])
                    | (u16::from(frames[usize::from(i)][2 * k + 1]) << 8)
            })
        })
        .collect();
    let shifts: Vec<usize> = (0..6usize)
        .map(|i| {
            (0..6)
                .filter(|k| rows[i + 1][*k] == rows[i][*k] << 1)
                .count()
        })
        .collect();
    assert_eq!(
        shifts,
        vec![4, 4, 1, 1, 1, 4],
        "rows that are a plain one-pixel shift, per animation step"
    );
}

/// Discovery only: which frames of a seed move which ground rows, and who.
#[test]
#[ignore = "P77m-a readout: ground-band writer census"]
fn observe_ground_band_writer_census() {
    let (mut m, mut snap, mut page) = ride(7, 600);
    let mut census: BTreeMap<u16, usize> = BTreeMap::new();
    for frame in 600..730u32 {
        domain_frame(&m, &mut snap, &mut page);
        let (steps, writes) = run_frame_steps(&mut m, 400_000);
        for (_step_at, entered_at, cells) in &writes {
            let cells: Vec<(u16, usize)> = cells
                .iter()
                .map(|(addr, _, _)| decode(&m, *addr))
                .filter(|(row, _)| *row >= 150)
                .collect();
            if cells.is_empty() {
                continue;
            }
            *census.entry(*entered_at).or_default() += 1;
            let rows: Vec<u16> = cells.iter().map(|c| c.0).collect();
            let cols: Vec<usize> = cells.iter().map(|c| c.1).collect();
            println!(
                "f{frame} pc=${entered_at:04X} n={} rows {}..{} cols {}..{}",
                cells.len(),
                rows.iter().min().unwrap_or(&0),
                rows.iter().max().unwrap_or(&0),
                cols.iter().min().unwrap_or(&0),
                cols.iter().max().unwrap_or(&0)
            );
        }
        let _ = steps;
    }
    println!("writer pc -> frames writing row >= 150: {census:?}");
}

/// Discovery only: the byte history of the cells the long sweep flagged, with
/// the walker's coordinates beside each change.
#[test]
#[ignore = "P77m-a readout: cell history of the residual cells"]
fn observe_machine_only_cell_changes() {
    for (seed, row, column) in [(7u32, 187u16, 24usize), (0, 184, 22), (7, 184, 26)] {
        let (mut m, mut snap, mut page) = ride(seed, 0);
        let mut previous = m.peek(line(&m, row as u8) + column as u16);
        println!("=== seed {seed} r{row}c{column}: starts {previous:02X}");
        for frame in 0..1200u32 {
            domain_frame(&m, &mut snap, &mut page);
            if m.run_frame(400_000) != MAIN {
                println!("  left the frame loop at f{frame}");
                break;
            }
            let now = m.peek(line(&m, row as u8) + column as u16);
            if now != previous {
                println!(
                    "  f{frame:4} {previous:02X}->{now:02X} walk={:02X} mvmt={:02X} side={:02X} xhi={:02X} xlo={:02X} wy={:02X}",
                    m.peek(WALK_FLAG),
                    m.peek(PARA_HORIZ_MVMT),
                    m.peek(SABOTAGE_SIDE),
                    m.peek(PARWALK_X_HI),
                    m.peek(PARWALK_X_LO),
                    m.peek(PARWALK_Y)
                );
                previous = now;
            }
        }
    }
}
