//! 【P292】the deep half of `$4D4A` (heights 5..=15) — the first
//! machine-verified witnesses for the entries 【P283b】's audit left as the
//! named breadth debt (r1): 「深半张表（高度 5..=15）无自然玩法证人——要么
//! 自然玩法永不产生它，要么得播种才能见」.
//!
//! **What was measured before this batch.** 【P230a】measured the ground
//! high-water `(4, 0, 17)` — the crown `init_game` paints — on both the
//! longest machine-verified game (5,128 frames) and the board-free ride:
//! the city never grows taller than birth, every lift is paid for by a dig
//! on the same column (heights monotone non-increasing). It also measured
//! the bytes past the table: `$4D5A` = `$10,$20,$40,$80`, then the hires
//! line-address table from `$4D5E`.
//!
//! **Why natural play cannot reach the deep half.** 【P52】(the free-fall
//! stimulus doc) found the natural barrier: the drop allocation's ground
//! guard refuses drops onto columns at height 4 or more, so a dropped
//! para's stop row stays at `$A5` (165) or lower — a drop never resolves
//! against a deep entry. The walker reseat lift (`ground[neighbour] += 1`)
//! is the only natural writer that could push a column past 4, and no
//! measured ride ever did. Heights ≥ 16 are a different story: the landing
//! check declines them by name (【P289b】`HeightOutsideTable`) — a board no
//! drop guard ever produces.
//!
//! **What this batch does.** The guard belongs to drop allocation, NOT to
//! the landing check — so the deep half is reachable by direct record poke,
//! the same door 【P52】used for the free-fall state (「the reachable
//! free-fall state is the direct poke」). This file seeds, for every height
//! 5..=15, a chute para (status `$7F`, one row per frame) on column 3 and a
//! free-fall para (status `$FF`, the permanent latch, three rows per frame)
//! on column 5, and rides the landing against the real ROM frame by frame:
//! the chute leg must end in SafeLanding (sound pair zero, ground lifted
//! `h → h+1`, no score — `$4B73`), the free-fall leg must end in the
//! collateral branch on a damaged unprotected column (ground dug
//! `h → h-1` — `$4B2F`, plus the `$4B4E` fall-through: +4 total). Every
//! frame `diff_fields` must be empty — the machine runs the same table
//! read, the same branch, the same score adds.
//!
//! **The walker barrier — and the decoy that suppresses it.** The deep
//! heights are themselves a walker stimulus: the detection's left sum
//! (columns 1..=15 ≥ 4, 【P289a】's `sabo_detect`) fires side 1 the moment
//! the two witness columns exist. While a witness para is live the SaboComm
//! busy scan (`status | old_status` of the eight records) defers the walk —
//! but the moment the witness paras land and retire, the next frame arms
//! the walk, and its reseat scan (left: from column 16 down, stop at the
//! first nonzero column) claims the collateral column and digs it a second
//! time. That is exactly why 【P52】's ride stayed stable (its ground sum
//! stayed under 4, so the detection never fired) while the deep half cannot
//! avoid it. A third record — the **decoy** — keeps one live chute para on
//! a ground-0 column for the whole span: its stop row is `$B4` (180), far
//! beyond the span's 12-row reach, so it never lands, and its liveness
//! holds the SaboComm deferral (and with it `check_sabotage_inner`'s early
//! return) for every frame. The ground changes this witness observes are
//! therefore exactly the two landing legs and nothing else.
//!
//! **The bit-mask bytes read mechanically.** Table entries 12..15 are the
//! machine's bit-mask bytes (`$4D56`, the 「unrelated table」【P230a】named),
//! but the landing check reads bytes mechanically: at heights 12..15 the
//! stop rows are `$01,$02,$04,$08` and the paras land at rows 1/2/4/8. The
//! witness pins the domain's faithfulness to that mechanical read — it does
//! not claim the ROM 「means」 them as stop rows. The stimulus placement
//! reads the machine's own bytes (`m.peek($4D4A+h)`), so the seed sits
//! machine-truth-high, and the direct layer below asserts
//! `PARA_STOP_ROW[h] == peek($4D4A+h)` for all 11 heights. The bit-mask
//! stop rows are 1/2/4/8, so the seed y uses `saturating_sub(2)` — the
//! placement parks at row 0 instead of wrapping u8.
//!
//! **What this batch does NOT prove.** (1) The deep spray rows' page ink —
//! the collateral branch merges its own body sprite at `table[h-1]`, which
//! for deep heights sits near the page top, outside the forced instrument's
//! fixed ink window (that sweep is queued as Part B). (2) Heights ≥ 16 —
//! the named decline, out of scope. (3) The height-15 witness lifts column
//! 3 to 16, one past the table — but inert inside the span: the census is
//! parked, the para retires, the decoy holds the walker dormant, and no
//! reader touches the column again.

