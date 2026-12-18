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

use crate::domain_tick_frame_tests::boot_quiet_game;
use crate::{SemanticMachine, MAIN};
use sabotage_domain::machine_shape::MachineShape;
use sabotage_domain::{Game, Screen};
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

fn domain_frame(game: &mut Game) {
    // P77t/P77w: the whole assembly - resolve flier windows from the domain's ROM
    // copy, wrap the page, run the frame - is the domain's own `Game::tick`, and
    // since P77w the session owns the state it acts on. The board holds nothing:
    // no `peek` on this path. Supply equality against the board is pinned by
    // `the_records_only_supply_matches_the_board_frame_after_frame`.
    game.tick(0, [false, false]);
}

/// Boot, seed and ride `frames` machine frames with the domain page alongside,
/// exactly as the page-long sweep does. Deterministic: the same call returns the
/// same machine, which is what lets a replay run on a second copy.
pub(crate) fn ride(seed: u32, frames: u32) -> (SemanticMachine, Game) {
    let mut m = boot_quiet_game(seed);
    seed_rng(&mut m, seed);
    let mut game = Game::new(
        m.domain_snapshot(),
        Screen::from_page(&page_of(&m)).expect("a page-sized buffer"),
    );
    for _ in 0..frames {
        domain_frame(&mut game);
        if m.run_frame(400_000) != MAIN {
            break;
        }
    }
    (m, game)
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
        let (mut m, _game) = ride(w.seed, w.frame);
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
        let (mut r, _game) = ride(w.seed, w.frame);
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
        let (mut m, _game) = ride(w.seed, w.frame);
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

        let (mut r, _game) = ride(w.seed, w.frame);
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
    let (mut m, mut game) = ride(7, 680);
    let mut sampled = 0usize;
    for frame in 680..702u32 {
        domain_frame(&mut game);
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
    let (m, _game) = ride(7, 1);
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
    let (mut m, mut game) = ride(7, 600);
    let mut census: BTreeMap<u16, usize> = BTreeMap::new();
    for frame in 600..730u32 {
        domain_frame(&mut game);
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
        let (mut m, mut game) = ride(seed, 0);
        let mut previous = m.peek(line(&m, row as u8) + column as u16);
        println!("=== seed {seed} r{row}c{column}: starts {previous:02X}");
        for frame in 0..1200u32 {
            domain_frame(&mut game);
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

/// Return address the fused `init_game` enters at (`$5CEC`), i.e. the routine that
/// raises the centre of the ground table before the first wave.
const INIT_GAME: u16 = 0x5cec;

/// An impossible return address: a routine that RTSes into it has run to completion.
const SENTINEL: u16 = 0x02ff;

/// Step `entry` with a sentinel return address, as the other routine-level witnesses do.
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
    while m.cpu.pc != SENTINEL + 1 && !m.cpu.crashed {
        m.step();
        steps += 1;
        assert!(
            steps < 2_000_000,
            "routine ${entry:04X} stuck at ${:04X}",
            m.cpu.pc
        );
    }
    assert!(!m.cpu.crashed, "routine ${entry:04X} crashed the cpu");
}

/// Ask the board's own `check_sabotage` which half it sends the saboteur to, with the
/// ground columns in `heights` and every other ground column flat.
///
/// The routine's two entry gates are asserted open rather than assumed: it returns at
/// once when the gun-death timer is running, and takes the walker path when a walk is
/// already in progress. A fresh machine answers zero for both.
fn side_picked_from(heights: &[(u16, u8)]) -> u8 {
    let mut m = SemanticMachine::new();
    assert_eq!(
        m.peek(crate::ram_map::GUN_DESTROY_TIMER),
        0,
        "gate 1: a live gun-death timer would make the routine return unread"
    );
    assert_eq!(
        m.peek(crate::ram_map::WALK_IN_PROGRESS),
        0,
        "gate 2: a walk already in progress would take the walker path"
    );
    for (column, height) in heights {
        m.poke(*column, *height);
    }
    run_routine(&mut m, CHECK_SABOTAGE);
    m.peek(SABOTAGE_SIDE)
}

/// ★【P222a】The centre of the city is **raised**, and the side the saboteur is sent to
/// is read off the **flanks of that rise** — not off the rise itself, and not off a die.
///
/// Three lenses, in the order the asserts run:
///
/// 1. **The law.** Six names, each equal to the literal the listing spells, and every
///    one of them derived from [`crate::ram_map::GROUND_BASE`] plus window arithmetic —
///    so the flank positions cannot drift away from the windows they flank.
/// 2. **What `init_game` paints.** Run `$5CEC` and read the six columns back: the crest
///    is `4`, the two inner flanks are `3` (one step under the bar that would pick a
///    side), the outer flanks are flat.
/// 3. **What `check_sabotage` reads.** The decision table, on the board's own routine:
///    the raised start picks nobody; maxing the **crest** out to `0xFF` still picks
///    nobody (★the crest is not in the decision at all); each inner flank at `4` picks
///    its half; each outer flank at the lower bar `3` picks the same half; and when no
///    single column clears its bar, the two 16-column sums decide. The sums also pin
///    the one-column **asymmetry**: `$43FA` is both a tested flank and the first column
///    of the right sum, while `$43F5` — the left half's inner flank — sits **outside**
///    the left sum and contributes nothing to it.
#[test]
fn the_side_pick_reads_the_ground_flanks_around_the_crest_it_raises() {
    use crate::ram_map::{
        GROUND_BASE, GROUND_CREST_BASE, GROUND_CREST_COLUMNS, SIDE_PICK_INNER_LEFT,
        SIDE_PICK_INNER_RIGHT, SIDE_PICK_OUTER_LEFT, SIDE_PICK_OUTER_RIGHT, SIDE_PICK_WINDOW_ADDS,
        SIDE_PICK_WINDOW_COLUMNS,
    };

    // Lens 1 — the names against the listing, and against the window law.
    assert_eq!(
        SIDE_PICK_INNER_LEFT, 0x43f5,
        "first test's column vs listing"
    );
    assert_eq!(
        SIDE_PICK_OUTER_LEFT, 0x43f4,
        "third test's column vs listing"
    );
    assert_eq!(
        SIDE_PICK_INNER_RIGHT, 0x43fa,
        "second test's column vs listing"
    );
    assert_eq!(
        SIDE_PICK_OUTER_RIGHT, 0x43fb,
        "fourth test's column vs listing"
    );
    assert_eq!(GROUND_CREST_BASE, 0x43f6, "first `#$04` store vs listing");
    assert_eq!(
        SIDE_PICK_INNER_LEFT,
        GROUND_BASE + SIDE_PICK_WINDOW_COLUMNS as u16,
        "the left inner flank is the column right after the 16-column left window"
    );
    assert_eq!(
        SIDE_PICK_OUTER_LEFT + 1,
        SIDE_PICK_INNER_LEFT,
        "the two left tests are adjacent columns, outer nearer the city edge"
    );
    assert_eq!(
        GROUND_CREST_BASE + GROUND_CREST_COLUMNS as u16,
        SIDE_PICK_INNER_RIGHT,
        "the four `#$04` columns lie in the gap between the two windows"
    );
    assert_eq!(
        SIDE_PICK_INNER_RIGHT + SIDE_PICK_WINDOW_ADDS as u16,
        GROUND_BASE + 36,
        "the right window adds the fifteen columns above its base, ending on ground column 36"
    );
    assert_eq!(
        GROUND_BASE + SIDE_PICK_WINDOW_ADDS as u16,
        SIDE_PICK_OUTER_LEFT,
        "the left window adds the fifteen columns above its base, ending on the outer flank"
    );
    assert_eq!(
        SIDE_PICK_OUTER_RIGHT - 1,
        SIDE_PICK_INNER_RIGHT,
        "the two right tests are adjacent columns, outer further from the centre"
    );

    // Lens 2 — init_game raises exactly these columns.
    let mut m = SemanticMachine::new();
    run_routine(&mut m, INIT_GAME);
    assert_eq!(m.peek(SIDE_PICK_INNER_LEFT), 3, "left inner shoulder");
    assert_eq!(m.peek(SIDE_PICK_INNER_RIGHT), 3, "right inner shoulder");
    for offset in 0..GROUND_CREST_COLUMNS as u16 {
        assert_eq!(
            m.peek(GROUND_CREST_BASE + offset),
            4,
            "crest column {offset}"
        );
    }
    assert_eq!(
        m.peek(SIDE_PICK_OUTER_LEFT),
        0,
        "the rise does not reach the outer flank"
    );
    assert_eq!(m.peek(SIDE_PICK_OUTER_RIGHT), 0, "nor its mirror");

    // Lens 3 — the decision table, run through the board's own routine.
    let flat: &[(u16, u8)] = &[];
    assert_eq!(
        side_picked_from(flat),
        0,
        "a flat city sends the saboteur nowhere"
    );
    assert_eq!(
        side_picked_from(&[(SIDE_PICK_INNER_LEFT, 3), (SIDE_PICK_INNER_RIGHT, 3)]),
        0,
        "the raised start is one step under both bars and picks nobody"
    );
    let crest: Vec<(u16, u8)> = (0..GROUND_CREST_COLUMNS as u16)
        .map(|n| (GROUND_CREST_BASE + n, 0xff))
        .collect();
    assert_eq!(
        side_picked_from(&crest),
        0,
        "★maxing the crest out changes nobody's mind: check_sabotage never reads it"
    );
    assert_eq!(
        side_picked_from(&[(SIDE_PICK_INNER_LEFT, 4)]),
        1,
        "the left inner flank at its bar sends the walk to the left half"
    );
    assert_eq!(
        side_picked_from(&[(SIDE_PICK_INNER_RIGHT, 4)]),
        2,
        "the right inner flank at its bar sends it to the right half"
    );
    assert_eq!(
        side_picked_from(&[(SIDE_PICK_OUTER_LEFT, 3)]),
        1,
        "the outer flank clears its own, lower bar"
    );
    assert_eq!(
        side_picked_from(&[(SIDE_PICK_OUTER_RIGHT, 3)]),
        2,
        "and so does its mirror"
    );
    // Sums: no single column reaches a bar, yet a half with four columns of ground wins.
    let right_sum: Vec<(u16, u8)> = (1..5).map(|n| (SIDE_PICK_INNER_RIGHT + n, 1)).collect();
    assert_eq!(
        side_picked_from(&right_sum),
        2,
        "four short columns inside the right window still pick the right half"
    );
    // ★The drop-the-base law, discriminated both ways: a `3` parked **on** a window's
    // base column earns that half nothing, while the same total spread one column
    // further out clears the bar. If the base were summed, each first case would pick.
    assert_eq!(
        side_picked_from(&[(SIDE_PICK_INNER_RIGHT, 3), (SIDE_PICK_OUTER_RIGHT, 1)]),
        0,
        "`$43FA` is tested as a flank but never added into its own window"
    );
    assert_eq!(
        side_picked_from(&[(SIDE_PICK_OUTER_RIGHT, 2), (SIDE_PICK_OUTER_RIGHT + 1, 2)]),
        2,
        "the same four units, one column off the base, do reach the bar"
    );
    assert_eq!(
        side_picked_from(&[(GROUND_BASE, 3), (GROUND_BASE + 1, 1)]),
        0,
        "★ground column 0 is neither tested nor summed: the side pick cannot see it"
    );
    let left_sum: Vec<(u16, u8)> = (0..4).map(|n| (SIDE_PICK_OUTER_LEFT - n, 1)).collect();
    assert_eq!(
        side_picked_from(&left_sum),
        1,
        "the left sum covers its outer flank, so four short columns still pick a half"
    );
    assert_eq!(
        side_picked_from(&[(SIDE_PICK_INNER_LEFT, 3)]),
        0,
        "★and the same `3` earns the left half nothing: the inner-left column sits one
         past the end of the left window, which is where the halves' one-column
         asymmetry lives"
    );
}

/// `check_sabotage`'s **second** branch — `$5972`, the walker's cycle start: scan
/// towards the gun for the next column to claim, **raise** the neighbour it climbed,
/// then **dig** the claimed column and re-seed the walk. The domain models the same
/// flow as `sabotage_domain::updates::sabo_cycle_reseat`.
const SABO_CYCLE_RESEAT: u16 = 0x5972;

/// How many frames of horizontal motion `$59B9 LDA #$07` seeds the walk with. The
/// call does not return with this value: the flow falls through into one update
/// pass, whose `$5A01 DEC $5B26` has already spent the first step by the time the
/// routine RTSes.
const WALK_HORIZ_STEPS: u8 = 7;

/// Run `$5972` on a fresh machine, with the saboteur on `side` and `columns` applied
/// to the ground table. ★The columns are given as **ground column numbers**, not
/// addresses: the point of this batch is that `$43E6` and `$43E4` are not columns of
/// their own, and spelling this helper in column numbers keeps the witness from
/// smuggling the old reading back in.
fn run_walker_scan(side: u8, columns: &[(u16, u8)]) -> SemanticMachine {
    use crate::ram_map::GROUND_BASE;
    let mut m = SemanticMachine::new();
    // Both entry gates are asserted open, not assumed: `$5972 LDA $5B2D` / `$5975 ORA
    // $5B26` / `$5978 BNE $59F9` skips the whole scan when a walk is already running.
    assert_eq!(
        m.peek(PARA_EXTRA_DROP),
        0,
        "gate 1: a pending extra drop would jump straight to the drawer"
    );
    assert_eq!(
        m.peek(PARA_HORIZ_MVMT),
        0,
        "gate 2: a walk in progress would take the same jump"
    );
    for (column, height) in columns {
        m.poke(GROUND_BASE + column, *height);
    }
    m.poke(SABOTAGE_SIDE, side);
    run_routine(&mut m, SABO_CYCLE_RESEAT);
    m
}

/// Which ground columns differ from `columns`, as `(column, byte)`.
fn ground_moves(m: &SemanticMachine, columns: &[(u16, u8)]) -> Vec<(u16, u8)> {
    use crate::ram_map::GROUND_BASE;
    (0..sabotage_domain::GROUND_COLUMNS as u16)
        .filter_map(|column| {
            let now = m.peek(GROUND_BASE + column);
            let laid = columns
                .iter()
                .find(|(c, _)| *c == column)
                .map_or(0, |(_, h)| *h);
            (now != laid).then_some((column, now))
        })
        .collect()
}

/// ★【P223a】`$43E6` and `$43E4` are not a second ground table: they are **the same table
/// read one column over**, and the column they reach is always the candidate's neighbour
/// **towards the city centre** — the column the walker raises, while the candidate is the
/// column it digs. The two never coincide.
///
/// Four lenses, in the order the asserts run:
///
/// 1. **The names.** `$43E6`/`$43E4` equal [`crate::ram_map::GROUND_BASE`] plus and minus
///    one, and the two centre column numbers the scans stop on are derived from the very
///    columns 【P222a】 named as the side pick's inner flanks — so the wall the walker stops
///    at cannot drift away from the shoulder the side is picked from. The scan starts
///    (`LDX #$11` / `LDX #$14`) sit one step **outside** their own centre.
/// 2. **A left-half walk** (`side 1`, candidate column 12): exactly two ground columns move
///    — the candidate loses one (dug, `$59C1`) and column 13 gains one (raised, `$5999`) —
///    and the walk re-seeds on the **candidate**.
/// 3. **A right-half walk** (`side 2`, candidate column 25): the mirror. Same two deltas,
///    on the **other** side of the candidate (`$59B1` raises column 24).
/// 4. **The centre stops the walk instead of being walked onto**: a lone column 16 on
///    `side 1` — and a lone column 21 on `side 2` — loads `#$FF` into
///    [`crate::ram_map::GUN_DESTROY_TIMER`] and leaves the whole ground table untouched.
///    The pairing is what makes this a law and not a coincidence: the **same** lone column
///    16 under `side 2` does not sabotage, because each half stops only on **its own**
///    centre column.
#[test]
fn the_walker_scan_raises_the_centreward_neighbour_and_digs_the_column_it_lands_on() {
    use crate::ram_map::{
        GROUND_BASE, GROUND_CENTREWARD_LEFT_BASE, GROUND_CENTREWARD_RIGHT_BASE,
        GROUND_CENTRE_LEFT_COLUMN, GROUND_CENTRE_RIGHT_COLUMN, SIDE_PICK_INNER_LEFT,
        SIDE_PICK_INNER_RIGHT,
    };

    // Lens 1 — two addresses, one table, and the centres are the P222a flanks.
    assert_eq!(
        GROUND_CENTREWARD_RIGHT_BASE, 0x43e6,
        "left scan's operand vs listing"
    );
    assert_eq!(
        GROUND_CENTREWARD_LEFT_BASE, 0x43e4,
        "right scan's operand vs listing"
    );
    assert_eq!(
        GROUND_CENTREWARD_RIGHT_BASE - GROUND_CENTREWARD_LEFT_BASE,
        2,
        "★one table, not two: the two operands bracket a ground column, so each is that
         table shifted by a single column — +1 for the left half, -1 for the right"
    );
    assert_eq!(
        GROUND_CENTREWARD_RIGHT_BASE,
        GROUND_BASE + 1,
        "the left scan reaches the column above its candidate"
    );
    assert_eq!(
        GROUND_CENTREWARD_LEFT_BASE,
        GROUND_BASE - 1,
        "the right scan reaches the column below its candidate"
    );
    assert_eq!(
        GROUND_CENTRE_LEFT_COLUMN, 16,
        "CPX #$10 at $598F vs the derived column number"
    );
    assert_eq!(
        GROUND_CENTRE_RIGHT_COLUMN, 21,
        "CPX #$15 at $59AD vs the derived column number"
    );
    assert_eq!(
        GROUND_BASE + GROUND_CENTRE_LEFT_COLUMN,
        SIDE_PICK_INNER_LEFT,
        "★the wall the left scan stops on is the same column the side pick tests as the
         left inner flank — one column, two laws"
    );
    assert_eq!(
        GROUND_BASE + GROUND_CENTRE_RIGHT_COLUMN,
        SIDE_PICK_INNER_RIGHT,
        "and the same for the right half"
    );
    assert_eq!(
        (GROUND_CENTRE_LEFT_COLUMN + 1) as u8,
        0x11,
        "the left scan starts one column outside its own centre: $5981 LDX #$11 then DEX"
    );
    assert_eq!(
        (GROUND_CENTRE_RIGHT_COLUMN - 1) as u8,
        0x14,
        "and so does the right scan, from below: $599F LDX #$14 then INX"
    );

    // Lens 2 — a left-half walk digs its candidate and raises the column above it.
    let left = run_walker_scan(1, &[(12, 4)]);
    assert_eq!(
        ground_moves(&left, &[(12, 4)]),
        vec![(12, 3), (13, 1)],
        "★the dig and the raise are different columns, and the raised one is the
         centre-ward neighbour: candidate 12 goes 4 -> 3, column 13 goes 0 -> 1"
    );
    assert_eq!(
        left.peek(PARWALK_X_HI),
        12,
        "the walker is seeded on the dug column, not on the raised neighbour"
    );
    assert_eq!(
        left.peek(PARA_HORIZ_MVMT),
        WALK_HORIZ_STEPS - 1,
        "the walk seeds {WALK_HORIZ_STEPS} steps and the flow spends the first one before RTS"
    );
    assert_eq!(
        left.peek(crate::ram_map::GUN_DESTROY_TIMER),
        0,
        "a walk that stopped short of the centre sabotages nothing"
    );

    // Lens 3 — the right half mirrors: same two deltas on the other side.
    let right = run_walker_scan(2, &[(25, 4)]);
    assert_eq!(
        ground_moves(&right, &[(25, 4)]),
        vec![(24, 1), (25, 3)],
        "★column 24 is raised and column 25 is dug: the neighbour is always the one
         towards the centre, never the one towards the city edge"
    );
    assert_eq!(
        right.peek(PARWALK_X_HI) + 1,
        25,
        "the walker is seeded on the dug column — its first step, taken in the same flow,
         has already moved it one column towards the centre"
    );

    // Lens 4 — reaching one's own centre is the sabotage, and it does not dig.
    for (side, centre) in [(1u8, 16u16), (2, 21)] {
        let m = run_walker_scan(side, &[(centre, 1)]);
        assert_eq!(
            m.peek(crate::ram_map::GUN_DESTROY_TIMER),
            0xff,
            "side {side} reaching its own centre column {centre} loads #$FF into $42E8"
        );
        assert_eq!(
            ground_moves(&m, &[(centre, 1)]),
            Vec::new(),
            "★and returns without digging or raising: the sabotage takes no step, so the
             ground it stood on is exactly as it was"
        );
    }
    // The pairing: a lone column 16 under side 2 is not that half's centre, and the
    // machine does not sabotage on it. (It reaches the column only by scanning past the
    // ground table's end, which is why only this half of the outcome is claimed — the
    // domain's scan refuses that walk by contract.)
    for (side, foreign) in [(1u8, 21u16), (2, 16)] {
        let m = run_walker_scan(side, &[(foreign, 1)]);
        assert_ne!(
            m.peek(crate::ram_map::GUN_DESTROY_TIMER),
            0xff,
            "★column {foreign} is the *other* half's centre: side {side} walks onto it
             instead of sabotaging, so the two centres are not interchangeable"
        );
    }
}

/// The byte 【P224a】's witness paints both ground tables with, so "who wrote this column"
/// is answerable after the fact: anything still holding it was never touched.
const POISON: u8 = 0xff;

/// Which columns of the table based at `base` still hold [`POISON`].
fn still_poisoned(m: &SemanticMachine, base: u16) -> Vec<u16> {
    (0..sabotage_domain::GROUND_COLUMNS as u16)
        .filter(|column| m.peek(base + column) == POISON)
        .collect()
}

/// ★【P224a】`$43BD` is not a second kind of table: it is **the ground table's twin** — the
/// same forty columns, forty bytes lower — and the one loop that clears them (`$5D5F LDX
/// #$24` / `$5D61 STA $43E5,X` / `$5D64 STA $43BD,X`) **stops at column 1**, so it leaves
/// **both bases and both three-column tails uninitialized**. ★This is the same
/// store-then-`DEX`-then-`BNE` idiom 【P222a】 caught in the two sum windows, and it is why
/// ground column 0 can be ignored by the whole side pick: nothing ever initialises it
/// either, so the machine is not "reading it wrong", it never touches it at all.
///
/// Four lenses, in the order the asserts run:
///
/// 1. **The law.** `$43BD` equals [`crate::ram_map::GROUND_BASE`] minus a whole table
///    ([`sabotage_domain::GROUND_COLUMNS`]), and the top column the clear reaches is
///    derived from 【P222a】's window arithmetic — the last column the right-hand sum adds.
///    ⇒ `init` clears precisely the columns the side pick is able to add up.
/// 2. **The span, measured.** Poison both tables, run `$5CEC`, read back: for **each** base
///    the survivors are exactly `{0, 37, 38, 39}`, and every column `1..=36` except the
///    centre band `16..=21` (which the crest paint right after writes to `3`/`4`) is zero.
/// 3. **The twin is unread.** Fill it with `#$FF` and run the 【P223a】 walker scan: the dig
///    and the raise come out **byte-identical** to the unpinned run, and the twin keeps its
///    poison — the scan never reads it, and nothing in the walk writes it.
/// 4. **What "never initialized" reads as.** On this machine the four bytes `init` leaves
///    alone read zero — which is *why* the domain's `ground: [0; GROUND_COLUMNS]` matches
///    today — while the byte **one past the table's end** already holds garbage (`$440D` =
///    80). So the zero is the RAM fixture's answer, not a ROM guarantee, and "uninitialized"
///    is not the same statement as "zero" at these addresses.
#[test]
fn the_init_clear_reaches_every_summed_column_and_stops_short_of_both_bases() {
    use crate::ram_map::{
        GROUND_BASE, GROUND_CREST_BASE, GROUND_CREST_COLUMNS, GROUND_INIT_LAST_COLUMN,
        GROUND_TWIN_BASE, SIDE_PICK_INNER_LEFT, SIDE_PICK_INNER_RIGHT,
    };
    let centre = (SIDE_PICK_INNER_LEFT - GROUND_BASE)..=(SIDE_PICK_INNER_RIGHT - GROUND_BASE);

    // Lens 1 — one table, forty bytes apart; the top column is the side pick's own reach.
    assert_eq!(GROUND_TWIN_BASE, 0x43bd, "the store at $5D64 vs listing");
    assert_eq!(
        GROUND_BASE - GROUND_TWIN_BASE,
        sabotage_domain::GROUND_COLUMNS as u16,
        "★the twin is exactly one table-width below ground, so the same column number \
         indexes both — that is why one `DEX` loop can clear both"
    );
    assert_eq!(
        GROUND_INIT_LAST_COLUMN, 36,
        "LDX #$24 at $5D5F vs the derived column number"
    );
    assert_eq!(
        GROUND_INIT_LAST_COLUMN,
        SIDE_PICK_INNER_RIGHT - GROUND_BASE + crate::ram_map::SIDE_PICK_WINDOW_ADDS as u16,
        "★`init` reaches exactly as far as the right-hand sum window adds: it clears the \
         columns the side pick can see and no further"
    );

    // Lens 2 — the cleared span, measured on the board's own routine.
    let mut m = SemanticMachine::new();
    for offset in 0..2 * sabotage_domain::GROUND_COLUMNS as u16 + 8 {
        m.poke(GROUND_TWIN_BASE + offset, POISON);
    }
    run_routine(&mut m, INIT_GAME);
    for (name, base) in [("ground", GROUND_BASE), ("twin", GROUND_TWIN_BASE)] {
        assert_eq!(
            still_poisoned(&m, base),
            vec![0, 37, 38, 39],
            "★{name} table: the base column and the three past the summed reach are the \
             only bytes `init` never writes — `STA` runs before `DEX`/`BNE`, so column 0 \
             never enters the loop, and `#$24` stops three columns short of the table's end"
        );
    }
    for column in 1..=GROUND_INIT_LAST_COLUMN {
        let want = if centre.contains(&column) {
            continue;
        } else {
            0
        };
        assert_eq!(
            m.peek(GROUND_BASE + column),
            want,
            "ground column {column} should have been cleared by $5D61"
        );
        assert_eq!(
            m.peek(GROUND_TWIN_BASE + column),
            want,
            "twin column {column} should have been cleared by $5D64"
        );
    }
    assert_eq!(
        m.peek(SIDE_PICK_INNER_LEFT),
        3,
        "the centre band is painted after the clear, not instead of it"
    );
    for offset in 0..GROUND_CREST_COLUMNS as u16 {
        assert_eq!(
            m.peek(GROUND_CREST_BASE + offset),
            4,
            "crest column {offset}"
        );
    }

    // Lens 3 — an unread table: poison it and the walker scan cannot tell.
    let mut m = SemanticMachine::new();
    for column in 0..sabotage_domain::GROUND_COLUMNS as u16 {
        m.poke(GROUND_BASE + column, 0);
        m.poke(GROUND_TWIN_BASE + column, POISON);
    }
    assert_eq!(
        m.peek(PARA_EXTRA_DROP),
        0,
        "gate 1: a pending extra drop would skip the scan"
    );
    assert_eq!(
        m.peek(PARA_HORIZ_MVMT),
        0,
        "gate 2: a walk would skip the scan"
    );
    m.poke(GROUND_BASE + 12, 4);
    m.poke(SABOTAGE_SIDE, 1);
    run_routine(&mut m, SABO_CYCLE_RESEAT);
    assert_eq!(
        ground_moves(&m, &[(12, 4)]),
        vec![(12, 3), (13, 1)],
        "★with the whole twin at #$FF the scan still digs 12 and raises 13: its operands \
         come from the ground table, not from the forty bytes below it"
    );
    assert_eq!(
        still_poisoned(&m, GROUND_TWIN_BASE),
        (0..sabotage_domain::GROUND_COLUMNS as u16).collect::<Vec<_>>(),
        "and one walk leaves the twin exactly as it was found — no writer there either"
    );

    // Lens 4 — what "never initialized" actually reads as, on this machine.
    let fresh = SemanticMachine::new();
    assert_eq!(
        still_poisoned(&fresh, GROUND_BASE),
        Vec::<u16>::new(),
        "sanity: the fresh machine is not pre-loaded with the poison byte"
    );
    let untouched_values: Vec<(u16, u8)> = [0u16, 37, 38, 39]
        .into_iter()
        .map(|column| (column, fresh.peek(GROUND_BASE + column)))
        .collect();
    assert_eq!(
        untouched_values,
        vec![(0, 0), (37, 0), (38, 0), (39, 0)],
        "★the four bytes `init` never writes read zero **on this machine** — which is why          the domain's `ground: [0; GROUND_COLUMNS]` matches today. The zero is the emulator's          RAM fixture, not a ROM guarantee: no instruction in the game ever initialises them."
    );
    assert_ne!(
        fresh.peek(GROUND_BASE + sabotage_domain::GROUND_COLUMNS as u16),
        0,
        "★and “uninitialized” is emphatically not “zero” in this address space: the byte          one column past the table's end ($440D) already holds garbage (measured 80, and          $440E/$440F hold 120/160) — the very bytes a runaway right-half scan walks into,          since its `INX` has no bound. The domain refuses that walk by contract          (`sabo_scan_right` asserts), so this is a recorded gap, not a modelled rule."
    );
}

/// Which ground columns differ from a 40-byte snapshot taken before the routine ran.
fn moved_since(m: &SemanticMachine, before: &[u8]) -> Vec<(u16, u8)> {
    use crate::ram_map::GROUND_BASE;
    (0..sabotage_domain::GROUND_COLUMNS as u16)
        .filter_map(|column| {
            let now = m.peek(GROUND_BASE + column);
            (now != before[column as usize]).then_some((column, now))
        })
        .collect()
}

/// The whole ground table, as 40 plain bytes.
fn ground_table(m: &SemanticMachine) -> Vec<u8> {
    use crate::ram_map::GROUND_BASE;
    (0..sabotage_domain::GROUND_COLUMNS as u16)
        .map(|column| m.peek(GROUND_BASE + column))
        .collect()
}

/// ★【P225a】The reseat scan stops on a **height comparison**, not on air — and the
/// freshly initialised city therefore lets it **walk off the end of the table**.
///
/// 【P223a】named the two centre columns as the wall a walk stops on, and the row after it
/// records the walk setup digging. What nobody had measured is what the scan does when it
/// reaches its own centre column and the centre is **lower than the crest behind it** —
/// which is exactly what `$5CEC` paints: shoulders `3` at columns 16/21 against a crest of
/// `4` at columns 17..20. The stop test is `$5989 SEC` / `$598A SBC $43E6,X` / `$598D BCC`
/// (and the mirror at `$59A7/$59A8/$59AB`): a borrow keeps the scan going, so a column
/// strictly below its centre-ward neighbour is **skipped**, whether it is zero or not.
///
/// Four lenses, in the order the asserts run:
///
/// 1. **The dig follows the stopper.** The scan claims the first column it meets that is **no
///    lower than** the column toward the centre (column 13 = `5` against an empty column 14),
///    digs it by one, raises its centre-ward neighbour, and the walk re-seeds on the claim.
///    ★What this lens cannot decide is height-versus-nonzero: on an empty upper table any
///    nonzero column already clears its neighbour, so the discriminator is lenses 2 and 4, where
///    a nonzero `3` under a crest of `4` is walked straight past. 【P225a tooth T1】 reversed
///    the gradient (`12 = 5`, `13 = 1`) and column 13 is still what gets claimed — only the dug
///    height moves (`1 → 0`), which is what the asserts actually pin.
///    while the lower column 12 = `1` is never reached from the side that scan starts on.
/// 2. **The fresh city, left half.** After the board's own `init_game`, a `side 1` reseat
///    skips column 16 (3 < 4), runs through the flat columns, and stops **past column 0**:
///    X wraps to `$FF`, the byte it digs is `$44E4` and the byte it raises is `$44E5` — both
///    inside [`crate::data::CODE_RANGES`], which the backend fills with `$FF`, and the whole
///    40-byte ground table is left **untouched**.
/// 3. **The fresh city, right half.** The mirror leaves the **other** end, and there the
///    first byte outside the table is `$440D` = `GROUND_BASE + GROUND_COLUMNS`: the scan
///    raises the table's own last column (39, i.e. `$440C`) and **digs the table's successor**
///    — the byte whose only reader is `$40E4 LDA $440D,X`, the difficulty ramp.
/// 4. **The state is legal, and so is the wall.** A staircase `1/2/3/4` climbing into the crest
///    (the shape the walk's own raise-plus-dig and the refill at `$4B73` produce, nothing
///    poked to an impossible value) still walks off. Making the shoulder level with **a crest the
///    scan can actually see** — `16 = 4` against `17 = 4`, not against an empty column — brings
///    the wall back: the scan stops on its own centre, loads
///    [`crate::ram_map::GUN_DESTROY_TIMER`], and leaves even `$44E4` alone. 【P225a tooth T2】
///    put `3` back in column 16 with the crest still standing and the stop disappears.
///    [`crate::ram_map::GUN_DESTROY_TIMER`], and leaves even `$44E4` alone.
///
/// ★What this batch does **not** do: it does not move the domain. The domain's
/// `sabotage_domain::updates::sabo_scan_left`/`sabo_scan_right` stop at the table's edge and
/// `assert` past it, with a message that already names `$44E4` as what the machine reads
/// there; this witness establishes that the asserted state is **reachable from a legal
/// board**, so those asserts are an open contract (queued as P226a), not a proof of
/// impossibility.
#[test]
fn the_reseat_scan_stops_on_height_not_on_air_so_the_fresh_city_lets_it_walk_off_the_table() {
    use crate::ram_map::{
        GROUND_BASE, GROUND_CENTREWARD_LEFT_BASE, GROUND_CENTREWARD_RIGHT_BASE, GUN_DESTROY_TIMER,
    };
    // The byte the right half's scan reaches one step past the table, and the two the left
    // half reaches after X wraps — spelled from the table, never as fresh magic.
    let past_the_end = GROUND_BASE + sabotage_domain::GROUND_COLUMNS as u16;
    let wrapped_first = GROUND_BASE.wrapping_add(0xff);
    let wrapped_second = GROUND_BASE.wrapping_add(0x100);
    assert_eq!(
        past_the_end, 0x440d,
        "the table successor vs the ramp reader $40E4"
    );
    assert_eq!(
        wrapped_first, 0x44e4,
        "where X=$FF reads, per $5984 LDA $43E5,X"
    );
    assert_eq!(
        GROUND_CENTREWARD_RIGHT_BASE - GROUND_CENTREWARD_LEFT_BASE,
        2,
        "one table addressed twice: the comparison and the raise both reach the column next          to the candidate, one base above and one below"
    );

    // Lens 1 — the dig follows the stopper: the first column no lower than its centre-ward
    // neighbour is claimed, dug by one, and re-seeds the walk. ★This lens is not a
    // height-versus-nonzero test — on an otherwise empty table every nonzero column already
    // clears an empty neighbour. Lenses 2 and 4 are where the two readings part company.
    // on the far side of it, so it is the taller neighbour that gets claimed.
    let m = run_walker_scan(1, &[(12, 1), (13, 5)]);
    assert_eq!(
        m.peek(PARWALK_X_HI),
        13,
        "★the scan claimed column 13 — the first column that is no lower than its centre-ward
         neighbour (column 14 stands empty), and the walk re-seeds on the stopper"
    );
    assert_eq!(
        ground_moves(&m, &[(12, 1), (13, 5)]),
        vec![(13, 4), (14, 1)],
        "the stopper is dug and its centre-ward neighbour raised; the skipped column 12 keeps          its own height"
    );

    // Lens 2 — the board's own fresh city, left half: the walk leaves through column 0.
    let mut m = SemanticMachine::new();
    run_routine(&mut m, INIT_GAME);
    assert_eq!(
        (
            m.peek(GROUND_BASE + 16),
            m.peek(GROUND_BASE + 17),
            m.peek(GROUND_BASE + 21)
        ),
        (3, 4, 3),
        "the city init paints is shoulders 3 against a crest of 4 — the shoulder is the          lower side of the very comparison the scan uses"
    );
    assert_eq!(
        m.peek(GUN_DESTROY_TIMER),
        0,
        "gate: init leaves no gun timer running"
    );
    assert_eq!(m.peek(PARA_EXTRA_DROP) | m.peek(PARA_HORIZ_MVMT), 0);
    let code_fill = m.peek(wrapped_first);
    assert_eq!(code_fill, 0xff, "the backend fills code ranges with $FF");
    let fresh = ground_table(&m);
    m.poke(SABOTAGE_SIDE, 1);
    run_routine(&mut m, SABO_CYCLE_RESEAT);
    assert_eq!(
        m.peek(GUN_DESTROY_TIMER),
        0,
        "no sabotage on this frame: the scan never stopped on the shoulder, so it never          reached the CPX #$10 branch at all"
    );
    assert_eq!(
        moved_since(&m, &fresh),
        Vec::<(u16, u8)>::new(),
        "the table itself is untouched"
    );
    assert_eq!(
        (m.peek(wrapped_first), m.peek(wrapped_second)),
        (0xfe, 0x00),
        "★X wrapped to $FF, so the dig landed on $44E4 and the raise on $44E5 — outside the          40-byte table, one decrement and one increment all the same"
    );

    // Lens 3 — the right half leaves through the far end, onto the table's own successor.
    let mut m = SemanticMachine::new();
    run_routine(&mut m, INIT_GAME);
    let ramp = m.peek(past_the_end);
    assert_eq!(
        ramp, 0x50,
        "the loaded byte past the table, read by $40E4 LDA $440D,X"
    );
    let fresh = ground_table(&m);
    m.poke(SABOTAGE_SIDE, 2);
    run_routine(&mut m, SABO_CYCLE_RESEAT);
    assert_eq!(
        m.peek(GUN_DESTROY_TIMER),
        0,
        "same on the right: column 21 is skipped too"
    );
    assert_eq!(
        moved_since(&m, &fresh),
        vec![(39, 1)],
        "the raise is the table's last column — $43E4 + 40 is $440C = column 39"
    );
    assert_eq!(
        m.peek(past_the_end),
        ramp - 1,
        "★and the dig is the byte one past the table: the machine walks the walk setup off          the end and decrements the difficulty ramp's own entry"
    );

    // Lens 4 — a legal staircase still walks off; a shoulder level with a crest that is really
    // there restores the wall 【P223a】 named, and with it the untouched-table exit.
    // The crest column is part of the staircase: `init_game` paints it at 4, and the walk's
    // own raise adds one at a time, so `1/2/3/4` is a shape inside what the board produces.
    // own raise adds one at a time, so `1/2/3/4` is a shape inside what the board produces.
    let stairs = [(14, 1), (15, 2), (16, 3), (17, 4)];
    let m = run_walker_scan(1, &stairs);
    assert_eq!(
        (
            m.peek(GUN_DESTROY_TIMER),
            ground_moves(&m, &stairs).len(),
            m.peek(0x44e4)
        ),
        (0, 0, 0xfe),
        "★every column of the staircase sits below its centre-ward neighbour, so all four are
         skipped and the dig again lands on $44E4 — no column is poked to a height the
         board itself cannot reach"
    );
    // The crest has to be on the board for the wall to mean anything: with column 17 empty the
    // scan stops on 4-vs-0 for the wrong reason, and a shoulder of 3 stops there too — tooth T2
    // proved that vacuous shape bites nothing.
    let level = [(16, 4), (17, 4)];
    let m = run_walker_scan(1, &level);
    assert_eq!(
        (
            m.peek(GUN_DESTROY_TIMER),
            ground_moves(&m, &level).len(),
            m.peek(wrapped_first),
        ),
        (0xff, 0, 0xff),
        "★with the shoulder level with the crest the scan stops on its own centre: equality is
         not a borrow, so the gun timer is loaded, the table is untouched, and $44E4 is
         untouched — the wall is a height condition, not a column number"
    );
}

/// ★【P227a】What the machine does with a reseat scan that has **left the city**, on both
/// halves — and where the dig actually lands.
///
/// 【P225a】established *that* the city `init_game` paints lets the scan walk off the end of the
/// ground table (the shoulder of `3` sits below a crest of `4`, and the stop law is a height
/// comparison, so the shoulder is skipped like any other lower column). What it deliberately
/// left unmeasured is the rest of that frame: the walk is re-seeded on the raw `X` the scan
/// stopped at, and the byte the dig lands on is **live state** on one half and the game's
/// **own program** on the other.
///
/// Four lenses, in the order the asserts run:
///
/// 1. **The right half digs the head of the para-drop ramp, and the trooper then falls through
///    the city.** The raise is column 39 — still inside the table; the dig is
///    [`crate::ram_map::GROUND_PAST_END`], `$50 → $4F`. `$59BE STX $5B29` stores the raw
///    `X = 40`, and the same frame's own step walks it back onto column 39 (visible as the pair
///    `x_lo = 6`, `column = 39`), so the trooper *draws* legally while its stop row came from
///    `PARA_STOP_ROW[79]` — a read **63 bytes past** the 16-entry table, which answers `47`
///    rather than any height the city has. The animation mode comes out `2` and the extra drop
///    **134** = `(0x50 − 2) × 5` mod 256: from row 50 that is a `MoveDown` run deeper than the
///    whole ground band. The walk leaves the city and then falls past it.
/// 2. **The left half digs the program image itself.** `X` wraps to `$FF`, so the dig is
///    [`crate::ram_map::GROUND_WRAPPED_DIG`] (`$FF → $FE`) and the raise is
///    [`crate::ram_map::GROUND_WRAPPED_RAISE`] (`$FF → $00`) — both bytes of the loaded
///    program — while the 40-column table is left **untouched**. The walk re-seeds on column
///    `$FF`, mode `0`, extra drop `0`, and its row comes from the same garbage read one
///    level further out (`$4D4A + $FF` = `$4E48` = `$80`).
/// 3. ★**The byte that half digs is not slack after the table — it is the threshold the next
///    game runs on.** Both ramps are indexed at **entry 0** by the path that opens a game
///    (`$40AF LDX #$FF` into `$40DD INX`), so a game opened from the title carries
///    [`crate::ram_map::PARA_DROP_THRESHOLD`] = `$50` and
///    [`crate::ram_map::FLIER_CREATE_THRESHOLD`] = `$40`, each equal to its own ramp head byte;
///    at the title screen the same two bytes are still `0`, because the load happens on the
///    open-a-game door and nowhere else. A right-half dig would therefore hand the **next**
///    game a para-drop threshold one lower: the escape leaks across games instead of dying
///    with the walk.
/// 4. **Neither exit destroys the gun.** The scan stopped outside the table, so `CPX #$10` /
///    `CPX #$15` never match, [`crate::ram_map::GUN_DESTROY_TIMER`] stays `0`, and the flow
///    falls through into the drawer — which is why an escape draws at all.
///
/// ★What this batch does **not** do: it does not move the domain.
/// `sabotage_domain::updates::sabo_scan_left`/`sabo_scan_right` still stop at the table edge and
/// `assert` past it, so a domain ride that reached this state would panic instead of reproducing
/// lenses 1 and 2. Whether the state is reachable in play is measured, not assumed — see
/// [`crate::domain_survival_bot_tests::the_whole_game_keeps_every_reseat_scan_inside_the_city`],
/// which finds no escape in a three-life game. Owning the dig is queued as P227b; the left
/// half's two bytes are program bytes, which the domain should not own at all, so the two halves
/// will not close the same way.
#[test]
fn a_reseat_scan_that_leaves_the_fresh_city_digs_the_ramp_and_falls_through_the_floor() {
    use crate::ram_map::{
        DIFFICULTY, FLIER_CREATE_RAMP, FLIER_CREATE_THRESHOLD, GROUND_BASE, GROUND_PAST_END,
        GROUND_WRAPPED_DIG, GROUND_WRAPPED_RAISE, GUN_DESTROY_TIMER, PARA_DROP_RAMP,
        PARA_DROP_THRESHOLD, SABO_ANIM_MODE,
    };
    // The stop-row table the walk setup indexes (the domain's `PARA_STOP_ROW`), and the two
    // out-of-range indices the two escapes feed it. Spelled from the table's own length so the
    // 63 bytes of garbage are visible as a count, not as magic.
    const STOP_ROW_TABLE: u16 = 0x4d4a;
    let past_the_table = sabotage_domain::PARA_STOP_ROW.len() as u16 + 63;
    assert_eq!(
        (GROUND_PAST_END, GROUND_PAST_END - GROUND_BASE),
        (PARA_DROP_RAMP, sabotage_domain::GROUND_COLUMNS as u16),
        "one byte, two names: the ground table's successor is the para-drop ramp's head"
    );
    assert_eq!(
        (GROUND_WRAPPED_DIG, GROUND_WRAPPED_RAISE),
        (0x44e4, 0x44e5),
        "where a wrapped X digs and raises, per $59C1 DEC $43E5,X / $5999 INC $43E6,X"
    );

    // Lens 1 — the right half leaves through the far end.
    let mut m = SemanticMachine::new();
    run_routine(&mut m, INIT_GAME);
    let ramp = m.peek(GROUND_PAST_END);
    assert_eq!(ramp, 0x50, "the loaded head of the para-drop ramp");
    assert_eq!(m.peek(STOP_ROW_TABLE + past_the_table), 47);
    let fresh = ground_table(&m);
    m.poke(SABOTAGE_SIDE, 2);
    run_routine(&mut m, SABO_CYCLE_RESEAT);
    assert_eq!(
        moved_since(&m, &fresh),
        vec![(39, 1)],
        "the only ground column the escape touches is its own last one"
    );
    assert_eq!(
        m.peek(GROUND_PAST_END),
        ramp - 1,
        "★the dig is the ramp's head byte"
    );
    assert_eq!(
        (
            m.peek(PARWALK_X_HI),
            m.peek(PARWALK_X_LO),
            m.peek(PARA_HORIZ_MVMT),
            m.peek(PARWALK_Y),
        ),
        (39, 6, 6, 50),
        "★the walk re-seeded on the raw X = 40 and this frame's own step brought it back to \
         column 39; its row is the garbage stop row 47 + 4, moved by the mode table — the \
         trooper is drawn legally while standing on nothing"
    );
    assert_eq!(
        (m.peek(SABO_ANIM_MODE), m.peek(PARA_EXTRA_DROP)),
        (2, 134),
        "★mode 2 and a 134-row extra drop = (0x50 - 2) * 5 mod 256 — from row 50 that is a fall \
         past the whole ground band, because the dug 'height' 79 indexes 63 bytes past the \
         16-entry stop-row table"
    );
    assert_eq!(
        (m.peek(GUN_DESTROY_TIMER), m.peek(GROUND_WRAPPED_DIG)),
        (0, 0xff),
        "the right exit loads no gun timer and never reaches the left half's program bytes"
    );

    // Lens 2 — the left half leaves through the near end, into the program image.
    let mut m = SemanticMachine::new();
    run_routine(&mut m, INIT_GAME);
    let fresh = ground_table(&m);
    m.poke(SABOTAGE_SIDE, 1);
    run_routine(&mut m, SABO_CYCLE_RESEAT);
    assert_eq!(
        moved_since(&m, &fresh),
        Vec::<(u16, u8)>::new(),
        "the table itself is untouched — the escape spent both of its writes outside it"
    );
    assert_eq!(
        (m.peek(GROUND_WRAPPED_DIG), m.peek(GROUND_WRAPPED_RAISE)),
        (0xfe, 0x00),
        "★a decrement and an increment on two bytes of the loaded program"
    );
    assert_eq!(
        (
            m.peek(PARWALK_X_HI),
            m.peek(PARWALK_X_LO),
            m.peek(PARA_HORIZ_MVMT),
            m.peek(PARWALK_Y),
            m.peek(SABO_ANIM_MODE),
            m.peek(PARA_EXTRA_DROP),
        ),
        (0xff, 1, 6, 130, 0, 0),
        "★column $FF, row 130 — the same garbage read one level further out ($4D4A + $FF = \
         $4E48 = $80, +4, moved by the mode-0 table) — with no extra drop, because the wrapped \
         difference is 0 and the extra-drop branch never runs"
    );
    assert_eq!(
        (m.peek(GUN_DESTROY_TIMER), m.peek(GROUND_PAST_END)),
        (0, 0x50),
        "and symmetrically: no gun timer, and the right half's ramp head is left alone"
    );

    // Lens 3 — the dug byte is the threshold the next game opens with.
    let opened = boot_quiet_game(0x1234);
    assert_eq!(
        (
            opened.peek(DIFFICULTY),
            opened.peek(PARA_DROP_THRESHOLD),
            opened.peek(FLIER_CREATE_THRESHOLD),
        ),
        (0, 0x50, 0x40),
        "★a game opened from the title indexes BOTH ramps at entry 0 — its thresholds ARE the \
         ramp head bytes, so the byte the right-half escape digs is the value the next game \
         will run its para-drop law on"
    );
    assert_eq!(
        (
            opened.peek(PARA_DROP_THRESHOLD),
            opened.peek(FLIER_CREATE_THRESHOLD)
        ),
        (opened.peek(PARA_DROP_RAMP), opened.peek(FLIER_CREATE_RAMP)),
        "the threshold and the head byte are the same byte, not two numbers that happen to agree"
    );
    let mut parked = SemanticMachine::new();
    let _ = parked.boot_to_title(Some(0));
    assert_eq!(
        (
            parked.peek(PARA_DROP_THRESHOLD),
            parked.peek(FLIER_CREATE_THRESHOLD)
        ),
        (0, 0),
        "at the title the thresholds are still zero: the ramp load belongs to the open-a-game \
         door ($40AF LDX #$FF → $40DD INX), which is exactly why an escape before a restart \
        changes the next game rather than this one"
    );
}