use crate::domain_tick_frame_tests::{boot_quiet_game, diff_fields, quiet_input};
use crate::{SemanticMachine, MAIN};
use sabotage_domain::{tick, Bcd16, PARA_STOP_ROW};

/// The drop-event census gate (`$42D6`): parked at `$FF`, the DEC chain
/// never reaches zero inside the span and the census never runs.
const DROP_EVENT_COUNTER: u16 = 0x42d6;
/// The para record base (`$436D`, stride 5: status, old_status, x, y, old_y).
const PARA_BASE: u16 = 0x436d;
const PARA_STRIDE: u16 = 5;
/// The ground table base (`$43E5`, 40 columns).
const GROUND_BASE: u16 = 0x43e5;
/// The stop-row table (`$4D4A`): 12 landing rows, then the bit-mask bytes.
const STOP_ROW_TABLE: u16 = 0x4d4a;
/// The chute witness's column — SafeLanding lifts it.
const CHUTE_COLUMN: u8 = 3;
/// The free-fall witness's column — the collateral branch digs it
/// (damaged, unprotected: neither 16 nor 21).
const COLLATERAL_COLUMN: u8 = 5;
/// The decoy's column — a ground-0 column whose `$B4` stop row keeps its
/// chute para airborne for the whole span, holding the SaboComm deferral
/// that keeps the walker dormant (see the module doc).
const DECOY_COLUMN: u8 = 10;
/// An open chute: `is_chute` (i8 > 0), one row per frame.
const CHUTE_STATUS: u8 = 0x7f;
/// Free fall: the permanent latch `is_countdown` excludes; three rows per frame.
const FREE_FALL_STATUS: u8 = 0xff;
/// The deep half: every height 【P230a】/【P283b】left as the breadth debt.
const DEEP_HEIGHTS: [u8; 11] = [5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
/// The ride length: the free-fall leg lands on frame 0, the chute leg on
/// frame 1 (bit-mask heights) or 2 (landing rows); the rest is retired.
const RIDE_FRAMES: u32 = 12;

/// Seeds the deep-half board for `height`: both witness columns at
/// `height`, a chute para on column 3, a free-fall para on column 5 and a
/// decoy chute para on column 10, the two witnesses two rows above the
/// machine's own stop-row byte for that height (saturating), the census
/// parked, slots 3..8 cleared.
fn seed_deep_board(m: &mut SemanticMachine, height: u8) {
    m.poke(DROP_EVENT_COUNTER, 0xff);
    m.poke(GROUND_BASE + u16::from(CHUTE_COLUMN), height);
    m.poke(GROUND_BASE + u16::from(COLLATERAL_COLUMN), height);
    // The decoy's column stays at 0 so its stop row is `$B4` (180).
    m.poke(GROUND_BASE + u16::from(DECOY_COLUMN), 0);
    let stop_row = m.peek(STOP_ROW_TABLE + u16::from(height));
    let para_y = stop_row.saturating_sub(2);
    // The para record fields in `$436D` order: status, old_status, x, y,
    // old_y — the P52 convention (old_status/old_y zero: there is no
    // previous frame to erase).
    let paras = [
        [CHUTE_STATUS, 0u8, CHUTE_COLUMN, para_y, 0u8],
        [FREE_FALL_STATUS, 0, COLLATERAL_COLUMN, para_y, 0],
        // The decoy: a chute para at row 0 on a ground-0 column. It never
        // lands inside the span and its liveness holds the SaboComm
        // deferral, keeping the walker dormant (see the module doc).
        [CHUTE_STATUS, 0, DECOY_COLUMN, 0, 0],
    ];
    for (slot, para) in paras.iter().enumerate() {
        for (field, &value) in para.iter().enumerate() {
            m.poke(PARA_BASE + slot as u16 * PARA_STRIDE + field as u16, value);
        }
    }
    // Clear the remaining slots so only the three seeded records are live.
    for slot in 3..8u16 {
        for field in 0..PARA_STRIDE {
            m.poke(PARA_BASE + slot * PARA_STRIDE + field, 0);
        }
    }
}

/// 【P292】the deep-half witness: for every height 5..=15 the landing check
/// reads the machine's own stop-row byte, and the two legs — SafeLanding's
/// lift, the collateral branch's dig — resolve against the real ROM in
/// lockstep, frame by frame.
#[test]
fn the_deep_half_lifts_and_digs_against_the_machine_on_every_height() {
    for &height in &DEEP_HEIGHTS {
        let mut m = boot_quiet_game(0);
        seed_deep_board(&mut m, height);
        // The direct layer: the domain's table equals the machine's own bytes.
        assert_eq!(
            PARA_STOP_ROW[usize::from(height)],
            m.peek(STOP_ROW_TABLE + u16::from(height)),
            "height {height}: $4D4A+{height} disagrees with PARA_STOP_ROW"
        );
        let mut snap = m.domain_snapshot();
        let input = quiet_input();
        let mut lift_frame: Option<u32> = None;
        let mut dig_frame: Option<u32> = None;
        for frame in 0..RIDE_FRAMES {
            tick(&mut snap, input);
            let pc = m.run_frame(400_000);
            assert_eq!(
                pc, MAIN,
                "height {height} frame {frame}: the machine left the loop at pc=${pc:04X}"
            );
            let machine = m.domain_snapshot();
            let diffs = diff_fields(&snap, &machine);
            assert!(diffs.is_empty(), "height {height} frame {frame}: {diffs:?}");
            if lift_frame.is_none() && snap.ground[usize::from(CHUTE_COLUMN)] == height + 1 {
                lift_frame = Some(frame);
            }
            if dig_frame.is_none() && snap.ground[usize::from(COLLATERAL_COLUMN)] == height - 1 {
                dig_frame = Some(frame);
            }
        }
        assert!(
            dig_frame.is_some(),
            "height {height}: the collateral dig never landed"
        );
        assert!(
            lift_frame.is_some(),
            "height {height}: the SafeLanding lift never landed"
        );
        assert_eq!(
            snap.ground[usize::from(CHUTE_COLUMN)],
            height + 1,
            "height {height}: the chute column did not end lifted"
        );
        assert_eq!(
            snap.ground[usize::from(COLLATERAL_COLUMN)],
            height - 1,
            "height {height}: the collateral column did not end dug"
        );
        assert_eq!(
            snap.paras[0].status, 0,
            "height {height}: the chute record survived its landing"
        );
        assert_eq!(
            snap.paras[1].status, 0,
            "height {height}: the free-fall record survived its landing"
        );
        // The free-fall leg pays +4 (the `$4B2F` collateral add plus the
        // `$4B4E` fall-through add); SafeLanding pays nothing.
        assert_eq!(
            snap.score,
            Bcd16::new(4, 0),
            "height {height}: the score is not the collateral +4"
        );
    }
}
